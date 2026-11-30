// SPDX-License-Identifier: GPL-3.0-or-later
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

//! Portable port of KiCad's `libs/core/include/core/json_serializers.h` at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7 (unit `libs.core.include.core.application.ui.p001`,
//! whose other headers are in `kicad_core::ui_include_core`).
//!
//! The header specialises three nlohmann templates:
//!
//! * `detail::char_traits<wxUniChar>`: `to_int_type`, `to_char_type` and `eof` over wx 3.2's
//!   `wxUniChar` (a `wxUint32` value; both conversions are the identity) — [`char_traits`];
//! * `adl_serializer<wxString>`: `from_json` is `wxString::FromUTF8( j.get<std::string>().c_str() )`
//!   (the accepted `kicad_map_helpers` decoder, reading up to the first NUL byte), `to_json` is
//!   `j = s.ToUTF8()` (the accepted `kicad_font::wx_conv::utf8_str`: the strict encoder, a view
//!   read as a C string, so up to the first NUL byte);
//! * `adl_serializer<std::optional<T>>`: `null` <-> `std::nullopt`, otherwise `T`'s serializer.
//!
//! An `nlohmann::json` value and nlohmann's own serializers (for `std::string`, `bool`, ...) are
//! the library's, so the JSON value is a host type implementing [`NlohmannJson`], and a value
//! type's serializer is an [`AdlSerializer`] implementation (the host supplies those of the
//! library's types). The bodies here call exactly the library operations the header calls:
//! `is_null`, `get<std::string>`, assignment from `nullptr` and from a C string.
//!
//! `wxString::ToUTF8` can reach `wxFAIL_MSG` in `wxMBConvStrictUTF8::FromWChar` for a code above
//! U+10FFFF; that `wxOnAssert` is the caller's `on_assert` (see `kicad_font::wx_conv`), and the
//! production callee is [`deferred_assert`], a deferral naming this unit.

extern crate alloc;

use alloc::vec::Vec;
use core::ffi::CStr;

use kicad_core::ui_header::{UI_HEADER_UNIT, WX_ON_ASSERT};
use kicad_font::wx_conv::{self, ConvError, OnAssert, WxAssert};
use kicad_font::FontError;
use kicad_map_helpers::wx_string::{WxError, WxString};

/// The header's `rust_module` part: `json_serializers.h`.
pub mod json_serializers {
    pub use crate::{
        char_traits, deferred_assert, AdlSerializer, NlohmannJson, SerializerError, WxUniChar,
    };
}

/// This unit.
pub const UNIT: &str = UI_HEADER_UNIT;

/// wx 3.2's `wxUniChar`: one `wxUint32` code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WxUniChar(pub u32);

/// `nlohmann::detail::char_traits<wxUniChar>`'s own members (the rest are `std::char_traits<char>`'s).
pub mod char_traits {
    use super::WxUniChar;

    /// `int_type`: `uint32_t`.
    pub type IntType = u32;

    /// `to_int_type( c )`: `static_cast<uint32_t>( c )`, wxUniChar's `operator unsigned int()`.
    pub const fn to_int_type(c: WxUniChar) -> IntType {
        c.0
    }

    /// `to_char_type( i )`: `static_cast<wxUniChar>( i )`, `wxUniChar( unsigned int )`.
    pub const fn to_char_type(i: IntType) -> WxUniChar {
        WxUniChar(i)
    }

    /// `eof()`: `static_cast<uint32_t>( EOF )`, EOF being -1 in glibc.
    pub const fn eof() -> IntType {
        u32::MAX
    }
}

/// The `nlohmann::json` operations the serializers call; the host's value implements them.
pub trait NlohmannJson {
    /// The library's exception (`type_error`, ...).
    type Error;

    /// `j.is_null()`.
    fn is_null(&self) -> bool;

    /// `j = nullptr`.
    fn assign_null(&mut self);

    /// `j.get<std::string>()`: the string's bytes, or the library's exception.
    fn get_string(&self) -> Result<Vec<u8>, Self::Error>;

    /// `j = s` for a `const char* s`: a string of the bytes before its NUL (`bytes` has none).
    fn assign_c_string(&mut self, bytes: &[u8]) -> Result<(), Self::Error>;
}

/// Why a serializer did not complete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SerializerError<E> {
    /// The library threw.
    Json(E),
    /// The body reached a callee no accepted unit implements (the production `wxOnAssert`).
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
    /// The pinned evaluation is undefined (reported by a host or an accepted callee).
    Undefined {
        upstream: &'static str,
        reason: &'static str,
    },
    /// A refused allocation (the reference would throw `std::bad_alloc`).
    Alloc { upstream: &'static str },
}

impl<E> From<FontError> for SerializerError<E> {
    fn from(error: FontError) -> Self {
        match error {
            FontError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            FontError::Undefined { upstream, reason } => Self::Undefined { upstream, reason },
            FontError::Alloc { upstream } => Self::Alloc { upstream },
        }
    }
}

impl<E> From<WxError> for SerializerError<E> {
    fn from(_: WxError) -> Self {
        Self::Alloc {
            upstream: "wxString",
        }
    }
}

/// `nlohmann::adl_serializer<T>` for a value type `T` over the host's JSON `J`.
pub trait AdlSerializer<J: NlohmannJson>: Sized {
    /// `static void to_json( json& j, const T& value )`.
    fn to_json(
        j: &mut J,
        value: &Self,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), SerializerError<J::Error>>;

    /// `static void from_json( const json& j, T& value )`.
    fn from_json(j: &J, value: &mut Self) -> Result<(), SerializerError<J::Error>>;
}

/// The production `wxOnAssert` for `to_json`: deferred, naming this unit (whose body reaches
/// the wx assertion handler through `wxString::ToUTF8`).
pub fn deferred_assert(_assert: &WxAssert) -> Result<(), FontError> {
    // UNPORTED(libs.core.include.core.application.ui.p001): wxOnAssert
    Err(FontError::Unported {
        upstream: WX_ON_ASSERT,
        unit: UNIT,
    })
}

impl<J: NlohmannJson> AdlSerializer<J> for WxString {
    /// `j = s.ToUTF8()`.
    fn to_json(
        j: &mut J,
        s: &Self,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), SerializerError<J::Error>> {
        let bytes = wx_conv::utf8_str(s, on_assert).map_err(|error| match error {
            ConvError::Font(error) => SerializerError::from(error),
            ConvError::Alloc => SerializerError::Alloc {
                upstream: "wxString::ToUTF8",
            },
        })?;
        j.assign_c_string(&bytes).map_err(SerializerError::Json)
    }

    /// `s = wxString::FromUTF8( j.get<std::string>().c_str() )`.
    fn from_json(j: &J, s: &mut Self) -> Result<(), SerializerError<J::Error>> {
        let mut bytes = j.get_string().map_err(SerializerError::Json)?;
        // c_str(): read as a C string, up to the first NUL.
        if let Some(end) = bytes.iter().position(|&b| b == 0) {
            bytes.truncate(end);
        }
        bytes
            .try_reserve_exact(1)
            .map_err(|_| SerializerError::Alloc {
                upstream: "std::string",
            })?;
        bytes.push(0);
        let text = CStr::from_bytes_with_nul(&bytes).map_err(|_| SerializerError::Undefined {
            upstream: "std::string::c_str",
            reason: "no terminator",
        })?;
        *s = WxString::from_utf8(Some(text))?;
        Ok(())
    }
}

impl<J: NlohmannJson, T: AdlSerializer<J> + Default> AdlSerializer<J> for Option<T> {
    /// `if( opt.has_value() ) j = *opt; else j = nullptr;`
    fn to_json(
        j: &mut J,
        opt: &Self,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), SerializerError<J::Error>> {
        match opt {
            Some(value) => T::to_json(j, value, on_assert),
            None => {
                j.assign_null();
                Ok(())
            }
        }
    }

    /// `if( j.is_null() ) opt = std::nullopt; else opt = j.template get<T>();` where
    /// `get<T>()` value-initialises a `T` and calls `T`'s `from_json` on it.
    fn from_json(j: &J, opt: &mut Self) -> Result<(), SerializerError<J::Error>> {
        if j.is_null() {
            *opt = None;
        } else {
            let mut value = T::default();
            T::from_json(j, &mut value)?;
            *opt = Some(value);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Default, PartialEq)]
    enum Json {
        #[default]
        Null,
        Str(Vec<u8>),
        Num,
    }

    impl NlohmannJson for Json {
        type Error = &'static str;
        fn is_null(&self) -> bool {
            *self == Json::Null
        }
        fn assign_null(&mut self) {
            *self = Json::Null;
        }
        fn get_string(&self) -> Result<Vec<u8>, &'static str> {
            match self {
                Json::Str(bytes) => Ok(bytes.clone()),
                _ => Err("type_error.302"),
            }
        }
        fn assign_c_string(&mut self, bytes: &[u8]) -> Result<(), &'static str> {
            *self = Json::Str(bytes.to_vec());
            Ok(())
        }
    }

    #[test]
    fn serializers() -> Result<(), SerializerError<&'static str>> {
        let mut j = Json::Num;
        let s = WxString::from_units(&[0x41, 0xE9, 0, 0x42])?;
        WxString::to_json(&mut j, &s, &mut deferred_assert)?;
        assert_eq!(j, Json::Str(b"A\xc3\xa9".to_vec()));
        let mut back = WxString::new();
        WxString::from_json(&Json::Str(b"A\xc3\xa9\0B".to_vec()), &mut back)?;
        assert_eq!(back.units(), &[0x41, 0xE9]);
        let mut opt = Some(WxString::new());
        Option::<WxString>::from_json(&Json::Null, &mut opt)?;
        assert!(opt.is_none());
        Option::<WxString>::to_json(&mut j, &None, &mut deferred_assert)?;
        assert_eq!(j, Json::Null);
        assert_eq!(
            Option::<WxString>::from_json(&Json::Num, &mut opt),
            Err(SerializerError::Json("type_error.302"))
        );
        let bad = WxString::from_units(&[0x110000])?;
        assert_eq!(
            WxString::to_json(&mut j, &bad, &mut deferred_assert),
            Err(SerializerError::Unported {
                upstream: WX_ON_ASSERT,
                unit: UNIT
            })
        );
        assert_eq!(char_traits::eof(), 0xFFFF_FFFF);
        Ok(())
    }
}
