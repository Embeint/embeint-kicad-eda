// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/pcb_screen.h`: `PCB_SCREEN`, the screen state of a board.
//!
//! The header declares the constructor and three public members; the constructor is defined in
//! `pcbnew/pcb_screen.cpp`, owned by [`PCBNEW_UI_P051`], and the `BASE_SCREEN` base class
//! belongs to its own unit. The members are `PCB_LAYER_ID`s ([`PcbLayerId`], the accepted
//! minimum co-port of `include/layer_ids.h`), set only by that constructor.

use crate::{unported, Result, PCBNEW_UI_P051};
use kicad_common::layer_ids::PcbLayerId;
use kicad_math::Vector2I;

/// `class PCB_SCREEN : public BASE_SCREEN` (the base class part is not modelled).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PcbScreen {
    /// `m_Active_Layer`.
    pub active_layer: PcbLayerId,
    /// `m_Route_Layer_TOP`.
    pub route_layer_top: PcbLayerId,
    /// `m_Route_Layer_BOTTOM`.
    pub route_layer_bottom: PcbLayerId,
}

impl PcbScreen {
    /// `PCB_SCREEN( const VECTOR2I& aPageSizeIU )`.
    pub fn new(_page_size_iu: &Vector2I) -> Result<Self> {
        // UNPORTED(pcbnew.application.ui.p051): PCB_SCREEN::PCB_SCREEN(const VECTOR2I&)
        unported("PCB_SCREEN::PCB_SCREEN(const VECTOR2I&)", PCBNEW_UI_P051)
    }
}
