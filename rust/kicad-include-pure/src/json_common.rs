// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/json_common.h`: the `std::char_traits<wxUniChar>` specialisation compiled against
//! libc++ 19.1.2 or later, the `ALLOW_EXCEPTIONS` and `IGNORE_COMMENTS` macros, and
//! `JSON_COMMON_EXPORT_STUB`.
//!
//! The specialisation is only compiled when `_LIBCPP_VERSION >= 190102` (libc++ no longer has a
//! generic `char_traits`); the pinned Linux build uses libstdc++, where it is absent.
//! [`char_traits`] ports it whole. Pointers into one array are indices into one slice; an
//! access outside the slice is the out-of-bounds access the C++ would make, refused as
//! [`Error::Undefined`].

use kicad_core_json::WxUniChar;

use crate::{Error, Result};

/// `ALLOW_EXCEPTIONS`.
pub const ALLOW_EXCEPTIONS: bool = true;
/// `IGNORE_COMMENTS`.
pub const IGNORE_COMMENTS: bool = true;

/// libc++ 19.1.2's `_LIBCPP_VERSION` threshold (`190102`) at and above which the
/// specialisation is compiled.
pub const LIBCPP_VERSION_THRESHOLD: u32 = 190_102;

/// Whether the header compiles the specialisation for the given standard library
/// (`Some( _LIBCPP_VERSION )` for libc++, `None` for another library such as libstdc++).
pub const fn specialisation_compiled(libcpp_version: Option<u32>) -> bool {
    match libcpp_version {
        Some(version) => version >= LIBCPP_VERSION_THRESHOLD,
        None => false,
    }
}

/// `class JSON_COMMON_EXPORT_STUB final : public nlohmann::json {}`: no constructors of its
/// own, so only the implicit default constructor (a null JSON value) and the implicit copy
/// and move operations.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct JsonCommonExportStub<J>(pub J);

impl<J: Default> JsonCommonExportStub<J> {
    /// The implicit default constructor: `nlohmann::json()`, a null value.
    pub fn new() -> Self {
        Self(J::default())
    }
}

/// `std::char_traits<wxUniChar>` (libc++ 19.1.2 or later only).
pub mod char_traits {
    use super::*;

    /// `char_type`.
    pub type CharType = WxUniChar;
    /// `int_type`.
    pub type IntType = i32;

    const OUT_OF_BOUNDS: Error = Error::Undefined {
        operation: "char_traits<wxUniChar> access outside the array",
    };

    fn at(s: &[WxUniChar], i: usize) -> Result<WxUniChar> {
        s.get(i).copied().ok_or(OUT_OF_BOUNDS)
    }

    /// `assign( char_type& c1, const char_type& c2 )`: `c1 = c2`.
    pub fn assign(c1: &mut CharType, c2: &CharType) {
        *c1 = *c2;
    }

    /// `eq( c1, c2 )`: `c1 == c2` (wxUniChar compares its `wxUint32` values).
    pub const fn eq(c1: CharType, c2: CharType) -> bool {
        c1.0 == c2.0
    }

    /// `lt( c1, c2 )`: `c1 < c2` (unsigned `wxUint32` values).
    pub const fn lt(c1: CharType, c2: CharType) -> bool {
        c1.0 < c2.0
    }

    /// `compare( s1, s2, n )`: -1, 1 or 0 by the first differing element of the first `n`.
    pub fn compare(s1: &[CharType], s2: &[CharType], n: usize) -> Result<i32> {
        for i in 0..n {
            let (a, b) = (at(s1, i)?, at(s2, i)?);
            if lt(a, b) {
                return Ok(-1);
            }
            if lt(b, a) {
                return Ok(1);
            }
        }
        Ok(0)
    }

    /// `length( s )`: the number of elements before the first `char_type( 0 )`.
    pub fn length(s: &[CharType]) -> Result<usize> {
        let mut len = 0;
        while !eq(at(s, len)?, WxUniChar(0)) {
            len += 1;
        }
        Ok(len)
    }

    /// `find( s, n, a )`: the index of the first of the first `n` elements equal to `a`, or
    /// `nullptr` (`None`).
    pub fn find(s: &[CharType], n: usize, a: &CharType) -> Result<Option<usize>> {
        for i in 0..n {
            if eq(at(s, i)?, *a) {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }

    fn check_range(buffer_len: usize, start: usize, n: usize) -> Result<()> {
        match start.checked_add(n) {
            Some(end) if end <= buffer_len => Ok(()),
            _ => Err(OUT_OF_BOUNDS),
        }
    }

    /// `move( s1, s2, n )` with `s1 = &buffer[dest]` and `s2 = &buffer[src]`: `n == 0`
    /// returns `s1`; otherwise a forward copy when `s1 < s2`, a backward copy when `s2 < s1`
    /// and nothing when they are equal. Returns `s1` (`dest`).
    pub fn move_(buffer: &mut [CharType], dest: usize, src: usize, n: usize) -> Result<usize> {
        if n == 0 {
            return Ok(dest);
        }
        if dest < src {
            check_range(buffer.len(), dest, n)?;
            check_range(buffer.len(), src, n)?;
            for i in 0..n {
                let c = at(buffer, src + i)?;
                if let Some(slot) = buffer.get_mut(dest + i) {
                    assign(slot, &c);
                }
            }
        } else if src < dest {
            check_range(buffer.len(), dest, n)?;
            check_range(buffer.len(), src, n)?;
            for i in (0..n).rev() {
                let c = at(buffer, src + i)?;
                if let Some(slot) = buffer.get_mut(dest + i) {
                    assign(slot, &c);
                }
            }
        }
        Ok(dest)
    }

    /// `copy( s1, s2, n )` with `s1 = &buffer[dest]` and `s2 = &buffer[src]`: a forward copy
    /// element by element (overlapping ranges see the elements already written). Returns
    /// `s1` (`dest`).
    pub fn copy(buffer: &mut [CharType], dest: usize, src: usize, n: usize) -> Result<usize> {
        if n > 0 {
            check_range(buffer.len(), dest, n)?;
            check_range(buffer.len(), src, n)?;
        }
        for i in 0..n {
            let c = at(buffer, src + i)?;
            if let Some(slot) = buffer.get_mut(dest + i) {
                assign(slot, &c);
            }
        }
        Ok(dest)
    }

    /// `assign( s, n, a )` with `s = &buffer[start]`: the `n` elements from `start` set to
    /// `a`. Returns `s` (`start`).
    pub fn assign_n(buffer: &mut [CharType], start: usize, n: usize, a: CharType) -> Result<usize> {
        if n > 0 {
            check_range(buffer.len(), start, n)?;
        }
        for i in 0..n {
            if let Some(slot) = buffer.get_mut(start + i) {
                assign(slot, &a);
            }
        }
        Ok(start)
    }

    /// `eof()`: `static_cast<int_type>( EOF )`, EOF being -1.
    pub const fn eof() -> IntType {
        -1
    }

    /// `eq_int_type( c1, c2 )`: `c1 == c2`.
    pub const fn eq_int_type(c1: IntType, c2: IntType) -> bool {
        c1 == c2
    }

    /// `not_eof( c )`: `eq_int_type( c, eof() ) ? ~eof() : c`.
    pub const fn not_eof(c: IntType) -> IntType {
        if eq_int_type(c, eof()) {
            !eof()
        } else {
            c
        }
    }

    /// `to_char_type( c )`: `char_type( c )`, `wxUniChar( int )`, which stores
    /// `(wxUint32)c`.
    pub const fn to_char_type(c: IntType) -> CharType {
        WxUniChar(c as u32)
    }

    /// `to_int_type( c )`: `static_cast<int_type>( c )`, `wxUniChar::operator int()`, which
    /// returns `(int)m_value`.
    pub const fn to_int_type(c: CharType) -> IntType {
        c.0 as i32
    }
}
