// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/hashtables.h`: `KiHashCombine`, the `iequal_to` and `fnv_1a` functors and the
//! `KEYWORD_MAP` they key.
//!
//! `std::size_t` is the 64-bit type of the pinned LP64 build, so it is `u64` here on every
//! target (wasm32 included). A C string is the bytes before its terminating NUL: the functions
//! take a byte slice and stop at its first NUL byte or at its end, whichever comes first, as
//! the C++ functions stop at the terminator of a `const char*`.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

/// The C string a `const char*` designates: the bytes before the first NUL (or all of them).
pub fn c_str(bytes: &[u8]) -> &[u8] {
    match bytes.iter().position(|&b| b == 0) {
        Some(end) => bytes.get(..end).unwrap_or(bytes),
        None => bytes,
    }
}

/// `KiHashCombine( std::size_t aSeed, std::size_t aValue )`:
/// `aSeed ^ ( aValue + 0x9e3779b9 + ( aSeed << 6 ) + ( aSeed >> 2 ) )`, every operation on
/// `size_t` (unsigned, modulo 2^64), evaluated left to right.
pub const fn ki_hash_combine(seed: u64, value: u64) -> u64 {
    seed ^ value
        .wrapping_add(0x9e37_79b9)
        .wrapping_add(seed << 6)
        .wrapping_add(seed >> 2)
}

/// `iequal_to::operator()( const char* x, const char* y )`: `!strcmp( x, y )`, so a
/// case-sensitive comparison of the two C strings.
pub fn iequal_to(x: &[u8], y: &[u8]) -> bool {
    c_str(x) == c_str(y)
}

/// `fnv_1a::operator()( const char* it )`: FNV-1a over the C string's bytes in `size_t`,
/// starting from `2166136261u`, each byte as `unsigned char`, multiplied by `16777619`.
pub fn fnv_1a(it: &[u8]) -> u64 {
    let mut hash: u64 = 2_166_136_261;
    for &byte in c_str(it) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    hash
}

/// `KEYWORD_MAP`: `std::unordered_map< const char*, int, fnv_1a, iequal_to >`. Keys are equal
/// when [`iequal_to`] says so, so the map is keyed by the C strings' contents, not by the
/// pointers. Iteration order (the unordered map's bucket order) is not modelled; lookups,
/// insertions, erasures and the size are.
#[derive(Clone, Debug, Default)]
pub struct KeywordMap {
    entries: BTreeMap<Vec<u8>, i32>,
}

impl KeywordMap {
    /// An empty map.
    pub fn new() -> Self {
        Self::default()
    }

    /// `emplace( key, value )`: inserts when no equal key is present. Returns whether it
    /// inserted and the value now stored under the key.
    pub fn emplace(&mut self, key: &[u8], value: i32) -> (bool, i32) {
        let key = c_str(key);
        if let Some(&stored) = self.entries.get(key) {
            return (false, stored);
        }
        self.entries.insert(key.to_vec(), value);
        (true, value)
    }

    /// `find( key )`: the value stored under an equal key.
    pub fn find(&self, key: &[u8]) -> Option<i32> {
        self.entries.get(c_str(key)).copied()
    }

    /// `count( key )`: 1 when an equal key is present, else 0.
    pub fn count(&self, key: &[u8]) -> usize {
        usize::from(self.entries.contains_key(c_str(key)))
    }

    /// `erase( key )`: the number of entries removed (0 or 1).
    pub fn erase(&mut self, key: &[u8]) -> usize {
        usize::from(self.entries.remove(c_str(key)).is_some())
    }

    /// `size()`.
    pub fn size(&self) -> usize {
        self.entries.len()
    }
}
