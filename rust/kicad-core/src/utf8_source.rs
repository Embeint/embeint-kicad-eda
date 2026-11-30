// SPDX-License-Identifier: GPL-3.0-or-later
//! `libs/core/utf8.cpp` (unit [`UTF8_SOURCE_UNIT`]): `UTF8::uni_forward` and `IsUTF8`.
//!
//! These two bodies need nothing but bytes and the wx assertion host, so they live next to the
//! `uni_iter` members that call `uni_forward` ([`crate::utf8`]). The members of `utf8.cpp` that
//! convert through wxWidgets' `wxConvUTF8` or write to a `std::ostream` (`UTF8( const wxString& )`,
//! `UTF8( const wchar_t* )`, `operator=( const wxString& )`, `operator+=( unsigned )`, `wx_str()`,
//! `operator wxString()` and `operator<<`) are in the crate `kicad_core_utf8`, which extends
//! [`Utf8`] with them: they need the accepted wx encoder (`kicad_font`) and `std::ostream` model
//! (`kicad_wx_stl_compat`), whose `kicad-math` closure this crate stays free of.
//!
//! # Assertions
//!
//! `uni_forward` reaches `wxFAIL_MSG` for an invalid sequence only when `aResult` is not null.
//! The handler is the caller's [`OnAssert`] (see [`crate::ui_header`]): a returning handler
//! continues as the reference does when wx's default handler returns, an error stops the body
//! there. The production callee, [`deferred_assert`], is a typed deferral naming this unit, whose
//! body reaches the assertion.

use core::ffi::CStr;

use crate::ui_header::{
    OnAssert, UiHeaderError, UiResult, WxAssert, FAIL_CONDITION, UTF8_SOURCE_UNIT, WX_ON_ASSERT,
};
use crate::utf8::Utf8;

/// This unit: `libs/core/utf8.cpp`.
pub const UNIT: &str = UTF8_SOURCE_UNIT;

/// The pinned source the assertions below are in, as [`WxAssert::header`] names it.
pub const SOURCE: &str = "utf8.cpp";

/// `wxFAIL_MSG( wxS( "uni_forward: invalid start byte" ) )`, `utf8.cpp:106`.
pub const INVALID_START: WxAssert = WxAssert {
    header: SOURCE,
    line: 106,
    function: "uni_forward",
    condition: FAIL_CONDITION,
    message: "uni_forward: invalid start byte",
};

const fn invalid_continuation(line: u32) -> WxAssert {
    WxAssert {
        header: SOURCE,
        line,
        function: "uni_forward",
        condition: FAIL_CONDITION,
        message: "uni_forward: invalid continuation byte",
    }
}

/// The two-byte sequence's `wxFAIL_MSG`, `utf8.cpp:115`.
pub const INVALID_CONTINUATION_2: WxAssert = invalid_continuation(115);
/// The three-byte sequence's `wxFAIL_MSG`, `utf8.cpp:134`.
pub const INVALID_CONTINUATION_3: WxAssert = invalid_continuation(134);
/// The four-byte sequence's `wxFAIL_MSG`, `utf8.cpp:154`.
pub const INVALID_CONTINUATION_4: WxAssert = invalid_continuation(154);

/// The production `wxOnAssert` of this unit's bodies: deferred. No unit ports the wx assertion
/// handler; the call is reached from `utf8.cpp`'s own bodies, so the deferral names this unit.
pub fn deferred_assert(_assert: &WxAssert) -> UiResult<()> {
    // UNPORTED(libs.core.application.ui.p001): wxOnAssert
    Err(UiHeaderError::Unported {
        upstream: WX_ON_ASSERT,
        unit: UTF8_SOURCE_UNIT,
    })
}

/// `uni_forward`'s `utf8_len` table for lead bytes 0x80..=0xFF (the top half the source omits):
/// the sequence length, 0 for an illegal prefix (RFC 3629: 80..C1 and F5..FF).
const UTF8_LEN: [u8; 128] = {
    let mut table = [0u8; 128];
    let mut i = 0;
    while i < 128 {
        let lead = 0x80 + i;
        table[i] = match lead {
            0xC2..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF4 => 4,
            _ => 0,
        };
        i += 1;
    }
    table
};

/// Reading past the bytes the caller says `aSequence` points to.
const READ_PAST: UiHeaderError = UiHeaderError::Undefined {
    upstream: "UTF8::uni_forward",
    reason: "reading past the end of the sequence",
};

impl Utf8 {
    /// `static int UTF8::uni_forward( const unsigned char* aSequence, unsigned* aResult )`.
    ///
    /// `sequence` is what `aSequence` points to: the bytes the body may read, in order. The body
    /// reads the lead byte and then only the continuation bytes it checks, stopping at the first
    /// that is not `10xxxxxx` (a NUL never is), so a NUL-terminated string, or a position in a
    /// `std::string` with its terminator, is always long enough. Reading beyond `sequence` is
    /// refused as [`UiHeaderError::Undefined`].
    ///
    /// `result` is `aResult`: `None` for a null pointer, otherwise the assertion handler of the
    /// `wxFAIL_MSG` the body then reaches for an invalid sequence. Returns the count (0 for an
    /// invalid sequence, which leaves `*aResult` unwritten) and the value stored through
    /// `aResult`, `None` when nothing is stored.
    ///
    /// As the source does, a two-byte sequence is not checked for an overlong form (C0 and C1
    /// are illegal leads), a three-byte one rejects E0 followed by less than A0 but accepts the
    /// UTF-16 surrogates ED A0..BF, and a four-byte one rejects F0 followed by less than 90 and
    /// F4 followed by more than 8F.
    ///
    /// # Errors
    /// The assertion handler's error; [`UiHeaderError::Undefined`] for a read beyond `sequence`.
    pub fn uni_forward(
        sequence: &[u8],
        result: Option<&mut OnAssert<'_>>,
    ) -> UiResult<(i32, Option<u32>)> {
        let byte = |i: usize| sequence.get(i).copied().ok_or(READ_PAST);
        let continuation = |b: u8| b & 0xC0 == 0x80;
        let s0 = byte(0)?;
        let wants = result.is_some();
        if s0 < 0x80 {
            return Ok((1, wants.then_some(u32::from(s0))));
        }
        // if( aResult ) wxFAIL_MSG( ... ); return 0;
        let fail =
            |at: &WxAssert, result: Option<&mut OnAssert<'_>>| -> UiResult<(i32, Option<u32>)> {
                if let Some(on_assert) = result {
                    on_assert(at)?;
                }
                Ok((0, None))
            };
        let len = UTF8_LEN.get(usize::from(s0 - 0x80)).copied().unwrap_or(0);
        let lead = u32::from(s0);
        let ch = match len {
            2 => {
                let s1 = byte(1)?;
                if !continuation(s1) {
                    return fail(&INVALID_CONTINUATION_2, result);
                }
                ((lead & 0x1F) << 6) + (u32::from(s1) & 0x3F)
            }
            3 => {
                // The || chain reads s[1], then s[2] only when s[1] is a continuation byte.
                let s1 = byte(1)?;
                if !continuation(s1) {
                    return fail(&INVALID_CONTINUATION_3, result);
                }
                let s2 = byte(2)?;
                if !continuation(s2) || (s0 == 0xE0 && s1 < 0xA0) {
                    return fail(&INVALID_CONTINUATION_3, result);
                }
                ((lead & 0x0F) << 12) + ((u32::from(s1) & 0x3F) << 6) + (u32::from(s2) & 0x3F)
            }
            4 => {
                let s1 = byte(1)?;
                if !continuation(s1) {
                    return fail(&INVALID_CONTINUATION_4, result);
                }
                let s2 = byte(2)?;
                if !continuation(s2) {
                    return fail(&INVALID_CONTINUATION_4, result);
                }
                let s3 = byte(3)?;
                if !continuation(s3) || (s0 == 0xF0 && s1 < 0x90) || (s0 == 0xF4 && s1 > 0x8F) {
                    return fail(&INVALID_CONTINUATION_4, result);
                }
                ((lead & 0x7) << 18)
                    + ((u32::from(s1) & 0x3F) << 12)
                    + ((u32::from(s2) & 0x3F) << 6)
                    + (u32::from(s3) & 0x3F)
            }
            // default: case 0:
            _ => return fail(&INVALID_START, result),
        };
        // len is 2, 3 or 4 here.
        Ok((i32::from(len), wants.then_some(ch)))
    }

    /// `UTF8::uni_forward( it, nullptr )` at a position of this string (no assertion is
    /// reachable): the count it returns for the bytes it may read there, 0 for an invalid
    /// sequence. A caller can tell from it whether `operator*` would read an unstored result.
    ///
    /// # Errors
    /// [`UiHeaderError::Undefined`] for a null iterator or a position outside the string.
    pub fn forward_count(&self, it: &crate::utf8::UniIter) -> UiResult<i32> {
        let sequence = self.sequence_at(it)?;
        Ok(Self::uni_forward(sequence.as_slice(), None)?.0)
    }

    /// `uni_iter::operator*()` and `operator->()` on an iterator of this string, with the genuine
    /// [`Self::uni_forward`] (a non-null `aResult`): an invalid sequence reaches its `wxFAIL_MSG`
    /// (`on_assert`) and then the read of the uninitialized result, refused as undefined.
    ///
    /// # Errors
    /// As [`Self::code_point_with`].
    pub fn code_point(
        &self,
        it: &crate::utf8::UniIter,
        on_assert: &mut OnAssert<'_>,
    ) -> UiResult<u32> {
        self.code_point_with(it, &mut |sequence: &[u8], want: bool| {
            if want {
                Self::uni_forward(sequence, Some(&mut *on_assert))
            } else {
                Self::uni_forward(sequence, None)
            }
        })
    }
}

/// `bool IsUTF8( const char* aString )` on a string that starts its array: [`is_utf8_in`] with
/// no element before `aString`. This is the adapter's storage contract (`std::string::c_str()`
/// points to the first element of the string's buffer).
///
/// # Errors
/// As [`is_utf8_in`]: [`UiHeaderError::Undefined`] for a length that wraps to a negative `int`,
/// since `next + len` then leaves the string's array.
pub fn is_utf8(string: &CStr) -> UiResult<bool> {
    is_utf8_in(string, 0)
}

/// `bool IsUTF8( const char* aString )`: whether `uni_forward` (with a null `aResult`, so no
/// assertion) walks the string's bytes to exactly its end.
///
/// `string` is what `aString` points to, and `preceding` the number of elements of the same
/// array before it: `aString` may point into a larger array, and `&CStr` alone does not say
/// whether its first byte is the array's first element.
///
/// `int len = strlen( aString )` keeps the low 32 bits of the length as a signed `int`, so a
/// string of 2^32 bytes counts as empty (true) and one whose length wraps to a smaller positive
/// value is checked only that far; a sequence may then step past `end`, which the source answers
/// with `false`. A length that wraps to a negative `int` puts `end = next + len` `-len` elements
/// before `aString`: within the array (`preceding >= -len`) the loop is skipped and `next > end`
/// returns `false`, as the source does; beyond its start the pointer arithmetic is undefined and
/// refused.
///
/// # Errors
/// [`UiHeaderError::Undefined`] for a length that wraps to a negative `int` larger in magnitude
/// than `preceding`.
pub fn is_utf8_in(string: &CStr, preceding: usize) -> UiResult<bool> {
    let bytes = string.to_bytes_with_nul();
    let strlen = u64::try_from(bytes.len().saturating_sub(1)).unwrap_or(u64::MAX);
    walk(bytes, strlen, preceding)
}

/// `IsUTF8`'s body for the bytes `aString` points to (its terminator included), its `strlen`
/// and the `preceding` elements of its array.
fn walk(bytes: &[u8], strlen: u64, preceding: usize) -> UiResult<bool> {
    // size_t -> int: the low 32 bits, as two's complement.
    let low = (strlen & 0xFFFF_FFFF) as u32;
    let len = i32::from_ne_bytes(low.to_ne_bytes());
    if len == 0 {
        return Ok(true);
    }
    let Ok(end) = usize::try_from(len) else {
        // end = next + len: -len elements before aString (at most 2^31).
        let before = usize::try_from(len.unsigned_abs()).unwrap_or(usize::MAX);
        if before > preceding {
            return Err(UiHeaderError::Undefined {
                upstream: "IsUTF8",
                reason: "a length that wraps to a negative int points before the string's array",
            });
        }
        // while( next < end ) is skipped; next > end.
        return Ok(false);
    };
    let mut next = 0usize;
    while next < end {
        let rest = bytes.get(next..).ok_or(READ_PAST)?;
        let (char_len, _) = Utf8::uni_forward(rest, None)?;
        if char_len == 0 {
            return Ok(false);
        }
        // A positive count of at most 4.
        next += usize::try_from(char_len).map_err(|_| READ_PAST)?;
    }
    // uni_forward() should find the exact end if it is truly UTF8
    if next > end {
        return Ok(false);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn forward(bytes: &[u8], want: bool) -> (i32, Option<u32>, Vec<WxAssert>) {
        let mut seen = Vec::new();
        let mut record = |at: &WxAssert| {
            seen.push(*at);
            Ok(())
        };
        let mut buffer = bytes.to_vec();
        buffer.push(0);
        let (count, value) = if want {
            Utf8::uni_forward(&buffer, Some(&mut record))
        } else {
            Utf8::uni_forward(&buffer, None)
        }
        .unwrap_or((-1, None));
        (count, value, seen)
    }

    #[test]
    fn decodes_and_rejects_as_the_source() {
        assert_eq!(forward(b"A", true), (1, Some(0x41), vec![]));
        assert_eq!(forward(b"", true), (1, Some(0), vec![]));
        assert_eq!(forward(b"A", false), (1, None, vec![]));
        assert_eq!(forward(&[0xC3, 0xA9], true), (2, Some(0xE9), vec![]));
        // Surrogates pass; E0 below A0 does not.
        assert_eq!(
            forward(&[0xED, 0xA0, 0x80], true),
            (3, Some(0xD800), vec![])
        );
        assert_eq!(
            forward(&[0xE0, 0x9F, 0xBF], true),
            (0, None, vec![INVALID_CONTINUATION_3])
        );
        assert_eq!(forward(&[0xE0, 0xA0, 0x80], true), (3, Some(0x800), vec![]));
        assert_eq!(
            forward(&[0xF4, 0x8F, 0xBF, 0xBF], true),
            (4, Some(0x10_FFFF), vec![])
        );
        assert_eq!(
            forward(&[0xF4, 0x90, 0x80, 0x80], true),
            (0, None, vec![INVALID_CONTINUATION_4])
        );
        assert_eq!(forward(&[0xF0, 0x8F, 0xBF, 0xBF], false), (0, None, vec![]));
        assert_eq!(forward(&[0xC0, 0x80], true), (0, None, vec![INVALID_START]));
        assert_eq!(forward(&[0x80], true), (0, None, vec![INVALID_START]));
        assert_eq!(forward(&[0xFF], false), (0, None, vec![]));
        assert_eq!(
            forward(&[0xC3], true),
            (0, None, vec![INVALID_CONTINUATION_2])
        );
        // The terminator stops a truncated sequence before any read past it.
        assert_eq!(
            forward(&[0xF0, 0x90], true),
            (0, None, vec![INVALID_CONTINUATION_4])
        );
        assert!(Utf8::uni_forward(&[0xF0, 0x90, 0x80], None).is_err());
        let mut stop = |_: &WxAssert| deferred_assert(&INVALID_START);
        assert_eq!(
            Utf8::uni_forward(&[0x80, 0], Some(&mut stop)),
            Err(UiHeaderError::Unported {
                upstream: WX_ON_ASSERT,
                unit: UTF8_SOURCE_UNIT
            })
        );
    }

    #[test]
    fn is_utf8_walks_to_the_end() {
        let check = |bytes: &[u8]| {
            let mut buffer = bytes.to_vec();
            buffer.push(0);
            CStr::from_bytes_with_nul(&buffer)
                .ok()
                .and_then(|s| is_utf8(s).ok())
        };
        assert_eq!(check(b""), Some(true));
        assert_eq!(check(b"abc"), Some(true));
        assert_eq!(check(&[0x61, 0xC3, 0xA9]), Some(true));
        assert_eq!(check(&[0x61, 0xC3]), Some(false));
        assert_eq!(check(&[0xED, 0xBF, 0xBF]), Some(true));
        assert_eq!(check(&[0xF5, 0x80, 0x80, 0x80]), Some(false));
        // A string inside a larger array: a positive length reads only its own bytes.
        assert_eq!(is_utf8_in(c"ab", 7), Ok(true));
    }

    /// The narrowed `int len` for lengths no test can allocate: `walk` takes `strlen` apart from
    /// the bytes, which a negative or zero `len` never reads.
    #[test]
    fn is_utf8_narrows_the_length() {
        const INT_MIN: u64 = 1 << 31;
        let undefined = Err(UiHeaderError::Undefined {
            upstream: "IsUTF8",
            reason: "a length that wraps to a negative int points before the string's array",
        });
        // 2^32 bytes: len 0, true without a read.
        assert_eq!(walk(b"\0", 1 << 32, 0), Ok(true));
        // 2^32 + 2 bytes: len 2, only the first two are checked.
        assert_eq!(walk(&[0x61, 0x62, 0xFF, 0], (1 << 32) + 2, 0), Ok(true));
        assert_eq!(walk(&[0x61, 0xC3, 0xA9, 0], (1 << 32) + 2, 0), Ok(false));
        // 2^31 bytes: len INT_MIN. At the array's first element (the adapter's std::string),
        // end leaves the array: undefined.
        assert_eq!(walk(b"\0", INT_MIN, 0), undefined);
        assert_eq!(walk(b"\0", INT_MIN, (1 << 31) - 1), undefined);
        // 2^31 elements into a larger array, end is its first element: the loop is skipped and
        // next > end, so false.
        assert_eq!(walk(b"\0", INT_MIN, 1 << 31), Ok(false));
        // 2^32 - 1 bytes: len -1, one element before aString.
        assert_eq!(walk(b"\0", (1 << 32) - 1, 0), undefined);
        assert_eq!(walk(b"\0", (1 << 32) - 1, 1), Ok(false));
    }
}
