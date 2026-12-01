// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `KIGFX::PREVIEW::ANGLE_ITEM` (`include/preview_items/angle_item.h`). The constructor,
//! `ViewBBox` and `drawPreviewShape` are in `common/preview_items/angle_item.cpp`
//! (`common.preview_items.application.ui.p001`).

use std::rc::{Rc, Weak};

use kicad_math::Box2I;
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::{View, ViewError, WxString};

use crate::simple_overlay_item::{
    overlay_view_draw, overlay_view_get_layers, SimpleOverlay, SimpleOverlayItem,
};
use crate::{class_name, unported, PreviewGal, PreviewResult, PREVIEW_SOURCES_P001_UNIT};

/// `ANGLE_ITEM`, observing an `EDIT_POINTS` (`P`, ported with the point editor) through
/// `std::weak_ptr`.
#[derive(Debug)]
pub struct AngleItem<P> {
    overlay: SimpleOverlayItem,
    /// `m_points`.
    points: Weak<P>,
}

impl<P> AngleItem<P> {
    /// `ANGLE_ITEM( const std::shared_ptr<EDIT_POINTS>& aPoints )`: out of line.
    pub fn new(points: &Rc<P>) -> PreviewResult<Self> {
        let _ = points;
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::ANGLE_ITEM::ANGLE_ITEM
        unported(
            "KIGFX::PREVIEW::ANGLE_ITEM::ANGLE_ITEM",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(overlay: SimpleOverlayItem, points: Weak<P>) -> Self {
        Self { overlay, points }
    }

    /// `SetEditPoints( const std::shared_ptr<EDIT_POINTS>& aPoints )`: `m_points = aPoints`,
    /// the `weak_ptr` assignment from a `shared_ptr` (an empty `shared_ptr` gives an empty
    /// observer).
    pub fn set_edit_points(&mut self, points: Option<&Rc<P>>) {
        self.points = match points {
            Some(points) => Rc::downgrade(points),
            None => Weak::new(),
        };
    }

    /// `m_points` (private; no accessor in the header).
    pub fn edit_points(&self) -> &Weak<P> {
        &self.points
    }
}

impl<P> SimpleOverlay for AngleItem<P> {
    fn overlay(&self) -> &SimpleOverlayItem {
        &self.overlay
    }

    fn overlay_mut(&mut self) -> &mut SimpleOverlayItem {
        &mut self.overlay
    }

    fn draw_preview_shape(
        &self,
        view: Option<&View>,
        gal: &mut dyn PreviewGal,
    ) -> PreviewResult<()> {
        let _ = (view, gal);
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::ANGLE_ITEM::drawPreviewShape
        unported(
            "KIGFX::PREVIEW::ANGLE_ITEM::drawPreviewShape",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }
}

impl<P> ViewItem for AngleItem<P> {
    fn view_item(&self) -> &ViewItemBase {
        self.overlay.view_item()
    }

    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        self.overlay.view_item_mut()
    }

    /// `ANGLE_ITEM` does not override `GetClass`: the inherited `SIMPLE_OVERLAY_ITEM` body.
    fn get_class(&self) -> Result<WxString, ViewError> {
        class_name("SIMPLE_OVERLAY_ITEM")
    }

    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::ANGLE_ITEM::ViewBBox
        unported(
            "KIGFX::PREVIEW::ANGLE_ITEM::ViewBBox",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
        overlay_view_draw(layer, view)
    }

    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        overlay_view_get_layers()
    }
}
