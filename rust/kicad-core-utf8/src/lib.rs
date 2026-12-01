// SPDX-License-Identifier: GPL-3.0-or-later
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

//! Portable port of KiCad's `libs/core/utf8.cpp` at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7
//! (unit `libs.core.application.ui.p001`): the `UTF8` members that convert through wxWidgets'
//! `wxConvUTF8` or write to a `std::ostream`, as [`Utf8Wx`] (implemented for
//! [`kicad_core::utf8::Utf8`], so they are methods of the accepted type) and [`insert`]. The unit's
//! other two bodies, `UTF8::uni_forward` and `IsUTF8`, need only bytes and are
//! `kicad_core::utf8_source`; [`utf8_cpp`] gathers all of them.
//!
//! The wxWidgets behaviour is that of 3.2.4 on the pinned `wxUSE_UNICODE_WCHAR` build (32-bit
//! signed `wchar_t`), where `wxConvUTF8` is a `wxMBConvStrictUTF8` (`src/common/strconv.cpp`):
//!
//! * encoding (`FromWChar`) masks each unit with 0x7FFFFFFF and writes one to four bytes up to
//!   0x10FFFF, surrogates included; a larger code reaches `wxFAIL_MSG( "trying to encode
//!   undefined Unicode character" )` (`strconv.cpp:1165`) and fails. This is the accepted
//!   `kicad_font::wx_conv::strict_utf8`; `wxString::utf8_str()` is its `utf8_str`.
//! * decoding (`ToWChar`) checks only the lead byte (80..C1 and F5..FF are rejected) and the
//!   `10xxxxxx` form of the continuation bytes, so overlong forms, surrogates and codes up to
//!   0x13FFFF decode; any failure gives the empty string. This is the accepted
//!   `kicad_map_helpers::wx_string::WxString::from_utf8`.
//!
//! # Assertions
//!
//! The strict encoder's `wxFAIL_MSG` calls the caller's [`OnAssert`] with
//! [`WxAssert::header`] `strconv.cpp` ([`STRCONV`]); a returning handler continues as the
//! reference does when wx's default handler returns (the conversion then fails), an error stops
//! the body there. The production callee is `kicad_core::utf8_source::deferred_assert`, a
//! deferral naming this unit.

extern crate alloc;

use alloc::vec::Vec;
use core::ffi::CStr;

use kicad_core::ui_header::{OnAssert, UiHeaderError, UiResult, WxAssert, WX_ON_ASSERT};
use kicad_core::utf8::Utf8;
use kicad_font::wx_conv::{self, ConvError};
use kicad_font::FontError;
use kicad_map_helpers::wx_string::{WChar, WxError, WxString};
use kicad_wx_stl_compat::ostream::{
    check_resources, CallContext, InsertError, OStream, StreamHost,
};

pub use kicad_core::utf8_source::{deferred_assert, is_utf8, UNIT};

/// The unit record's `rust_module`: every body of `libs/core/utf8.cpp`.
pub mod utf8_cpp {
    pub use crate::{deferred_safe_convert, insert, Utf8Wx};
    pub use kicad_core::utf8::Utf8;
    pub use kicad_core::utf8_source::{
        deferred_assert, is_utf8, INVALID_CONTINUATION_2, INVALID_CONTINUATION_3,
        INVALID_CONTINUATION_4, INVALID_START,
    };
}

/// The pinned file of the strict encoder's assertion, as [`WxAssert::header`] names it.
pub const STRCONV: &str = "strconv.cpp";

/// The strict encoder's `wxFAIL_MSG` (`strconv.cpp:1165`, `wxMBConvStrictUTF8::FromWChar`), as
/// this crate's handlers receive it.
pub const STRICT_UTF8_ASSERT: WxAssert = WxAssert {
    header: STRCONV,
    line: wx_conv::STRICT_UTF8_ASSERT.line,
    function: wx_conv::STRICT_UTF8_ASSERT.function,
    condition: wx_conv::STRICT_UTF8_ASSERT.condition,
    message: wx_conv::STRICT_UTF8_ASSERT.message,
};

const fn alloc_error(upstream: &'static str) -> UiHeaderError {
    UiHeaderError::Alloc { upstream }
}

/// The handler error of a stopped conversion, when the handler's own error was not kept.
const STOPPED: UiHeaderError = UiHeaderError::Unported {
    upstream: WX_ON_ASSERT,
    unit: UNIT,
};

/// Run a `kicad_font::wx_conv` conversion with `on_assert` as its handler: the encoder's
/// assertion reaches `on_assert` as [`STRICT_UTF8_ASSERT`], and an error `on_assert` returns
/// stops the conversion and is returned unchanged.
fn with_handler<T>(
    on_assert: &mut OnAssert<'_>,
    upstream: &'static str,
    convert: impl FnOnce(&mut wx_conv::OnAssert<'_>) -> Result<T, ConvError>,
) -> UiResult<T> {
    let mut stopped = None;
    let outcome = {
        let mut bridge = |at: &wx_conv::WxAssert| -> Result<(), FontError> {
            let mapped = WxAssert {
                header: STRCONV,
                line: at.line,
                function: at.function,
                condition: at.condition,
                message: at.message,
            };
            on_assert(&mapped).map_err(|error| {
                stopped = Some(error);
                FontError::Unported {
                    upstream: WX_ON_ASSERT,
                    unit: UNIT,
                }
            })
        };
        convert(&mut bridge)
    };
    match outcome {
        Ok(value) => Ok(value),
        Err(ConvError::Alloc) => Err(alloc_error(upstream)),
        Err(ConvError::Font(_)) => Err(stopped.unwrap_or(STOPPED)),
    }
}

fn wx_error(error: WxError) -> UiHeaderError {
    match error {
        WxError::Alloc { .. } | WxError::CapacityExceeded { .. } => alloc_error("wxString"),
    }
}

/// `(const char*) o.utf8_str()`: the bytes up to the first NUL of `wxString::utf8_str()`.
fn utf8_str(o: &WxString, on_assert: &mut OnAssert<'_>) -> UiResult<Vec<u8>> {
    with_handler(on_assert, "wxString::utf8_str", |handler| {
        wx_conv::utf8_str(o, handler)
    })
}

/// `wxString( c_str(), wxConvUTF8 )`: the bytes before the first NUL, decoded by the strict
/// decoder (`ConvertStr( psz, npos, conv )`, empty on failure), then, because this constructor
/// builds its `std::wstring` from the converted buffer's pointer alone, cut at the first NUL
/// unit (an overlong `E0 80 80` decodes to one).
fn decode(bytes: &[u8]) -> UiResult<WxString> {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    let text = bytes.get(..end).unwrap_or_default();
    let mut c_string = Vec::new();
    c_string
        .try_reserve_exact(text.len().saturating_add(1))
        .map_err(|_| alloc_error("UTF8::wx_str"))?;
    c_string.extend_from_slice(text);
    c_string.push(0);
    let c_str = CStr::from_bytes_with_nul(&c_string).map_err(|_| alloc_error("UTF8::wx_str"))?;
    let converted = WxString::from_utf8(Some(c_str)).map_err(wx_error)?;
    let units = converted.units();
    match units.iter().position(|&unit| unit == 0) {
        Some(nul) => WxString::from_units(units.get(..nul).unwrap_or_default()).map_err(wx_error),
        None => Ok(converted),
    }
}

/// The constructor's name, as its errors report it.
const FROM_WCHAR: &str = "UTF8::UTF8(const wchar_t*)";

/// wx 3.2.4's `wxSafeConvertWX2MB` (`include/wx/strconv.h`): `wxConvWhateverWorks.cWC2MB`.
pub const WX_SAFE_CONVERT_WX2MB: &str = "wxSafeConvertWX2MB";

/// The production `wxSafeConvertWX2MB( txt )` of `UTF8( const wchar_t* )`'s `catch( ... )`:
/// deferred. `wxConvWhateverWorks` tries the C library's converter for the process's locale
/// before strict UTF-8, and no unit ports it; the call is reached from `utf8.cpp`'s own body,
/// so the deferral names this unit. `txt` is the units before the first NUL unit.
///
/// # Errors
/// Always the [`UiHeaderError::Unported`] deferral.
pub fn deferred_safe_convert(_txt: &[WChar]) -> UiResult<Vec<u8>> {
    // UNPORTED(libs.core.application.ui.p001): wxSafeConvertWX2MB
    Err(UiHeaderError::Unported {
        upstream: WX_SAFE_CONVERT_WX2MB,
        unit: UNIT,
    })
}

/// `UTF8( const wchar_t* )` with its `try` block and its recovery as parameters: `units` are the
/// units before the first NUL unit. An allocation failure of the `try` block (the `catch( ... )`)
/// continues with `m_s.assign( recover( txt ) )`, whose own allocation failure propagates; every
/// other error of the `try` block propagates unchanged. An error the assertion handler returns
/// stops the body where it is (the [`OnAssert`] contract) whatever its variant, so it is told
/// apart from the `try` block's own allocation failures by its origin, not by its variant.
fn from_wchar_with(
    units: &[WChar],
    on_assert: &mut OnAssert<'_>,
    attempt: impl FnOnce(&[WChar], &mut OnAssert<'_>) -> UiResult<Utf8>,
    recover: impl FnOnce(&[WChar]) -> UiResult<Vec<u8>>,
) -> UiResult<Utf8> {
    let mut host_stopped = false;
    let outcome = {
        let mut tracking = |at: &WxAssert| {
            let result = on_assert(at);
            if result.is_err() {
                host_stopped = true;
            }
            result
        };
        attempt(units, &mut tracking)
    };
    match outcome {
        Err(UiHeaderError::Alloc { .. }) if !host_stopped => {
            // catch( ... ): auto string = wxSafeConvertWX2MB( txt ); m_s.assign( string );
            // `string` is a wxCharBuffer, so the assignment takes it as a C string: the bytes
            // before its first NUL.
            let string = recover(units)?;
            let end = string.iter().position(|&b| b == 0).unwrap_or(string.len());
            Utf8::from_string(string.get(..end).unwrap_or_default())
        }
        other => other,
    }
}

/// `UTF8( const wchar_t* )`'s `try` block for the units before the first NUL unit.
fn convert_wchar(units: &[WChar], on_assert: &mut OnAssert<'_>) -> UiResult<Utf8> {
    // std::vector< char > temp( wcslen( txt ) * 4 + 1 ), zeroed.
    let size = units
        .len()
        .checked_mul(4)
        .and_then(|n| n.checked_add(1))
        .ok_or(alloc_error(FROM_WCHAR))?;
    let mut temp = Vec::new();
    temp.try_reserve_exact(size)
        .map_err(|_| alloc_error(FROM_WCHAR))?;
    for &unit in units {
        // FromWChar writes each character in full before reading the next, and the buffer has
        // room for four bytes per unit, so its `dstLen < len` checks never stop it.
        let encoded = with_handler(on_assert, FROM_WCHAR, |handler| {
            wx_conv::strict_utf8(core::slice::from_ref(&unit), handler)
        })?;
        match encoded {
            Some(bytes) => temp.extend_from_slice(&bytes),
            // wxFAIL_MSG returned; break: wxCONV_FAILED, which the body ignores.
            None => break,
        }
    }
    // m_s.assign( temp.data() ): up to the first NUL byte (the zeroed tail ends it).
    let end = temp.iter().position(|&b| b == 0).unwrap_or(temp.len());
    Utf8::from_string(temp.get(..end).unwrap_or_default())
}

/// The `libs/core/utf8.cpp` members of `UTF8` that convert through `wxConvUTF8`.
pub trait Utf8Wx: Sized {
    /// `UTF8( const wxString& o )`: `m_s( (const char*) o.utf8_str() )`, the strict encoding of
    /// all of `o`'s units read as a C string (to the first NUL byte, from a NUL unit or a unit
    /// 0x80000000), or empty when the encoding fails after its assertion.
    ///
    /// # Errors
    /// The assertion handler's error, or [`UiHeaderError::Alloc`].
    fn from_wx_string(o: &WxString, on_assert: &mut OnAssert<'_>) -> UiResult<Self>;

    /// `UTF8( const wchar_t* txt )`. `txt` is the array the pointer points to: its units up to
    /// the first NUL unit (`wcslen`), or all of them when it has none (the terminator then
    /// follows them).
    ///
    /// The body sizes a zeroed `std::vector<char>` of `wcslen( txt ) * 4 + 1` bytes, calls
    /// `wxConvUTF8.WC2MB( temp.data(), txt, temp.size() )`, i.e. one `FromWChar` with an implicit
    /// length, and assigns `temp.data()` as a C string. The encoder writes each character before
    /// it reads the next and stops at a code above U+10FFFF after its assertion, so the result
    /// is the encoding of the units before the first such code (whose failure `WC2MB` reports
    /// and the body ignores), cut at the first NUL byte. `shrink_to_fit` changes no observable
    /// value.
    ///
    /// The `catch( ... )` covers the whole `try` block: the vector, the conversion and
    /// `m_s.assign`. When any of them cannot allocate, the body continues with
    /// `m_s.assign( wxSafeConvertWX2MB( txt ) )`, wx 3.2.4's `wxConvWhateverWorks.cWC2MB( txt )`
    /// (the C library's locale converter first, then strict UTF-8), which can succeed where the
    /// first attempt failed. That recovery depends on the process's C locale and is not ported:
    /// it is the typed deferral [`deferred_safe_convert`], after which the assignment of its
    /// result is implemented. An assertion handler's error is not an exception and does not
    /// reach the `catch`.
    ///
    /// # Errors
    /// The assertion handler's error; [`UiHeaderError::Unported`] naming `wxSafeConvertWX2MB`
    /// when the `try` block cannot allocate; [`UiHeaderError::Alloc`] only when the assignment
    /// after the recovery cannot allocate (outside the `catch`, as in the reference).
    fn from_wchar(txt: &[WChar], on_assert: &mut OnAssert<'_>) -> UiResult<Self>;

    /// `UTF8& operator=( const wxString& o )`: `m_s = (const char*) o.utf8_str()`, as
    /// [`Self::from_wx_string`]. Returns `*this`.
    ///
    /// # Errors
    /// The assertion handler's error (the string is then unchanged), or
    /// [`UiHeaderError::Alloc`].
    fn assign_wx_string(
        &mut self,
        o: &WxString,
        on_assert: &mut OnAssert<'_>,
    ) -> UiResult<&mut Self>;

    /// `UTF8& operator+=( unsigned w_ch )`: one byte for `w_ch <= 0x7F`; otherwise the bytes
    /// of `UTF8( wide_chr )` for the two-unit array `{ wchar_t( w_ch ), 0 }` (the conversion to
    /// `wchar_t` keeps the 32 bits, so a value from 0x80000000 is negative and the encoder masks
    /// it to 31 bits: 0x80000041 appends `A`, 0x80000000 a NUL byte that ends the C string, so
    /// nothing; a code above U+10FFFF appends nothing after its assertion). Returns `*this`.
    ///
    /// # Errors
    /// The assertion handler's error (the string is then unchanged), or
    /// [`UiHeaderError::Alloc`].
    fn append_unicode(&mut self, w_ch: u32, on_assert: &mut OnAssert<'_>) -> UiResult<&mut Self>;

    /// `wxString wx_str() const`: `wxString( c_str(), wxConvUTF8 )`, the strict decoding of the
    /// bytes before the first NUL, empty when it fails, cut at the first NUL unit. No assertion
    /// is reachable.
    ///
    /// # Errors
    /// [`UiHeaderError::Alloc`].
    fn wx_str(&self) -> UiResult<WxString>;

    /// `operator wxString() const`: the same body as [`Self::wx_str`].
    ///
    /// # Errors
    /// [`UiHeaderError::Alloc`].
    fn to_wx_string(&self) -> UiResult<WxString>;
}

impl Utf8Wx for Utf8 {
    fn from_wx_string(o: &WxString, on_assert: &mut OnAssert<'_>) -> UiResult<Self> {
        Utf8::from_string(&utf8_str(o, on_assert)?)
    }

    fn from_wchar(txt: &[WChar], on_assert: &mut OnAssert<'_>) -> UiResult<Self> {
        let length = txt.iter().position(|&unit| unit == 0).unwrap_or(txt.len());
        let units = txt.get(..length).unwrap_or_default();
        from_wchar_with(units, on_assert, convert_wchar, deferred_safe_convert)
    }

    fn assign_wx_string(
        &mut self,
        o: &WxString,
        on_assert: &mut OnAssert<'_>,
    ) -> UiResult<&mut Self> {
        let bytes = utf8_str(o, on_assert)?;
        self.assign_string(&bytes)
    }

    fn append_unicode(&mut self, w_ch: u32, on_assert: &mut OnAssert<'_>) -> UiResult<&mut Self> {
        if w_ch <= 0x7F {
            // m_s.operator+=( char( w_ch ) )
            return self.append_char(w_ch as u8);
        }
        // wchar_t wide_chr[2] = { w_ch, 0 }: the unsigned value's 32 bits as a signed wchar_t.
        let wide_chr = [WChar::from_ne_bytes(w_ch.to_ne_bytes()), 0];
        let substr = Utf8::from_wchar(&wide_chr, on_assert)?;
        self.append_utf8(&substr)
    }

    fn wx_str(&self) -> UiResult<WxString> {
        decode(self.c_str())
    }

    fn to_wx_string(&self) -> UiResult<WxString> {
        decode(self.c_str())
    }
}

/// `std::ostream& operator<<( std::ostream& aStream, const UTF8& aRhs )`:
/// `aStream << static_cast<const std::string&>( aRhs )`, libstdc++'s string inserter
/// (`__ostream_insert` of every byte, embedded NULs included, padded to `width()` with `fill()`),
/// on the accepted [`OStream`] model in `context`. Returns the same stream.
///
/// # Errors
/// What the stream propagates ([`InsertError`]), including the port's refusal of a width the
/// model does not pad into an unbounded buffer.
pub fn insert<'a, H: StreamHost>(
    stream: &'a mut OStream<H>,
    rhs: &Utf8,
    context: CallContext,
) -> Result<&'a mut OStream<H>, InsertError<H::Exception>> {
    check_resources(stream)?;
    stream.insert_string(rhs.as_string(), context)?;
    Ok(stream)
}

#[cfg(test)]
mod tests;
