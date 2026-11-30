// SPDX-License-Identifier: GPL-3.0-or-later
//! `TYPE_ID` (`using TYPE_ID = size_t;` in `property_mgr.h`) and the values the reference gives
//! it.
//!
//! Every `TYPE_ID` KiCad registers is `TYPE_HASH( T )`, `typeid( T ).hash_code()`
//! (`include/properties/property.h`). That value is implementation-defined. On the reference
//! (GCC 13.3, libstdc++, x86-64 Linux, where `__GXX_MERGED_TYPEINFO_NAMES` is 0) it is
//!
//! ```text
//! std::_Hash_bytes( name(), strlen( name() ), 0xc70f6907 )
//! ```
//!
//! where `name()` is the Itanium ABI type-info name (`"8EDA_ITEM"` for `EDA_ITEM`) without the
//! leading `'*'` libstdc++ adds for a type with internal linkage, and `_Hash_bytes` is the
//! 64-bit MurmurHash2 variant of libstdc++'s `hash_bytes.cc`. [`hash_bytes`] reproduces it
//! exactly and [`hash_code`] applies it to a type-info name, so a Rust type that records its
//! C++ type-info name ([`KicadType`]) has the reference's `TYPE_ID` ([`type_hash`]).
//!
//! These values belong to the reference platform. Other C++ implementations give other values
//! (a 32-bit libstdc++ hashes with 32-bit MurmurHash2; MSVC hashes its decorated names), so
//! anything ordered by `TYPE_ID`, such as the iteration order of `PROPERTY_MANAGER`'s
//! `std::unordered_map<TYPE_ID, ...>` members, follows the reference platform only. `TYPE_ID`
//! is `u64` (the reference's `size_t`), not `usize`, so wasm32 computes the same values.

use alloc::string::String;
use core::fmt::Write;

/// `TYPE_ID`: a type's `typeid( T ).hash_code()` on the reference platform.
pub type TypeId = u64;

/// The seed `std::type_info::hash_code()` passes to `std::_Hash_bytes`.
pub const TYPE_INFO_HASH_SEED: u64 = 0xc70f_6907;

/// The multiplier of libstdc++'s 64-bit `_Hash_bytes`.
const MUL: u64 = (0xc6a4_a793_u64 << 32) + 0x5bd1_e995;

/// `shift_mix( v )`: `v ^ ( v >> 47 )`.
const fn shift_mix(v: u64) -> u64 {
    v ^ (v >> 47)
}

/// `load_bytes( p, n )` for `n < 8`: the first `n` bytes as a little-endian number, built from
/// the last byte down (`result = ( result << 8 ) + p[i]`).
fn load_bytes(bytes: &[u8]) -> u64 {
    bytes.iter().rev().fold(0, |result, &byte| {
        (result << 8).wrapping_add(u64::from(byte))
    })
}

/// `std::_Hash_bytes( ptr, len, seed )` of 64-bit libstdc++ (`libsupc++/hash_bytes.cc`). Its
/// `size_t` arithmetic is modulo 2^64, as here.
pub fn hash_bytes(bytes: &[u8], seed: u64) -> u64 {
    // `len` is a `size_t`; a slice length always fits in it on the reference platform.
    let len = bytes.len() as u64;
    let mut hash = seed ^ len.wrapping_mul(MUL);
    let mut chunks = bytes.chunks_exact(8);
    for chunk in &mut chunks {
        let mut word = [0u8; 8];
        word.copy_from_slice(chunk);
        // unaligned_load: a memcpy, so the host (x86-64) byte order.
        let data = shift_mix(u64::from_le_bytes(word).wrapping_mul(MUL)).wrapping_mul(MUL);
        hash ^= data;
        hash = hash.wrapping_mul(MUL);
    }
    let tail = chunks.remainder();
    if !tail.is_empty() {
        let data = load_bytes(tail);
        hash ^= data;
        hash = hash.wrapping_mul(MUL);
    }
    hash = shift_mix(hash).wrapping_mul(MUL);
    shift_mix(hash)
}

/// `std::type_info::name()` of a type whose type-info object stores `raw`: libstdc++ skips a
/// leading `'*'` (its mark of a name it must compare by address, used for types with internal
/// linkage).
pub fn type_info_name(raw: &str) -> &str {
    raw.strip_prefix('*').unwrap_or(raw)
}

/// `std::type_info::hash_code()` of a type whose type-info object stores `raw`.
pub fn hash_code(raw: &str) -> TypeId {
    let name = type_info_name(raw);
    hash_bytes(name.as_bytes(), TYPE_INFO_HASH_SEED)
}

/// A Rust type standing for a C++ type, with that type's Itanium type-info name.
pub trait KicadType {
    /// The type-info object's name, as `typeid( T )` stores it (with libstdc++'s `'*'` for a
    /// type with internal linkage).
    const TYPE_INFO_NAME: &'static str;
}

/// `TYPE_HASH( T )` of the C++ type `T` stands for.
pub fn type_hash<T: KicadType + ?Sized>() -> TypeId {
    hash_code(T::TYPE_INFO_NAME)
}

/// The type-info name of a class declared at namespace scope in the global namespace, such as
/// `EDA_ITEM` (`"8EDA_ITEM"`): its identifier's length and the identifier. Nested and
/// namespaced names use `N ... E` and are not built here.
pub fn global_class_name(identifier: &str) -> Option<String> {
    let mut name = String::new();
    name.try_reserve(identifier.len().checked_add(20)?).ok()?;
    write!(name, "{}{identifier}", identifier.len()).ok()?;
    Some(name)
}
