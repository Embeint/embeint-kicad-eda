// SPDX-License-Identifier: GPL-3.0-or-later
//! `LSEQ::TestLayers` from `common/lseq.cpp`, on a minimum co-port of `LSEQ` from
//! `include/lseq.h` (unit `include.application.pure.p004`).

use crate::layer_ids::PcbLayerId;
use alloc::collections::TryReserveError;
use alloc::vec::Vec;

/// `class LSEQ : public BASE_SEQ`, where `BASE_SEQ` is `std::vector<PCB_LAYER_ID>`: an
/// ordered sequence of layers. Only the header's constructors are co-ported.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lseq {
    layers: Vec<PcbLayerId>,
}

impl Lseq {
    /// `LSEQ()`: the empty sequence.
    #[must_use]
    pub const fn new() -> Self {
        Self { layers: Vec::new() }
    }

    /// `LSEQ( InputIterator aStart, InputIterator aEnd )` and
    /// `LSEQ( std::initializer_list<PCB_LAYER_ID> )`: a copy of `layers` in order. A
    /// refused allocation is the reference's `std::bad_alloc`.
    pub fn from_layers(layers: &[PcbLayerId]) -> Result<Self, TryReserveError> {
        let mut copy = Vec::new();
        copy.try_reserve_exact(layers.len())?;
        copy.extend_from_slice(layers);
        Ok(Self { layers: copy })
    }

    /// The layers, as the inherited `std::vector` interface exposes them.
    #[must_use]
    pub fn layers(&self) -> &[PcbLayerId] {
        &self.layers
    }

    /// `int LSEQ::TestLayers( PCB_LAYER_ID aRhs, PCB_LAYER_ID aLhs ) const`.
    ///
    /// 0 when the two layers are equal, before any search. Otherwise `std::find` gives
    /// each layer's first position, or `end()` when it is absent, and the result is
    /// `std::distance( itRhs, itLhs )`: the `ptrdiff_t` difference of the `aLhs` and
    /// `aRhs` positions, converted to `int` on return. Every difference of two positions
    /// in one vector fits the 64-bit `ptrdiff_t`; the `int` conversion keeps its low 32
    /// bits (C++20 modular conversion, as GCC defines it), which `as i32` reproduces.
    #[must_use]
    pub fn test_layers(&self, rhs: PcbLayerId, lhs: PcbLayerId) -> i32 {
        if rhs == lhs {
            return 0;
        }

        let it_rhs = self.find(rhs);
        let it_lhs = self.find(lhs);

        // Positions are at most isize::MAX, so the i128 difference is exact.
        (it_lhs as i128 - it_rhs as i128) as i32
    }

    /// `std::find( begin(), end(), aLayer )` as a position; `size()` for `end()`.
    fn find(&self, layer: PcbLayerId) -> usize {
        self.layers
            .iter()
            .position(|candidate| *candidate == layer)
            .unwrap_or(self.layers.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq(values: &[i32]) -> Result<Lseq, TryReserveError> {
        let layers: Vec<PcbLayerId> = values.iter().copied().map(PcbLayerId).collect();
        Lseq::from_layers(&layers)
    }

    #[test]
    fn distances() -> Result<(), TryReserveError> {
        let s = seq(&[0, 2, 4, 2, -1])?;
        assert_eq!(s.test_layers(PcbLayerId(0), PcbLayerId(4)), 2);
        assert_eq!(s.test_layers(PcbLayerId(4), PcbLayerId(0)), -2);
        // First occurrence of a duplicate.
        assert_eq!(s.test_layers(PcbLayerId(2), PcbLayerId(-1)), 3);
        // Absent layers are end().
        assert_eq!(s.test_layers(PcbLayerId(7), PcbLayerId(0)), -5);
        assert_eq!(s.test_layers(PcbLayerId(0), PcbLayerId(7)), 5);
        assert_eq!(s.test_layers(PcbLayerId(7), PcbLayerId(9)), 0);
        // Equal layers return before the search, present or not.
        assert_eq!(s.test_layers(PcbLayerId(9), PcbLayerId(9)), 0);
        assert_eq!(Lseq::new().test_layers(PcbLayerId(1), PcbLayerId(2)), 0);
        Ok(())
    }
}
