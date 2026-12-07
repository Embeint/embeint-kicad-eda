// SPDX-License-Identifier: GPL-3.0-or-later
//! Minimum canonical KIID byte/path co-port for document reconciliation.
//! The remaining random/string/timestamp KIID operations are not implemented here.
use std::{cmp::Ordering, collections::TryReserveError, vec::Vec};

/// KIID::FromBytes/AsBytes and header equality/order, using existing locked UUID storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Kiid(uuid::Uuid);
impl Kiid {
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(uuid::Uuid::from_bytes(bytes))
    }
    pub const fn as_bytes(&self) -> [u8; 16] {
        *self.0.as_bytes()
    }
}

/// KIID_PATH compares length first, then UUIDs; ordinary Vec lexical order differs.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct KiidPath(Vec<Kiid>);
impl KiidPath {
    pub const fn new() -> Self {
        Self(Vec::new())
    }
    pub fn from_kiids(values: &[Kiid]) -> Result<Self, TryReserveError> {
        let mut result = Self::new();
        result.0.try_reserve_exact(values.len())?;
        result.0.extend_from_slice(values);
        Ok(result)
    }
    pub fn try_push(&mut self, value: Kiid) -> Result<(), TryReserveError> {
        self.0.try_reserve(1)?;
        self.0.push(value);
        Ok(())
    }
    pub fn as_slice(&self) -> &[Kiid] {
        &self.0
    }
    pub fn try_clone(&self) -> Result<Self, TryReserveError> {
        Self::from_kiids(&self.0)
    }
}
impl Ord for KiidPath {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.cmp(&other.0))
    }
}
impl PartialOrd for KiidPath {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bytes_and_length_first_path_order() -> Result<(), TryReserveError> {
        let low = Kiid::from_bytes([0; 16]);
        let high = Kiid::from_bytes([255; 16]);
        assert!(low < high);
        assert_eq!(high.as_bytes(), [255; 16]);
        let short = KiidPath::from_kiids(&[high])?;
        let long = KiidPath::from_kiids(&[low, low])?;
        assert!(short < long);
        let mut copied = short.try_clone()?;
        copied.try_push(low)?;
        assert_eq!(short.as_slice().len(), 1);
        assert_eq!(copied.as_slice().len(), 2);
        Ok(())
    }
}
