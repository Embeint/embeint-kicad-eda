// SPDX-License-Identifier: GPL-3.0-or-later
//! Minimum co-port of `PCB_LAYER_ID` from `include/layer_ids.h`, owned by unit
//! `include.application.ui.p009`, for `LSEQ::TestLayers`.

/// `enum PCB_LAYER_ID : int`.
///
/// The enumeration has the fixed underlying type `int`, so every `int` is a valid value,
/// named or not (`UNDEFINED_LAYER` is -1, `UNSELECTED_LAYER` -2, `F_Cu` 0 up to
/// `PCB_LAYER_ID_COUNT` 128). Equality is equality of the underlying values. The
/// Other enumerator names and the header's inline helpers are left to the header unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PcbLayerId(pub i32);

impl PcbLayerId {
    /// Minimum constants co-ported for PNS::SIZES_SETTINGS's empty-map defaults.
    pub const F_CU: Self = Self(0);
    pub const B_CU: Self = Self(2);
    /// `Edge_Cuts = 25`, co-ported for the board-edge bounding preview item.
    pub const EDGE_CUTS: Self = Self(25);
}
