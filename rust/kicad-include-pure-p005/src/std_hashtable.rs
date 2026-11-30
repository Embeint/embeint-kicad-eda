// SPDX-License-Identifier: GPL-3.0-or-later
//! libstdc++'s (GCC 13.3) `std::unordered_map<std::string, V>`, as far as `property_holder.h`
//! observes it: lookup, `operator[]`, `erase( key )`, `clear()`, iteration order, `size()`,
//! `bucket_count()`, and the copy and move constructors and assignments.
//!
//! The model keeps libstdc++'s structure, so iteration order follows from the same steps
//! (`bits/hashtable.h`, `bits/hashtable_policy.h`, `src/c++11/hashtable_c++0x.cc`,
//! `src/shared/hashtable-aux.cc`):
//!
//! - one singly linked list of nodes from `_M_before_begin`; each node caches its hash code
//!   (`std::hash<std::string>` is not a fast hash, so `__cache_default` is true);
//! - `_M_buckets[b]` points to the node *before* the first node of bucket `b` (or to
//!   `_M_before_begin`), or is null; the bucket of a code is `code % _M_bucket_count`;
//! - `std::hash<std::string>` is `std::_Hash_bytes( data, size, 0xc70f6907 )`;
//! - `_Prime_rehash_policy` with `_M_max_load_factor = 1.0f`: a default-constructed map has one
//!   bucket and `_M_next_resize = 0`, so its first insertion rehashes to 13 buckets;
//! - a new node goes to the front of its bucket, or to the front of the list when its bucket is
//!   empty (`_M_insert_bucket_begin`), after any rehash `_M_need_rehash` asks for;
//! - a rehash relinks the nodes in list order (`_M_rehash_aux( n, true_type )`);
//! - `find` and `erase( key )` scan the list linearly while `size() <= 20`
//!   (`__small_size_threshold()` of a slow hash), and hash otherwise; the found node is the same;
//! - the copy constructor and copy assignment copy the bucket count, element count and rehash
//!   policy and rebuild the list in the source's order (`_M_assign`); the move constructor and
//!   move assignment take the source's state and reset the source to one bucket, no element and
//!   `_M_next_resize = 0` (`_M_reset`).
//!
//! Nodes live in an arena indexed by position; a `Link` stands for a `__node_base_ptr` (null,
//! `&_M_before_begin` or a node). `std::bad_alloc` is reported as [`Error::BadAlloc`] where an
//! allocation is refused; a rehash whose bucket allocation fails restores the policy state, as
//! `_M_rehash` does.

use crate::std_any::CopyConstructible;
use crate::{Error, Result};
use alloc::vec;
use alloc::vec::Vec;
use kicad_hash::hash_bytes;

/// The seed `std::_Hash_impl::hash` passes to `std::_Hash_bytes` (`std::hash<std::string>`).
pub const STRING_HASH_SEED: u64 = 0xc70f_6907;

/// `_Hashtable_hash_traits<std::hash<std::string>>::__small_size_threshold()`: 20, as
/// `std::__is_fast_hash<std::hash<std::string>>` is false.
pub const SMALL_SIZE_THRESHOLD: usize = 20;

/// `_Prime_rehash_policy::_S_growth_factor`.
const GROWTH_FACTOR: u64 = 2;

/// `__fast_bkt` of `_Prime_rehash_policy::_M_next_bkt`.
const FAST_BKT: [u8; 14] = [2, 2, 2, 3, 5, 5, 7, 7, 11, 11, 11, 11, 13, 13];

/// `std::__detail::__prime_list` for a 64-bit `unsigned long` (256 + 48 primes and the
/// sentinel), from libstdc++'s `src/shared/hashtable-aux.cc` (GPL-3.0 with the GCC Runtime
/// Library Exception).
const PRIME_LIST: [u64; 305] = [
    2,
    3,
    5,
    7,
    11,
    13,
    17,
    19,
    23,
    29,
    31,
    37,
    41,
    43,
    47,
    53,
    59,
    61,
    67,
    71,
    73,
    79,
    83,
    89,
    97,
    103,
    109,
    113,
    127,
    137,
    139,
    149,
    157,
    167,
    179,
    193,
    199,
    211,
    227,
    241,
    257,
    277,
    293,
    313,
    337,
    359,
    383,
    409,
    439,
    467,
    503,
    541,
    577,
    619,
    661,
    709,
    761,
    823,
    887,
    953,
    1031,
    1109,
    1193,
    1289,
    1381,
    1493,
    1613,
    1741,
    1879,
    2029,
    2179,
    2357,
    2549,
    2753,
    2971,
    3209,
    3469,
    3739,
    4027,
    4349,
    4703,
    5087,
    5503,
    5953,
    6427,
    6949,
    7517,
    8123,
    8783,
    9497,
    10273,
    11113,
    12011,
    12983,
    14033,
    15173,
    16411,
    17749,
    19183,
    20753,
    22447,
    24281,
    26267,
    28411,
    30727,
    33223,
    35933,
    38873,
    42043,
    45481,
    49201,
    53201,
    57557,
    62233,
    67307,
    72817,
    78779,
    85229,
    92203,
    99733,
    107897,
    116731,
    126271,
    136607,
    147793,
    159871,
    172933,
    187091,
    202409,
    218971,
    236897,
    256279,
    277261,
    299951,
    324503,
    351061,
    379787,
    410857,
    444487,
    480881,
    520241,
    562841,
    608903,
    658753,
    712697,
    771049,
    834181,
    902483,
    976369,
    1056323,
    1142821,
    1236397,
    1337629,
    1447153,
    1565659,
    1693859,
    1832561,
    1982627,
    2144977,
    2320627,
    2510653,
    2716249,
    2938679,
    3179303,
    3439651,
    3721303,
    4026031,
    4355707,
    4712381,
    5098259,
    5515729,
    5967347,
    6456007,
    6984629,
    7556579,
    8175383,
    8844859,
    9569143,
    10352717,
    11200489,
    12117689,
    13109983,
    14183539,
    15345007,
    16601593,
    17961079,
    19431899,
    21023161,
    22744717,
    24607243,
    26622317,
    28802401,
    31160981,
    33712729,
    36473443,
    39460231,
    42691603,
    46187573,
    49969847,
    54061849,
    58488943,
    63278561,
    68460391,
    74066549,
    80131819,
    86693767,
    93793069,
    101473717,
    109783337,
    118773397,
    128499677,
    139022417,
    150406843,
    162723577,
    176048909,
    190465427,
    206062531,
    222936881,
    241193053,
    260944219,
    282312799,
    305431229,
    330442829,
    357502601,
    386778277,
    418451333,
    452718089,
    489790921,
    529899637,
    573292817,
    620239453,
    671030513,
    725980837,
    785430967,
    849749479,
    919334987,
    994618837,
    1076067617,
    1164186217,
    1259520799,
    1362662261,
    1474249943,
    1594975441,
    1725587117,
    1866894511,
    2019773507,
    2185171673,
    2364114217,
    2557710269,
    2767159799,
    2993761039,
    3238918481,
    3504151727,
    3791104843,
    4101556399,
    4294967291,
    6442450933,
    8589934583,
    12884901857,
    17179869143,
    25769803693,
    34359738337,
    51539607367,
    68719476731,
    103079215087,
    137438953447,
    206158430123,
    274877906899,
    412316860387,
    549755813881,
    824633720731,
    1099511627689,
    1649267441579,
    2199023255531,
    3298534883309,
    4398046511093,
    6597069766607,
    8796093022151,
    13194139533241,
    17592186044399,
    26388279066581,
    35184372088777,
    52776558133177,
    70368744177643,
    105553116266399,
    140737488355213,
    211106232532861,
    281474976710597,
    562949953421231,
    1125899906842597,
    2251799813685119,
    4503599627370449,
    9007199254740881,
    18014398509481951,
    36028797018963913,
    72057594037927931,
    144115188075855859,
    288230376151711717,
    576460752303423433,
    1152921504606846883,
    2305843009213693951,
    4611686018427387847,
    9223372036854775783,
    18446744073709551557,
    18446744073709551557,
];

/// `double` to `size_t` for the policy's in-range results (every reachable value is below
/// 2^64; `as` truncates toward zero as the conversion does).
fn to_size(value: f64) -> u64 {
    value as u64
}

/// `std::__detail::_Prime_rehash_policy`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrimeRehashPolicy {
    /// `_M_max_load_factor` (a `float`; `unordered_map` never changes it here).
    max_load_factor: f32,
    /// `_M_next_resize` (mutable: `_M_need_rehash` and `_M_next_bkt` update it).
    next_resize: u64,
}

impl PrimeRehashPolicy {
    /// `_Prime_rehash_policy( float __z = 1.0 )`.
    pub const fn new() -> Self {
        Self {
            max_load_factor: 1.0,
            next_resize: 0,
        }
    }

    /// `_M_state()`.
    pub const fn next_resize(&self) -> u64 {
        self.next_resize
    }

    /// `_M_next_bkt( __n )`: a bucket count no smaller than `n`.
    pub fn next_bkt(&mut self, n: u64) -> u64 {
        let max_load_factor = f64::from(self.max_load_factor);
        if let Some(fast) = usize::try_from(n).ok().and_then(|i| FAST_BKT.get(i)) {
            if n == 0 {
                // Special case on container 1st initialization with 0 bucket count hint:
                // _M_next_resize stays 0 so the next insertion allocates.
                return 1;
            }
            self.next_resize = to_size((f64::from(*fast) * max_load_factor).floor());
            return u64::from(*fast);
        }

        // Number of primes (without sentinel), and the second-to-last prime's position: the
        // search excludes it, so anything above the third-to-last returns that position.
        let n_primes = PRIME_LIST.len() - 1;
        let last_prime = n_primes - 1;
        let searched = PRIME_LIST.get(6..last_prime).unwrap_or(&[]);
        let next = 6 + searched.partition_point(|prime| *prime < n);
        let bucket = PRIME_LIST.get(next).copied().unwrap_or(u64::MAX);

        if next == last_prime {
            // The biggest bucket count: never rehash again.
            self.next_resize = u64::MAX;
        } else {
            self.next_resize = to_size((bucket as f64 * max_load_factor).floor());
        }

        bucket
    }

    /// `_M_need_rehash( __n_bkt, __n_elt, __n_ins )`: whether to rehash, and to how many buckets.
    pub fn need_rehash(&mut self, n_bkt: u64, n_elt: u64, n_ins: u64) -> (bool, u64) {
        let wanted = n_elt.wrapping_add(n_ins);
        if wanted > self.next_resize {
            // _M_next_resize 0 means nothing is allocated yet: start with 11 buckets.
            let floor_count = if self.next_resize != 0 { 0 } else { 11 };
            let min_bkts = wanted.max(floor_count) as f64 / f64::from(self.max_load_factor);
            if min_bkts >= n_bkt as f64 {
                let grown = to_size(min_bkts.floor() + 1.0).max(n_bkt.wrapping_mul(GROWTH_FACTOR));
                return (true, self.next_bkt(grown));
            }

            self.next_resize = to_size((n_bkt as f64 * f64::from(self.max_load_factor)).floor());
            return (false, 0);
        }
        (false, 0)
    }
}

impl Default for PrimeRehashPolicy {
    fn default() -> Self {
        Self::new()
    }
}

/// A `__node_base_ptr`: null, `&_M_before_begin`, or a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Link {
    Null,
    BeforeBegin,
    Node(usize),
}

#[derive(Debug)]
struct Node<V> {
    next: Option<usize>,
    key: Vec<u8>,
    code: u64,
    value: V,
}

/// `std::unordered_map<std::string, V>` of libstdc++.
#[derive(Debug)]
pub struct UnorderedMap<V> {
    nodes: Vec<Option<Node<V>>>,
    free: Vec<usize>,
    buckets: Vec<Link>,
    before_begin: Option<usize>,
    element_count: usize,
    policy: PrimeRehashPolicy,
}

/// `std::hash<std::string>()( aKey )`.
pub fn string_hash(key: &[u8]) -> u64 {
    hash_bytes(key, STRING_HASH_SEED)
}

fn copy_key(key: &[u8]) -> Result<Vec<u8>> {
    let mut copy = Vec::new();
    copy.try_reserve_exact(key.len())
        .map_err(|_| Error::BadAlloc)?;
    copy.extend_from_slice(key);
    Ok(copy)
}

fn null_buckets(count: u64) -> Result<Vec<Link>> {
    let count = usize::try_from(count).map_err(|_| Error::BadAlloc)?;
    let mut buckets = Vec::new();
    buckets
        .try_reserve_exact(count)
        .map_err(|_| Error::BadAlloc)?;
    buckets.resize(count, Link::Null);
    Ok(buckets)
}

impl<V: Default> UnorderedMap<V> {
    /// `operator[]( const key_type& __k )`: the node of `key`, inserting a value-initialised
    /// mapped value if there is none.
    pub fn index_or_insert(&mut self, key: &[u8]) -> Result<&mut V> {
        let code = string_hash(key);
        let bkt = self.bucket_index(code);
        let found = match self.find_before_node(bkt, key, code)? {
            Some(prev) => self.next_of(prev)?,
            None => None,
        };
        let index = match found {
            Some(index) => index,
            None => {
                let node = Node {
                    next: None,
                    key: copy_key(key)?,
                    code: 0,
                    value: V::default(),
                };
                let index = self.allocate(node)?;
                if let Err(error) = self.insert_unique_node(bkt, code, index) {
                    // The scoped node is deallocated when the insertion throws.
                    self.deallocate(index)?;
                    return Err(error);
                }
                index
            }
        };
        Ok(&mut self.node_mut(index)?.value)
    }
}

impl<V> UnorderedMap<V> {
    /// The default constructor: one bucket (`_M_single_bucket`), no element.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            free: Vec::new(),
            buckets: vec![Link::Null],
            before_begin: None,
            element_count: 0,
            policy: PrimeRehashPolicy::new(),
        }
    }

    /// `size()`.
    pub fn len(&self) -> usize {
        self.element_count
    }

    /// `empty()`.
    pub fn is_empty(&self) -> bool {
        self.element_count == 0
    }

    /// `bucket_count()`.
    pub fn bucket_count(&self) -> u64 {
        self.buckets.len() as u64
    }

    /// The rehash policy's state (`_M_rehash_policy._M_state()`).
    pub fn next_resize(&self) -> u64 {
        self.policy.next_resize()
    }

    fn node(&self, index: usize) -> Result<&Node<V>> {
        self.nodes
            .get(index)
            .and_then(Option::as_ref)
            .ok_or(Error::Invariant)
    }

    fn node_mut(&mut self, index: usize) -> Result<&mut Node<V>> {
        self.nodes
            .get_mut(index)
            .and_then(Option::as_mut)
            .ok_or(Error::Invariant)
    }

    fn allocate(&mut self, node: Node<V>) -> Result<usize> {
        if let Some(index) = self.free.pop() {
            let slot = self.nodes.get_mut(index).ok_or(Error::Invariant)?;
            *slot = Some(node);
            return Ok(index);
        }
        self.nodes.try_reserve(1).map_err(|_| Error::BadAlloc)?;
        self.free
            .try_reserve(self.nodes.len() + 1)
            .map_err(|_| Error::BadAlloc)?;
        self.nodes.push(Some(node));
        Ok(self.nodes.len() - 1)
    }

    fn deallocate(&mut self, index: usize) -> Result<()> {
        let slot = self.nodes.get_mut(index).ok_or(Error::Invariant)?;
        if slot.take().is_none() {
            return Err(Error::Invariant);
        }
        // allocate() reserved room for every slot in the free list.
        self.free.push(index);
        Ok(())
    }

    fn bucket_index(&self, code: u64) -> usize {
        // bucket_count >= 1, and the remainder is below it.
        (code % self.bucket_count()) as usize
    }

    fn bucket(&self, bkt: usize) -> Result<Link> {
        self.buckets.get(bkt).copied().ok_or(Error::Invariant)
    }

    fn set_bucket(&mut self, bkt: usize, link: Link) -> Result<()> {
        *self.buckets.get_mut(bkt).ok_or(Error::Invariant)? = link;
        Ok(())
    }

    /// `__p->_M_nxt` of a non-null base pointer.
    fn next_of(&self, link: Link) -> Result<Option<usize>> {
        match link {
            Link::Null => Err(Error::Invariant),
            Link::BeforeBegin => Ok(self.before_begin),
            Link::Node(index) => Ok(self.node(index)?.next),
        }
    }

    fn set_next(&mut self, link: Link, next: Option<usize>) -> Result<()> {
        match link {
            Link::Null => Err(Error::Invariant),
            Link::BeforeBegin => {
                self.before_begin = next;
                Ok(())
            }
            Link::Node(index) => {
                self.node_mut(index)?.next = next;
                Ok(())
            }
        }
    }

    /// `_M_find_before_node( __bkt, __k, __code )`: the node before `key`'s node in its bucket.
    fn find_before_node(&self, bkt: usize, key: &[u8], code: u64) -> Result<Option<Link>> {
        let mut prev = self.bucket(bkt)?;
        if prev == Link::Null {
            return Ok(None);
        }

        let mut p = self.next_of(prev)?.ok_or(Error::Invariant)?;
        loop {
            let node = self.node(p)?;
            // _M_equals: the cached code, then the key.
            if node.code == code && node.key == key {
                return Ok(Some(prev));
            }

            let Some(next) = node.next else { break };
            if self.bucket_index(self.node(next)?.code) != bkt {
                break;
            }
            prev = Link::Node(p);
            p = next;
        }

        Ok(None)
    }

    /// `_M_find_before_node( __k )`: the linear search of a small table, keys only.
    fn find_before_node_linear(&self, key: &[u8]) -> Result<Option<Link>> {
        let mut prev = Link::BeforeBegin;
        let mut p = self.before_begin;
        while let Some(index) = p {
            let node = self.node(index)?;
            if node.key == key {
                return Ok(Some(prev));
            }
            prev = Link::Node(index);
            p = node.next;
        }
        Ok(None)
    }

    /// `find( __k )`: the node of `key`.
    fn find(&self, key: &[u8]) -> Result<Option<usize>> {
        if self.len() <= SMALL_SIZE_THRESHOLD {
            let mut p = self.before_begin;
            while let Some(index) = p {
                let node = self.node(index)?;
                if node.key == key {
                    return Ok(Some(index));
                }
                p = node.next;
            }
            return Ok(None);
        }

        let code = string_hash(key);
        let bkt = self.bucket_index(code);
        match self.find_before_node(bkt, key, code)? {
            Some(prev) => self.next_of(prev),
            None => Ok(None),
        }
    }

    /// `find( __k ) != end()`.
    pub fn contains(&self, key: &[u8]) -> Result<bool> {
        Ok(self.find(key)?.is_some())
    }

    /// `find( __k )->second`.
    pub fn get(&self, key: &[u8]) -> Result<Option<&V>> {
        match self.find(key)? {
            Some(index) => Ok(Some(&self.node(index)?.value)),
            None => Ok(None),
        }
    }

    /// `_M_insert_unique_node( __bkt, __code, __node, 1 )`.
    fn insert_unique_node(&mut self, bkt: usize, code: u64, index: usize) -> Result<()> {
        let saved_state = self.policy.next_resize;
        let (do_rehash, count) =
            self.policy
                .need_rehash(self.bucket_count(), self.element_count as u64, 1);

        let mut bkt = bkt;
        if do_rehash {
            self.rehash(count, saved_state)?;
            bkt = self.bucket_index(code);
        }

        self.node_mut(index)?.code = code;

        // Always insert at the beginning of the bucket.
        self.insert_bucket_begin(bkt, index)?;
        self.element_count += 1;
        Ok(())
    }

    /// `_M_insert_bucket_begin( __bkt, __node )`.
    fn insert_bucket_begin(&mut self, bkt: usize, index: usize) -> Result<()> {
        let first = self.bucket(bkt)?;
        if first != Link::Null {
            // Bucket is not empty: insert after the bucket's before-begin node.
            let next = self.next_of(first)?;
            self.node_mut(index)?.next = next;
            self.set_next(first, Some(index))?;
        } else {
            // The bucket is empty: the node goes to the front of the list and the bucket holds
            // _M_before_begin.
            self.node_mut(index)?.next = self.before_begin;
            self.before_begin = Some(index);

            if let Some(next) = self.node(index)?.next {
                // The former begin bucket pointed to _M_before_begin.
                let next_bkt = self.bucket_index(self.node(next)?.code);
                self.set_bucket(next_bkt, Link::Node(index))?;
            }

            self.set_bucket(bkt, Link::BeforeBegin)?;
        }
        Ok(())
    }

    /// `_M_rehash( __bkt_count, __state )`: restore the policy state if the buckets cannot be
    /// allocated.
    fn rehash(&mut self, count: u64, saved_state: u64) -> Result<()> {
        match self.rehash_aux(count) {
            Ok(()) => Ok(()),
            Err(error) => {
                self.policy.next_resize = saved_state;
                Err(error)
            }
        }
    }

    /// `_M_rehash_aux( __bkt_count, true_type )`.
    fn rehash_aux(&mut self, count: u64) -> Result<()> {
        let mut new_buckets = null_buckets(count)?;
        let mut p = self.before_begin;
        self.before_begin = None;
        let mut bbegin_bkt = 0usize;
        while let Some(index) = p {
            let node = self.node(index)?;
            let next = node.next;
            // count >= 1, and the remainder is below it.
            let bkt = (node.code % count) as usize;
            let slot = new_buckets.get(bkt).copied().ok_or(Error::Invariant)?;
            if slot == Link::Null {
                self.node_mut(index)?.next = self.before_begin;
                self.before_begin = Some(index);
                *new_buckets.get_mut(bkt).ok_or(Error::Invariant)? = Link::BeforeBegin;
                if self.node(index)?.next.is_some() {
                    *new_buckets.get_mut(bbegin_bkt).ok_or(Error::Invariant)? = Link::Node(index);
                }
                bbegin_bkt = bkt;
            } else {
                let after = self.next_of(slot)?;
                self.node_mut(index)?.next = after;
                self.set_next(slot, Some(index))?;
            }

            p = next;
        }

        self.buckets = new_buckets;
        Ok(())
    }

    /// `erase( __k )`: the number of erased elements (0 or 1).
    pub fn erase(&mut self, key: &[u8]) -> Result<usize> {
        let (bkt, prev, index);
        if self.len() <= SMALL_SIZE_THRESHOLD {
            let Some(found) = self.find_before_node_linear(key)? else {
                return Ok(0);
            };
            prev = found;
            index = self.next_of(prev)?.ok_or(Error::Invariant)?;
            bkt = self.bucket_index(self.node(index)?.code);
        } else {
            let code = string_hash(key);
            bkt = self.bucket_index(code);

            // Look for the node before the first matching node.
            let Some(found) = self.find_before_node(bkt, key, code)? else {
                return Ok(0);
            };
            prev = found;
            index = self.next_of(prev)?.ok_or(Error::Invariant)?;
        }

        self.erase_node(bkt, prev, index)?;
        Ok(1)
    }

    /// `_M_erase( __bkt, __prev_n, __n )`.
    fn erase_node(&mut self, bkt: usize, prev: Link, index: usize) -> Result<()> {
        let next = self.node(index)?.next;
        if prev == self.bucket(bkt)? {
            let next_bkt = match next {
                Some(next) => self.bucket_index(self.node(next)?.code),
                None => 0,
            };
            self.remove_bucket_begin(bkt, next, next_bkt)?;
        } else if let Some(next) = next {
            let next_bkt = self.bucket_index(self.node(next)?.code);
            if next_bkt != bkt {
                self.set_bucket(next_bkt, prev)?;
            }
        }

        self.set_next(prev, next)?;
        self.deallocate(index)?;
        self.element_count -= 1;
        Ok(())
    }

    /// `_M_remove_bucket_begin( __bkt, __next, __next_bkt )`.
    fn remove_bucket_begin(
        &mut self,
        bkt: usize,
        next: Option<usize>,
        next_bkt: usize,
    ) -> Result<()> {
        if next.is_none() || next_bkt != bkt {
            // Bucket is now empty. First update the next bucket, if any.
            if next.is_some() {
                let first = self.bucket(bkt)?;
                self.set_bucket(next_bkt, first)?;
            }

            // Second update the before-begin node if necessary.
            if self.bucket(bkt)? == Link::BeforeBegin {
                self.before_begin = next;
            }
            self.set_bucket(bkt, Link::Null)?;
        }
        Ok(())
    }

    /// `clear()`: every node freed and every bucket null; the bucket count and the policy
    /// state stay.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.free.clear();
        self.buckets.fill(Link::Null);
        self.element_count = 0;
        self.before_begin = None;
    }

    /// The elements in iteration order (`begin()` to `end()`).
    pub fn entries(&self) -> Result<Vec<(&[u8], &V)>> {
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(self.element_count)
            .map_err(|_| Error::BadAlloc)?;
        let mut p = self.before_begin;
        while let Some(index) = p {
            let node = self.node(index)?;
            entries.push((node.key.as_slice(), &node.value));
            p = node.next;
        }
        Ok(entries)
    }

    /// The move constructor `_Hashtable( _Hashtable&& )`: this map's state, leaving it reset
    /// (`_M_reset`: one bucket, no element, `_M_next_resize = 0`).
    pub fn take(&mut self) -> Self {
        let max_load_factor = self.policy.max_load_factor;
        let mut reset = Self::new();
        reset.policy.max_load_factor = max_load_factor;
        core::mem::replace(self, reset)
    }

    /// `_M_move_assign( std::move( __ht ), true_type )`: `source`'s state, which is reset.
    pub fn move_assign(&mut self, source: &mut Self) {
        *self = source.take();
    }
}

impl<V: CopyConstructible> UnorderedMap<V> {
    /// The copy constructor: the source's bucket count, element count and policy, and its
    /// nodes copied in list order (`_M_assign`).
    pub fn try_clone(&self) -> Result<Self> {
        let mut copy = Self {
            nodes: Vec::new(),
            free: Vec::new(),
            buckets: null_buckets(self.bucket_count())?,
            before_begin: None,
            element_count: self.element_count,
            policy: self.policy,
        };
        copy.nodes
            .try_reserve_exact(self.element_count)
            .map_err(|_| Error::BadAlloc)?;
        copy.free
            .try_reserve_exact(self.element_count)
            .map_err(|_| Error::BadAlloc)?;

        let mut source = self.before_begin;
        let mut prev: Option<usize> = None;
        while let Some(index) = source {
            let node = self.node(index)?;
            copy.nodes.push(Some(Node {
                next: None,
                key: copy_key(&node.key)?,
                code: node.code,
                value: node.value.copy()?,
            }));
            let this = copy.nodes.len() - 1;
            let bkt = copy.bucket_index(node.code);
            match prev {
                None => {
                    // The special first node pointed to by _M_before_begin (_M_update_bbegin).
                    copy.before_begin = Some(this);
                    copy.set_bucket(bkt, Link::BeforeBegin)?;
                }
                Some(prev) => {
                    copy.node_mut(prev)?.next = Some(this);
                    if copy.bucket(bkt)? == Link::Null {
                        copy.set_bucket(bkt, Link::Node(prev))?;
                    }
                }
            }
            prev = Some(this);
            source = node.next;
        }
        Ok(copy)
    }

    /// Copy assignment (`_M_assign_elements`): the same state as the copy constructor's. On a
    /// refused allocation this map is left unchanged (the reference clears it).
    pub fn copy_assign(&mut self, source: &Self) -> Result<()> {
        *self = source.try_clone()?;
        Ok(())
    }
}

impl<V> Default for UnorderedMap<V> {
    fn default() -> Self {
        Self::new()
    }
}
