// SPDX-License-Identifier: GPL-3.0-or-later
//! `libs/core/include/core/utf8.h`: the `UTF8` class's inline members and `UTF8::uni_iter`.
//!
//! `UTF8` wraps a `std::string m_s` of arbitrary bytes; [`Utf8`] holds them as a `Vec<u8>`. The
//! inline members are libstdc++'s `std::string` operations on it, as GCC 13.3 compiles them:
//! sizes and positions are the reference's 64-bit `size_t` (`npos` is `u64::MAX`), `compare`
//! returns `traits_type::compare` (glibc 2.39's x86-64 SSE2 `memcmp`, whose nonzero value depends
//! on the length compared) or else the size difference clamped to `int`, and `<`/`>` are C++20's
//! `<=>` over `compare`. `MAYBE_VERIFY_UTF8` expands to nothing (`DEBUG` is not defined in the
//! reference build).
//!
//! `uni_iter` holds a pointer into the string's bytes; [`UniIter`] holds the offset from the
//! string's start, or `None` for the default-constructed null pointer. Comparisons are meaningful
//! between iterators of one string (the caller's responsibility, as the reference's pointer
//! comparisons are); a null pointer orders before every position (GCC's address order).
//! `operator-` refuses a position outside the string (undefined pointer arithmetic).
//!
//! The members `utf8.h` declares but `libs/core/utf8.cpp` defines (unit [`crate::ui_header::UTF8_SOURCE_UNIT`])
//! return [`UiHeaderError::Unported`] naming that unit: `IsUTF8`, `UTF8( const wxString& )`,
//! `UTF8( const wchar_t* )`, `operator+=( unsigned )`, `operator=( const wxString& )`,
//! `wx_str()`, `operator wxString()`, `uni_forward` and `operator<<`. `uni_iter`'s `operator++`,
//! `operator*` and `operator->` call `uni_forward` first, so they defer too.

use core::ffi::CStr;

use kicad_map_helpers::wx_string::{WChar, WxString};

use crate::ui_header::{unported_utf8, UiHeaderError, UiResult};

/// `UTF8::npos` (`std::string::npos`).
pub const NPOS: u64 = u64::MAX;

const ALLOC: UiHeaderError = UiHeaderError::Alloc {
    upstream: "std::string",
};

fn size64(len: usize) -> u64 {
    u64::try_from(len).unwrap_or(u64::MAX)
}

fn copy(bytes: &[u8]) -> UiResult<Vec<u8>> {
    let mut out = Vec::new();
    out.try_reserve_exact(bytes.len()).map_err(|_| ALLOC)?;
    out.extend_from_slice(bytes);
    Ok(out)
}

/// glibc 2.39's x86-64 `__memcmp_sse2`, the `memcmp` the reference process runs (its
/// `GLIBC_TUNABLES` make AVX2 unusable, so the ifunc selects the SSE2 variant), returning what
/// that code returns for `n` bytes (read from its disassembly): 0 when the ranges are equal;
/// otherwise, for `n == 1` and `n > 16`, the difference of the first differing bytes as unsigned
/// chars; for `n` in 2..=3, `((a0 - b0) << 23) + ((a1 - b1) << 15) + (a[n-1] - b[n-1])` (two
/// big-endian bytes shifted right by one, the last byte in the low bits); for `n` in 4..=16, -1
/// or 1 from an unsigned comparison of big-endian words (the first and last four, or eight, bytes).
fn glibc_memcmp(a: &[u8], b: &[u8]) -> i32 {
    let n = a.len().min(b.len());
    let (Some(a), Some(b)) = (a.get(..n), b.get(..n)) else {
        return 0;
    };
    if a == b {
        return 0;
    }
    let byte = |v: &[u8], i: usize| i32::from(v.get(i).copied().unwrap_or(0));
    let word = |v: &[u8], range: core::ops::Range<usize>| {
        v.get(range)
            .unwrap_or_default()
            .iter()
            .fold(0u64, |acc, &x| (acc << 8) | u64::from(x))
    };
    let ordered = |x: u64, y: u64| if x < y { -1 } else { 1 };
    match n {
        1 => byte(a, 0) - byte(b, 0),
        2 | 3 => {
            ((byte(a, 0) - byte(b, 0)) << 23)
                + ((byte(a, 1) - byte(b, 1)) << 15)
                + (byte(a, n - 1) - byte(b, n - 1))
        }
        4..=8 => {
            let x = (word(a, 0..4) << 32) | word(a, n - 4..n);
            let y = (word(b, 0..4) << 32) | word(b, n - 4..n);
            ordered(x, y)
        }
        9..=16 => {
            let (x, y) = (word(a, 0..8), word(b, 0..8));
            if x != y {
                ordered(x, y)
            } else {
                ordered(word(a, n - 8..n), word(b, n - 8..n))
            }
        }
        _ => match a.iter().zip(b).find(|(x, y)| x != y) {
            Some((x, y)) => i32::from(*x) - i32::from(*y),
            None => 0,
        },
    }
}

/// libstdc++'s `traits_type::compare( a, b, min( n1, n2 ) )` (`memcmp`, 0 for no bytes), then
/// `_S_compare( n1, n2 )`.
fn compare_bytes(a: &[u8], b: &[u8]) -> i32 {
    let r = glibc_memcmp(a, b);
    if r != 0 {
        return r;
    }
    // _S_compare: difference_type( n1 - n2 ), clamped to int.
    let d = i128::from(size64(a.len())) - i128::from(size64(b.len()));
    i32::try_from(d.clamp(i128::from(i32::MIN), i128::from(i32::MAX))).unwrap_or(0)
}

/// Why `substr` threw: libstdc++'s `std::out_of_range` from `_M_check`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubstrOutOfRange {
    /// `__pos`.
    pub pos: u64,
    /// `this->size()`.
    pub size: u64,
}

impl SubstrOutOfRange {
    /// The exception's `what()`.
    pub fn what(&self) -> String {
        format!(
            "basic_string::substr: __pos (which is {}) > this->size() (which is {})",
            self.pos, self.size
        )
    }
}

/// `class UTF8`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Utf8 {
    m_s: Vec<u8>,
}

impl Utf8 {
    /// `UTF8()`.
    pub fn new() -> Self {
        Self::default()
    }

    /// `UTF8( const char* txt )`: the bytes up to the terminating NUL.
    pub fn from_c_str(txt: &CStr) -> UiResult<Self> {
        Ok(Self {
            m_s: copy(txt.to_bytes())?,
        })
    }

    /// `UTF8( const std::string& o )`.
    pub fn from_string(o: &[u8]) -> UiResult<Self> {
        Ok(Self { m_s: copy(o)? })
    }

    /// `UTF8( const UTF8& o )`.
    pub fn try_clone(&self) -> UiResult<Self> {
        Self::from_string(&self.m_s)
    }

    /// `UTF8( const wxString& o )`, defined in `utf8.cpp`.
    pub fn from_wx_string(_o: &WxString) -> UiResult<Self> {
        // UNPORTED(libs.core.application.ui.p001): UTF8::UTF8(const wxString&)
        unported_utf8("UTF8::UTF8(const wxString&)")
    }

    /// `UTF8( const wchar_t* txt )`, defined in `utf8.cpp`.
    pub fn from_wchar(_txt: &[WChar]) -> UiResult<Self> {
        // UNPORTED(libs.core.application.ui.p001): UTF8::UTF8(const wchar_t*)
        unported_utf8("UTF8::UTF8(const wchar_t*)")
    }

    /// `c_str()`: the bytes before the terminator (embedded NULs included; a C string reader
    /// stops at the first).
    pub fn c_str(&self) -> &[u8] {
        &self.m_s
    }

    /// `empty()`.
    pub fn empty(&self) -> bool {
        self.m_s.is_empty()
    }

    /// `find( char c )`.
    pub fn find(&self, c: u8) -> u64 {
        self.find_from(c, 0)
    }

    /// `find( char c, size_t s )`.
    pub fn find_from(&self, c: u8, s: u64) -> u64 {
        let Ok(start) = usize::try_from(s) else {
            return NPOS;
        };
        match self.m_s.get(start..) {
            Some(tail) if start < self.m_s.len() => match tail.iter().position(|&b| b == c) {
                Some(i) => size64(start + i),
                None => NPOS,
            },
            _ => NPOS,
        }
    }

    /// `clear()`.
    pub fn clear(&mut self) {
        self.m_s.clear();
    }

    /// `length()`.
    pub fn length(&self) -> u64 {
        size64(self.m_s.len())
    }

    /// `size()`.
    pub fn size(&self) -> u64 {
        size64(self.m_s.len())
    }

    /// `compare( const std::string& s )`.
    pub fn compare(&self, s: &[u8]) -> i32 {
        compare_bytes(&self.m_s, s)
    }

    /// `operator==( const UTF8& rhs )`.
    pub fn eq_utf8(&self, rhs: &Utf8) -> bool {
        self.m_s == rhs.m_s
    }

    /// `operator==( const std::string& rhs )`.
    pub fn eq_string(&self, rhs: &[u8]) -> bool {
        self.m_s == rhs
    }

    /// `operator==( const char* s )`: `compare( s ) == 0` against the bytes up to its NUL.
    pub fn eq_c_str(&self, s: &CStr) -> bool {
        self.m_s == s.to_bytes()
    }

    /// `operator!=( const UTF8& rhs )`.
    pub fn ne_utf8(&self, rhs: &Utf8) -> bool {
        !self.eq_utf8(rhs)
    }

    /// `operator<( const UTF8& rhs )`.
    pub fn lt_utf8(&self, rhs: &Utf8) -> bool {
        compare_bytes(&self.m_s, &rhs.m_s) < 0
    }

    /// `operator>( const UTF8& rhs )`.
    pub fn gt_utf8(&self, rhs: &Utf8) -> bool {
        compare_bytes(&self.m_s, &rhs.m_s) > 0
    }

    /// `find_first_of( const std::string& str, size_type pos = 0 )`.
    pub fn find_first_of(&self, chars: &[u8], pos: u64) -> u64 {
        if chars.is_empty() {
            return NPOS;
        }
        let Ok(start) = usize::try_from(pos) else {
            return NPOS;
        };
        let Some(tail) = self.m_s.get(start..) else {
            return NPOS;
        };
        match tail.iter().position(|b| chars.contains(b)) {
            Some(i) => size64(start + i),
            None => NPOS,
        }
    }

    fn append(&mut self, bytes: &[u8]) -> UiResult<&mut Self> {
        self.m_s.try_reserve(bytes.len()).map_err(|_| ALLOC)?;
        self.m_s.extend_from_slice(bytes);
        Ok(self)
    }

    /// `operator+=( const UTF8& str )`.
    pub fn append_utf8(&mut self, s: &Utf8) -> UiResult<&mut Self> {
        let bytes = copy(&s.m_s)?;
        self.append(&bytes)
    }

    /// `operator+=( char ch )`.
    pub fn append_char(&mut self, ch: u8) -> UiResult<&mut Self> {
        self.append(&[ch])
    }

    /// `operator+=( const char* s )`.
    pub fn append_c_str(&mut self, s: &CStr) -> UiResult<&mut Self> {
        self.append(s.to_bytes())
    }

    /// `operator+=( unsigned w_ch )`, defined in `utf8.cpp`.
    pub fn append_unicode(&mut self, _w_ch: u32) -> UiResult<&mut Self> {
        // UNPORTED(libs.core.application.ui.p001): UTF8::operator+=(unsigned int)
        unported_utf8("UTF8::operator+=(unsigned int)")
    }

    /// `operator=( const wxString& o )`, defined in `utf8.cpp`.
    pub fn assign_wx_string(&mut self, _o: &WxString) -> UiResult<&mut Self> {
        // UNPORTED(libs.core.application.ui.p001): UTF8::operator=(const wxString&)
        unported_utf8("UTF8::operator=(const wxString&)")
    }

    /// `operator=( const std::string& o )`.
    pub fn assign_string(&mut self, o: &[u8]) -> UiResult<&mut Self> {
        self.m_s = copy(o)?;
        Ok(self)
    }

    /// `operator=( const char* s )`.
    pub fn assign_c_str(&mut self, s: &CStr) -> UiResult<&mut Self> {
        self.assign_string(s.to_bytes())
    }

    /// `operator=( char c )`: a one-character string.
    pub fn assign_char(&mut self, c: u8) -> UiResult<&mut Self> {
        self.assign_string(&[c])
    }

    /// `operator=( const UTF8& aOther )`.
    pub fn assign(&mut self, other: &Utf8) -> UiResult<&mut Self> {
        let bytes = copy(&other.m_s)?;
        self.m_s = bytes;
        Ok(self)
    }

    /// `operator=( UTF8&& aOther )` with `this != &aOther`: libstdc++'s move assignment leaves
    /// `aOther` empty (`__str.clear()`).
    pub fn move_assign(&mut self, other: &mut Utf8) -> &mut Self {
        self.m_s = core::mem::take(&mut other.m_s);
        self
    }

    /// `operator=( UTF8&& aOther )` with `this == &aOther`: the guard skips the move.
    pub fn move_assign_self(&mut self) -> &mut Self {
        self
    }

    /// `substr( size_t pos = 0, size_t len = npos )`.
    pub fn substr(&self, pos: u64, len: u64) -> Result<UiResult<Vec<u8>>, SubstrOutOfRange> {
        let size = self.size();
        if pos > size {
            return Err(SubstrOutOfRange { pos, size });
        }
        let count = len.min(size - pos);
        let start = usize::try_from(pos).unwrap_or(usize::MAX);
        let end = usize::try_from(pos + count).unwrap_or(usize::MAX);
        Ok(copy(self.m_s.get(start..end).unwrap_or(&[])))
    }

    /// `operator const std::string&()`.
    pub fn as_string(&self) -> &[u8] {
        &self.m_s
    }

    /// `wx_str()`, defined in `utf8.cpp`.
    pub fn wx_str(&self) -> UiResult<WxString> {
        // UNPORTED(libs.core.application.ui.p001): UTF8::wx_str
        unported_utf8("UTF8::wx_str")
    }

    /// `operator wxString()`, defined in `utf8.cpp`.
    pub fn to_wx_string(&self) -> UiResult<WxString> {
        // UNPORTED(libs.core.application.ui.p001): UTF8::operator wxString
        unported_utf8("UTF8::operator wxString")
    }

    /// `begin()` .. `end()`: the bytes, read only.
    pub fn bytes(&self) -> core::slice::Iter<'_, u8> {
        self.m_s.iter()
    }

    /// `ubegin()`: `uni_iter( m_s.data() )`.
    pub fn ubegin(&self) -> UniIter {
        UniIter { it: Some(0) }
    }

    /// `uend()`: `uni_iter( m_s.data() + m_s.size() )`.
    pub fn uend(&self) -> UniIter {
        UniIter {
            it: Some(self.m_s.len()),
        }
    }

    /// `static int uni_forward( const unsigned char* aSequence, unsigned* aResult )`, defined in
    /// `utf8.cpp`.
    pub fn uni_forward(_sequence: &[u8], _want_result: bool) -> UiResult<(i32, Option<u32>)> {
        // UNPORTED(libs.core.application.ui.p001): UTF8::uni_forward
        unported_utf8("UTF8::uni_forward")
    }

    /// The bytes `uni_forward` would read from `it` onwards, the terminator included.
    fn sequence_at(&self, it: &UniIter) -> UiResult<&[u8]> {
        match it.it {
            None => Err(UiHeaderError::Undefined {
                upstream: "UTF8::uni_forward",
                reason: "reading through a null uni_iter",
            }),
            Some(offset) => Ok(self.m_s.get(offset..).unwrap_or(&[])),
        }
    }

    /// `uni_iter::operator++()` on an iterator of this string: `it += uni_forward( it )`.
    pub fn increment(&self, it: &mut UniIter) -> UiResult<()> {
        let sequence = self.sequence_at(it)?;
        let (_count, _) = Self::uni_forward(sequence, false)?;
        Ok(())
    }

    /// `uni_iter::operator++( int )`: the iterator before the step.
    pub fn post_increment(&self, it: &mut UniIter) -> UiResult<UniIter> {
        let before = *it;
        self.increment(it)?;
        Ok(before)
    }

    /// `uni_iter::operator*()` (and `operator->()`): the code point at the position.
    pub fn code_point(&self, it: &UniIter) -> UiResult<u32> {
        let sequence = self.sequence_at(it)?;
        let (_count, result) = Self::uni_forward(sequence, true)?;
        Ok(result.unwrap_or(0))
    }

    /// `uni_iter::operator-( int aVal )` on an iterator of this string.
    ///
    /// # Errors
    /// [`UiHeaderError::Undefined`] if the result would leave `[data(), data() + size()]`, or
    /// for a null iterator and a nonzero `aVal`.
    pub fn minus(&self, it: &UniIter, a_val: i32) -> UiResult<UniIter> {
        const OUTSIDE: UiHeaderError = UiHeaderError::Undefined {
            upstream: "UTF8::uni_iter::operator-",
            reason: "pointer arithmetic outside the string",
        };
        match it.it {
            None if a_val == 0 => Ok(*it),
            None => Err(OUTSIDE),
            Some(offset) => {
                let target = i128::try_from(offset).map_err(|_| OUTSIDE)? - i128::from(a_val);
                let len = i128::try_from(self.m_s.len()).map_err(|_| OUTSIDE)?;
                if (0..=len).contains(&target) {
                    Ok(UniIter {
                        it: Some(usize::try_from(target).map_err(|_| OUTSIDE)?),
                    })
                } else {
                    Err(OUTSIDE)
                }
            }
        }
    }
}

/// `IsUTF8( const char* aString )`, defined in `utf8.cpp`.
pub fn is_utf8(_string: &CStr) -> UiResult<bool> {
    // UNPORTED(libs.core.application.ui.p001): IsUTF8
    unported_utf8("IsUTF8")
}

/// `operator<<( std::ostream&, const UTF8& )`, defined in `utf8.cpp`; the stream is a host value.
pub fn write_to_stream<S>(_stream: &mut S, _rhs: &Utf8) -> UiResult<()> {
    // UNPORTED(libs.core.application.ui.p001): operator<<(std::ostream&, const UTF8&)
    unported_utf8("operator<<(std::ostream&, const UTF8&)")
}

/// `UTF8::uni_iter`: `None` is the null pointer of `uni_iter()`, `Some( n )` the string's
/// `data() + n`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UniIter {
    it: Option<usize>,
}

impl UniIter {
    /// `uni_iter()`: a null pointer.
    pub fn new() -> Self {
        Self { it: None }
    }

    /// The offset from the string's data, `None` for null.
    pub fn offset(&self) -> Option<usize> {
        self.it
    }

    /// `operator==`.
    pub fn equals(&self, other: &Self) -> bool {
        self.it == other.it
    }

    /// `operator!=`.
    pub fn not_equals(&self, other: &Self) -> bool {
        self.it != other.it
    }

    /// `operator<` (`None`, the null pointer, orders first).
    pub fn less(&self, other: &Self) -> bool {
        self.it < other.it
    }

    /// `operator<=`.
    pub fn less_equal(&self, other: &Self) -> bool {
        self.it <= other.it
    }

    /// `operator>`.
    pub fn greater(&self, other: &Self) -> bool {
        self.it > other.it
    }

    /// `operator>=`.
    pub fn greater_equal(&self, other: &Self) -> bool {
        self.it >= other.it
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(bytes: &[u8]) -> Utf8 {
        Utf8::from_string(bytes).unwrap_or_default()
    }

    #[test]
    fn string_members() {
        let s = u(b"abcab");
        assert_eq!(s.find(b'b'), 1);
        assert_eq!(s.find_from(b'b', 2), 4);
        assert_eq!(s.find_from(b'b', 5), NPOS);
        assert_eq!(s.find_from(b'b', NPOS), NPOS);
        assert_eq!(s.find_first_of(b"cx", 0), 2);
        assert_eq!(s.find_first_of(b"", 0), NPOS);
        // Three bytes: ((a0 - b0) << 23) + ((a1 - b1) << 15) + (a2 - b2).
        assert_eq!(s.compare(b"abd"), i32::from(b'c') - i32::from(b'd'));
        assert_eq!(u(b"ba").compare(b"ab"), (1 << 23) - (1 << 15) - 1);
        // Four to sixteen bytes: the sign only.
        assert_eq!(
            u(&[0xac, 0xff, 0x7f, 0x62]).compare(&[0x00, 0xe2, 0x00, 0xac]),
            1
        );
        assert_eq!(u(b"aaaaaaaaab").compare(b"aaaaaaaaac"), -1);
        // Above sixteen bytes: the first differing bytes' difference.
        assert_eq!(
            u(&[7; 20]).compare(&[7, 7, 7, 1, 9, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7]),
            6
        );
        assert_eq!(s.compare(b"abc"), 2);
        assert_eq!(u(b"\x80").compare(b"\x01"), 127);
        assert!(u(b"a").lt_utf8(&u(b"ab")));
        assert_eq!(s.substr(3, NPOS), Ok(Ok(b"ab".to_vec())));
        assert_eq!(
            s.substr(6, 0).map_err(|e| e.what()),
            Err("basic_string::substr: __pos (which is 6) > this->size() (which is 5)".into())
        );
        let mut a = u(b"x");
        let mut b = u(b"yz");
        a.move_assign(&mut b);
        assert_eq!((a.as_string(), b.as_string()), (&b"yz"[..], &b""[..]));
    }

    #[test]
    fn iterators() {
        let s = u(b"ab");
        let begin = s.ubegin();
        let end = s.uend();
        assert!(begin.less(&end) && UniIter::new().less(&begin));
        assert_eq!(s.minus(&end, 2), Ok(begin));
        assert!(s.minus(&end, -1).is_err());
        assert!(s.minus(&UniIter::new(), 1).is_err());
        assert!(matches!(
            s.code_point(&begin),
            Err(UiHeaderError::Unported { .. })
        ));
        assert!(matches!(
            s.code_point(&UniIter::new()),
            Err(UiHeaderError::Undefined { .. })
        ));
    }
}
