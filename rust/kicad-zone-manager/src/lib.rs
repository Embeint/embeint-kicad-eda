// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2023 Ethan Chien <liangtie.qian@gmail.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]
//! Zone preview primitives, ported from pinned KiCad source.
extern crate alloc;
use alloc::vec::Vec;
use kicad_common::layer_ids::PcbLayerId;
use kicad_math::Box2I;
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::{ViewError, WxString};

pub const UNIT: &str = "pcbnew.zone_manager.application.thin.replacement.p001";

/// `BOARD_EDGES_BOUNDING_ITEM`: an owned box supplying the zone preview extents.
/// The base retains its default flags (both false, despite this item's board use).
/// Destruction must reach [`Self::destroy`] before releasing a host-owned item.
#[derive(Debug)]
pub struct BoardEdgesBoundingItem {
    base: ViewItemBase,
    bbox: Box2I,
}
impl BoardEdgesBoundingItem {
    /// `BOARD_EDGES_BOUNDING_ITEM(BOX2I)`: copy/move the entire box, without normalization.
    pub fn new(bbox: Box2I) -> Self {
        Self {
            base: ViewItemBase::default(),
            bbox,
        }
    }

    /// The empty derived destructor then reaches the canonical base destructor.
    /// Its fallible lifetime hook cannot be hidden in Rust `Drop`.
    pub fn destroy(&mut self) -> Result<(), ViewError> {
        self.base.destroy()
    }
}
impl ViewItem for BoardEdgesBoundingItem {
    fn view_item(&self) -> &ViewItemBase {
        &self.base
    }
    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        &mut self.base
    }
    fn get_class(&self) -> Result<WxString, ViewError> {
        WxString::from_units(&(*b"BOARD_EDGES_BOUNDING_ITEM").map(i32::from)).map_err(|_| {
            ViewError::ResourceLimit {
                operation: "BOARD_EDGES_BOUNDING_ITEM::GetClass",
            }
        })
    }
    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        Ok(self.bbox)
    }
    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        let mut layers = Vec::new();
        layers
            .try_reserve_exact(1)
            .map_err(|_| ViewError::ResourceLimit {
                operation: "BOARD_EDGES_BOUNDING_ITEM::ViewGetLayers",
            })?;
        layers.push(PcbLayerId::EDGE_CUTS.0);
        Ok(layers)
    }
}
