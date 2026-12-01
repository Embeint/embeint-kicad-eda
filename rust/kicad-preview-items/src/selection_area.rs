// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `KIGFX::PREVIEW::SELECTION_AREA` (`include/preview_items/selection_area.h`): a selection
//! area (a rectangle, or a lasso polygon) in a VIEW, drawn corner-to-corner between two points.
//! This is useful when selecting a rectangular area, for lasso-select or zooming, for example.
//!
//! The constructor, `ViewBBox` and `ViewDraw` are in `common/preview_items/selection_area.cpp`
//! (`common.preview_items.application.ui.p002`).

use kicad_math::shape::ShapeError;
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::{Box2I, Vector2I};
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::{View, ViewError, WxString};

use crate::coports::{SelectionMode, LAYER_GP_OVERLAY};
use crate::simple_overlay_item::{overlay_view_get_layers, SimpleOverlay, SimpleOverlayItem};
use crate::{class_name, unported, PreviewResult, PREVIEW_SOURCES_P002_UNIT};

/// `SELECTION_AREA::SelectionLayer = LAYER_GP_OVERLAY`.
pub const SELECTION_LAYER: i32 = LAYER_GP_OVERLAY;

/// `KIGFX::PREVIEW::SELECTION_AREA`.
#[derive(Debug)]
pub struct SelectionArea {
    overlay: SimpleOverlayItem,
    /// `m_additive`.
    additive: bool,
    /// `m_subtractive`.
    subtractive: bool,
    /// `m_exclusiveOr`.
    exclusive_or: bool,
    /// `m_mode`.
    mode: SelectionMode,
    /// `m_origin`, used for box selection.
    origin: Vector2I,
    /// `m_end`, used for box selection.
    end: Vector2I,
    /// `m_shape_poly`, used for lasso selection.
    shape_poly: ShapeLineChain,
}

/// Every member of a [`SelectionArea`], for [`SelectionArea::from_members`].
#[derive(Debug)]
pub struct SelectionAreaMembers {
    pub overlay: SimpleOverlayItem,
    pub additive: bool,
    pub subtractive: bool,
    pub exclusive_or: bool,
    pub mode: SelectionMode,
    pub origin: Vector2I,
    pub end: Vector2I,
    pub shape_poly: ShapeLineChain,
}

fn shape_error(error: ShapeError) -> ViewError {
    match error {
        ShapeError::Unported { upstream, unit } => ViewError::Unported { upstream, unit },
        ShapeError::Allocation => ViewError::ResourceLimit {
            operation: "SHAPE_LINE_CHAIN copy assignment",
        },
        _ => ViewError::Undefined {
            operation: "SHAPE_LINE_CHAIN copy assignment",
        },
    }
}

impl SelectionArea {
    /// `SELECTION_AREA()`: out of line.
    pub fn new() -> PreviewResult<Self> {
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::SELECTION_AREA::SELECTION_AREA
        unported(
            "KIGFX::PREVIEW::SELECTION_AREA::SELECTION_AREA",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(m: SelectionAreaMembers) -> Self {
        Self {
            overlay: m.overlay,
            additive: m.additive,
            subtractive: m.subtractive,
            exclusive_or: m.exclusive_or,
            mode: m.mode,
            origin: m.origin,
            end: m.end,
            shape_poly: m.shape_poly,
        }
    }

    /// `SetOrigin( const VECTOR2I& aOrigin )`: the origin of the rectangle (the fixed corner).
    pub fn set_origin(&mut self, origin: Vector2I) {
        self.origin = origin;
    }

    /// `SetEnd( const VECTOR2I& aEnd )`: the current end of the rectangle (the corner that
    /// moves with the cursor).
    pub fn set_end(&mut self, end: Vector2I) {
        self.end = end;
    }

    /// `GetOrigin() const`.
    pub fn get_origin(&self) -> Vector2I {
        self.origin
    }

    /// `GetEnd() const`.
    pub fn get_end(&self) -> Vector2I {
        self.end
    }

    /// `SetAdditive( bool aAdditive )`.
    pub fn set_additive(&mut self, additive: bool) {
        self.additive = additive;
    }

    /// `SetSubtractive( bool aSubtractive )`.
    pub fn set_subtractive(&mut self, subtractive: bool) {
        self.subtractive = subtractive;
    }

    /// `SetExclusiveOr( bool aExclusiveOr )`.
    pub fn set_exclusive_or(&mut self, exclusive_or: bool) {
        self.exclusive_or = exclusive_or;
    }

    /// `SetMode( SELECTION_MODE aMode )`.
    pub fn set_mode(&mut self, mode: SelectionMode) {
        self.mode = mode;
    }

    /// `GetMode() const`.
    pub fn get_mode(&self) -> SelectionMode {
        self.mode
    }

    /// `SetPoly( SHAPE_LINE_CHAIN& aPoly )`: `m_shape_poly = aPoly`, the defaulted copy
    /// assignment. A `SHAPE_LINE_CHAIN` cannot alias the item's own member here (the borrow
    /// rules exclude `SetPoly( GetPoly() )`, which C++ allows and which is a self-assignment of
    /// every member); that call is a harness limit, not an undefined input.
    pub fn set_poly(&mut self, poly: &ShapeLineChain) -> PreviewResult<()> {
        self.shape_poly.assign_from(poly).map_err(shape_error)
    }

    /// `GetPoly()`: the lasso polygon, mutably.
    pub fn get_poly(&mut self) -> &mut ShapeLineChain {
        &mut self.shape_poly
    }

    /// `m_additive`, `m_subtractive` and `m_exclusiveOr` (private; no accessors in the
    /// header).
    pub fn modifiers(&self) -> (bool, bool, bool) {
        (self.additive, self.subtractive, self.exclusive_or)
    }
}

impl SimpleOverlay for SelectionArea {
    fn overlay(&self) -> &SimpleOverlayItem {
        &self.overlay
    }

    fn overlay_mut(&mut self) -> &mut SimpleOverlayItem {
        &mut self.overlay
    }
}

impl ViewItem for SelectionArea {
    fn view_item(&self) -> &ViewItemBase {
        self.overlay.view_item()
    }

    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        self.overlay.view_item_mut()
    }

    /// `GetClass() const`: "SELECTION_AREA".
    fn get_class(&self) -> Result<WxString, ViewError> {
        class_name("SELECTION_AREA")
    }

    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::SELECTION_AREA::ViewBBox
        unported(
            "KIGFX::PREVIEW::SELECTION_AREA::ViewBBox",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }

    /// `ViewDraw( int aLayer, KIGFX::VIEW* aView ) const override final`: out of line.
    fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
        let _ = (layer, view);
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::SELECTION_AREA::ViewDraw
        unported(
            "KIGFX::PREVIEW::SELECTION_AREA::ViewDraw",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }

    /// Inherited `SIMPLE_OVERLAY_ITEM::ViewGetLayers`.
    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        overlay_view_get_layers()
    }
}
