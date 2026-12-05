// SPDX-License-Identifier: GPL-3.0-or-later
//! Fallible registry storage. Ordered maps use sorted contiguous entries; the type registry
//! retains libstdc++'s identity-hash bucket insertion/rehash order and accepted prime policy.
use crate::{PropertiesError, PropertiesResult};
use alloc::vec::Vec;
use kicad_include_pure_p005::std_hashtable::PrimeRehashPolicy;

pub(crate) fn reserve<T>(v: &mut Vec<T>, additional: usize) -> PropertiesResult<()> {
    v.try_reserve(additional)
        .map_err(|_| PropertiesError::Alloc {
            upstream: "PROPERTY_MANAGER storage",
        })
}
pub(crate) fn push<T>(v: &mut Vec<T>, value: T) -> PropertiesResult<()> {
    reserve(v, 1)?;
    v.push(value);
    Ok(())
}
pub(crate) fn copy<T: Copy>(v: &[T]) -> PropertiesResult<Vec<T>> {
    let mut out = Vec::new();
    reserve(&mut out, v.len())?;
    out.extend_from_slice(v);
    Ok(out)
}

/// A sorted map with checked allocations (including replacement without allocation).
pub struct OrderedMap<K, V>(Vec<(K, V)>);
impl<K: Ord, V> Default for OrderedMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: Ord, V> OrderedMap<K, V> {
    pub const fn new() -> Self {
        Self(Vec::new())
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.0
            .binary_search_by(|(k, _)| k.cmp(key))
            .ok()
            .map(|i| self.0.remove(i).1)
    }
    pub fn clear(&mut self) {
        while self.0.pop().is_some() {}
    }
    pub fn get(&self, key: &K) -> Option<&V> {
        self.0
            .binary_search_by(|(k, _)| k.cmp(key))
            .ok()
            .and_then(|i| self.0.get(i))
            .map(|(_, v)| v)
    }
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.0
            .binary_search_by(|(k, _)| k.cmp(key))
            .ok()
            .and_then(|i| self.0.get_mut(i))
            .map(|(_, v)| v)
    }
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&K, &V)> {
        self.0.iter().map(|(k, v)| (k, v))
    }
    pub fn insert(&mut self, key: K, value: V) -> PropertiesResult<Option<V>> {
        match self.0.binary_search_by(|(k, _)| k.cmp(&key)) {
            Ok(i) => self
                .0
                .get_mut(i)
                .map(|(_, v)| Some(core::mem::replace(v, value)))
                .ok_or(PropertiesError::Undefined {
                    upstream: "registry invariant",
                }),
            Err(i) => {
                reserve(&mut self.0, 1)?;
                self.0.insert(i, (key, value));
                Ok(None)
            }
        }
    }
}

impl<K, V> Drop for OrderedMap<K, V> {
    fn drop(&mut self) {
        // libstdc++ _Rb_tree::_M_erase visits right subtree, node, then left subtree.
        while self.0.pop().is_some() {}
    }
}

pub(crate) struct TypeRegistry<V> {
    entries: Vec<(u64, V)>,
    buckets: u64,
    policy: PrimeRehashPolicy,
}
impl<V> TypeRegistry<V> {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            buckets: 1,
            policy: PrimeRehashPolicy::new(),
        }
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn contains_key(&self, key: &u64) -> bool {
        self.get(key).is_some()
    }
    pub fn get(&self, key: &u64) -> Option<&V> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
    pub fn get_mut(&mut self, key: &u64) -> Option<&mut V> {
        self.entries
            .iter_mut()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (u64, &mut V)> {
        self.entries.iter_mut().map(|(k, v)| (*k, v))
    }
    pub fn keys(&self) -> impl Iterator<Item = u64> + '_ {
        self.entries.iter().map(|(k, _)| *k)
    }
    pub fn iter(&self) -> impl Iterator<Item = (u64, &V)> {
        self.entries.iter().map(|(k, v)| (*k, v))
    }
    pub fn insert(&mut self, key: u64, value: V) -> PropertiesResult<()> {
        if self.contains_key(&key) {
            return Ok(());
        }
        reserve(&mut self.entries, 1)?;
        let mut policy = self.policy;
        let (rehash, buckets) = policy.need_rehash(self.buckets, self.entries.len() as u64, 1);
        if rehash {
            let mut reordered = Vec::new();
            reserve(&mut reordered, self.entries.len() + 1)?;
            // _M_rehash_aux: each old node is prepended to its new bucket; an empty
            // bucket is prepended to the entire chain. No hash caching for size_t.
            for entry in self.entries.drain(..) {
                let bucket = entry.0 % buckets;
                let at = reordered
                    .iter()
                    .position(|(k, _): &(u64, V)| *k % buckets == bucket)
                    .unwrap_or(0);
                reordered.insert(at, entry);
            }
            self.entries = reordered;
            self.buckets = buckets;
        }
        self.policy = policy;
        let at = self
            .entries
            .iter()
            .position(|(k, _)| *k % self.buckets == key % self.buckets)
            .unwrap_or(0);
        self.entries.insert(at, (key, value));
        Ok(())
    }
}
