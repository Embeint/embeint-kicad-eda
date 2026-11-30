// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `KIGFX::PREVIEW::RULER_ITEM` (`include/preview_items/ruler_item.h`): a drawn ruler item for
//! showing the distance between two points. The constructor, `ViewBBox`, `ViewGetLayers`,
//! `ViewDraw` and `GetDimensionStrings` are in `common/preview_items/ruler_item.cpp`
//! (`common.preview_items.application.ui.p002`).

use kicad_gal::Color4D;
use kicad_math::Box2I;
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::{View, ViewError, WxString};

use crate::coports::EdaUnits;
use crate::{class_name, unported, PreviewResult, PREVIEW_SOURCES_P002_UNIT};

/// `RULER_ITEM`, keeping a `const TWO_POINT_GEOMETRY_MANAGER&` (`M`) and a
/// `const EDA_IU_SCALE&` (`S`).
#[derive(Debug)]
pub struct RulerItem<'a, M: ?Sized, S: ?Sized> {
    view_item: ViewItemBase,
    /// `m_geomMgr`.
    geom_mgr: &'a M,
    /// `m_userUnits`.
    user_units: EdaUnits,
    /// `m_iuScale`.
    iu_scale: &'a S,
    /// `m_flipX`.
    flip_x: bool,
    /// `m_flipY`.
    flip_y: bool,
    /// `m_color`.
    color: Option<Color4D>,
    /// `m_showTicks = true`.
    show_ticks: bool,
    /// `m_showEndArrowHead = false`.
    show_end_arrow_head: bool,
}

/// The in-class initialisers of `m_showTicks` and `m_showEndArrowHead`.
pub const DEFAULT_SHOW_TICKS: bool = true;
/// See [`DEFAULT_SHOW_TICKS`].
pub const DEFAULT_SHOW_END_ARROW_HEAD: bool = false;

impl<'a, M: ?Sized, S: ?Sized> RulerItem<'a, M, S> {
    /// `RULER_ITEM( const TWO_POINT_GEOMETRY_MANAGER&, const EDA_IU_SCALE&, EDA_UNITS userUnits,
    /// bool aFlipX, bool aFlipY )`: out of line.
    pub fn new(
        geom_mgr: &'a M,
        iu_scale: &'a S,
        user_units: EdaUnits,
        flip_x: bool,
        flip_y: bool,
    ) -> PreviewResult<Self> {
        let _ = (geom_mgr, iu_scale, user_units, flip_x, flip_y);
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::RULER_ITEM::RULER_ITEM
        unported(
            "KIGFX::PREVIEW::RULER_ITEM::RULER_ITEM",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructor: the constructor's arguments, with
    /// `m_color` disengaged and the in-class initialisers of `m_showTicks` and
    /// `m_showEndArrowHead`. Not a constructor port.
    pub fn from_members(
        view_item: ViewItemBase,
        geom_mgr: &'a M,
        iu_scale: &'a S,
        user_units: EdaUnits,
        flip_x: bool,
        flip_y: bool,
    ) -> Self {
        Self {
            view_item,
            geom_mgr,
            user_units,
            iu_scale,
            flip_x,
            flip_y,
            color: None,
            show_ticks: DEFAULT_SHOW_TICKS,
            show_end_arrow_head: DEFAULT_SHOW_END_ARROW_HEAD,
        }
    }

    /// `SetColor( const COLOR4D& aColor )`: engages `m_color`.
    pub fn set_color(&mut self, color: Color4D) {
        self.color = Some(color);
    }

    /// `SetShowTicks( bool aShow )`.
    pub fn set_show_ticks(&mut self, show: bool) {
        self.show_ticks = show;
    }

    /// `SetShowEndArrowHead( bool aShow )`.
    pub fn set_show_end_arrow_head(&mut self, show: bool) {
        self.show_end_arrow_head = show;
    }

    /// `SwitchUnits( EDA_UNITS aUnits )`: switch the ruler units.
    pub fn switch_units(&mut self, units: EdaUnits) {
        self.user_units = units;
    }

    /// `UpdateDir( bool aFlipX, bool aFlipY )`.
    pub fn update_dir(&mut self, flip_x: bool, flip_y: bool) {
        self.flip_x = flip_x;
        self.flip_y = flip_y;
    }

    /// `GetDimensionStrings() const`: out of line.
    pub fn get_dimension_strings(&self) -> PreviewResult<Vec<WxString>> {
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::RULER_ITEM::GetDimensionStrings
        unported(
            "KIGFX::PREVIEW::RULER_ITEM::GetDimensionStrings",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }

    /// `m_color` (private).
    pub fn color(&self) -> Option<&Color4D> {
        self.color.as_ref()
    }

    /// `m_showTicks` and `m_showEndArrowHead` (private).
    pub fn shows(&self) -> (bool, bool) {
        (self.show_ticks, self.show_end_arrow_head)
    }

    /// `m_userUnits` (private).
    pub fn user_units(&self) -> EdaUnits {
        self.user_units
    }

    /// `m_flipX` and `m_flipY` (private).
    pub fn flips(&self) -> (bool, bool) {
        (self.flip_x, self.flip_y)
    }

    /// `m_geomMgr` and `m_iuScale` (private).
    pub fn references(&self) -> (&'a M, &'a S) {
        (self.geom_mgr, self.iu_scale)
    }
}

impl<M: ?Sized, S: ?Sized> ViewItem for RulerItem<'_, M, S> {
    fn view_item(&self) -> &ViewItemBase {
        &self.view_item
    }

    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        &mut self.view_item
    }

    /// `GetClass() const`: "RULER_ITEM".
    fn get_class(&self) -> Result<WxString, ViewError> {
        class_name("RULER_ITEM")
    }

    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::RULER_ITEM::ViewBBox
        unported(
            "KIGFX::PREVIEW::RULER_ITEM::ViewBBox",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }

    fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
        let _ = (layer, view);
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::RULER_ITEM::ViewDraw
        unported(
            "KIGFX::PREVIEW::RULER_ITEM::ViewDraw",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }

    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::RULER_ITEM::ViewGetLayers
        unported(
            "KIGFX::PREVIEW::RULER_ITEM::ViewGetLayers",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }
}
