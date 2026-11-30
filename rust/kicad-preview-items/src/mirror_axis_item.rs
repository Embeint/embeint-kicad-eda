// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `MIRROR_AXIS_ITEM` (`include/preview_items/mirror_axis_item.h`): preview of the axis the
//! selection is about to be mirrored about. Every member is inline.

use kicad_math::{Box2I, Vector2, Vector2D, Vector2I};
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::{View, ViewError, WxString};

use crate::simple_overlay_item::{
    overlay_view_draw, overlay_view_get_layers, SimpleOverlay, SimpleOverlayItem,
};
use crate::{class_name, PreviewGal, PreviewResult};

/// The `KIGFX::PREVIEW::TWO_POINT_GEOMETRY_MANAGER` members the item reads
/// (`include/preview_items/two_point_geom_manager.h`, unit
/// `include.preview_items.application.pure.p001`, implements it).
pub trait TwoPointGeometry {
    /// `GetOrigin() const`.
    fn get_origin(&self) -> Vector2I;
    /// `GetEnd() const`.
    fn get_end(&self) -> Vector2I;
}

/// `MIRROR_AXIS_ITEM`, keeping a `const TWO_POINT_GEOMETRY_MANAGER&`.
#[derive(Debug)]
pub struct MirrorAxisItem<'a, M: TwoPointGeometry + ?Sized> {
    overlay: SimpleOverlayItem,
    /// `m_geomMgr`.
    geom_mgr: &'a M,
}

impl<'a, M: TwoPointGeometry + ?Sized> MirrorAxisItem<'a, M> {
    /// `explicit MIRROR_AXIS_ITEM( const TWO_POINT_GEOMETRY_MANAGER& aGeomMgr )`: inline, but
    /// its base `SIMPLE_OVERLAY_ITEM()` is out of line, so it defers before `m_geomMgr` is
    /// bound.
    pub fn new(geom_mgr: &'a M) -> PreviewResult<Self> {
        let overlay = SimpleOverlayItem::new()?;
        Ok(Self { overlay, geom_mgr })
    }

    /// The constructor's own body over a fixture base: [`SimpleOverlayItem::from_members`]
    /// stands in for the deferred `SIMPLE_OVERLAY_ITEM()`; the member initialiser
    /// `m_geomMgr( aGeomMgr )` is the header's.
    pub fn with_overlay(overlay: SimpleOverlayItem, geom_mgr: &'a M) -> Self {
        Self { overlay, geom_mgr }
    }

    /// `drawPreviewShape( KIGFX::VIEW* aView ) const` (private override):
    ///
    /// ```text
    /// KIGFX::GAL* gal = aView->GetGAL();
    /// gal->SetLineWidth( aView->ToWorld( 1.0 ) );
    /// gal->DrawLine( m_geomMgr.GetOrigin(), m_geomMgr.GetEnd() );
    /// ```
    ///
    /// `gal` is the host GAL `aView->GetGAL()` names. A null `aView`, or a view with no GAL
    /// (the member call through the null pointer is sequenced before its argument), is
    /// undefined. `VIEW::ToWorld( double )` is in `common/view/view.cpp`, so the body defers
    /// there today.
    fn draw_preview(&self, view: Option<&View>, gal: &mut dyn PreviewGal) -> PreviewResult<()> {
        let view = view.ok_or(ViewError::Undefined {
            operation: "MIRROR_AXIS_ITEM::drawPreviewShape through a null VIEW*",
        })?;
        if view.get_gal().is_none() {
            return Err(ViewError::Undefined {
                operation: "GAL::SetLineWidth through a null GAL*",
            });
        }
        let width = view.to_world_size(1.0)?;
        // float is IEC 559 here, so every double lies between two adjacent float values (the
        // infinities included) and converts by round-to-nearest, as `as f32` does.
        gal.set_line_width(width as f32)?;
        let origin = self.geom_mgr.get_origin();
        let end = self.geom_mgr.get_end();
        gal.draw_line(to_double(origin), to_double(end))
    }
}

/// The `VECTOR2I` to `const VECTOR2D&` conversion at the `DrawLine` call (exact).
fn to_double(v: Vector2I) -> Vector2D {
    Vector2::new(f64::from(v.x), f64::from(v.y))
}

impl<M: TwoPointGeometry + ?Sized> SimpleOverlay for MirrorAxisItem<'_, M> {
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
        self.draw_preview(view, gal)
    }
}

impl<M: TwoPointGeometry + ?Sized> ViewItem for MirrorAxisItem<'_, M> {
    fn view_item(&self) -> &ViewItemBase {
        self.overlay.view_item()
    }

    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        self.overlay.view_item_mut()
    }

    /// `GetClass() const`: "MIRROR_AXIS_ITEM".
    fn get_class(&self) -> Result<WxString, ViewError> {
        class_name("MIRROR_AXIS_ITEM")
    }

    /// `ViewBBox() const`:
    ///
    /// ```text
    /// BOX2I bbox( m_geomMgr.GetOrigin(), m_geomMgr.GetEnd() - m_geomMgr.GetOrigin() );
    /// bbox.Normalize();
    /// ```
    ///
    /// The difference is `int` arithmetic (undefined on overflow) before it widens to the
    /// box's size type; the constructor normalises, then `Normalize()` runs again.
    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        let origin = self.geom_mgr.get_origin();
        let size = self
            .geom_mgr
            .get_end()
            .try_sub(self.geom_mgr.get_origin())?;
        let mut bbox = Box2I::new(origin, Vector2::new(i64::from(size.x), i64::from(size.y)))?;
        bbox.normalize()?;
        Ok(bbox)
    }

    /// Inherited `SIMPLE_OVERLAY_ITEM::ViewDraw`.
    fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
        overlay_view_draw(layer, view)
    }

    /// Inherited `SIMPLE_OVERLAY_ITEM::ViewGetLayers`.
    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        overlay_view_get_layers()
    }
}
