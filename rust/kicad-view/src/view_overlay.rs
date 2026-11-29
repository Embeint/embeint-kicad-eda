// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad include/view/view_overlay.h.
// Copyright (C) 2013-2017 CERN
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
// @author Tomasz Wlostowski <tomasz.wlostowski@cern.ch>
// @author Maciej Suminski <maciej.suminski@cern.ch>
//! `KIGFX::VIEW_OVERLAY`: a `VIEW_ITEM` that records drawing commands and replays them on the
//! GAL.
//!
//! Only `GetStrokeColor` and `GetFillColor` are defined in the header. The constructor, the
//! drawing primitives, the draw settings and the `VIEW_ITEM` overrides are defined in
//! `common/view/view_overlay.cpp` (unit `common.view.application.ui.p002`) and return
//! [`ViewError::Unported`]; until that unit lands no overlay can be constructed. The
//! `COMMAND` structures are only declared in the header (defined in the same source), so the
//! command list is not modelled.
//!
//! `Polygon( const SHAPE_POLY_SET& )` is not declared: `SHAPE_POLY_SET` is not ported yet
//! (unit `libs.kimath.include.geometry.application.ui.p005`).
use crate::view_item::{ViewItem, ViewItemBase};
use crate::{unported, View, ViewError};
use kicad_map_helpers::WxString;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::seg::Seg;
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::{Box2I, Vector2D, Vector2I};

/// The members of `KIGFX::COLOR4D` (`include/gal/color4d.h`, unit
/// `include.gal.application.ui.p001`), only as the value the overlay stores and returns. No
/// `COLOR4D` body is ported here; that unit owns the type and should adopt these fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color4D {
    /// Red component.
    pub r: f64,
    /// Green component.
    pub g: f64,
    /// Blue component.
    pub b: f64,
    /// Alpha component.
    pub a: f64,
}

/// `KIGFX::VIEW_OVERLAY`. Copying is deleted in C++, so it is neither `Clone` nor `Copy`.
#[derive(Debug)]
pub struct ViewOverlay {
    base: ViewItemBase,
    /// `m_strokeColor`.
    pub(crate) stroke_color: Color4D,
    /// `m_fillColor`.
    pub(crate) fill_color: Color4D,
}

/// A member defined in `common/view/view_overlay.cpp`; each use carries its `UNPORTED` tag.
macro_rules! deferred {
    ($(#[$doc:meta])* $name:ident ( $($arg:ident : $ty:ty),* ) => $upstream:literal) => {
        $(#[$doc])*
        pub fn $name(&mut self, $($arg: $ty),*) -> Result<(), ViewError> {
            let _ = ($($arg,)*);
            unported($upstream)
        }
    };
}

impl ViewOverlay {
    /// `VIEW_OVERLAY()`.
    pub fn new() -> Result<Self, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::VIEW_OVERLAY
        unported("KIGFX::VIEW_OVERLAY::VIEW_OVERLAY")
    }

    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::Clear
    deferred!(
        /// `Clear()`.
        clear() => "KIGFX::VIEW_OVERLAY::Clear"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::Line
    deferred!(
        /// `Line( const VECTOR2D& aStartPoint, const VECTOR2D& aEndPoint )`.
        line(start_point: &Vector2D, end_point: &Vector2D) => "KIGFX::VIEW_OVERLAY::Line"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::Line
    deferred!(
        /// `Line( const SEG& aSeg )`.
        line_seg(seg: &Seg) => "KIGFX::VIEW_OVERLAY::Line"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::Segment
    deferred!(
        /// `Segment( const VECTOR2D& aStartPoint, const VECTOR2D& aEndPoint, double aWidth )`.
        segment(start_point: &Vector2D, end_point: &Vector2D, width: f64)
            => "KIGFX::VIEW_OVERLAY::Segment"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::Circle
    deferred!(
        /// `Circle( const VECTOR2D& aCenterPoint, double aRadius )`.
        circle(center_point: &Vector2D, radius: f64) => "KIGFX::VIEW_OVERLAY::Circle"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::Arc
    deferred!(
        /// `Arc( const VECTOR2D& aCenterPoint, double aRadius, const EDA_ANGLE& aStartAngle,
        /// const EDA_ANGLE& aEndAngle )`.
        arc(center_point: &Vector2D, radius: f64, start_angle: &EdaAngle, end_angle: &EdaAngle)
            => "KIGFX::VIEW_OVERLAY::Arc"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::Rectangle
    deferred!(
        /// `Rectangle( const VECTOR2D& aStartPoint, const VECTOR2D& aEndPoint )`.
        rectangle(start_point: &Vector2D, end_point: &Vector2D)
            => "KIGFX::VIEW_OVERLAY::Rectangle"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::Cross
    deferred!(
        /// `Cross( const VECTOR2D& aP, int aSize )`.
        cross(p: &Vector2D, size: i32) => "KIGFX::VIEW_OVERLAY::Cross"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::Polygon
    deferred!(
        /// `Polygon( const std::deque<VECTOR2D>& aPointList )`.
        polygon(point_list: &[Vector2D]) => "KIGFX::VIEW_OVERLAY::Polygon"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::Polyline
    deferred!(
        /// `Polyline( const SHAPE_LINE_CHAIN& aPolyLine )`.
        polyline(poly_line: &ShapeLineChain) => "KIGFX::VIEW_OVERLAY::Polyline"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::Polygon
    deferred!(
        /// `Polygon( const VECTOR2D aPointList[], int aListSize )`: the slice carries both.
        polygon_points(point_list: &[Vector2D], list_size: i32)
            => "KIGFX::VIEW_OVERLAY::Polygon"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::BitmapText
    deferred!(
        /// `BitmapText( const wxString& aText, const VECTOR2I& aPosition,
        /// const EDA_ANGLE& aAngle )`.
        bitmap_text(text: &WxString, position: &Vector2I, angle: &EdaAngle)
            => "KIGFX::VIEW_OVERLAY::BitmapText"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::SetIsFill
    deferred!(
        /// `SetIsFill( bool aIsFillEnabled )`.
        set_is_fill(is_fill_enabled: bool) => "KIGFX::VIEW_OVERLAY::SetIsFill"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::SetIsStroke
    deferred!(
        /// `SetIsStroke( bool aIsStrokeEnabled )`.
        set_is_stroke(is_stroke_enabled: bool) => "KIGFX::VIEW_OVERLAY::SetIsStroke"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::SetFillColor
    deferred!(
        /// `SetFillColor( const COLOR4D& aColor )`.
        set_fill_color(color: &Color4D) => "KIGFX::VIEW_OVERLAY::SetFillColor"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::SetStrokeColor
    deferred!(
        /// `SetStrokeColor( const COLOR4D& aColor )`.
        set_stroke_color(color: &Color4D) => "KIGFX::VIEW_OVERLAY::SetStrokeColor"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::SetGlyphSize
    deferred!(
        /// `SetGlyphSize( const VECTOR2I& aSize )`.
        set_glyph_size(size: &Vector2I) => "KIGFX::VIEW_OVERLAY::SetGlyphSize"
    );
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::SetLineWidth
    deferred!(
        /// `SetLineWidth( double aLineWidth )`.
        set_line_width(line_width: f64) => "KIGFX::VIEW_OVERLAY::SetLineWidth"
    );

    /// `GetStrokeColor()` (inline): `m_strokeColor`.
    pub fn get_stroke_color(&self) -> &Color4D {
        &self.stroke_color
    }

    /// `GetFillColor()` (inline): `m_fillColor`.
    pub fn get_fill_color(&self) -> &Color4D {
        &self.fill_color
    }
}

impl ViewItem for ViewOverlay {
    fn view_item(&self) -> &ViewItemBase {
        &self.base
    }

    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        &mut self.base
    }

    fn get_class(&self) -> Result<WxString, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::GetClass
        unported("KIGFX::VIEW_OVERLAY::GetClass")
    }

    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::ViewBBox
        unported("KIGFX::VIEW_OVERLAY::ViewBBox")
    }

    fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
        let _ = (layer, view);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::ViewDraw
        unported("KIGFX::VIEW_OVERLAY::ViewDraw")
    }

    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_OVERLAY::ViewGetLayers
        unported("KIGFX::VIEW_OVERLAY::ViewGetLayers")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colour_getters_return_the_stored_members() {
        let stroke = Color4D {
            r: 0.25,
            g: -0.0,
            b: f64::from_bits(0x7ff4_0000_0000_0001),
            a: 1.0,
        };
        let fill = Color4D {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        let overlay = ViewOverlay {
            base: ViewItemBase::default(),
            stroke_color: stroke,
            fill_color: fill,
        };
        let s = overlay.get_stroke_color();
        assert_eq!(
            [s.r, s.g, s.b, s.a].map(f64::to_bits),
            [stroke.r, stroke.g, stroke.b, stroke.a].map(f64::to_bits)
        );
        assert_eq!(*overlay.get_fill_color(), fill);
    }

    #[test]
    fn constructor_is_deferred() {
        assert!(matches!(
            ViewOverlay::new(),
            Err(ViewError::Unported { upstream: "KIGFX::VIEW_OVERLAY::VIEW_OVERLAY", unit })
                if unit == crate::VIEW_SOURCES_UNIT
        ));
    }
}
