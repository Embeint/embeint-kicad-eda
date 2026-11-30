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
//! `uni_iter` holds a pointer into the string's bytes; [`UniIter`] holds the string's identity
//! ([`StringId`], the host's handle for the live string's storage) and the offset from its start,
//! or nothing for the default-constructed null pointer. Every non-null position the header can
//! form lies in `[data(), data() + size()]` (the terminator included), inside the string's own
//! array, so:
//!
//! * `==` and `!=` are defined for any two iterators (the C++ compares the raw pointers): equal
//!   exactly when both are null, or both name the same string and offset. Positions in two
//!   different live strings are never equal; two empty strings' `ubegin()`s are not either.
//! * `<`, `<=`, `>` and `>=` between positions in one string order the offsets. Between
//!   positions in two different strings the C++ result is unspecified (not undefined): it is
//!   the order of two allocations in the reference process, which the port cannot reproduce, so
//!   those return [`UiHeaderError::Unspecified`]. A null pointer against a position is
//!   unspecified in C++ as well; the pinned GCC x86-64 build compares addresses as unsigned
//!   integers and the null pointer is address 0, so null orders first. That is the reference's
//!   choice, reproduced here, not a portable C++ guarantee (nor `std::less`'s total order, which
//!   these operators do not use).
//!
//! `operator-` and `operator++` refuse a position outside `[data(), data() + size()]`: the
//! standard guarantees no larger range for a string's storage, so the pointer arithmetic is
//! undefined there.
//!
//! The members `utf8.h` declares but `libs/core/utf8.cpp` defines (unit [`crate::ui_header::UTF8_SOURCE_UNIT`])
//! return [`UiHeaderError::Unported`] naming that unit: `IsUTF8`, `UTF8( const wxString& )`,
//! `UTF8( const wchar_t* )`, `operator+=( unsigned )`, `operator=( const wxString& )`,
//! `wx_str()`, `operator wxString()`, `uni_forward` and `operator<<`. `uni_iter`'s `operator++`,
//! `operator++( int )`, `operator*` and `operator->` are this unit's bodies around a
//! `uni_forward` call: they take the callee as a parameter ([`UniForward`]; the `_with` forms)
//! and implement what follows it. The plain forms pass [`Utf8::uni_forward`], so they defer
//! there today.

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

    /// `ubegin()`: `uni_iter( m_s.data() )`. `string` is this string's identity: the host gives
    /// each live string a distinct one, as each has its own storage in the reference.
    pub fn ubegin(&self, string: StringId) -> UniIter {
        UniIter {
            it: Some((string, 0)),
        }
    }

    /// `uend()`: `uni_iter( m_s.data() + m_s.size() )`, `string` as for [`Self::ubegin`].
    pub fn uend(&self, string: StringId) -> UniIter {
        UniIter {
            it: Some((string, self.m_s.len())),
        }
    }

    /// `static int uni_forward( const unsigned char* aSequence, unsigned* aResult )`, defined in
    /// `utf8.cpp`.
    pub fn uni_forward(_sequence: &[u8], _want_result: bool) -> UiResult<(i32, Option<u32>)> {
        // UNPORTED(libs.core.application.ui.p001): UTF8::uni_forward
        unported_utf8("UTF8::uni_forward")
    }

    /// What `uni_forward( it, ... )` can read at `it`: it reads at most four bytes and stops at
    /// the first that is not a continuation byte (a NUL never is), so this is the next four
    /// bytes, or the rest of the string and its terminating NUL. Embedded NULs stay.
    fn sequence_at(&self, it: &UniIter) -> UiResult<Sequence> {
        let Some((_, offset)) = it.it else {
            return Err(UiHeaderError::Undefined {
                upstream: "UTF8::uni_forward",
                reason: "reading through a null uni_iter",
            });
        };
        let rest = self.m_s.get(offset..).ok_or(OUTSIDE)?;
        let mut sequence = Sequence {
            bytes: [0; 5],
            len: 0,
        };
        for (slot, &byte) in sequence.bytes.iter_mut().zip(rest.iter().take(4)) {
            *slot = byte;
            sequence.len += 1;
        }
        if rest.len() < 4 {
            // The terminator (already zero in the buffer).
            sequence.len += 1;
        }
        Ok(sequence)
    }

    /// `uni_iter::operator++()` on an iterator of this string: `it += uni_forward( it )`, with
    /// the production [`Self::uni_forward`].
    pub fn increment(&self, it: &mut UniIter) -> UiResult<()> {
        self.increment_with(it, &mut Self::uni_forward)
    }

    /// `uni_iter::operator++()` with the `uni_forward` callee supplied by the caller: the
    /// iterator moves on by the count it returns.
    ///
    /// # Errors
    /// The callee's error; [`UiHeaderError::Undefined`] for a null iterator or if the moved
    /// position would leave `[data(), data() + size()]`. The iterator is unchanged on error.
    pub fn increment_with(
        &self,
        it: &mut UniIter,
        uni_forward: &mut UniForward<'_>,
    ) -> UiResult<()> {
        let sequence = self.sequence_at(it)?;
        let (count, _) = uni_forward(sequence.as_slice(), false)?;
        *it = self.moved(it, i128::from(count))?;
        Ok(())
    }

    /// `uni_iter::operator++( int )`: copies the iterator, steps it as `operator++()` does and
    /// returns the copy (production [`Self::uni_forward`]).
    pub fn post_increment(&self, it: &mut UniIter) -> UiResult<UniIter> {
        self.post_increment_with(it, &mut Self::uni_forward)
    }

    /// `uni_iter::operator++( int )` with the `uni_forward` callee supplied by the caller.
    ///
    /// # Errors
    /// As [`Self::increment_with`]; the iterator is unchanged on error.
    pub fn post_increment_with(
        &self,
        it: &mut UniIter,
        uni_forward: &mut UniForward<'_>,
    ) -> UiResult<UniIter> {
        let ret = *it;
        self.increment_with(it, uni_forward)?;
        Ok(ret)
    }

    /// `uni_iter::operator*()` (and `operator->()`): the code point at the position (production
    /// [`Self::uni_forward`]).
    pub fn code_point(&self, it: &UniIter) -> UiResult<u32> {
        self.code_point_with(it, &mut Self::uni_forward)
    }

    /// `uni_iter::operator*()` with the `uni_forward` callee supplied by the caller: the value
    /// it stores through `aResult`.
    ///
    /// # Errors
    /// The callee's error; [`UiHeaderError::Undefined`] for a null iterator, or when the callee
    /// stores nothing (`uni_forward` stores nothing for an invalid sequence): `operator*` then
    /// returns its uninitialized local `result`.
    pub fn code_point_with(&self, it: &UniIter, uni_forward: &mut UniForward<'_>) -> UiResult<u32> {
        let sequence = self.sequence_at(it)?;
        let (_count, result) = uni_forward(sequence.as_slice(), true)?;
        result.ok_or(UiHeaderError::Undefined {
            upstream: "UTF8::uni_iter::operator*",
            reason: "reading the uninitialized result uni_forward did not store",
        })
    }

    /// `it` moved by `delta` bytes, refused outside `[data(), data() + size()]`.
    fn moved(&self, it: &UniIter, delta: i128) -> UiResult<UniIter> {
        let Some((string, offset)) = it.it else {
            return Err(OUTSIDE);
        };
        let target = i128::try_from(offset).map_err(|_| OUTSIDE)? + delta;
        let len = i128::try_from(self.m_s.len()).map_err(|_| OUTSIDE)?;
        if !(0..=len).contains(&target) {
            return Err(OUTSIDE);
        }
        Ok(UniIter {
            it: Some((string, usize::try_from(target).map_err(|_| OUTSIDE)?)),
        })
    }

    /// `uni_iter::operator-( int aVal )` on an iterator of this string.
    ///
    /// # Errors
    /// [`UiHeaderError::Undefined`] if the result would leave `[data(), data() + size()]`, or
    /// for a null iterator and a nonzero `aVal`.
    pub fn minus(&self, it: &UniIter, a_val: i32) -> UiResult<UniIter> {
        match it.it {
            None if a_val == 0 => Ok(*it),
            _ => self.moved(it, -i128::from(a_val)),
        }
    }
}

/// Pointer arithmetic that leaves `[data(), data() + size()]`, or moves a null pointer.
const OUTSIDE: UiHeaderError = UiHeaderError::Undefined {
    upstream: "UTF8::uni_iter",
    reason: "pointer arithmetic outside the string",
};

/// The bytes [`Utf8::sequence_at`] gives `uni_forward`: at most four bytes and a terminator.
struct Sequence {
    bytes: [u8; 5],
    len: usize,
}

impl Sequence {
    fn as_slice(&self) -> &[u8] {
        self.bytes.get(..self.len).unwrap_or_default()
    }
}

/// A `UTF8::uni_forward( aSequence, aResult )` callee: given the bytes it may read (see
/// `sequence_at`: at most four, or the rest of the string and its terminator) and whether
/// `aResult` is non-null, the count it returns and the value it stores through `aResult`
/// (`None` if it stores none).
pub type UniForward<'a> = dyn FnMut(&[u8], bool) -> UiResult<(i32, Option<u32>)> + 'a;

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

/// A live `UTF8`'s identity: the host's handle for its storage (the address `data()` returns in
/// the reference). The host gives each live string a distinct one; identities carry no order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StringId(pub u64);

/// `UTF8::uni_iter`: `None` is the null pointer of `uni_iter()`, `Some( ( s, n ) )` the
/// `data() + n` of the string whose identity is `s`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UniIter {
    it: Option<(StringId, usize)>,
}

impl UniIter {
    /// `uni_iter()`: a null pointer.
    pub fn new() -> Self {
        Self { it: None }
    }

    /// The identity of the string the position is in, `None` for null.
    pub fn string(&self) -> Option<StringId> {
        self.it.map(|(string, _)| string)
    }

    /// The offset from the string's data, `None` for null.
    pub fn offset(&self) -> Option<usize> {
        self.it.map(|(_, offset)| offset)
    }

    /// `operator==`: the same pointer (both null, or one string and offset).
    pub fn equals(&self, other: &Self) -> bool {
        self.it == other.it
    }

    /// `operator!=`.
    pub fn not_equals(&self, other: &Self) -> bool {
        !self.equals(other)
    }

    /// The reference's pointer order (see the module notes): null first, offsets within one
    /// string, unspecified across strings.
    fn order(&self, other: &Self, upstream: &'static str) -> UiResult<core::cmp::Ordering> {
        use core::cmp::Ordering;
        match (self.it, other.it) {
            (None, None) => Ok(Ordering::Equal),
            (None, Some(_)) => Ok(Ordering::Less),
            (Some(_), None) => Ok(Ordering::Greater),
            (Some((a, x)), Some((b, y))) if a == b => Ok(x.cmp(&y)),
            (Some(_), Some(_)) => Err(UiHeaderError::Unspecified {
                upstream,
                reason: "ordering pointers into different strings",
            }),
        }
    }

    /// `operator<`.
    ///
    /// # Errors
    /// [`UiHeaderError::Unspecified`] for positions in two different strings.
    pub fn less(&self, other: &Self) -> UiResult<bool> {
        Ok(self.order(other, "UTF8::uni_iter::operator<")?.is_lt())
    }

    /// `operator<=`; errors as [`Self::less`].
    pub fn less_equal(&self, other: &Self) -> UiResult<bool> {
        Ok(self.order(other, "UTF8::uni_iter::operator<=")?.is_le())
    }

    /// `operator>`; errors as [`Self::less`].
    pub fn greater(&self, other: &Self) -> UiResult<bool> {
        Ok(self.order(other, "UTF8::uni_iter::operator>")?.is_gt())
    }

    /// `operator>=`; errors as [`Self::less`].
    pub fn greater_equal(&self, other: &Self) -> UiResult<bool> {
        Ok(self.order(other, "UTF8::uni_iter::operator>=")?.is_ge())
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
        let begin = s.ubegin(StringId(1));
        let end = s.uend(StringId(1));
        assert_eq!(begin.less(&end), Ok(true));
        assert_eq!(UniIter::new().less(&begin), Ok(true));
        assert_eq!(UniIter::new().less_equal(&UniIter::new()), Ok(true));
        assert_eq!(s.minus(&end, 2), Ok(begin));
        assert!(s.minus(&end, -1).is_err());
        assert!(s.minus(&UniIter::new(), 1).is_err());
        assert_eq!(s.minus(&UniIter::new(), 0), Ok(UniIter::new()));
        assert!(matches!(
            s.code_point(&begin),
            Err(UiHeaderError::Unported { .. })
        ));
        assert!(matches!(
            s.code_point(&UniIter::new()),
            Err(UiHeaderError::Undefined { .. })
        ));
    }

    #[test]
    fn iterators_of_different_strings() {
        // The C++ compares raw pointers: positions in two live strings are never equal, even two
        // empty strings' beginnings or strings with equal contents.
        let (a, b, e, f) = (u(b"ab"), u(b"ab"), u(b""), u(b""));
        let pairs = [
            (a.ubegin(StringId(1)), b.ubegin(StringId(2))),
            (a.uend(StringId(1)), b.uend(StringId(2))),
            (a.uend(StringId(1)), b.ubegin(StringId(2))),
            (e.ubegin(StringId(3)), f.ubegin(StringId(4))),
        ];
        for (x, y) in pairs {
            assert!(!x.equals(&y) && x.not_equals(&y));
            for order in [
                x.less(&y),
                x.less_equal(&y),
                x.greater(&y),
                x.greater_equal(&y),
            ] {
                assert!(matches!(order, Err(UiHeaderError::Unspecified { .. })));
            }
        }
        assert!(e.ubegin(StringId(3)).equals(&e.uend(StringId(3))));
        assert!(a.ubegin(StringId(1)).not_equals(&UniIter::new()));
        assert_eq!(a.ubegin(StringId(1)).greater(&UniIter::new()), Ok(true));
    }

    /// The bodies around `uni_forward`, with a callee that decodes like it for these bytes.
    #[test]
    fn increment_advances_by_uni_forward() {
        let mut seen = Vec::new();
        let mut forward = |seq: &[u8], want: bool| -> UiResult<(i32, Option<u32>)> {
            seen.push(seq.to_vec());
            Ok(match seq.first().copied().unwrap_or(0) {
                c @ 0..=0x7f => (1, want.then_some(u32::from(c))),
                0xc3 => (2, want.then_some(0xe9)),
                _ => (0, None),
            })
        };
        // "a", U+00E9, "b".
        let s = u(&[0x61, 0xc3, 0xa9, 0x62]);
        let id = StringId(7);
        let mut it = s.ubegin(id);
        assert_eq!(s.increment_with(&mut it, &mut forward), Ok(()));
        assert_eq!((it.string(), it.offset()), (Some(id), Some(1)));
        assert_eq!(s.code_point_with(&it, &mut forward), Ok(0xe9));
        let before = s.post_increment_with(&mut it, &mut forward);
        assert_eq!(before.map(|b| b.offset()), Ok(Some(1)));
        assert_eq!(it.offset(), Some(3));
        assert_eq!(s.increment_with(&mut it, &mut forward), Ok(()));
        assert!(it.equals(&s.uend(id)));
        // At the end uni_forward reads the terminator and returns 1: one past it is outside.
        assert!(matches!(
            s.increment_with(&mut it, &mut forward),
            Err(UiHeaderError::Undefined { .. })
        ));
        assert_eq!(it.offset(), Some(4));
        // An invalid byte: no step, and operator* reads an uninitialized result.
        let bad = u(&[0x80]);
        let mut at = bad.ubegin(StringId(8));
        assert_eq!(bad.increment_with(&mut at, &mut forward), Ok(()));
        assert_eq!(at.offset(), Some(0));
        assert!(matches!(
            bad.code_point_with(&at, &mut forward),
            Err(UiHeaderError::Undefined { .. })
        ));
        // The sequences: four bytes, else the rest and the terminator.
        assert_eq!(
            seen,
            [
                vec![0x61, 0xc3, 0xa9, 0x62],
                vec![0xc3, 0xa9, 0x62, 0],
                vec![0xc3, 0xa9, 0x62, 0],
                vec![0x62, 0],
                vec![0],
                vec![0x80, 0],
                vec![0x80, 0],
            ]
        );
        // A count that leaves the string is refused and the iterator kept.
        let mut far = |_: &[u8], _: bool| -> UiResult<(i32, Option<u32>)> { Ok((9, None)) };
        assert!(bad.post_increment_with(&mut at, &mut far).is_err());
        assert_eq!(at.offset(), Some(0));
    }
}
