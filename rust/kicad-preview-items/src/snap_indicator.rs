// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `KIGFX::SNAP_INDICATOR` (`include/preview_items/snap_indicator.h`): a view item drawing an
//! origin marker with an optional snap type indicator. Its constructors, `Clone`, `ViewBBox`
//! and `ViewDraw` are in `common/preview_items/snap_indicator.cpp`
//! (`common.preview_items.application.ui.p002`); its base `ORIGIN_VIEWITEM` is
//! `include.application.ui.p010` (header) and `common.application.ui.p029` (source), and its
//! members are not modelled here.

use kicad_gal::Color4D;
use kicad_math::{Box2I, Vector2D};
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::{View, ViewError, WxString};

use crate::coports::PT_NONE;
use crate::{class_name, unported, PreviewResult, PREVIEW_SOURCES_P002_UNIT};

/// The unit owning `include/origin_viewitem.h` (the inherited inline `ViewGetLayers`).
pub const ORIGIN_VIEWITEM_HEADER_UNIT: &str = "include.application.ui.p010";

/// The default arguments of `SNAP_INDICATOR( const COLOR4D& aColor = COLOR4D::WHITE,
/// int aSize = 16, const VECTOR2D& aPosition = VECTOR2D( 0, 0 ) )`: the size and position
/// (`COLOR4D::WHITE` is the accepted `kicad_gal` constant).
pub const DEFAULT_SIZE: i32 = 16;

/// `KIGFX::SNAP_INDICATOR`.
#[derive(Debug)]
pub struct SnapIndicator {
    view_item: ViewItemBase,
    /// `m_snapTypes = POINT_TYPE::PT_NONE`: a mask of `POINT_TYPE`.
    snap_types: i32,
}

impl SnapIndicator {
    /// `SNAP_INDICATOR( const COLOR4D& aColor, int aSize, const VECTOR2D& aPosition )`: out of
    /// line.
    pub fn new(color: Color4D, size: i32, position: Vector2D) -> PreviewResult<Self> {
        let _ = (color, size, position);
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::SNAP_INDICATOR::SNAP_INDICATOR
        unported(
            "KIGFX::SNAP_INDICATOR::SNAP_INDICATOR",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }

    /// `SNAP_INDICATOR( const VECTOR2D& aPosition, EDA_ITEM_FLAGS flags )`: out of line.
    pub fn with_flags(position: Vector2D, flags: u32) -> PreviewResult<Self> {
        let _ = (position, flags);
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::SNAP_INDICATOR::SNAP_INDICATOR
        unported(
            "KIGFX::SNAP_INDICATOR::SNAP_INDICATOR",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructors: `m_snapTypes` from its in-class
    /// initialiser. Not a constructor port.
    pub fn from_members(view_item: ViewItemBase) -> Self {
        Self {
            view_item,
            snap_types: PT_NONE,
        }
    }

    /// `Clone() const`: out of line.
    pub fn clone_item(&self) -> PreviewResult<Self> {
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::SNAP_INDICATOR::Clone
        unported("KIGFX::SNAP_INDICATOR::Clone", PREVIEW_SOURCES_P002_UNIT)
    }

    /// `SetSnapTypes( int aSnapTypes )`: the mask of point types this snap item represents.
    pub fn set_snap_types(&mut self, snap_types: i32) {
        self.snap_types = snap_types;
    }

    /// `GetSnapTypes() const`.
    pub fn get_snap_types(&self) -> i32 {
        self.snap_types
    }
}

impl ViewItem for SnapIndicator {
    fn view_item(&self) -> &ViewItemBase {
        &self.view_item
    }

    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        &mut self.view_item
    }

    /// `GetClass() const`: "SNAP_INDICATOR".
    fn get_class(&self) -> Result<WxString, ViewError> {
        class_name("SNAP_INDICATOR")
    }

    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::SNAP_INDICATOR::ViewBBox
        unported("KIGFX::SNAP_INDICATOR::ViewBBox", PREVIEW_SOURCES_P002_UNIT)
    }

    fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
        let _ = (layer, view);
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::SNAP_INDICATOR::ViewDraw
        unported("KIGFX::SNAP_INDICATOR::ViewDraw", PREVIEW_SOURCES_P002_UNIT)
    }

    /// Inherited `ORIGIN_VIEWITEM::ViewGetLayers`, inline in `origin_viewitem.h`.
    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        // UNPORTED(include.application.ui.p010): KIGFX::ORIGIN_VIEWITEM::ViewGetLayers
        unported(
            "KIGFX::ORIGIN_VIEWITEM::ViewGetLayers",
            ORIGIN_VIEWITEM_HEADER_UNIT,
        )
    }
}
