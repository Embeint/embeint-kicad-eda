// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/plotters/plotter_dxf.h`: `DXF_COLOR_T` and `DXF_PLOTTER`.
//!
//! # Ported bodies
//!
//! The header's inline bodies: the constructor body ([`DxfPlotter::new`], which defers before it
//! completes, see below), `GetPlotterType`, `GetDefaultFileExtension`, `SetTextMode`,
//! `SetCurrentLineWidth`, `GetUnits`, `GetUnitScaling`, `GetMeasurementDirective`, `GetInsUnits`,
//! the in-class default of `m_handle` and the enumerator values of `DXF_COLOR_T`.
//!
//! # Deferrals
//!
//! The constructor first constructs the `PLOTTER` base ([`PlotterState::new`], unit
//! [`crate::PLOTTER_CPP_UNIT`]), then reads `COLOR4D::BLACK` (out-of-line in `color4d.cpp`, the
//! accepted [`Color4D::black`] of unit `common.gal.application.ui.p001`) and calls `SetUnits`. Everything defined in
//! `common/plotters/DXF_plotter.cpp` returns [`PlotError::Unported`] naming
//! [`crate::DXF_PLOTTER_CPP_UNIT`] (`PlotText` and `plotOneLineOfText`:
//! [`crate::DXF_PLOTTER_TEXT_UNIT`]).

use alloc::vec::Vec;

use kicad_common::layer_ids::PcbLayerId;
use kicad_font::font::Font;
use kicad_gal::Color4D;
use kicad_map_helpers::wx_string::WxString;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::vector::{Vector2D, Vector2I};

use kicad_math::shape_poly_set::ShapePolySet;

use crate::deferred::{Metrics, TextAttributes};
use crate::plotter::{
    DxfLayerOutputMode, DxfUnits, FillT, GrTextHAlign, GrTextVAlign, LineStyle, PlotData,
    PlotFormat, PlotTextMode, Plotter, PlotterState,
};
use crate::{
    ascii_text, unported, PlotError, PlotResult, DXF_PLOTTER_CPP_UNIT, DXF_PLOTTER_TEXT_UNIT,
};

/// The names of `enum class DXF_COLOR_T`'s enumerators, by value (`BLACK = 0`, each next one
/// more, `NBCOLORS` last).
pub const DXF_COLOR_NAMES: [&str; 250] = [
    "BLACK",
    "RED",
    "YELLOW",
    "GREEN",
    "CYAN",
    "BLUE",
    "MAGENTA",
    "WHITE",
    "BROWN",
    "ORANGE",
    "LIGHTRED",
    "LIGHTYELLOW",
    "LIGHTGREEN",
    "LIGHTCYAN",
    "LIGHTBLUE",
    "LIGHTMAGENTA",
    "LIGHTORANGE",
    "LIGHTGRAY",
    "DARKRED",
    "DARKYELLOW",
    "DARKGREEN",
    "DARKCYAN",
    "DARKBLUE",
    "DARKMAGENTA",
    "DARKBROWN",
    "DARKORANGE",
    "DARKGRAY",
    "PURERED",
    "PUREYELLOW",
    "PUREGREEN",
    "PURECYAN",
    "PUREBLUE",
    "PUREMAGENTA",
    "PUREORANGE",
    "PUREGRAY",
    "REDONE",
    "REDTWO",
    "REDTHREE",
    "REDFOUR",
    "REDFIVE",
    "REDSIX",
    "ORANGEONE",
    "ORANGETWO",
    "ORANGETHREE",
    "ORANGEFOUR",
    "ORANGEFIVE",
    "REDSEVEN",
    "REDEIGHT",
    "ORANGESIX",
    "REDNINE",
    "ORANGESEVEN",
    "ORANGEEIGHT",
    "ORANGENINE",
    "ORANGETEN",
    "ORANGEELEVEN",
    "ORANGETWELVE",
    "ORANGETHIRTEEN",
    "ORANGEFOURTEEN",
    "YELLOWONE",
    "YELLOWTWO",
    "YELLOWTHREE",
    "YELLOWFOUR",
    "YELLOWFIVE",
    "YELLOWSIX",
    "YELLOWSEVEN",
    "YELLOWEIGHT",
    "YELLOWNINE",
    "YELLOWTEN",
    "YELLOWELEVEN",
    "YELLOWTWELVE",
    "YELLOWTHIRTEEN",
    "YELLOWFOURTEEN",
    "GREENONE",
    "GREENTWO",
    "GREENTHREE",
    "GREENFOUR",
    "GREENFIVE",
    "GREENSIX",
    "GREENSEVEN",
    "GREENEIGHT",
    "GREENNINE",
    "GREENTEN",
    "GREENELEVEN",
    "GREENTWELVE",
    "GREENTHIRTEEN",
    "GREENFOURTEEN",
    "GREENFIFTEEN",
    "GREENSIXTEEN",
    "GREENSEVENTEEN",
    "GREENEIGHTEEN",
    "GREENNINETEEN",
    "GREENTWENTY",
    "GREENTWENTYONE",
    "GREENTWENTYTWO",
    "GREENTWENTYTHREE",
    "GREENTWENTYFOUR",
    "GREENTWENTYFIVE",
    "GREENTWENTYSIX",
    "GREENTWENTYSEVEN",
    "GREENTWENTYEIGHT",
    "GREENTWENTYNINE",
    "GREENTHIRTY",
    "GREENTHIRTYONE",
    "GREENTHIRTYTWO",
    "GREENTHIRTYTHREE",
    "GREENTHIRTYFOUR",
    "GREENTHIRTYFIVE",
    "GREENTHIRTYSIX",
    "GREENTHIRTYSEVEN",
    "GREENTHIRTYEIGHT",
    "GREENTHIRTYNINE",
    "GREENFORTY",
    "GREENFORTYONE",
    "GREENFORTYTWO",
    "GREENFORTYTHREE",
    "GREENFORTYFOUR",
    "GREENFORTYFIVE",
    "GREENFORTYSIX",
    "GREENFORTYSEVEN",
    "GREENFORTYEIGHT",
    "GREENFORTYNINE",
    "GREENFIFTY",
    "GREENFIFTYONE",
    "GREENFIFTYTWO",
    "GREENFIFTYTHREE",
    "GREENFIFTYFOUR",
    "GREENFIFTYFIVE",
    "GREENFIFTYSIX",
    "GREENFIFTYSEVEN",
    "GREENFIFTYEIGHT",
    "GREENFIFTYNINE",
    "GREENSIXTY",
    "GREENSIXTYONE",
    "GREENSIXTYTWO",
    "GREENSIXTYTHREE",
    "GREENSIXTYFOUR",
    "GREENSIXTYFIVE",
    "CYANONE",
    "CYANTWO",
    "CYANTHREE",
    "CYANFOUR",
    "CYANFIVE",
    "CYANSIX",
    "CYANSEVEN",
    "BLUEONE",
    "BLUETWO",
    "BLUETHREE",
    "BLUEFOUR",
    "BLUEFIVE",
    "BLUESIX",
    "BLUESEVEN",
    "BLUEEIGHT",
    "BLUENINE",
    "BLUETEN",
    "BLUEELEVEN",
    "BLUETWELVE",
    "BLUETHIRTEEN",
    "BLUEFOURTEEN",
    "BLUEFIFTEEN",
    "BLUESIXTEEN",
    "BLUESEVENTEEN",
    "BLUEEIGHTEEN",
    "BLUENINETEEN",
    "BLUETWENTY",
    "BLUETWENTYONE",
    "BLUETWENTYTWO",
    "BLUETWENTYTHREE",
    "BLUETWENTYFOUR",
    "BLUETWENTYFIVE",
    "BLUETWENTYSIX",
    "BLUETWENTYSEVEN",
    "BLUETWENTYEIGHT",
    "BLUETWENTYNINE",
    "BLUETHIRTY",
    "BLUETHIRTYONE",
    "BLUETHIRTYTWO",
    "BLUETHIRTYETHREE",
    "BLUETHIRTYFOUR",
    "VIOLETONE",
    "VIOLETTWO",
    "VIOLETTHREE",
    "VIOLETFOUR",
    "VIOLETFIVE",
    "VIOLETSIX",
    "VIOLETSEVEN",
    "VIOLETEIGHT",
    "VIOLETNINE",
    "VIOLETTEN",
    "VIOLETELEVEN",
    "VIOLETTWELVE",
    "VIOLETTHIRTEEN",
    "VIOLETFOURTEEN",
    "VIOLETFIFTEEN",
    "VIOLETSIXTEEN",
    "VIOLETSEVENTEEN",
    "VIOLETEIGHTEEN",
    "VIOLETNINETEEN",
    "VIOLETTWENTY",
    "VIOLETTWENTYONE",
    "VIOLETTWENTYTWO",
    "VIOLETTWENTYTHREE",
    "VIOLETTWENTYFOUR",
    "VIOLETTWENTYFIVE",
    "VIOLETTWENTYSIX",
    "VIOLETTWENTYSEVEN",
    "VIOLETTWENTYEIGHT",
    "VIOLETTWENTYNINE",
    "VIOLETTHIRTY",
    "MAGENTAONE",
    "MAGENTATWO",
    "MAGENTATHREE",
    "MAGENTAFOUR",
    "MAGENTAFIVE",
    "MAGENTASIX",
    "MAGENTASEVEN",
    "MAGENTAEIGHT",
    "MAGENTANINE",
    "MAGENTATEN",
    "MAGENTAELEVEN",
    "MAGENTATWELVE",
    "MAGENTATHIRTEEN",
    "MAGENTAFOURTEEN",
    "REDTEN",
    "REDELEVEN",
    "VIOLETTHIRTYONE",
    "REDTWELVE",
    "REDTHIRTEEN",
    "REDFOURTEEN",
    "REDFIFTEEN",
    "REDSIXTEEN",
    "REDSEVENTEEN",
    "REDEIGHTEEN",
    "REDNINETEEN",
    "REDTWENTY",
    "REDTWENTYONE",
    "REDTWENTYTWO",
    "REDTWENTYTHREE",
    "REDTWENTYFOUR",
    "REDTWENTYFIVE",
    "REDTWENTYSIX",
    "REDTWENTYSEVEN",
    "REDTWENTYEIGHT",
    "REDTWENTYNINE",
    "REDTHIRTY",
    "REDTHIRTYONE",
    "GRAYONE",
    "GRAYTWO",
    "GRAYTHREE",
    "GRAYFOUR",
    "NBCOLORS",
];

/// `enum class DXF_COLOR_T` (fixed underlying type `int`: every `int` is a value). The named
/// values are the indices of [`DXF_COLOR_NAMES`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DxfColor(pub i32);

impl DxfColor {
    /// `BLACK`, the first enumerator.
    pub const BLACK: Self = Self(0);
    /// `NBCOLORS`, the number of colors.
    pub const NBCOLORS: Self = Self(249);
}

/// `DXF_PLOTTER::DXF_LAYOUT`: the layout bookkeeping carried from `StartPlot` to `EndPlot`.
/// `std::string`s are their bytes.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DxfLayout {
    /// `name` ("Model", "Layout1", "Layout2").
    pub name: Vec<u8>,
    /// `blockName`.
    pub block_name: Vec<u8>,
    /// `blockRecordHandle`.
    pub block_record_handle: Vec<u8>,
    /// `layoutHandle`.
    pub layout_handle: Vec<u8>,
    /// `isPaperSpace`.
    pub is_paper_space: bool,
}

/// `DXF_PLOTTER`: the base members and its own protected members, in declaration order.
#[derive(Debug)]
pub struct DxfPlotter {
    /// The `PLOTTER` base.
    pub base: PlotterState,
    /// `m_textAsLines`.
    pub text_as_lines: bool,
    /// `m_currentColor`.
    pub current_color: Color4D,
    /// `m_currentLineType`.
    pub current_line_type: LineStyle,
    /// `m_plotUnits`.
    pub plot_units: DxfUnits,
    /// `m_unitScalingFactor`.
    pub unit_scaling_factor: f64,
    /// `m_measurementDirective`.
    pub measurement_directive: u32,
    /// `m_insUnits`.
    pub ins_units: u32,
    /// `m_handle` (in-class default 0; zero is reserved by the DXF specification).
    pub handle: u64,
    /// `m_modelSpaceHandle`.
    pub model_space_handle: Vec<u8>,
    /// `m_dxfLayouts`.
    pub dxf_layouts: Vec<DxfLayout>,
    /// `m_namedObjectDictHandle`.
    pub named_object_dict_handle: Vec<u8>,
    /// `m_layoutDictHandle`.
    pub layout_dict_handle: Vec<u8>,
    /// `m_plotStyleNameDictHandle`.
    pub plot_style_name_dict_handle: Vec<u8>,
    /// `m_plotStyleNormalHandle`.
    pub plot_style_normal_handle: Vec<u8>,
}

impl DxfPlotter {
    /// `DXF_PLOTTER()`: the `PLOTTER()` base, then the member initialisers and the body
    /// ([`DxfPlotter::construct`]). The base constructor is deferred, so this defers there.
    pub fn new() -> PlotResult<Self> {
        let base = PlotterState::new(None)?;
        Self::construct(base)
    }

    /// The rest of `DXF_PLOTTER()` once the base is constructed: `m_textAsLines( false )` and the
    /// in-class defaults, then the body `m_textAsLines = true; m_currentColor = COLOR4D::BLACK;
    /// m_currentLineType = LINE_STYLE::SOLID; SetUnits( DXF_UNITS::INCH );`. `SetUnits` is
    /// deferred, so this defers there.
    pub fn construct(base: PlotterState) -> PlotResult<Self> {
        let mut plotter = Self {
            base,
            text_as_lines: false,
            current_color: Color4D::new(),
            // Indeterminate until the body assigns it.
            current_line_type: LineStyle::SOLID,
            // Indeterminate until SetUnits assigns them.
            plot_units: DxfUnits::INCH,
            unit_scaling_factor: 0.0,
            measurement_directive: 0,
            ins_units: 0,
            handle: 0,
            model_space_handle: Vec::new(),
            dxf_layouts: Vec::new(),
            named_object_dict_handle: Vec::new(),
            layout_dict_handle: Vec::new(),
            plot_style_name_dict_handle: Vec::new(),
            plot_style_normal_handle: Vec::new(),
        };
        plotter.text_as_lines = true;
        plotter.current_color = Color4D::black();
        plotter.current_line_type = LineStyle::SOLID;
        plotter.set_units(DxfUnits::INCH)?;
        Ok(plotter)
    }

    /// `static wxString GetDefaultFileExtension() { return wxString( wxT( "dxf" ) ); }`.
    pub fn get_default_file_extension() -> PlotResult<WxString> {
        ascii_text(b"dxf", "DXF_PLOTTER::GetDefaultFileExtension")
    }

    /// `void SetUnits( DXF_UNITS aUnit )`. Deferred (`DXF_plotter.cpp`).
    pub fn set_units(&mut self, _unit: DxfUnits) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::SetUnits
        unported("DXF_PLOTTER::SetUnits", DXF_PLOTTER_CPP_UNIT)
    }

    /// `DXF_UNITS GetUnits() const { return m_plotUnits; }`.
    pub fn get_units(&self) -> DxfUnits {
        self.plot_units
    }

    /// `double GetUnitScaling() const { return m_unitScalingFactor; }`.
    pub fn get_unit_scaling(&self) -> f64 {
        self.unit_scaling_factor
    }

    /// `unsigned int GetMeasurementDirective() const { return m_measurementDirective; }`.
    pub fn get_measurement_directive(&self) -> u32 {
        self.measurement_directive
    }

    /// `unsigned int GetInsUnits() const { return m_insUnits; }`.
    pub fn get_ins_units(&self) -> u32 {
        self.ins_units
    }

    /// `int FindNearestLegacyColor( int aR, int aG, int aB )`. Deferred (`DXF_plotter.cpp`).
    pub fn find_nearest_legacy_color(&mut self, _r: i32, _g: i32, _b: i32) -> PlotResult<i32> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::FindNearestLegacyColor
        unported("DXF_PLOTTER::FindNearestLegacyColor", DXF_PLOTTER_CPP_UNIT)
    }

    /// `wxString GetCurrentLayerName( DXF_LAYER_OUTPUT_MODE aMode, std::optional<PCB_LAYER_ID>
    /// aLayerId = std::nullopt )`. Deferred (`DXF_plotter.cpp`).
    pub fn get_current_layer_name(
        &mut self,
        _mode: DxfLayerOutputMode,
        _layer_id: Option<PcbLayerId>,
    ) -> PlotResult<WxString> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::GetCurrentLayerName
        unported("DXF_PLOTTER::GetCurrentLayerName", DXF_PLOTTER_CPP_UNIT)
    }

    /// Protected `void plotOneLineOfText( ... )`. Deferred (`DXF_plotter.cpp`).
    pub fn plot_one_line_of_text(
        &mut self,
        _pos: Vector2I,
        _color: &Color4D,
        _text: &WxString,
        _attrs: &TextAttributes,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p002): DXF_PLOTTER::plotOneLineOfText
        unported("DXF_PLOTTER::plotOneLineOfText", DXF_PLOTTER_TEXT_UNIT)
    }

    /// Protected `std::string nextHandle()`. Deferred (`DXF_plotter.cpp`).
    pub fn next_handle(&mut self) -> PlotResult<Vec<u8>> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::nextHandle
        unported("DXF_PLOTTER::nextHandle", DXF_PLOTTER_CPP_UNIT)
    }

    /// Protected `std::string emitEntityHandle( const char* aEntityType, const char* aSubclass,
    /// const std::string& aLayerName, const std::string& aOwner = "" )`. Deferred.
    pub fn emit_entity_handle(
        &mut self,
        _entity_type: &[u8],
        _subclass: Option<&[u8]>,
        _layer_name: &[u8],
        _owner: &[u8],
    ) -> PlotResult<Vec<u8>> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::emitEntityHandle
        unported("DXF_PLOTTER::emitEntityHandle", DXF_PLOTTER_CPP_UNIT)
    }

    /// Protected `void writeObjectsSection()`. Deferred.
    pub fn write_objects_section(&mut self) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::writeObjectsSection
        unported("DXF_PLOTTER::writeObjectsSection", DXF_PLOTTER_CPP_UNIT)
    }

    /// Protected `std::string emitSymbolTableHeader( const char* aTableName, int aCount )`.
    /// Deferred.
    pub fn emit_symbol_table_header(
        &mut self,
        _table_name: &[u8],
        _count: i32,
    ) -> PlotResult<Vec<u8>> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::emitSymbolTableHeader
        unported("DXF_PLOTTER::emitSymbolTableHeader", DXF_PLOTTER_CPP_UNIT)
    }
}

/// A deferral of a `DXF_plotter.cpp` override.
fn dxf_unported<T>(upstream: &'static str) -> PlotResult<T> {
    Err(PlotError::Unported {
        upstream,
        unit: DXF_PLOTTER_CPP_UNIT,
    })
}

impl Plotter for DxfPlotter {
    fn plotter(&self) -> &PlotterState {
        &self.base
    }

    fn plotter_mut(&mut self) -> &mut PlotterState {
        &mut self.base
    }

    /// `PLOT_FORMAT GetPlotterType() const override { return PLOT_FORMAT::DXF; }`.
    fn get_plotter_type(&self) -> PlotFormat {
        PlotFormat::DXF
    }

    /// `void SetTextMode( PLOT_TEXT_MODE mode ) override`: DXF handles NATIVE text by emitting
    /// TEXT entities; DEFAULT keeps the current mode.
    fn set_text_mode(&mut self, mode: PlotTextMode) -> PlotResult<()> {
        if mode != PlotTextMode::DEFAULT {
            self.text_as_lines = mode != PlotTextMode::NATIVE;
        }
        Ok(())
    }

    fn start_plot(&mut self, _page_number: &WxString) -> PlotResult<bool> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::StartPlot
        dxf_unported("DXF_PLOTTER::StartPlot")
    }

    fn end_plot(&mut self) -> PlotResult<bool> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::EndPlot
        dxf_unported("DXF_PLOTTER::EndPlot")
    }

    /// `void SetCurrentLineWidth( int width, void* aData = nullptr ) override {
    /// m_currentPenWidth = 0; }`: no thick primitives, so no line width.
    fn set_current_line_width(&mut self, _width: i32, _data: PlotData<'_>) -> PlotResult<()> {
        self.base.current_pen_width = 0;
        Ok(())
    }

    fn set_dash(&mut self, _line_width: i32, _line_style: LineStyle) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::SetDash
        dxf_unported("DXF_PLOTTER::SetDash")
    }

    fn set_color(&mut self, _color: &Color4D) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::SetColor
        dxf_unported("DXF_PLOTTER::SetColor")
    }

    fn set_viewport(
        &mut self,
        _offset: Vector2I,
        _ius_per_decimil: f64,
        _scale: f64,
        _mirror: bool,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::SetViewport
        dxf_unported("DXF_PLOTTER::SetViewport")
    }

    fn rect(
        &mut self,
        _p1: Vector2I,
        _p2: Vector2I,
        _fill: FillT,
        _width: i32,
        _corner_radius: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::Rect
        dxf_unported("DXF_PLOTTER::Rect")
    }

    fn circle(
        &mut self,
        _pos: Vector2I,
        _diametre: i32,
        _fill: FillT,
        _width: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::Circle
        dxf_unported("DXF_PLOTTER::Circle")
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
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::Arc
        dxf_unported("DXF_PLOTTER::Arc")
    }

    fn plot_poly(
        &mut self,
        _corner_list: &[Vector2I],
        _fill: FillT,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::PlotPoly
        dxf_unported("DXF_PLOTTER::PlotPoly")
    }

    fn plot_poly_chain(
        &mut self,
        _line_chain: &ShapeLineChain,
        _fill: FillT,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::PlotPoly
        dxf_unported("DXF_PLOTTER::PlotPoly")
    }

    fn thick_segment(
        &mut self,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::ThickSegment
        dxf_unported("DXF_PLOTTER::ThickSegment")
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
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::ThickArc
        dxf_unported("DXF_PLOTTER::ThickArc")
    }

    fn thick_rect(
        &mut self,
        _p1: Vector2I,
        _p2: Vector2I,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::ThickRect
        dxf_unported("DXF_PLOTTER::ThickRect")
    }

    fn thick_circle(
        &mut self,
        _pos: Vector2I,
        _diametre: i32,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::ThickCircle
        dxf_unported("DXF_PLOTTER::ThickCircle")
    }

    fn filled_circle(
        &mut self,
        _pos: Vector2I,
        _diametre: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::FilledCircle
        dxf_unported("DXF_PLOTTER::FilledCircle")
    }

    fn thick_poly(
        &mut self,
        _poly: &ShapePolySet,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::ThickPoly
        dxf_unported("DXF_PLOTTER::ThickPoly")
    }

    fn pen_to(&mut self, _pos: Vector2I, _plume: i8) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::PenTo
        dxf_unported("DXF_PLOTTER::PenTo")
    }

    fn flash_pad_circle(
        &mut self,
        _pad_pos: Vector2I,
        _diameter: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::FlashPadCircle
        dxf_unported("DXF_PLOTTER::FlashPadCircle")
    }

    fn flash_pad_oval(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _pad_orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::FlashPadOval
        dxf_unported("DXF_PLOTTER::FlashPadOval")
    }

    fn flash_pad_rect(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _pad_orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::FlashPadRect
        dxf_unported("DXF_PLOTTER::FlashPadRect")
    }

    fn flash_pad_round_rect(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _corner_radius: i32,
        _orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::FlashPadRoundRect
        dxf_unported("DXF_PLOTTER::FlashPadRoundRect")
    }

    fn flash_pad_custom(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _pad_orient: &EdaAngle,
        _polygons: Option<&mut ShapePolySet>,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::FlashPadCustom
        dxf_unported("DXF_PLOTTER::FlashPadCustom")
    }

    fn flash_pad_trapez(
        &mut self,
        _pad_pos: Vector2I,
        _corners: &[Vector2I; 4],
        _pad_orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::FlashPadTrapez
        dxf_unported("DXF_PLOTTER::FlashPadTrapez")
    }

    fn flash_regular_polygon(
        &mut self,
        _shape_pos: Vector2I,
        _diameter: i32,
        _corner_count: i32,
        _orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::FlashRegularPolygon
        dxf_unported("DXF_PLOTTER::FlashRegularPolygon")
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
        // UNPORTED(common.plotters.application.ui.p001): DXF_PLOTTER::Text
        dxf_unported("DXF_PLOTTER::Text")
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
        // UNPORTED(common.plotters.application.ui.p002): DXF_PLOTTER::PlotText
        unported("DXF_PLOTTER::PlotText", DXF_PLOTTER_TEXT_UNIT)
    }
}
