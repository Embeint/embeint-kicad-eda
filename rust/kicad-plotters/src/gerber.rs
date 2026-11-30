// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/plotters/plotter_gerber.h`: `GERBER_PLOTTER`.
//!
//! # Ported bodies
//!
//! The header's inline bodies: `GetPlotterType`, `GetDefaultFileExtension`, the empty `SetDash`
//! and `SetColor` (RS274X has no dashing nor colours), `UseX2format`, `UseX2NetAttributes` and
//! `DisableApertMacros`.
//!
//! # Deferrals
//!
//! Everything defined in `common/plotters/GERBER_plotter.cpp`, the constructor included, returns
//! [`PlotError::Unported`] naming [`crate::GERBER_PLOTTER_CPP_UNIT`].

use alloc::vec::Vec;

use kicad_font::font::Font;
use kicad_gal::Color4D;
use kicad_map_helpers::wx_string::WxString;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::shape_arc::ShapeArc;
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::vector::{Vector2D, Vector2I};

use kicad_math::shape_poly_set::ShapePolySet;

use crate::deferred::{
    AperMacroFreepolyList, Aperture, ApertureType, GbrMetadata, GbrNetlistMetadata, Metrics,
    TextAttributes,
};
use crate::plotter::{
    FillT, GrTextHAlign, GrTextVAlign, LineStyle, OutputFileHandle, PlotData, PlotFormat, Plotter,
    PlotterState,
};
use crate::{ascii_text, PlotError, PlotResult, GERBER_PLOTTER_CPP_UNIT};

/// A deferral of a `GERBER_plotter.cpp` body.
fn gerber_unported<T>(upstream: &'static str) -> PlotResult<T> {
    Err(PlotError::Unported {
        upstream,
        unit: GERBER_PLOTTER_CPP_UNIT,
    })
}

/// `GERBER_PLOTTER`: the base members and its own protected members, in declaration order.
#[derive(Debug)]
pub struct GerberPlotter {
    /// The `PLOTTER` base.
    pub base: PlotterState,
    /// `m_objectAttributesDictionary` (the bytes of the `std::string`).
    pub object_attributes_dictionary: Vec<u8>,
    /// `m_apertureAttribute`.
    pub aperture_attribute: i32,
    /// `workFile`.
    pub work_file: Option<OutputFileHandle>,
    /// `finalFile`.
    pub final_file: Option<OutputFileHandle>,
    /// `m_workFilename`.
    pub work_filename: WxString,
    /// `m_apertures`.
    pub apertures: Vec<Aperture>,
    /// `m_currentApertureIdx`.
    pub current_aperture_idx: i32,
    /// `m_hasApertureRoundRect`.
    pub has_aperture_round_rect: bool,
    /// `m_hasApertureRotOval`.
    pub has_aperture_rot_oval: bool,
    /// `m_hasApertureRotRect`.
    pub has_aperture_rot_rect: bool,
    /// `m_hasApertureOutline4P`.
    pub has_aperture_outline_4p: bool,
    /// `m_hasApertureChamferedRect`.
    pub has_aperture_chamfered_rect: bool,
    /// `m_gerberUnitInch`.
    pub gerber_unit_inch: bool,
    /// `m_gerberUnitFmt`.
    pub gerber_unit_fmt: i32,
    /// `m_gerberDisableApertMacros`.
    pub gerber_disable_apert_macros: bool,
    /// `m_useX2format`.
    pub use_x2_format: bool,
    /// `m_useNetAttributes`.
    pub use_net_attributes: bool,
    /// `m_am_freepoly_list`.
    pub am_freepoly_list: AperMacroFreepolyList,
}

impl GerberPlotter {
    /// `GERBER_PLOTTER()`. Deferred (`GERBER_plotter.cpp`).
    pub fn new() -> PlotResult<Self> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::GERBER_PLOTTER
        gerber_unported("GERBER_PLOTTER::GERBER_PLOTTER")
    }

    /// `static wxString GetDefaultFileExtension() { return wxString( wxT( "gbr" ) ); }`.
    pub fn get_default_file_extension() -> PlotResult<WxString> {
        ascii_text(b"gbr", "GERBER_PLOTTER::GetDefaultFileExtension")
    }

    /// `void UseX2format( bool aEnable ) { m_useX2format = aEnable; }`.
    pub fn use_x2_format(&mut self, enable: bool) {
        self.use_x2_format = enable;
    }

    /// `void UseX2NetAttributes( bool aEnable ) { m_useNetAttributes = aEnable; }`.
    pub fn use_x2_net_attributes(&mut self, enable: bool) {
        self.use_net_attributes = enable;
    }

    /// `void DisableApertMacros( bool aDisable ) { m_gerberDisableApertMacros = aDisable; }`.
    pub fn disable_apert_macros(&mut self, disable: bool) {
        self.gerber_disable_apert_macros = disable;
    }

    /// `void PlotPolyAsRegion( const SHAPE_LINE_CHAIN& aPoly, FILL_T aFill, int aWidth,
    /// GBR_METADATA* aGbrMetadata )`. Deferred.
    pub fn plot_poly_as_region(
        &mut self,
        _poly: &ShapeLineChain,
        _fill: FillT,
        _width: i32,
        _gbr_metadata: Option<&mut GbrMetadata>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::PlotPolyAsRegion
        gerber_unported("GERBER_PLOTTER::PlotPolyAsRegion")
    }

    /// `void FlashPadChamferRoundRect( ... )`. Deferred.
    #[allow(clippy::too_many_arguments)]
    pub fn flash_pad_chamfer_round_rect(
        &mut self,
        _shape_pos: Vector2I,
        _pad_size: Vector2I,
        _corner_radius: i32,
        _chamfer_ratio: f64,
        _chamfer_positions: i32,
        _pad_orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::FlashPadChamferRoundRect
        gerber_unported("GERBER_PLOTTER::FlashPadChamferRoundRect")
    }

    /// `void PlotGerberRegion( const std::vector<VECTOR2I>& aCornerList, GBR_METADATA*
    /// aGbrMetadata )`. Deferred.
    pub fn plot_gerber_region(
        &mut self,
        _corner_list: &[Vector2I],
        _gbr_metadata: Option<&mut GbrMetadata>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::PlotGerberRegion
        gerber_unported("GERBER_PLOTTER::PlotGerberRegion")
    }

    /// `void PlotGerberRegion( const SHAPE_LINE_CHAIN& aPoly, GBR_METADATA* aGbrMetadata )`.
    /// Deferred.
    pub fn plot_gerber_region_chain(
        &mut self,
        _poly: &ShapeLineChain,
        _gbr_metadata: Option<&mut GbrMetadata>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::PlotGerberRegion
        gerber_unported("GERBER_PLOTTER::PlotGerberRegion")
    }

    /// `void ClearAllAttributes()`. Deferred.
    pub fn clear_all_attributes(&mut self) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::ClearAllAttributes
        gerber_unported("GERBER_PLOTTER::ClearAllAttributes")
    }

    /// `int GetOrCreateAperture( const VECTOR2I& aSize, int aRadius, const EDA_ANGLE& aRotation,
    /// APERTURE::APERTURE_TYPE aType, int aApertureAttribute, const std::string&
    /// aCustomAttribute )`. Deferred.
    pub fn get_or_create_aperture(
        &mut self,
        _size: Vector2I,
        _radius: i32,
        _rotation: &EdaAngle,
        _aperture_type: ApertureType,
        _aperture_attribute: i32,
        _custom_attribute: &[u8],
    ) -> PlotResult<i32> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::GetOrCreateAperture
        gerber_unported("GERBER_PLOTTER::GetOrCreateAperture")
    }

    /// `int GetOrCreateAperture( const std::vector<VECTOR2I>& aCorners, ... )`. Deferred.
    pub fn get_or_create_aperture_polygon(
        &mut self,
        _corners: &[Vector2I],
        _rotation: &EdaAngle,
        _aperture_type: ApertureType,
        _aperture_attribute: i32,
        _custom_attribute: &[u8],
    ) -> PlotResult<i32> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::GetOrCreateAperture
        gerber_unported("GERBER_PLOTTER::GetOrCreateAperture")
    }

    /// Protected `void plotRoundRectAsRegion( ... )`. Deferred.
    pub fn plot_round_rect_as_region(
        &mut self,
        _rect_center: Vector2I,
        _size: Vector2I,
        _corner_radius: i32,
        _orient: &EdaAngle,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::plotRoundRectAsRegion
        gerber_unported("GERBER_PLOTTER::plotRoundRectAsRegion")
    }

    /// Protected `void plotArc( const VECTOR2I& aCenter, const EDA_ANGLE& aStartAngle, const
    /// EDA_ANGLE& aEndAngle, double aRadius, bool aPlotInRegion )`. Deferred.
    pub fn plot_arc(
        &mut self,
        _center: Vector2I,
        _start_angle: &EdaAngle,
        _end_angle: &EdaAngle,
        _radius: f64,
        _plot_in_region: bool,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::plotArc
        gerber_unported("GERBER_PLOTTER::plotArc")
    }

    /// Protected `void plotArc( const SHAPE_ARC& aArc, bool aPlotInRegion )`. Deferred.
    pub fn plot_arc_shape(&mut self, _arc: &ShapeArc, _plot_in_region: bool) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::plotArc
        gerber_unported("GERBER_PLOTTER::plotArc")
    }

    /// Protected `void selectAperture( const VECTOR2I& aSize, ... )`. Deferred.
    pub fn select_aperture(
        &mut self,
        _size: Vector2I,
        _radius: i32,
        _rotation: &EdaAngle,
        _aperture_type: ApertureType,
        _aperture_attribute: i32,
        _custom_attribute: &[u8],
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::selectAperture
        gerber_unported("GERBER_PLOTTER::selectAperture")
    }

    /// Protected `void selectAperture( const std::vector<VECTOR2I>& aCorners, ... )`. Deferred.
    pub fn select_aperture_polygon(
        &mut self,
        _corners: &[Vector2I],
        _polygon_rotation: &EdaAngle,
        _aperture_type: ApertureType,
        _aperture_attribute: i32,
        _custom_attribute: &[u8],
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::selectAperture
        gerber_unported("GERBER_PLOTTER::selectAperture")
    }

    /// Protected `void selectApertureWithAttributes( ... )`. Deferred.
    pub fn select_aperture_with_attributes(
        &mut self,
        _pos: Vector2I,
        _gbr_metadata: Option<&mut GbrMetadata>,
        _size: Vector2I,
        _radius: i32,
        _angle: &EdaAngle,
        _aperture_type: ApertureType,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::selectApertureWithAttributes
        gerber_unported("GERBER_PLOTTER::selectApertureWithAttributes")
    }

    /// Protected `void emitDcode( const VECTOR2D& pt, int dcode )`. Deferred.
    pub fn emit_dcode(&mut self, _pt: Vector2D, _dcode: i32) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::emitDcode
        gerber_unported("GERBER_PLOTTER::emitDcode")
    }

    /// Protected `void formatNetAttribute( GBR_NETLIST_METADATA* aData )`. Deferred.
    pub fn format_net_attribute(
        &mut self,
        _data: Option<&mut GbrNetlistMetadata>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::formatNetAttribute
        gerber_unported("GERBER_PLOTTER::formatNetAttribute")
    }

    /// Protected `void clearNetAttribute()`. Deferred.
    pub fn clear_net_attribute(&mut self) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::clearNetAttribute
        gerber_unported("GERBER_PLOTTER::clearNetAttribute")
    }

    /// Protected `void writeApertureList()`. Deferred.
    pub fn write_aperture_list(&mut self) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::writeApertureList
        gerber_unported("GERBER_PLOTTER::writeApertureList")
    }
}

impl Plotter for GerberPlotter {
    fn plotter(&self) -> &PlotterState {
        &self.base
    }

    fn plotter_mut(&mut self) -> &mut PlotterState {
        &mut self.base
    }

    /// `PLOT_FORMAT GetPlotterType() const override { return PLOT_FORMAT::GERBER; }`.
    fn get_plotter_type(&self) -> PlotFormat {
        PlotFormat::GERBER
    }

    fn start_plot(&mut self, _page_number: &WxString) -> PlotResult<bool> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::StartPlot
        gerber_unported("GERBER_PLOTTER::StartPlot")
    }

    fn end_plot(&mut self) -> PlotResult<bool> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::EndPlot
        gerber_unported("GERBER_PLOTTER::EndPlot")
    }

    fn set_current_line_width(&mut self, _width: i32, _data: PlotData<'_>) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::SetCurrentLineWidth
        gerber_unported("GERBER_PLOTTER::SetCurrentLineWidth")
    }

    /// `void SetDash( int aLineWidth, LINE_STYLE aLineStyle ) override {}`: RS274X has no
    /// dashing.
    fn set_dash(&mut self, _line_width: i32, _line_style: LineStyle) -> PlotResult<()> {
        Ok(())
    }

    /// `void SetColor( const COLOR4D& aColor ) override {}`: nor colours.
    fn set_color(&mut self, _color: &Color4D) -> PlotResult<()> {
        Ok(())
    }

    fn set_viewport(
        &mut self,
        _offset: Vector2I,
        _ius_per_decimil: f64,
        _scale: f64,
        _mirror: bool,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::SetViewport
        gerber_unported("GERBER_PLOTTER::SetViewport")
    }

    fn rect(
        &mut self,
        _p1: Vector2I,
        _p2: Vector2I,
        _fill: FillT,
        _width: i32,
        _corner_radius: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::Rect
        gerber_unported("GERBER_PLOTTER::Rect")
    }

    fn circle(
        &mut self,
        _pos: Vector2I,
        _diametre: i32,
        _fill: FillT,
        _width: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::Circle
        gerber_unported("GERBER_PLOTTER::Circle")
    }

    fn arc(
        &mut self,
        _center: Vector2D,
        _start_angle: &EdaAngle,
        _angle: &EdaAngle,
        _radius: f64,
        _fill: FillT,
        _width: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::Arc
        gerber_unported("GERBER_PLOTTER::Arc")
    }

    fn thick_segment(
        &mut self,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::ThickSegment
        gerber_unported("GERBER_PLOTTER::ThickSegment")
    }

    fn thick_rect(
        &mut self,
        _p1: Vector2I,
        _p2: Vector2I,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::ThickRect
        gerber_unported("GERBER_PLOTTER::ThickRect")
    }

    fn thick_circle(
        &mut self,
        _pos: Vector2I,
        _diametre: i32,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::ThickCircle
        gerber_unported("GERBER_PLOTTER::ThickCircle")
    }

    fn filled_circle(
        &mut self,
        _pos: Vector2I,
        _diametre: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::FilledCircle
        gerber_unported("GERBER_PLOTTER::FilledCircle")
    }

    fn thick_poly(
        &mut self,
        _poly: &ShapePolySet,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::ThickPoly
        gerber_unported("GERBER_PLOTTER::ThickPoly")
    }

    fn plot_poly(
        &mut self,
        _corner_list: &[Vector2I],
        _fill: FillT,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::PlotPoly
        gerber_unported("GERBER_PLOTTER::PlotPoly")
    }

    fn plot_poly_chain(
        &mut self,
        _line_chain: &ShapeLineChain,
        _fill: FillT,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::PlotPoly
        gerber_unported("GERBER_PLOTTER::PlotPoly")
    }

    fn pen_to(&mut self, _pos: Vector2I, _plume: i8) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::PenTo
        gerber_unported("GERBER_PLOTTER::PenTo")
    }

    fn text(
        &mut self,
        _pos: Vector2I,
        _color: &Color4D,
        _text: &WxString,
        _orient: &EdaAngle,
        _size: Vector2I,
        _h_justify: GrTextHAlign,
        _v_justify: GrTextVAlign,
        _pen_width: i32,
        _italic: bool,
        _bold: bool,
        _multiline_allowed: bool,
        _font: Option<&dyn Font>,
        _font_metrics: &Metrics,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::Text
        gerber_unported("GERBER_PLOTTER::Text")
    }

    fn plot_text(
        &mut self,
        _pos: Vector2I,
        _color: &Color4D,
        _text: &WxString,
        _attributes: &TextAttributes,
        _font: Option<&dyn Font>,
        _font_metrics: &Metrics,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::PlotText
        gerber_unported("GERBER_PLOTTER::PlotText")
    }

    fn flash_pad_circle(
        &mut self,
        _pad_pos: Vector2I,
        _diameter: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::FlashPadCircle
        gerber_unported("GERBER_PLOTTER::FlashPadCircle")
    }

    fn flash_pad_oval(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _pad_orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::FlashPadOval
        gerber_unported("GERBER_PLOTTER::FlashPadOval")
    }

    fn flash_pad_rect(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _pad_orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::FlashPadRect
        gerber_unported("GERBER_PLOTTER::FlashPadRect")
    }

    fn flash_pad_round_rect(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _corner_radius: i32,
        _orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::FlashPadRoundRect
        gerber_unported("GERBER_PLOTTER::FlashPadRoundRect")
    }

    fn flash_pad_custom(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _pad_orient: &EdaAngle,
        _polygons: Option<&mut ShapePolySet>,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::FlashPadCustom
        gerber_unported("GERBER_PLOTTER::FlashPadCustom")
    }

    fn flash_pad_trapez(
        &mut self,
        _pad_pos: Vector2I,
        _corners: &[Vector2I; 4],
        _pad_orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::FlashPadTrapez
        gerber_unported("GERBER_PLOTTER::FlashPadTrapez")
    }

    fn flash_regular_polygon(
        &mut self,
        _shape_pos: Vector2I,
        _diameter: i32,
        _corner_count: i32,
        _orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::FlashRegularPolygon
        gerber_unported("GERBER_PLOTTER::FlashRegularPolygon")
    }

    fn set_layer_polarity(&mut self, _positive: bool) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::SetLayerPolarity
        gerber_unported("GERBER_PLOTTER::SetLayerPolarity")
    }

    fn set_gerber_coordinates_format(
        &mut self,
        _resolution: i32,
        _use_inches: bool,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::SetGerberCoordinatesFormat
        gerber_unported("GERBER_PLOTTER::SetGerberCoordinatesFormat")
    }

    fn start_block(&mut self, _data: PlotData<'_>) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::StartBlock
        gerber_unported("GERBER_PLOTTER::StartBlock")
    }

    fn end_block(&mut self, _data: PlotData<'_>) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::EndBlock
        gerber_unported("GERBER_PLOTTER::EndBlock")
    }

    fn thick_arc(
        &mut self,
        _centre: Vector2D,
        _start_angle: &EdaAngle,
        _angle: &EdaAngle,
        _radius: f64,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p003): GERBER_PLOTTER::ThickArc
        gerber_unported("GERBER_PLOTTER::ThickArc")
    }
}
