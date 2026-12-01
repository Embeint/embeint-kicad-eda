// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `KIGFX::PREVIEW::SIMPLE_OVERLAY_ITEM` (`include/preview_items/simple_overlay_item.h`): a
//! visual area drawn on a canvas, used to temporarily demarcate an area or show something on
//! an overlay (the drag select lasso box, for example). It provides a fill, stroke and width,
//! which is probably sufficient for most simple previews; an inheritor can override this.
//!
//! The constructor, `ViewGetLayers`, `ViewDraw` and `setupGal` are in
//! `common/preview_items/simple_overlay_item.cpp` (`common.preview_items.application.ui.p002`).

use kicad_gal::Color4D;
use kicad_math::Box2I;
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::{View, ViewError, WxString};

use crate::{class_name, unported, PreviewResult, PREVIEW_SOURCES_P002_UNIT};

/// The members `SIMPLE_OVERLAY_ITEM` adds to `EDA_ITEM`.
#[derive(Debug)]
pub struct SimpleOverlayItem {
    view_item: ViewItemBase,
    /// `m_fillColor`.
    fill_color: Color4D,
    /// `m_strokeColor`.
    stroke_color: Color4D,
    /// `m_lineWidth`.
    line_width: f64,
}

impl SimpleOverlayItem {
    /// `SIMPLE_OVERLAY_ITEM()`: out of line.
    pub fn new() -> PreviewResult<Self> {
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::SIMPLE_OVERLAY_ITEM::SIMPLE_OVERLAY_ITEM
        unported(
            "KIGFX::PREVIEW::SIMPLE_OVERLAY_ITEM::SIMPLE_OVERLAY_ITEM",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructor: every member as given. Not a
    /// constructor port.
    pub fn from_members(
        view_item: ViewItemBase,
        fill_color: Color4D,
        stroke_color: Color4D,
        line_width: f64,
    ) -> Self {
        Self {
            view_item,
            fill_color,
            stroke_color,
            line_width,
        }
    }

    /// `SetStrokeColor( const COLOR4D& aNewColor )`: the stroke color to set before drawing
    /// the preview.
    pub fn set_stroke_color(&mut self, color: Color4D) {
        self.stroke_color = color;
    }

    /// `SetFillColor( const COLOR4D& aNewColor )`: the fill color to set before drawing the
    /// preview.
    pub fn set_fill_color(&mut self, color: Color4D) {
        self.fill_color = color;
    }

    /// `SetLineWidth( double aNewWidth )`: the line width to set before drawing the preview.
    pub fn set_line_width(&mut self, width: f64) {
        self.line_width = width;
    }

    /// `m_strokeColor` (private; no accessor in the header).
    pub fn stroke_color(&self) -> &Color4D {
        &self.stroke_color
    }

    /// `m_fillColor` (private; no accessor in the header).
    pub fn fill_color(&self) -> &Color4D {
        &self.fill_color
    }

    /// `m_lineWidth` (private; no accessor in the header).
    pub fn line_width(&self) -> f64 {
        self.line_width
    }

    /// The embedded `VIEW_ITEM` members.
    pub fn view_item(&self) -> &ViewItemBase {
        &self.view_item
    }

    /// The embedded `VIEW_ITEM` members, mutably.
    pub fn view_item_mut(&mut self) -> &mut ViewItemBase {
        &mut self.view_item
    }
}

/// `SIMPLE_OVERLAY_ITEM`'s virtual members a subclass may override, over the embedded
/// [`SimpleOverlayItem`]. Each subclass implements [`ViewItem`] through
/// [`overlay_view_get_layers`] and [`overlay_view_draw`] unless it overrides them.
pub trait SimpleOverlay {
    /// The embedded `SIMPLE_OVERLAY_ITEM` members.
    fn overlay(&self) -> &SimpleOverlayItem;

    /// The embedded `SIMPLE_OVERLAY_ITEM` members, mutably.
    fn overlay_mut(&mut self) -> &mut SimpleOverlayItem;

    /// `drawPreviewShape( KIGFX::VIEW* aView ) const` (private virtual): draw the preview
    /// onto the view's GAL after `setupGal()`. The header's body does nothing.
    fn draw_preview_shape(
        &self,
        view: Option<&View>,
        gal: &mut dyn crate::PreviewGal,
    ) -> PreviewResult<()> {
        let _ = (view, gal);
        Ok(())
    }
}

/// `SIMPLE_OVERLAY_ITEM::ViewGetLayers() const`: out of line.
pub fn overlay_view_get_layers() -> PreviewResult<Vec<i32>> {
    // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::SIMPLE_OVERLAY_ITEM::ViewGetLayers
    unported(
        "KIGFX::PREVIEW::SIMPLE_OVERLAY_ITEM::ViewGetLayers",
        PREVIEW_SOURCES_P002_UNIT,
    )
}

/// `SIMPLE_OVERLAY_ITEM::ViewDraw( int aLayer, KIGFX::VIEW* aView ) const`: out of line (it
/// calls `setupGal` and `drawPreviewShape`).
pub fn overlay_view_draw(layer: i32, view: Option<&View>) -> PreviewResult<()> {
    let _ = (layer, view);
    // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::SIMPLE_OVERLAY_ITEM::ViewDraw
    unported(
        "KIGFX::PREVIEW::SIMPLE_OVERLAY_ITEM::ViewDraw",
        PREVIEW_SOURCES_P002_UNIT,
    )
}

/// A plain `SIMPLE_OVERLAY_ITEM` (the class is concrete).
impl SimpleOverlay for SimpleOverlayItem {
    fn overlay(&self) -> &SimpleOverlayItem {
        self
    }

    fn overlay_mut(&mut self) -> &mut SimpleOverlayItem {
        self
    }
}

impl ViewItem for SimpleOverlayItem {
    fn view_item(&self) -> &ViewItemBase {
        &self.view_item
    }

    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        &mut self.view_item
    }

    /// `GetClass() const`: "SIMPLE_OVERLAY_ITEM".
    fn get_class(&self) -> Result<WxString, ViewError> {
        class_name("SIMPLE_OVERLAY_ITEM")
    }

    /// `ViewBBox()`: `SIMPLE_OVERLAY_ITEM` does not override `EDA_ITEM::ViewBBox`, which is in
    /// `common/eda_item.cpp`.
    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        // UNPORTED(common.application.ui.p013): EDA_ITEM::ViewBBox
        unported("EDA_ITEM::ViewBBox", crate::EDA_ITEM_SOURCE_UNIT)
    }

    fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
        overlay_view_draw(layer, view)
    }

    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        overlay_view_get_layers()
    }
}
