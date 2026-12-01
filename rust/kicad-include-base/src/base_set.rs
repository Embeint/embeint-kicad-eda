// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/base_set.h`: `BASE_SET`, a `sul::dynamic_bitset<uint64_t>` that grows on single-bit
//! writes, with its iterators, operators, formatting and `std::hash<BASE_SET>`.
//!
//! # The base class
//!
//! `sul::dynamic_bitset` (the pinned header-only `thirdparty/dynamic_bitset`, not a unit) is
//! modelled as its storage: a vector of 64-bit blocks and a bit count, with the library's
//! invariant that the bits of the last block beyond the count are zero (`sanitize`). The
//! members `BASE_SET` calls (`resize`, the single-bit and whole-set `set`/`reset`/`flip`,
//! `operator&=`/`|=`/`^=`, `test`, both `operator[]` and `size`) are ported from the pinned
//! source; `num_blocks`/`data` and `operator==` (bit count and blocks) expose the storage.
//!
//! The oracle compiles with `NDEBUG`, so the library's `assert( pos < size() )` checks are
//! compiled out: a position beyond the bit count but inside the block storage reads or writes
//! that block's bit (always zero to read, the library's invariant), which is defined; a block
//! index beyond the vector is an out-of-bounds access, undefined and refused
//! ([`Error::Undefined`]).
//!
//! # Sizes
//!
//! `size_t` is `u64`, `ptrdiff_t` and `ssize_t` are `i64` on every target, so results are the
//! same natively and in WebAssembly. Storage is allocated fallibly; a size the host cannot hold
//! is [`Error::ResourceLimit`] (the reference would throw `std::bad_alloc` or
//! `std::length_error`), never a panic.

use crate::{Error, Result};
use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;
use kicad_core::kicad_algo::lexicographical_compare_three_way;

/// `bits_per_block` of `dynamic_bitset<uint64_t>`.
pub const BITS_PER_BLOCK: u64 = 64;

/// The default argument of `BASE_SET( size_t size = 64 )`.
pub const DEFAULT_SIZE: u64 = 64;

/// The undefined operation of `ParseHex` with `aStart` at the start of its buffer: the
/// `aStart - 1` it forms before its loop points before the array ([expr.add]).
pub const PARSE_HEX_BEFORE_BUFFER: &str = "BASE_SET::ParseHex forms aStart - 1 before the buffer";

const OUT_OF_BLOCKS: Error = Error::Undefined {
    operation: "sul::dynamic_bitset block access out of range",
};

/// `BASE_SET`.
#[derive(Debug, PartialEq, Eq)]
pub struct BaseSet {
    blocks: Vec<u64>,
    bits: u64,
}

/// `blocks_required( nbits )`.
const fn blocks_required(nbits: u64) -> u64 {
    nbits / BITS_PER_BLOCK + (nbits % BITS_PER_BLOCK > 0) as u64
}

/// `bit_mask( pos )`.
const fn bit_mask(pos: u64) -> u64 {
    1u64 << (pos % BITS_PER_BLOCK)
}

/// A vector of `count` copies of `value`, allocated fallibly.
fn filled(count: u64, value: u64, operation: &'static str) -> Result<Vec<u64>> {
    let count = usize::try_from(count).map_err(|_| Error::ResourceLimit { operation })?;
    let mut blocks = Vec::new();
    blocks
        .try_reserve_exact(count)
        .map_err(|_| Error::ResourceLimit { operation })?;
    blocks.resize(count, value);
    Ok(blocks)
}

/// A string with room for `count` bytes, allocated fallibly.
fn string_with_capacity(count: u64, operation: &'static str) -> Result<String> {
    let count = usize::try_from(count).map_err(|_| Error::ResourceLimit { operation })?;
    let mut s = String::new();
    s.try_reserve_exact(count)
        .map_err(|_| Error::ResourceLimit { operation })?;
    Ok(s)
}

/// `std::string( ret.rbegin(), ret.rend() )` of an ASCII string, allocated fallibly.
fn reversed(ret: &str, operation: &'static str) -> Result<String> {
    let mut out = string_with_capacity(ret.len() as u64, operation)?;
    out.extend(ret.chars().rev());
    Ok(out)
}

impl BaseSet {
    /// `BASE_SET( size_t size = 64 )`: `dynamic_bitset( size )`, `size` cleared bits.
    pub fn new(size: u64) -> Result<Self> {
        Ok(Self {
            blocks: filled(blocks_required(size), 0, "BASE_SET( size_t size )")?,
            bits: size,
        })
    }

    /// `BASE_SET()`: the default argument, 64 cleared bits.
    pub fn with_default_size() -> Result<Self> {
        Self::new(DEFAULT_SIZE)
    }

    /// The implicit copy constructor, allocated fallibly.
    pub fn try_clone(&self) -> Result<Self> {
        let mut blocks = Vec::new();
        blocks
            .try_reserve_exact(self.blocks.len())
            .map_err(|_| Error::ResourceLimit {
                operation: "BASE_SET copy",
            })?;
        blocks.extend_from_slice(&self.blocks);
        Ok(Self {
            blocks,
            bits: self.bits,
        })
    }

    /// The implicit copy assignment `*this = aOther`.
    pub fn assign_from(&mut self, other: &Self) -> Result<()> {
        *self = other.try_clone()?;
        Ok(())
    }

    /// `size()`: the number of bits.
    pub fn size(&self) -> u64 {
        self.bits
    }

    /// `num_blocks()`.
    pub fn num_blocks(&self) -> usize {
        self.blocks.len()
    }

    /// `data()`: the blocks, least significant bits first.
    pub fn blocks(&self) -> &[u64] {
        &self.blocks
    }

    fn block(&self, pos: u64) -> Result<u64> {
        usize::try_from(pos / BITS_PER_BLOCK)
            .ok()
            .and_then(|i| self.blocks.get(i).copied())
            .ok_or(OUT_OF_BLOCKS)
    }

    fn block_mut(&mut self, pos: u64) -> Result<&mut u64> {
        usize::try_from(pos / BITS_PER_BLOCK)
            .ok()
            .and_then(|i| self.blocks.get_mut(i))
            .ok_or(OUT_OF_BLOCKS)
    }

    /// `sanitize()`: clear the bits of the last block beyond the count.
    fn sanitize(&mut self) {
        let shift = self.bits % BITS_PER_BLOCK;
        if shift > 0 {
            if let Some(last) = self.blocks.last_mut() {
                *last &= !(u64::MAX << shift);
            }
        }
    }

    /// `dynamic_bitset::resize( size_type nbits, bool value = false )`.
    pub fn resize(&mut self, nbits: u64, value: bool) -> Result<()> {
        if nbits == self.bits {
            return Ok(());
        }
        let old_num_blocks = self.blocks.len();
        let new_num_blocks = blocks_required(nbits);
        let init_value = if value { u64::MAX } else { 0 };
        let new_len = usize::try_from(new_num_blocks).map_err(|_| Error::ResourceLimit {
            operation: "dynamic_bitset::resize",
        })?;
        if new_len != old_num_blocks {
            if new_len > old_num_blocks {
                self.blocks
                    .try_reserve_exact(new_len - old_num_blocks)
                    .map_err(|_| Error::ResourceLimit {
                        operation: "dynamic_bitset::resize",
                    })?;
            }
            self.blocks.resize(new_len, init_value);
        }
        if value && nbits > self.bits && old_num_blocks > 0 {
            // Set the value of the new bits in the old last block (extra_bits_number() of the
            // old count).
            let extra_bits = self.bits % BITS_PER_BLOCK;
            if extra_bits > 0 {
                if let Some(block) = self.blocks.get_mut(old_num_blocks - 1) {
                    *block |= init_value << extra_bits;
                }
            }
        }
        self.bits = nbits;
        self.sanitize();
        Ok(())
    }

    /// `dynamic_bitset::test( size_type pos ) const`, also the `const` `operator[]`.
    pub fn test(&self, pos: u64) -> Result<bool> {
        Ok(self.block(pos)? & bit_mask(pos) != 0)
    }

    /// `operator[]( size_type pos ) const`: `test( pos )`.
    pub fn get(&self, pos: u64) -> Result<bool> {
        self.test(pos)
    }

    /// Assignment through the non-`const` `operator[]( size_type pos )`'s `reference`
    /// (`set( pos, value )` on the referenced block).
    pub fn assign(&mut self, pos: u64, value: bool) -> Result<()> {
        let block = self.block_mut(pos)?;
        if value {
            *block |= bit_mask(pos);
        } else {
            *block &= !bit_mask(pos);
        }
        Ok(())
    }

    /// `dynamic_bitset::set( size_type pos, bool value )`.
    fn bitset_set(&mut self, pos: u64, value: bool) -> Result<()> {
        self.assign(pos, value)
    }

    /// `dynamic_bitset::flip( size_type pos )`.
    fn bitset_flip(&mut self, pos: u64) -> Result<()> {
        *self.block_mut(pos)? ^= bit_mask(pos);
        Ok(())
    }

    /// `if( pos >= size() ) resize( pos + 1 );` (`pos + 1` wraps to 0 for `SIZE_MAX`, which
    /// then leaves `pos` outside the storage).
    fn grow_to(&mut self, pos: u64) -> Result<()> {
        if pos >= self.size() {
            self.resize(pos.wrapping_add(1), false)?;
        }
        Ok(())
    }

    /// `BASE_SET& set( size_t pos )`: set a bit, growing the set to hold it.
    pub fn set(&mut self, pos: u64) -> Result<&mut Self> {
        self.grow_to(pos)?;
        self.bitset_set(pos, true)?;
        Ok(self)
    }

    /// `BASE_SET& set( size_t pos, bool value )`.
    pub fn set_value(&mut self, pos: u64, value: bool) -> Result<&mut Self> {
        self.grow_to(pos)?;
        self.bitset_set(pos, value)?;
        Ok(self)
    }

    /// `BASE_SET& set()`: set all bits to 1.
    pub fn set_all(&mut self) -> &mut Self {
        self.blocks.fill(u64::MAX);
        self.sanitize();
        self
    }

    /// `BASE_SET& reset( size_t pos )`.
    pub fn reset(&mut self, pos: u64) -> Result<&mut Self> {
        self.grow_to(pos)?;
        self.bitset_set(pos, false)?;
        Ok(self)
    }

    /// `BASE_SET& reset()`: clear all bits.
    pub fn reset_all(&mut self) -> &mut Self {
        self.blocks.fill(0);
        self
    }

    /// `BASE_SET& flip( size_t pos )`.
    pub fn flip(&mut self, pos: u64) -> Result<&mut Self> {
        self.grow_to(pos)?;
        self.bitset_flip(pos)?;
        Ok(self)
    }

    /// `BASE_SET& flip()`: flip all bits.
    pub fn flip_all(&mut self) -> &mut Self {
        for block in &mut self.blocks {
            *block = !*block;
        }
        self.sanitize();
        self
    }

    /// `BASE_SET operator~() const`: a flipped copy.
    pub fn not(&self) -> Result<Self> {
        let mut result = self.try_clone()?;
        result.flip_all();
        Ok(result)
    }

    /// The shared body of `operator&=`, `operator|=` and `operator^=`: equal sizes apply the
    /// library operator; a shorter `this` is resized to the other's size first; a longer one
    /// applies a copy of the other resized to this size.
    fn compound(&mut self, other: &Self, op: fn(u64, u64) -> u64) -> Result<&mut Self> {
        let my_size = self.size();
        let other_size = other.size();
        if my_size == other_size {
            self.apply(other, op);
        } else if my_size < other_size {
            self.resize(other_size, false)?;
            self.apply(other, op);
        } else {
            let mut tmp = other.try_clone()?;
            tmp.resize(my_size, false)?;
            self.apply(&tmp, op);
        }
        Ok(self)
    }

    /// `dynamic_bitset::operator&=` (and `|=`, `^=`) on equal sizes: block by block.
    fn apply(&mut self, rhs: &Self, op: fn(u64, u64) -> u64) {
        for (block, other) in self.blocks.iter_mut().zip(rhs.blocks.iter()) {
            *block = op(*block, *other);
        }
    }

    /// `BASE_SET& operator&=( const BASE_SET& other )`. `a &= a` is `and_assign` of a copy
    /// (equal sizes, so the block-wise result is the same).
    pub fn and_assign(&mut self, other: &Self) -> Result<&mut Self> {
        self.compound(other, |a, b| a & b)
    }

    /// `BASE_SET& operator|=( const BASE_SET& other )`.
    pub fn or_assign(&mut self, other: &Self) -> Result<&mut Self> {
        self.compound(other, |a, b| a | b)
    }

    /// `BASE_SET& operator^=( const BASE_SET& other )`.
    pub fn xor_assign(&mut self, other: &Self) -> Result<&mut Self> {
        self.compound(other, |a, b| a ^ b)
    }

    /// `int compare( const BASE_SET& other ) const`:
    /// `alg::lexicographical_compare_three_way( begin(), end(), other.begin(), other.end() )`
    /// over the bits as `bool`.
    pub fn compare(&self, other: &Self) -> i32 {
        lexicographical_compare_three_way(self.bits_iter(), other.bits_iter(), |a, b| {
            Some(a.cmp(b))
        })
    }

    /// `bool operator<( const BASE_SET& other ) const`.
    pub fn lt(&self, other: &Self) -> bool {
        self.compare(other) < 0
    }

    /// The bits in order, as `*const_iterator` reads them (every position is below the size).
    fn bits_iter(&self) -> impl Iterator<Item = bool> + '_ {
        (0..self.bits).map(move |pos| self.test(pos).unwrap_or(false))
    }

    /// `std::string FmtBin() const`: the bits, most significant first, with `_` between nibbles
    /// and `|` between bytes. `static_cast<int>( size() )` is the modular conversion GCC
    /// defines, so a size beyond `INT_MAX` gives a nonpositive count and an empty string.
    pub fn fmt_bin(&self) -> Result<String> {
        let bit_count = self.size() as i32;
        let reserve = u64::try_from(bit_count).unwrap_or(0).saturating_mul(2);
        let mut ret = string_with_capacity(reserve, "BASE_SET::FmtBin")?;
        let mut bit: i32 = 0;
        while bit < bit_count {
            if bit != 0 {
                if bit % 8 == 0 {
                    ret.push('|');
                } else if bit % 4 == 0 {
                    ret.push('_');
                }
            }
            // `( *this )[bit]` converts the nonnegative int to size_type.
            ret.push(if self.get(bit as u64)? { '1' } else { '0' });
            bit += 1;
        }
        reversed(&ret, "BASE_SET::FmtBin")
    }

    /// `std::string FmtHex() const`: lower-case hex nibbles, most significant first, with `_`
    /// between groups of eight.
    pub fn fmt_hex(&self) -> Result<String> {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let nibble_count = self.size().wrapping_add(3) / 4;
        let mut ret = string_with_capacity(
            nibble_count.saturating_add(nibble_count / 8),
            "BASE_SET::FmtHex",
        )?;
        for nibble in 0..nibble_count {
            let mut ndx: u32 = 0;
            for nibble_bit in 0..4u64 {
                let nibble_pos = nibble_bit + nibble * 4;
                if nibble_pos >= self.size() {
                    break;
                }
                if self.get(nibble_pos)? {
                    ndx |= 1 << nibble_bit;
                }
            }
            if nibble != 0 && nibble % 8 == 0 {
                ret.push('_');
            }
            // assert( ndx < arrayDim( hex ) ): ndx is a nibble.
            let digit = HEX.get(ndx as usize).copied().unwrap_or(b'0');
            ret.push(char::from(digit));
        }
        reversed(&ret, "BASE_SET::FmtHex")
    }

    /// `int ParseHex( const std::string& str )`: `ParseHex( str.c_str(), static_cast<int>(
    /// str.length() ) )`. `c_str()` points at the start of the string's buffer, so the
    /// `aStart - 1` the parser forms on every call is undefined and every call is refused (see
    /// [`BaseSet::parse_hex`]).
    pub fn parse_hex_str(&mut self, s: &[u8]) -> Result<i32> {
        self.parse_hex(s, s.len() as i32)
    }

    /// `int ParseHex( const char* aStart, int aCount )` with `aStart` at the first byte of the
    /// caller's buffer `bytes`. A negative count or one beyond the buffer is refused as a
    /// pointer outside the buffer; any other count is refused because the parser forms `aStart
    /// - 1` before its loop ([expr.add]; see
    /// `port/upstream-issues/base-set-parse-hex-before-begin-pointer.md`). The overload is
    /// defined only for an `aStart` inside a larger array: [`BaseSet::parse_hex_at`].
    pub fn parse_hex(&mut self, bytes: &[u8], count: i32) -> Result<i32> {
        if count < 0 || usize::try_from(count).map_or(true, |n| n > bytes.len()) {
            return Err(Error::Undefined {
                operation: "BASE_SET::ParseHex pointer outside the buffer",
            });
        }
        self.parse_hex_at(bytes, 0, count)
    }

    /// `int ParseHex( const char* aStart, int aCount )` with `aStart = &buffer[start]`, inside
    /// the array `buffer` (which has no terminator). The pointers are modelled as offsets from
    /// `buffer[0]`: `rstart = start + aCount - 1` and `rend = start - 1`. Forming either outside
    /// `[0, buffer.len()]`, or reading outside `buffer`, is undefined and refused; `start == 0`
    /// is the before-the-buffer `aStart - 1` ([`PARSE_HEX_BEFORE_BUFFER`]).
    ///
    /// Parsing stops at the first non-hex byte (which is consumed) except `_`, or once every
    /// bit is assigned. The return is the number of bytes consumed; when positive, the parsed
    /// bits replace this set's.
    pub fn parse_hex_at(&mut self, buffer: &[u8], start: usize, count: i32) -> Result<i32> {
        let outside = Error::Undefined {
            operation: "BASE_SET::ParseHex pointer outside the buffer",
        };
        let len = i64::try_from(buffer.len()).map_err(|_| outside)?;
        let start = i64::try_from(start).map_err(|_| outside)?;
        if start > len {
            return Err(outside);
        }
        if start == 0 {
            return Err(Error::Undefined {
                operation: PARSE_HEX_BEFORE_BUFFER,
            });
        }
        // rstart = aStart + aCount - 1 and rend = aStart - 1.
        let first = start + i64::from(count) - 1;
        if first < 0 || first > len {
            return Err(outside);
        }
        let mut rstart = first;
        let rend = start - 1;

        let mut tmp = BaseSet::new(self.size())?;
        // static_cast<const int>( size() ): modular.
        let bitcount = self.size() as i32;
        let mut nibble_ndx: i32 = 0;
        while rstart > rend {
            let byte = usize::try_from(rstart)
                .ok()
                .and_then(|i| buffer.get(i).copied())
                .ok_or(Error::Undefined {
                    operation: "BASE_SET::ParseHex pointer outside the buffer",
                })?;
            // int cc = *rstart--; char is signed on the oracle's x86-64.
            let cc = i32::from(byte as i8);
            rstart -= 1;
            if cc == i32::from(b'_') {
                continue;
            }
            let nibble = if (i32::from(b'0')..=i32::from(b'9')).contains(&cc) {
                cc - i32::from(b'0')
            } else if (i32::from(b'a')..=i32::from(b'f')).contains(&cc) {
                cc - i32::from(b'a') + 10
            } else if (i32::from(b'A')..=i32::from(b'F')).contains(&cc) {
                cc - i32::from(b'A') + 10
            } else {
                break;
            };
            let mut bit = nibble_ndx.checked_mul(4).ok_or(Error::Undefined {
                operation: "BASE_SET::ParseHex int overflow",
            })?;
            let mut ndx = 0;
            while bit < bitcount && ndx < 4 {
                if nibble & (1 << ndx) != 0 {
                    // tmp.set( bit ): bit is in [0, bitcount), inside tmp.
                    tmp.set(bit as u64)?;
                }
                bit += 1;
                ndx += 1;
            }
            if bit >= bitcount {
                break;
            }
            nibble_ndx += 1;
        }
        // static_cast<int>( aStart + aCount - 1 - rstart ).
        let byte_count = (first - rstart) as i32;
        if byte_count > 0 {
            *self = tmp;
        }
        Ok(byte_count)
    }

    /// `iterator begin()`.
    pub fn begin(&self) -> BaseSetIterator<'_> {
        BaseSetIterator::new(self, 0)
    }

    /// `iterator end()`.
    pub fn end(&self) -> BaseSetIterator<'_> {
        BaseSetIterator::new(self, self.size())
    }

    /// `const_iterator begin() const`.
    pub fn begin_const(&self) -> BaseSetConstIterator<'_> {
        BaseSetConstIterator::new(self, 0)
    }

    /// `const_iterator end() const`.
    pub fn end_const(&self) -> BaseSetConstIterator<'_> {
        BaseSetConstIterator::new(self, self.size())
    }

    /// `set_bits_iterator set_bits_begin() const`.
    pub fn set_bits_begin(&self) -> SetBitsIterator<'_> {
        SetBitsIterator::new(self, 0)
    }

    /// `set_bits_iterator set_bits_end() const`.
    pub fn set_bits_end(&self) -> SetBitsIterator<'_> {
        SetBitsIterator::new(self, self.size())
    }

    /// `set_bits_reverse_iterator set_bits_rbegin() const`: from `size() - 1` (converted to
    /// `ssize_t`; an empty set gives -1).
    pub fn set_bits_rbegin(&self) -> Result<SetBitsReverseIterator<'_>> {
        SetBitsReverseIterator::new(self, self.size().wrapping_sub(1) as i64)
    }

    /// `set_bits_reverse_iterator set_bits_rend() const`.
    pub fn set_bits_rend(&self) -> Result<SetBitsReverseIterator<'_>> {
        SetBitsReverseIterator::new(self, -1)
    }

    /// `std::hash<BASE_SET>::operator()`: `hashVal = hashVal * 31 + std::hash<int>()( bit )`
    /// over the bits in order (`size_t`, wrapping; `std::hash<int>` of 0 or 1 is the value).
    pub fn std_hash(&self) -> u64 {
        self.bits_iter().fold(0u64, |hash_val, bit| {
            hash_val.wrapping_mul(31).wrapping_add(u64::from(bit))
        })
    }
}

/// `BASE_SET operator&( const BASE_SET& lhs, const BASE_SET& rhs )`.
pub fn and(lhs: &BaseSet, rhs: &BaseSet) -> Result<BaseSet> {
    let mut result = lhs.try_clone()?;
    result.and_assign(rhs)?;
    Ok(result)
}

/// `BASE_SET operator|( const BASE_SET& lhs, const BASE_SET& rhs )`.
pub fn or(lhs: &BaseSet, rhs: &BaseSet) -> Result<BaseSet> {
    let mut result = lhs.try_clone()?;
    result.or_assign(rhs)?;
    Ok(result)
}

/// `BASE_SET operator^( const BASE_SET& lhs, const BASE_SET& rhs )`.
pub fn xor(lhs: &BaseSet, rhs: &BaseSet) -> Result<BaseSet> {
    let mut result = lhs.try_clone()?;
    result.xor_assign(rhs)?;
    Ok(result)
}

/// Declares `BASE_SET::iterator` or `BASE_SET::const_iterator` (identical bodies; the C++
/// `iterator` holds a non-`const` pointer it never writes through).
macro_rules! position_iterator {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug)]
        pub struct $name<'a> {
            set: &'a BaseSet,
            pos: u64,
        }

        impl<'a> $name<'a> {
            /// The constructor `( set, pos )`.
            pub fn new(set: &'a BaseSet, pos: u64) -> Self {
                Self { set, pos }
            }

            /// The position (`m_pos`).
            pub fn pos(&self) -> u64 {
                self.pos
            }

            /// `bool operator*() const`: `m_set->test( m_pos )`.
            pub fn deref(&self) -> Result<bool> {
                self.set.test(self.pos)
            }

            /// `operator++()`: `++m_pos` (`size_t`, wrapping).
            pub fn inc(&mut self) -> &mut Self {
                self.pos = self.pos.wrapping_add(1);
                self
            }

            /// `operator+( difference_type n ) const`: `m_pos + n`, `n` converted to `size_t`
            /// (wrapping).
            pub fn add(&self, n: i64) -> Self {
                Self::new(self.set, self.pos.wrapping_add(n as u64))
            }

            /// `operator-( const ... & other ) const`: `static_cast<difference_type>( m_pos ) -
            /// static_cast<difference_type>( other.m_pos )`; the conversions are modular, an
            /// overflowing subtraction is undefined and refused.
            pub fn sub(&self, other: &Self) -> Result<i64> {
                (self.pos as i64)
                    .checked_sub(other.pos as i64)
                    .ok_or(Error::Undefined {
                        operation: "BASE_SET iterator difference overflow",
                    })
            }

        }

        /// The `operator==` the defaulted `operator<=>` implies: `m_set`, then `m_pos`.
        impl PartialEq for $name<'_> {
            fn eq(&self, other: &Self) -> bool {
                core::ptr::eq(self.set, other.set) && self.pos == other.pos
            }
        }

        impl Eq for $name<'_> {}

        /// The defaulted `operator<=>`: `m_set <=> other.m_set`, then `m_pos`. The order of
        /// pointers to distinct sets is unspecified ([expr.rel]), so it is `None`.
        impl PartialOrd for $name<'_> {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                core::ptr::eq(self.set, other.set).then(|| self.pos.cmp(&other.pos))
            }
        }
    };
}

position_iterator! {
    /// `BASE_SET::iterator`.
    BaseSetIterator
}

position_iterator! {
    /// `BASE_SET::const_iterator`.
    BaseSetConstIterator
}

/// `BASE_SET::set_bits_iterator`: the positions of the set bits, ascending.
#[derive(Clone, Copy, Debug)]
pub struct SetBitsIterator<'a> {
    base_set: &'a BaseSet,
    index: u64,
}

impl<'a> SetBitsIterator<'a> {
    /// `set_bits_iterator( const BASE_SET& baseSet, size_t index )`, advancing to the first set
    /// bit at or after `index`.
    pub fn new(base_set: &'a BaseSet, index: u64) -> Self {
        let mut it = Self { base_set, index };
        it.advance_to_next_set_bit();
        it
    }

    /// `size_t operator*() const`.
    pub fn deref(&self) -> u64 {
        self.index
    }

    /// `operator++()`: `++m_index` (wrapping), then advance.
    pub fn inc(&mut self) -> &mut Self {
        self.index = self.index.wrapping_add(1);
        self.advance_to_next_set_bit();
        self
    }

    /// `advance_to_next_set_bit()`: every position read is below the size.
    fn advance_to_next_set_bit(&mut self) {
        while self.index < self.base_set.size() && !self.base_set.test(self.index).unwrap_or(true) {
            self.index += 1;
        }
    }
}

/// `set_bits_iterator::operator==` and `operator!=`: by index only.
impl PartialEq for SetBitsIterator<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
    }
}

/// `BASE_SET::set_bits_reverse_iterator`: the positions of the set bits, descending.
#[derive(Clone, Copy, Debug)]
pub struct SetBitsReverseIterator<'a> {
    base_set: &'a BaseSet,
    index: i64,
}

impl<'a> SetBitsReverseIterator<'a> {
    /// `set_bits_reverse_iterator( const BASE_SET& baseSet, ssize_t index )`, retreating to the
    /// last set bit at or before `index`. A start beyond the block storage reads outside it,
    /// undefined and refused.
    pub fn new(base_set: &'a BaseSet, index: i64) -> Result<Self> {
        let mut it = Self { base_set, index };
        it.advance_to_previous_set_bit()?;
        Ok(it)
    }

    /// `ssize_t operator*() const`.
    pub fn deref(&self) -> i64 {
        self.index
    }

    /// `operator++()`: `--m_index` (undefined below `SSIZE_MIN`, refused), then retreat.
    pub fn inc(&mut self) -> Result<&mut Self> {
        self.index = self.index.checked_sub(1).ok_or(Error::Undefined {
            operation: "BASE_SET::set_bits_reverse_iterator decrement overflow",
        })?;
        self.advance_to_previous_set_bit()?;
        Ok(self)
    }

    /// `advance_to_previous_set_bit()`: `while( m_index >= 0 && !m_baseSet.test( m_index ) )
    /// --m_index;`.
    fn advance_to_previous_set_bit(&mut self) -> Result<()> {
        while self.index >= 0 && !self.base_set.test(self.index as u64)? {
            self.index -= 1;
        }
        Ok(())
    }
}

/// `set_bits_reverse_iterator::operator==` and `operator!=`: by index only.
impl PartialEq for SetBitsReverseIterator<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
    }
}
