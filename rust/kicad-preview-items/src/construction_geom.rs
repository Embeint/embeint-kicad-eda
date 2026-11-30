// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `KIGFX::CONSTRUCTION_GEOM` (`include/preview_items/construction_geom.h`): shows
//! construction geometry for things like line extensions, arc centers, etc. The constructor,
//! `DimensionBracketSegments`, `ViewBBox`, `ViewDraw`, `ViewGetLayers`, `AddDrawable`,
//! `SetSnapGuides`, `SetDimensionBrackets` and `ClearDrawables` are in
//! `common/preview_items/construction_geom.cpp` (`common.preview_items.application.ui.p001`).

use kicad_gal::Color4D;
use kicad_math::circle::Circle;
use kicad_math::half_line::HalfLine;
use kicad_math::line::Line;
use kicad_math::seg_header::Seg;
use kicad_math::shape_arc::ShapeArc;
use kicad_math::{Box2I, Vector2I};
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::{View, ViewError, WxString};

use crate::{class_name, unported, PreviewResult, PREVIEW_SOURCES_P001_UNIT};

/// `DRAWABLE = std::variant<SEG, LINE, HALF_LINE, CIRCLE, SHAPE_ARC, VECTOR2I>`: the supported
/// items.
#[derive(Debug)]
pub enum Drawable {
    Seg(Seg),
    Line(Line),
    HalfLine(HalfLine),
    Circle(Circle),
    ShapeArc(ShapeArc),
    Vector2I(Vector2I),
}

/// `CONSTRUCTION_GEOM::SNAP_GUIDE`.
#[derive(Clone, Debug)]
pub struct SnapGuide {
    /// `Segment`.
    pub segment: Seg,
    /// `Color`.
    pub color: Color4D,
    /// `LineWidth`.
    pub line_width: i32,
}

/// `CONSTRUCTION_GEOM::DRAWABLE_INFO` (private).
#[derive(Debug)]
pub struct DrawableInfo {
    /// `Item`.
    pub item: Drawable,
    /// `IsPersistent`.
    pub is_persistent: bool,
    /// `LineWidth`.
    pub line_width: i32,
}

/// `KIGFX::CONSTRUCTION_GEOM`.
#[derive(Debug)]
pub struct ConstructionGeom {
    view_item: ViewItemBase,
    /// `m_color`.
    color: Color4D,
    /// `m_persistentColor`.
    persistent_color: Color4D,
    /// `m_drawables`: the items to draw.
    drawables: Vec<DrawableInfo>,
    /// `m_snapGuides`.
    snap_guides: Vec<SnapGuide>,
    /// `m_dimensionBrackets`.
    dimension_brackets: Vec<Seg>,
    /// `m_snapLine`: the snap line to draw.
    snap_line: Option<Seg>,
}

/// Every member of a [`ConstructionGeom`], for [`ConstructionGeom::from_members`].
#[derive(Debug)]
pub struct ConstructionGeomMembers {
    pub view_item: ViewItemBase,
    pub color: Color4D,
    pub persistent_color: Color4D,
    pub drawables: Vec<DrawableInfo>,
    pub snap_guides: Vec<SnapGuide>,
    pub dimension_brackets: Vec<Seg>,
    pub snap_line: Option<Seg>,
}

impl ConstructionGeom {
    /// `CONSTRUCTION_GEOM()`: out of line.
    pub fn new() -> PreviewResult<Self> {
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::CONSTRUCTION_GEOM::CONSTRUCTION_GEOM
        unported(
            "KIGFX::CONSTRUCTION_GEOM::CONSTRUCTION_GEOM",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(m: ConstructionGeomMembers) -> Self {
        Self {
            view_item: m.view_item,
            color: m.color,
            persistent_color: m.persistent_color,
            drawables: m.drawables,
            snap_guides: m.snap_guides,
            dimension_brackets: m.dimension_brackets,
            snap_line: m.snap_line,
        }
    }

    /// `static DimensionBracketSegments( const SEG& aSpan, int aTickLength, int aOffset = 0 )`:
    /// out of line.
    pub fn dimension_bracket_segments(
        span: &Seg,
        tick_length: i32,
        offset: i32,
    ) -> PreviewResult<[Seg; 3]> {
        let _ = (span, tick_length, offset);
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::CONSTRUCTION_GEOM::DimensionBracketSegments
        unported(
            "KIGFX::CONSTRUCTION_GEOM::DimensionBracketSegments",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// `SetColor( const COLOR4D& aColor )`.
    pub fn set_color(&mut self, color: Color4D) {
        self.color = color;
    }

    /// `SetPersistentColor( const COLOR4D& aColor )`.
    pub fn set_persistent_color(&mut self, color: Color4D) {
        self.persistent_color = color;
    }

    /// `AddDrawable( const DRAWABLE& aItem, bool aIsPersistent, int aLineWidth = 1 )`: out of
    /// line.
    pub fn add_drawable(
        &mut self,
        item: &Drawable,
        is_persistent: bool,
        line_width: i32,
    ) -> PreviewResult<()> {
        let _ = (item, is_persistent, line_width);
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::CONSTRUCTION_GEOM::AddDrawable
        unported(
            "KIGFX::CONSTRUCTION_GEOM::AddDrawable",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// `SetSnapGuides( std::vector<SNAP_GUIDE> aGuides )`: out of line.
    pub fn set_snap_guides(&mut self, guides: Vec<SnapGuide>) -> PreviewResult<()> {
        let _ = guides;
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::CONSTRUCTION_GEOM::SetSnapGuides
        unported(
            "KIGFX::CONSTRUCTION_GEOM::SetSnapGuides",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// `SetDimensionBrackets( std::vector<SEG> aBrackets )`: out of line.
    pub fn set_dimension_brackets(&mut self, brackets: Vec<Seg>) -> PreviewResult<()> {
        let _ = brackets;
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::CONSTRUCTION_GEOM::SetDimensionBrackets
        unported(
            "KIGFX::CONSTRUCTION_GEOM::SetDimensionBrackets",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// `DimensionBrackets() const`.
    pub fn dimension_brackets(&self) -> &[Seg] {
        &self.dimension_brackets
    }

    /// `HasDimensionBrackets() const`: `!m_dimensionBrackets.empty()`.
    pub fn has_dimension_brackets(&self) -> bool {
        !self.dimension_brackets.is_empty()
    }

    /// `ClearDrawables()`: out of line.
    pub fn clear_drawables(&mut self) -> PreviewResult<()> {
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::CONSTRUCTION_GEOM::ClearDrawables
        unported(
            "KIGFX::CONSTRUCTION_GEOM::ClearDrawables",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// `SetSnapLine( const SEG& aLine )`: engages `m_snapLine` with a copy (`SEG`'s copy
    /// keeps its index).
    pub fn set_snap_line(&mut self, line: &Seg) {
        self.snap_line = Some(*line);
    }

    /// `ClearSnapLine()`: `m_snapLine.reset()`.
    pub fn clear_snap_line(&mut self) {
        self.snap_line = None;
    }

    /// `m_color` and `m_persistentColor` (private).
    pub fn colors(&self) -> (&Color4D, &Color4D) {
        (&self.color, &self.persistent_color)
    }

    /// `m_snapLine` (private).
    pub fn snap_line(&self) -> Option<&Seg> {
        self.snap_line.as_ref()
    }

    /// `m_drawables` and `m_snapGuides` (private).
    pub fn drawables(&self) -> (&[DrawableInfo], &[SnapGuide]) {
        (&self.drawables, &self.snap_guides)
    }
}

impl ViewItem for ConstructionGeom {
    fn view_item(&self) -> &ViewItemBase {
        &self.view_item
    }

    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        &mut self.view_item
    }

    /// `GetClass() const`: "CONSTRUCTION_GEOM".
    fn get_class(&self) -> Result<WxString, ViewError> {
        class_name("CONSTRUCTION_GEOM")
    }

    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::CONSTRUCTION_GEOM::ViewBBox
        unported(
            "KIGFX::CONSTRUCTION_GEOM::ViewBBox",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
        let _ = (layer, view);
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::CONSTRUCTION_GEOM::ViewDraw
        unported(
            "KIGFX::CONSTRUCTION_GEOM::ViewDraw",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::CONSTRUCTION_GEOM::ViewGetLayers
        unported(
            "KIGFX::CONSTRUCTION_GEOM::ViewGetLayers",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }
}
