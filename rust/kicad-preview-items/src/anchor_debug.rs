// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `KIGFX::ANCHOR_DEBUG` (`include/preview_items/anchor_debug.h`): a view item drawing debug
//! items for anchors, handy when verifying how many anchors are placed, and where. Only
//! `GetClass` is inline; the constructor, `Clone`, `ViewGetLayers`, `ViewBBox`, `ViewDraw`,
//! `ClearAnchors`, `AddAnchor` and `SetNearest` are in `common/preview_items/anchor_debug.cpp`
//! (`common.preview_items.application.ui.p001`).

use kicad_math::{Box2I, Vector2I};
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::{View, ViewError, WxString};

use crate::{class_name, unported, PreviewResult, PREVIEW_SOURCES_P001_UNIT};

/// `KIGFX::ANCHOR_DEBUG`.
///
/// `m_anchors` is a `std::map<VECTOR2I, size_t>` ordered by `VECTOR2::operator<`, which
/// compares squared norms, so distinct points of equal norm are one key. No inline body reads
/// it; its container is left to the unit porting `AddAnchor`, and only `m_nearest` is modelled.
#[derive(Debug)]
pub struct AnchorDebug {
    view_item: ViewItemBase,
    /// `m_nearest`.
    nearest: Option<Vector2I>,
}

impl AnchorDebug {
    /// `ANCHOR_DEBUG()`: out of line.
    pub fn new() -> PreviewResult<Self> {
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::ANCHOR_DEBUG::ANCHOR_DEBUG
        unported(
            "KIGFX::ANCHOR_DEBUG::ANCHOR_DEBUG",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(view_item: ViewItemBase, nearest: Option<Vector2I>) -> Self {
        Self { view_item, nearest }
    }

    /// `m_nearest` (private).
    pub fn nearest(&self) -> Option<Vector2I> {
        self.nearest
    }

    /// `ClearAnchors()`: out of line.
    pub fn clear_anchors(&mut self) -> PreviewResult<()> {
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::ANCHOR_DEBUG::ClearAnchors
        unported(
            "KIGFX::ANCHOR_DEBUG::ClearAnchors",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// `AddAnchor( const VECTOR2I& aAnchor )`: out of line.
    pub fn add_anchor(&mut self, anchor: Vector2I) -> PreviewResult<()> {
        let _ = anchor;
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::ANCHOR_DEBUG::AddAnchor
        unported("KIGFX::ANCHOR_DEBUG::AddAnchor", PREVIEW_SOURCES_P001_UNIT)
    }

    /// `SetNearest( const OPT_VECTOR2I& aNearest )`: out of line.
    pub fn set_nearest(&mut self, nearest: Option<Vector2I>) -> PreviewResult<()> {
        let _ = nearest;
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::ANCHOR_DEBUG::SetNearest
        unported("KIGFX::ANCHOR_DEBUG::SetNearest", PREVIEW_SOURCES_P001_UNIT)
    }

    /// `Clone() const`: out of line.
    pub fn clone_item(&self) -> PreviewResult<Self> {
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::ANCHOR_DEBUG::Clone
        unported("KIGFX::ANCHOR_DEBUG::Clone", PREVIEW_SOURCES_P001_UNIT)
    }
}

impl ViewItem for AnchorDebug {
    fn view_item(&self) -> &ViewItemBase {
        &self.view_item
    }

    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        &mut self.view_item
    }

    /// `GetClass() const`: "ANCHOR_DEBUG".
    fn get_class(&self) -> Result<WxString, ViewError> {
        class_name("ANCHOR_DEBUG")
    }

    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::ANCHOR_DEBUG::ViewBBox
        unported("KIGFX::ANCHOR_DEBUG::ViewBBox", PREVIEW_SOURCES_P001_UNIT)
    }

    fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
        let _ = (layer, view);
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::ANCHOR_DEBUG::ViewDraw
        unported("KIGFX::ANCHOR_DEBUG::ViewDraw", PREVIEW_SOURCES_P001_UNIT)
    }

    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::ANCHOR_DEBUG::ViewGetLayers
        unported(
            "KIGFX::ANCHOR_DEBUG::ViewGetLayers",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }
}
