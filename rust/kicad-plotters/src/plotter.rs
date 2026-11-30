// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/plotters/plotter.h`: the plot enumerations, `PLOT_PARAMS`, and the `PLOTTER` base as
//! the object-safe [`Plotter`] trait over [`PlotterState`], with the non-virtual members in
//! [`PlotterExt`].
//!
//! # Ported bodies
//!
//! Every inline body of the header: `PLOT_PARAMS::GetDXFPlotMode` (with its `wxFAIL`) and
//! `GetTextMode`; `PLOTTER`'s virtual defaults `SetNegative`, `SetColorMode`, `SetPageSettings`,
//! `GetCurrentLineWidth`, `SetCreator`, `SetTitle`, `SetAuthor`, `SetSubject`, `HyperlinkBox`,
//! `HyperlinkMenu`, `Bookmark`, `SetLayerPolarity`, `SetTextMode`,
//! `SetGerberCoordinatesFormat`, `SetSvgCoordinatesFormat`, `SetPlotBBox`, `StartBlock` and
//! `EndBlock`; and the non-virtual `GetColorMode`, `SetRenderSettings`, `RenderSettings`,
//! `PageSettings`, `SetPlotMirrored`, `GetPlotMirrored`, `AddLineToHeader`,
//! `ClearHeaderLinesList`, `SetLayersToExport`, `GetLayer`, `SetLayer`, `MarkFootprintPlotted`,
//! `WasFootprintPlotted`, `ClearPlottedFootprints`, `GetIUsPerDecimil`, `GetPlotterArcLowDef`,
//! `GetPlotterArcHighDef`, `MoveTo`, `LineTo`, `FinishTo`, `PenFinish`,
//! `GetPlotOffsetUserUnits` and `GetPlotScale`; the static constants.
//!
//! # Deferrals
//!
//! Out-of-line in `common/plotters/plotter.cpp` ([`crate::PLOTTER_CPP_UNIT`]): the constructor
//! ([`PlotterState::new`]) and destructor, `OpenFile`, both `Arc`, `BezierCurve`,
//! `PlotPoly( const SHAPE_LINE_CHAIN& ... )`, `PlotImage`, `ThickSegment`, both `ThickArc`,
//! `ThickRect`, `ThickCircle`, `FilledCircle`, `ThickOval`, `ThickPoly`, `Text`, `PlotText`,
//! `Marker`, `polyArc`, the seven marker helpers, `userToDeviceCoordinates`, both
//! `userToDeviceSize`, `GetDotMarkLenIU`, `GetDashMarkLenIU` and `GetDashGapLenIU`. In
//! `common_plot_functions.cpp` ([`crate::COMMON_PLOT_FUNCTIONS_UNIT`]): `PlotDrawingSheet` and
//! `GetDefaultPlotExtension`.

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::any::Any;

use kicad_common::layer_ids::PcbLayerId;
use kicad_font::font::Font;
use kicad_gal::Color4D;
use kicad_map_helpers::wx_string::WxString;
use kicad_math::box2::Box2I;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::vector::{Vector2D, Vector2I};

use kicad_math::shape_poly_set::ShapePolySet;

use crate::deferred::{EdaShape, Metrics, TextAttributes, TitleBlock, WxImage};
use crate::page_info::PageInfo;
use crate::{
    clone_text, unported, PlotError, PlotResult, COMMON_PLOT_FUNCTIONS_UNIT, PLOTTER_CPP_UNIT,
    UNIT, WX_ON_ASSERT,
};

// ---------------------------------------------------------------------------------------------
// Enumerations.

/// `enum class DXF_UNITS` (fixed underlying type `int`: every `int` is a value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DxfUnits(pub i32);

impl DxfUnits {
    pub const INCH: Self = Self(0);
    pub const MM: Self = Self(1);
}

/// `enum class PLOT_FORMAT` (fixed underlying type `int`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlotFormat(pub i32);

impl PlotFormat {
    pub const UNDEFINED: Self = Self(-1);
    pub const FIRST_FORMAT: Self = Self(0);
    pub const HPGL: Self = Self(0);
    pub const GERBER: Self = Self(1);
    pub const POST: Self = Self(2);
    pub const DXF: Self = Self(3);
    pub const PDF: Self = Self(4);
    pub const SVG: Self = Self(5);
    pub const PNG: Self = Self(6);
    pub const LAST_FORMAT: Self = Self(6);
}

/// `enum DXF_OUTLINE_MODE`: unscoped without a fixed underlying type, enumerators 0 and 1, so
/// those are its only values ([dcl.enum]/8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DxfOutlineMode {
    /// `SKETCH`: draw segment outlines only.
    Sketch = 0,
    /// `FILLED`: solid segments.
    Filled = 1,
}

/// `enum class PLOT_TEXT_MODE` (fixed underlying type `int`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlotTextMode(pub i32);

impl PlotTextMode {
    pub const STROKE: Self = Self(0);
    pub const NATIVE: Self = Self(1);
    pub const PHANTOM: Self = Self(2);
    pub const DEFAULT: Self = Self(3);
}

/// `enum class DXF_LAYER_OUTPUT_MODE` (fixed underlying type `int`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DxfLayerOutputMode(pub i32);

impl DxfLayerOutputMode {
    pub const LAYER_NAME: Self = Self(0);
    pub const LAYER_COLOR_NAME: Self = Self(1);
    pub const CURRENT_LAYER_NAME: Self = Self(2);
    pub const CURRENT_LAYER_COLOR_NAME: Self = Self(3);
}

/// Minimum co-port of `enum class LINE_STYLE` (`include/stroke_params.h`, unit
/// `include.application.thin.replacement.p004`): fixed underlying type `int`, so every `int` is a
/// value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineStyle(pub i32);

impl LineStyle {
    pub const DEFAULT: Self = Self(-1);
    pub const SOLID: Self = Self(0);
    pub const FIRST_TYPE: Self = Self(0);
    pub const DASH: Self = Self(1);
    pub const DOT: Self = Self(2);
    pub const DASHDOT: Self = Self(3);
    pub const DASHDOTDOT: Self = Self(4);
    pub const LAST_TYPE: Self = Self(4);
}

/// Minimum co-port of `enum class FILL_T : int` (`include/eda_fill.h`, unit
/// `include.application.pure.p002`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FillT(pub i32);

impl FillT {
    pub const NO_FILL: Self = Self(1);
    pub const FILLED_SHAPE: Self = Self(2);
    pub const FILLED_WITH_BG_BODYCOLOR: Self = Self(3);
    pub const FILLED_WITH_COLOR: Self = Self(4);
    pub const HATCH: Self = Self(5);
    pub const REVERSE_HATCH: Self = Self(6);
    pub const CROSS_HATCH: Self = Self(7);
}

/// `GR_TEXT_H_ALIGN_T` (`include/font/text_attributes.h`) as its value, for `PLOTTER::Text`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrTextHAlign(pub i32);

/// `GR_TEXT_V_ALIGN_T` (`include/font/text_attributes.h`) as its value, for `PLOTTER::Text`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrTextVAlign(pub i32);

// ---------------------------------------------------------------------------------------------
// Host handles and auxiliary data.

/// A `FILE*` the host opened (`PLOTTER::m_outputFile`, `GERBER_PLOTTER::workFile`/`finalFile`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutputFileHandle(pub u64);

/// A `RENDER_SETTINGS*`: the plotter stores it and never owns it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderSettingsHandle(pub u64);

/// A `const PROJECT*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProjectHandle(pub u64);

/// A `const FOOTPRINT*`, compared by identity. `std::set<const FOOTPRINT*>` orders by address;
/// handles order by value, which the host assigns in address order. The order is not observable
/// through any header body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FootprintHandle(pub u64);

/// The `void* aData` auxiliary argument (mainly Gerber attributes): an optional object the
/// overriding plotter downcasts. `None` is `nullptr`.
pub type PlotData<'a> = Option<&'a mut dyn Any>;

// ---------------------------------------------------------------------------------------------
// wxFAIL.

/// The arguments of one `wxOnAssert` call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WxAssert {
    /// `__LINE__` in the pinned header.
    pub line: u32,
    /// `__WXFUNCTION__` (GCC's `__FUNCTION__`: the unqualified member name).
    pub function: &'static str,
    /// `#cond`.
    pub condition: &'static str,
    /// The message (`wxFAIL` passes a null `const char*`, an empty `wxString`).
    pub message: &'static str,
}

/// `wxFAIL` in `PLOT_PARAMS::GetDXFPlotMode` (`plotter.h:111`): `wxFAIL_MSG( (const char*) NULL )`,
/// `wxFAIL_COND_MSG( "Assert failure", msg )`, whose `#cond` quotes the literal.
pub const ASSERT_GET_DXF_PLOT_MODE: WxAssert = WxAssert {
    line: 111,
    function: "GetDXFPlotMode",
    condition: "\"Assert failure\"",
    message: "",
};

/// The host's `wxOnAssert` (called only when wxWidgets has an assertion handler): `Ok` when it
/// returns without requesting `wxTrap()`, an error to stop the body there.
pub type OnAssert<'a> = dyn FnMut(&WxAssert) -> PlotResult<()> + 'a;

/// The production `wxOnAssert`: deferred. No unit ports the wx assertion handler; the call is
/// reached from this unit's own body, so the deferral names this unit.
pub fn deferred_assert(_assert: &WxAssert) -> PlotResult<()> {
    // UNPORTED(include.plotters.application.ui.p001): wxOnAssert
    unported(WX_ON_ASSERT, UNIT)
}

// ---------------------------------------------------------------------------------------------
// PLOT_PARAMS.

/// `PLOT_PARAMS`: the plot options a plotter reads. Implementors (later `PCB_PLOT_PARAMS`)
/// override the methods; the provided bodies are the header defaults.
pub trait PlotParams {
    /// `virtual DXF_OUTLINE_MODE GetDXFPlotMode() const { wxFAIL; return FILLED; }`. The
    /// `wxFAIL` reaches `on_assert` (see [`OnAssert`]); `Ok` continues to the return.
    fn get_dxf_plot_mode(&self, on_assert: &mut OnAssert<'_>) -> PlotResult<DxfOutlineMode> {
        on_assert(&ASSERT_GET_DXF_PLOT_MODE)?;
        Ok(DxfOutlineMode::Filled)
    }

    /// `virtual PLOT_TEXT_MODE GetTextMode() const { return PLOT_TEXT_MODE::DEFAULT; }`.
    fn get_text_mode(&self) -> PlotTextMode {
        PlotTextMode::DEFAULT
    }
}

/// A `PLOT_PARAMS` with every default (the class is concrete in C++).
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultPlotParams;

impl PlotParams for DefaultPlotParams {}

// ---------------------------------------------------------------------------------------------
// PLOTTER.

/// `PLOTTER::DO_NOT_SET_LINE_WIDTH`: skip pen selection.
pub const DO_NOT_SET_LINE_WIDTH: i32 = -2;
/// `PLOTTER::USE_DEFAULT_LINE_WIDTH`: use the default pen.
pub const USE_DEFAULT_LINE_WIDTH: i32 = -1;
/// `PLOTTER::MARKER_COUNT`: the number of drill map marker shapes.
pub const MARKER_COUNT: u32 = 58;

/// The protected members of `PLOTTER`, in declaration order.
///
/// The fields are public because format plotters in other crates and test fixtures build and
/// read them, as C++ subclasses read protected members.
#[derive(Debug)]
pub struct PlotterState {
    /// `m_plotScale`.
    pub plot_scale: f64,
    /// `m_IUsPerDecimil`.
    pub ius_per_decimil: f64,
    /// `m_iuPerDeviceUnit`.
    pub iu_per_device_unit: f64,
    /// `m_plotOffset`, in IUs.
    pub plot_offset: Vector2I,
    /// `m_plotMirror`.
    pub plot_mirror: bool,
    /// `m_mirrorIsHorizontal`.
    pub mirror_is_horizontal: bool,
    /// `m_yaxisReversed`.
    pub yaxis_reversed: bool,
    /// `m_outputFile` (`None` is `nullptr`).
    pub output_file: Option<OutputFileHandle>,
    /// `m_colorMode`.
    pub color_mode: bool,
    /// `m_negativeMode`.
    pub negative_mode: bool,
    /// `m_currentPenWidth`.
    pub current_pen_width: i32,
    /// `m_penState` (`char`, signed on the reference ABI): `'U'`, `'D'` or `'Z'`.
    pub pen_state: i8,
    /// `m_penLastpos`.
    pub pen_lastpos: Vector2I,
    /// `m_creator`.
    pub creator: WxString,
    /// `m_filename`.
    pub filename: WxString,
    /// `m_title`.
    pub title: WxString,
    /// `m_author`.
    pub author: WxString,
    /// `m_subject`.
    pub subject: WxString,
    /// `m_pageInfo`.
    pub page_info: PageInfo,
    /// `m_paperSize`, in IUs.
    pub paper_size: Vector2I,
    /// `m_headerExtraLines` (`wxArrayString`).
    pub header_extra_lines: Vec<WxString>,
    /// `m_renderSettings` (`None` is `nullptr`).
    pub render_settings: Option<RenderSettingsHandle>,
    /// `m_project` (`None` is `nullptr`).
    pub project: Option<ProjectHandle>,
    /// `m_layersToExport`.
    pub layers_to_export: Vec<(PcbLayerId, WxString)>,
    /// `m_layer`.
    pub layer: PcbLayerId,
    /// `m_plottedFootprints` (`None` is a stored `nullptr`).
    pub plotted_footprints: BTreeSet<Option<FootprintHandle>>,
}

impl PlotterState {
    /// `PLOTTER( const PROJECT* aProject = nullptr )`. Deferred: the constructor (and the
    /// default `PAGE_INFO` of `m_pageInfo`) is out-of-line in `plotter.cpp`.
    pub fn new(_project: Option<ProjectHandle>) -> PlotResult<Self> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::PLOTTER
        unported("PLOTTER::PLOTTER", PLOTTER_CPP_UNIT)
    }
}

/// `PLOTTER`, the base plotter engine. See the crate documentation for the shape.
///
/// Every method takes `&self` (for `const` members) or `&mut self`, so `dyn Plotter` is a
/// plotter object. Methods return [`PlotResult`] where the body may defer or allocate, or an
/// override may.
pub trait Plotter {
    /// The protected base members.
    fn plotter(&self) -> &PlotterState;

    /// The protected base members, mutably.
    fn plotter_mut(&mut self) -> &mut PlotterState;

    /// `virtual PLOT_FORMAT GetPlotterType() const = 0`.
    fn get_plotter_type(&self) -> PlotFormat;

    /// `virtual bool StartPlot( const wxString& aPageNumber ) = 0`.
    fn start_plot(&mut self, page_number: &WxString) -> PlotResult<bool>;

    /// `virtual bool EndPlot() = 0`.
    fn end_plot(&mut self) -> PlotResult<bool>;

    /// `virtual void SetNegative( bool aNegative ) { m_negativeMode = aNegative; }`.
    fn set_negative(&mut self, negative: bool) -> PlotResult<()> {
        self.plotter_mut().negative_mode = negative;
        Ok(())
    }

    /// `virtual void SetColorMode( bool aColorMode ) { m_colorMode = aColorMode; }`.
    fn set_color_mode(&mut self, color_mode: bool) -> PlotResult<()> {
        self.plotter_mut().color_mode = color_mode;
        Ok(())
    }

    /// `virtual void SetPageSettings( const PAGE_INFO& aPageSettings ) { m_pageInfo =
    /// aPageSettings; }`.
    fn set_page_settings(&mut self, page_settings: &PageInfo) -> PlotResult<()> {
        self.plotter_mut().page_info = page_settings.try_clone()?;
        Ok(())
    }

    /// `virtual void SetCurrentLineWidth( int width, void* aData = nullptr ) = 0`.
    fn set_current_line_width(&mut self, width: i32, data: PlotData<'_>) -> PlotResult<()>;

    /// `virtual int GetCurrentLineWidth() const { return m_currentPenWidth; }`.
    fn get_current_line_width(&self) -> i32 {
        self.plotter().current_pen_width
    }

    /// `virtual void SetColor( const COLOR4D& color ) = 0`.
    fn set_color(&mut self, color: &Color4D) -> PlotResult<()>;

    /// `virtual void SetDash( int aLineWidth, LINE_STYLE aLineStyle ) = 0`.
    fn set_dash(&mut self, line_width: i32, line_style: LineStyle) -> PlotResult<()>;

    /// `virtual void SetCreator( const wxString& aCreator ) { m_creator = aCreator; }`.
    fn set_creator(&mut self, creator: &WxString) -> PlotResult<()> {
        self.plotter_mut().creator = clone_text(creator, "PLOTTER::SetCreator")?;
        Ok(())
    }

    /// `virtual void SetTitle( const wxString& aTitle ) { m_title = aTitle; }`.
    fn set_title(&mut self, title: &WxString) -> PlotResult<()> {
        self.plotter_mut().title = clone_text(title, "PLOTTER::SetTitle")?;
        Ok(())
    }

    /// `virtual void SetAuthor( const wxString& aAuthor ) { m_author = aAuthor; }`.
    fn set_author(&mut self, author: &WxString) -> PlotResult<()> {
        self.plotter_mut().author = clone_text(author, "PLOTTER::SetAuthor")?;
        Ok(())
    }

    /// `virtual void SetSubject( const wxString& aSubject ) { m_subject = aSubject; }`.
    fn set_subject(&mut self, subject: &WxString) -> PlotResult<()> {
        self.plotter_mut().subject = clone_text(subject, "PLOTTER::SetSubject")?;
        Ok(())
    }

    /// `virtual void SetViewport( const VECTOR2I& aOffset, double aIusPerDecimil, double aScale,
    /// bool aMirror ) = 0`.
    fn set_viewport(
        &mut self,
        offset: Vector2I,
        ius_per_decimil: f64,
        scale: f64,
        mirror: bool,
    ) -> PlotResult<()>;

    /// `virtual bool OpenFile( const wxString& aFullFilename )`. Deferred (`plotter.cpp`).
    fn open_file(&mut self, _full_filename: &WxString) -> PlotResult<bool> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::OpenFile
        unported("PLOTTER::OpenFile", PLOTTER_CPP_UNIT)
    }

    /// `virtual void Rect( const VECTOR2I& p1, const VECTOR2I& p2, FILL_T fill, int width,
    /// int aCornerRadius = 0 ) = 0`.
    fn rect(
        &mut self,
        p1: Vector2I,
        p2: Vector2I,
        fill: FillT,
        width: i32,
        corner_radius: i32,
    ) -> PlotResult<()>;

    /// `virtual void Circle( const VECTOR2I& pos, int diametre, FILL_T fill, int width ) = 0`.
    fn circle(&mut self, pos: Vector2I, diametre: i32, fill: FillT, width: i32) -> PlotResult<()>;

    /// `virtual void Arc( const VECTOR2D& aStart, const VECTOR2D& aMid, const VECTOR2D& aEnd,
    /// FILL_T aFill, int aWidth )`. Deferred (`plotter.cpp`).
    fn arc_through(
        &mut self,
        _start: Vector2D,
        _mid: Vector2D,
        _end: Vector2D,
        _fill: FillT,
        _width: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::Arc
        unported("PLOTTER::Arc", PLOTTER_CPP_UNIT)
    }

    /// `virtual void Arc( const VECTOR2D& aCenter, const EDA_ANGLE& aStartAngle, const EDA_ANGLE&
    /// aAngle, double aRadius, FILL_T aFill, int aWidth )`. Deferred (`plotter.cpp`).
    fn arc(
        &mut self,
        _center: Vector2D,
        _start_angle: &EdaAngle,
        _angle: &EdaAngle,
        _radius: f64,
        _fill: FillT,
        _width: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::Arc
        unported("PLOTTER::Arc", PLOTTER_CPP_UNIT)
    }

    /// `virtual void BezierCurve( ... )`. Deferred (`plotter.cpp`).
    fn bezier_curve(
        &mut self,
        _start: Vector2I,
        _control1: Vector2I,
        _control2: Vector2I,
        _end: Vector2I,
        _tolerance: i32,
        _line_thickness: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::BezierCurve
        unported("PLOTTER::BezierCurve", PLOTTER_CPP_UNIT)
    }

    /// `virtual void PenTo( const VECTOR2I& pos, char plume ) = 0`.
    fn pen_to(&mut self, pos: Vector2I, plume: i8) -> PlotResult<()>;

    /// `virtual void PlotPoly( const std::vector<VECTOR2I>& aCornerList, FILL_T aFill, int aWidth,
    /// void* aData ) = 0`.
    fn plot_poly(
        &mut self,
        corner_list: &[Vector2I],
        fill: FillT,
        width: i32,
        data: PlotData<'_>,
    ) -> PlotResult<()>;

    /// `virtual void PlotPoly( const SHAPE_LINE_CHAIN& aLineChain, FILL_T aFill, int aWidth,
    /// void* aData )`. Deferred (`plotter.cpp`).
    fn plot_poly_chain(
        &mut self,
        _line_chain: &ShapeLineChain,
        _fill: FillT,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::PlotPoly
        unported("PLOTTER::PlotPoly", PLOTTER_CPP_UNIT)
    }

    /// `virtual void PlotImage( const wxImage& aImage, const VECTOR2I& aPos, double aScaleFactor,
    /// double aAlpha )`. Deferred (`plotter.cpp`).
    fn plot_image(
        &mut self,
        _image: &WxImage,
        _pos: Vector2I,
        _scale_factor: f64,
        _alpha: f64,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::PlotImage
        unported("PLOTTER::PlotImage", PLOTTER_CPP_UNIT)
    }

    /// `virtual void ThickSegment( ... )`. Deferred (`plotter.cpp`).
    fn thick_segment(
        &mut self,
        _start: Vector2I,
        _end: Vector2I,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::ThickSegment
        unported("PLOTTER::ThickSegment", PLOTTER_CPP_UNIT)
    }

    /// `virtual void ThickArc( const EDA_SHAPE& aArcShape, void* aData, int aWidth )`. Deferred
    /// (`plotter.cpp`).
    fn thick_arc_shape(
        &mut self,
        _arc_shape: &EdaShape,
        _data: PlotData<'_>,
        _width: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::ThickArc
        unported("PLOTTER::ThickArc", PLOTTER_CPP_UNIT)
    }

    /// `virtual void ThickArc( const VECTOR2D& aCentre, const EDA_ANGLE& aStAngle, const
    /// EDA_ANGLE& aAngle, double aRadius, int aWidth, void* aData )`. Deferred (`plotter.cpp`).
    fn thick_arc(
        &mut self,
        _centre: Vector2D,
        _start_angle: &EdaAngle,
        _angle: &EdaAngle,
        _radius: f64,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::ThickArc
        unported("PLOTTER::ThickArc", PLOTTER_CPP_UNIT)
    }

    /// `virtual void ThickRect( ... )`. Deferred (`plotter.cpp`).
    fn thick_rect(
        &mut self,
        _p1: Vector2I,
        _p2: Vector2I,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::ThickRect
        unported("PLOTTER::ThickRect", PLOTTER_CPP_UNIT)
    }

    /// `virtual void ThickCircle( ... )`. Deferred (`plotter.cpp`).
    fn thick_circle(
        &mut self,
        _pos: Vector2I,
        _diametre: i32,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::ThickCircle
        unported("PLOTTER::ThickCircle", PLOTTER_CPP_UNIT)
    }

    /// `virtual void FilledCircle( ... )`. Deferred (`plotter.cpp`).
    fn filled_circle(
        &mut self,
        _pos: Vector2I,
        _diametre: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::FilledCircle
        unported("PLOTTER::FilledCircle", PLOTTER_CPP_UNIT)
    }

    /// `virtual void ThickOval( ... )`. Deferred (`plotter.cpp`).
    fn thick_oval(
        &mut self,
        _pos: Vector2I,
        _size: Vector2I,
        _orient: &EdaAngle,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::ThickOval
        unported("PLOTTER::ThickOval", PLOTTER_CPP_UNIT)
    }

    /// `virtual void ThickPoly( const SHAPE_POLY_SET& aPoly, int aWidth, void* aData )`. Deferred
    /// (`plotter.cpp`).
    fn thick_poly(
        &mut self,
        _poly: &ShapePolySet,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::ThickPoly
        unported("PLOTTER::ThickPoly", PLOTTER_CPP_UNIT)
    }

    /// `virtual void FlashPadCircle( const VECTOR2I& aPadPos, int aDiameter, void* aData ) = 0`.
    fn flash_pad_circle(
        &mut self,
        pad_pos: Vector2I,
        diameter: i32,
        data: PlotData<'_>,
    ) -> PlotResult<()>;

    /// `virtual void FlashPadOval( ... ) = 0`.
    fn flash_pad_oval(
        &mut self,
        pad_pos: Vector2I,
        size: Vector2I,
        pad_orient: &EdaAngle,
        data: PlotData<'_>,
    ) -> PlotResult<()>;

    /// `virtual void FlashPadRect( ... ) = 0`.
    fn flash_pad_rect(
        &mut self,
        pad_pos: Vector2I,
        size: Vector2I,
        pad_orient: &EdaAngle,
        data: PlotData<'_>,
    ) -> PlotResult<()>;

    /// `virtual void FlashPadRoundRect( ... ) = 0`.
    fn flash_pad_round_rect(
        &mut self,
        pad_pos: Vector2I,
        size: Vector2I,
        corner_radius: i32,
        orient: &EdaAngle,
        data: PlotData<'_>,
    ) -> PlotResult<()>;

    /// `virtual void FlashPadCustom( ..., SHAPE_POLY_SET* aPolygons, void* aData ) = 0`.
    fn flash_pad_custom(
        &mut self,
        pad_pos: Vector2I,
        size: Vector2I,
        pad_orient: &EdaAngle,
        polygons: Option<&mut ShapePolySet>,
        data: PlotData<'_>,
    ) -> PlotResult<()>;

    /// `virtual void FlashPadTrapez( const VECTOR2I& aPadPos, const VECTOR2I* aCorners, ... ) = 0`
    /// (`aCorners` points to four corners).
    fn flash_pad_trapez(
        &mut self,
        pad_pos: Vector2I,
        corners: &[Vector2I; 4],
        pad_orient: &EdaAngle,
        data: PlotData<'_>,
    ) -> PlotResult<()>;

    /// `virtual void FlashRegularPolygon( ... ) = 0`.
    fn flash_regular_polygon(
        &mut self,
        shape_pos: Vector2I,
        diameter: i32,
        corner_count: i32,
        orient: &EdaAngle,
        data: PlotData<'_>,
    ) -> PlotResult<()>;

    /// `virtual void Text( ... )`. Deferred (`plotter.cpp`).
    #[allow(clippy::too_many_arguments)]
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
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::Text
        unported("PLOTTER::Text", PLOTTER_CPP_UNIT)
    }

    /// `virtual void PlotText( ... )`. Deferred (`plotter.cpp`). The default `aFontMetrics`,
    /// `KIFONT::METRICS::Default()`, is the caller's to supply.
    #[allow(clippy::too_many_arguments)]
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
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::PlotText
        unported("PLOTTER::PlotText", PLOTTER_CPP_UNIT)
    }

    /// `virtual void HyperlinkBox( const BOX2I& aBox, const wxString& aDestinationURL ) {}`:
    /// nothing for most plotters.
    fn hyperlink_box(&mut self, _box: &Box2I, _destination_url: &WxString) -> PlotResult<()> {
        Ok(())
    }

    /// `virtual void HyperlinkMenu( const BOX2I& aBox, const std::vector<wxString>& aDestURLs )
    /// {}`: nothing for most plotters.
    fn hyperlink_menu(&mut self, _box: &Box2I, _dest_urls: &[WxString]) -> PlotResult<()> {
        Ok(())
    }

    /// `virtual void Bookmark( const BOX2I& aBox, const wxString& aName, const wxString&
    /// aGroupName = wxEmptyString ) {}`: nothing for most plotters.
    fn bookmark(
        &mut self,
        _box: &Box2I,
        _name: &WxString,
        _group_name: &WxString,
    ) -> PlotResult<()> {
        Ok(())
    }

    /// `virtual void SetLayerPolarity( bool aPositive ) {}`: nothing for most plotters.
    fn set_layer_polarity(&mut self, _positive: bool) -> PlotResult<()> {
        Ok(())
    }

    /// `virtual void SetTextMode( PLOT_TEXT_MODE mode ) {}`: nothing for most plotters.
    fn set_text_mode(&mut self, _mode: PlotTextMode) -> PlotResult<()> {
        Ok(())
    }

    /// `virtual void SetGerberCoordinatesFormat( int aResolution, bool aUseInches = false ) {}`:
    /// nothing except for the Gerber plotter.
    fn set_gerber_coordinates_format(
        &mut self,
        _resolution: i32,
        _use_inches: bool,
    ) -> PlotResult<()> {
        Ok(())
    }

    /// `virtual void SetSvgCoordinatesFormat( unsigned aPrecision ) {}`: nothing except for the
    /// SVG plotter.
    fn set_svg_coordinates_format(&mut self, _precision: u32) -> PlotResult<()> {
        Ok(())
    }

    /// `virtual void SetPlotBBox( const BOX2I& aBBoxIU ) {}`: nothing except for the SVG plotter.
    fn set_plot_bbox(&mut self, _bbox_iu: &Box2I) -> PlotResult<()> {
        Ok(())
    }

    /// `virtual void StartBlock( void* aData ) {}`.
    fn start_block(&mut self, _data: PlotData<'_>) -> PlotResult<()> {
        Ok(())
    }

    /// `virtual void EndBlock( void* aData ) {}`.
    fn end_block(&mut self, _data: PlotData<'_>) -> PlotResult<()> {
        Ok(())
    }

    /// Protected `virtual void polyArc( ... )`. Deferred (`plotter.cpp`).
    fn poly_arc(
        &mut self,
        _centre: Vector2D,
        _start_angle: &EdaAngle,
        _angle: &EdaAngle,
        _radius: f64,
        _fill: FillT,
        _width: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::polyArc
        unported("PLOTTER::polyArc", PLOTTER_CPP_UNIT)
    }

    /// Protected `virtual VECTOR2D userToDeviceCoordinates( const VECTOR2I& aCoordinate )`.
    /// Deferred (`plotter.cpp`).
    fn user_to_device_coordinates(&mut self, _coordinate: Vector2I) -> PlotResult<Vector2D> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::userToDeviceCoordinates
        unported("PLOTTER::userToDeviceCoordinates", PLOTTER_CPP_UNIT)
    }

    /// Protected `virtual VECTOR2D userToDeviceSize( const VECTOR2I& size )`. Deferred
    /// (`plotter.cpp`).
    fn user_to_device_size_vector(&mut self, _size: Vector2I) -> PlotResult<Vector2D> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::userToDeviceSize
        unported("PLOTTER::userToDeviceSize", PLOTTER_CPP_UNIT)
    }

    /// Protected `virtual double userToDeviceSize( double size ) const`. Deferred
    /// (`plotter.cpp`).
    fn user_to_device_size(&self, _size: f64) -> PlotResult<f64> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::userToDeviceSize
        unported("PLOTTER::userToDeviceSize", PLOTTER_CPP_UNIT)
    }
}

/// `double` to `int` as the implicit conversion of a `return`: truncation toward zero, defined
/// only when the truncated value is an `int` ([conv.fpint]).
fn double_to_int(value: f64, upstream: &'static str) -> PlotResult<i32> {
    // -2147483649 < value < 2147483648, false for a NaN.
    if value > -2_147_483_649.0 && value < 2_147_483_648.0 {
        // The range check makes the conversion exact and in range.
        #[allow(clippy::cast_possible_truncation)]
        Ok(value as i32)
    } else {
        Err(PlotError::Undefined { upstream })
    }
}

/// The non-virtual members of `PLOTTER`, for every plotter (blanket implementation: a plotter
/// cannot override them, as in C++).
pub trait PlotterExt: Plotter {
    /// `bool GetColorMode() const { return m_colorMode; }`.
    fn get_color_mode(&self) -> bool {
        self.plotter().color_mode
    }

    /// `void SetRenderSettings( RENDER_SETTINGS* aSettings ) { m_renderSettings = aSettings; }`.
    fn set_render_settings(&mut self, settings: Option<RenderSettingsHandle>) {
        self.plotter_mut().render_settings = settings;
    }

    /// `RENDER_SETTINGS* RenderSettings() { return m_renderSettings; }`.
    fn render_settings(&self) -> Option<RenderSettingsHandle> {
        self.plotter().render_settings
    }

    /// `PAGE_INFO& PageSettings() { return m_pageInfo; }`.
    fn page_settings(&mut self) -> &mut PageInfo {
        &mut self.plotter_mut().page_info
    }

    /// `void SetPlotMirrored( bool aMirror ) { m_plotMirror = aMirror; }`.
    fn set_plot_mirrored(&mut self, mirror: bool) {
        self.plotter_mut().plot_mirror = mirror;
    }

    /// `bool GetPlotMirrored() const { return m_plotMirror; }`.
    fn get_plot_mirrored(&self) -> bool {
        self.plotter().plot_mirror
    }

    /// `void AddLineToHeader( const wxString& aExtraString ) { m_headerExtraLines.Add(
    /// aExtraString ); }`: appends one copy.
    fn add_line_to_header(&mut self, extra_string: &WxString) -> PlotResult<()> {
        const UPSTREAM: &str = "PLOTTER::AddLineToHeader";
        let copy = clone_text(extra_string, UPSTREAM)?;
        let lines = &mut self.plotter_mut().header_extra_lines;
        lines
            .try_reserve(1)
            .map_err(|_| PlotError::Alloc { upstream: UPSTREAM })?;
        lines.push(copy);
        Ok(())
    }

    /// `void ClearHeaderLinesList() { m_headerExtraLines.Clear(); }`.
    fn clear_header_lines_list(&mut self) {
        self.plotter_mut().header_extra_lines.clear();
    }

    /// `void SetLayersToExport( const std::vector<std::pair<PCB_LAYER_ID, wxString>>&
    /// aLayersToExport ) { m_layersToExport = aLayersToExport; }`. A refused allocation leaves
    /// the members unchanged.
    fn set_layers_to_export(
        &mut self,
        layers_to_export: &[(PcbLayerId, WxString)],
    ) -> PlotResult<()> {
        const UPSTREAM: &str = "PLOTTER::SetLayersToExport";
        let mut copy = Vec::new();
        copy.try_reserve_exact(layers_to_export.len())
            .map_err(|_| PlotError::Alloc { upstream: UPSTREAM })?;
        for (layer, name) in layers_to_export {
            copy.push((*layer, clone_text(name, UPSTREAM)?));
        }
        self.plotter_mut().layers_to_export = copy;
        Ok(())
    }

    /// `PCB_LAYER_ID GetLayer() const { return m_layer; }`.
    fn get_layer(&self) -> PcbLayerId {
        self.plotter().layer
    }

    /// `void SetLayer( PCB_LAYER_ID aLayer ) { m_layer = aLayer; }`.
    fn set_layer(&mut self, layer: PcbLayerId) {
        self.plotter_mut().layer = layer;
    }

    /// `void MarkFootprintPlotted( const FOOTPRINT* aFootprint ) { m_plottedFootprints.insert(
    /// aFootprint ); }`.
    fn mark_footprint_plotted(&mut self, footprint: Option<FootprintHandle>) {
        self.plotter_mut().plotted_footprints.insert(footprint);
    }

    /// `bool WasFootprintPlotted( const FOOTPRINT* aFootprint ) const { return
    /// m_plottedFootprints.count( aFootprint ) > 0; }`.
    fn was_footprint_plotted(&self, footprint: Option<FootprintHandle>) -> bool {
        self.plotter().plotted_footprints.contains(&footprint)
    }

    /// `void ClearPlottedFootprints() { m_plottedFootprints.clear(); }`.
    fn clear_plotted_footprints(&mut self) {
        self.plotter_mut().plotted_footprints.clear();
    }

    /// `double GetIUsPerDecimil() const { return m_IUsPerDecimil; }`.
    fn get_ius_per_decimil(&self) -> f64 {
        self.plotter().ius_per_decimil
    }

    /// `int GetPlotterArcLowDef() const { return m_IUsPerDecimil * 8; }`: the product (exact
    /// unless it overflows to an infinity) truncated to `int`; undefined out of range.
    fn get_plotter_arc_low_def(&self) -> PlotResult<i32> {
        double_to_int(
            self.plotter().ius_per_decimil * 8.0,
            "PLOTTER::GetPlotterArcLowDef",
        )
    }

    /// `int GetPlotterArcHighDef() const { return m_IUsPerDecimil * 2; }`.
    fn get_plotter_arc_high_def(&self) -> PlotResult<i32> {
        double_to_int(
            self.plotter().ius_per_decimil * 2.0,
            "PLOTTER::GetPlotterArcHighDef",
        )
    }

    /// `void MoveTo( const VECTOR2I& pos ) { PenTo( pos, 'U' ); }`.
    fn move_to(&mut self, pos: Vector2I) -> PlotResult<()> {
        self.pen_to(pos, b'U' as i8)
    }

    /// `void LineTo( const VECTOR2I& pos ) { PenTo( pos, 'D' ); }`.
    fn line_to(&mut self, pos: Vector2I) -> PlotResult<()> {
        self.pen_to(pos, b'D' as i8)
    }

    /// `void FinishTo( const VECTOR2I& pos ) { PenTo( pos, 'D' ); PenTo( pos, 'Z' ); }`.
    fn finish_to(&mut self, pos: Vector2I) -> PlotResult<()> {
        self.pen_to(pos, b'D' as i8)?;
        self.pen_to(pos, b'Z' as i8)
    }

    /// `void PenFinish() { PenTo( VECTOR2I( 0, 0 ), 'Z' ); }` (the point is not important with Z
    /// motion).
    fn pen_finish(&mut self) -> PlotResult<()> {
        self.pen_to(Vector2I::new(0, 0), b'Z' as i8)
    }

    /// `void Marker( const VECTOR2I& aPosition, int aDiameter, unsigned aShapeId )`. Deferred
    /// (`plotter.cpp`).
    fn marker(&mut self, _position: Vector2I, _diameter: i32, _shape_id: u32) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::Marker
        unported("PLOTTER::Marker", PLOTTER_CPP_UNIT)
    }

    /// Protected `void markerCircle( const VECTOR2I& pos, int radius )`. Deferred.
    fn marker_circle(&mut self, _pos: Vector2I, _radius: i32) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::markerCircle
        unported("PLOTTER::markerCircle", PLOTTER_CPP_UNIT)
    }

    /// Protected `void markerHBar( const VECTOR2I& pos, int radius )`. Deferred.
    fn marker_h_bar(&mut self, _pos: Vector2I, _radius: i32) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::markerHBar
        unported("PLOTTER::markerHBar", PLOTTER_CPP_UNIT)
    }

    /// Protected `void markerSlash( const VECTOR2I& pos, int radius )`. Deferred.
    fn marker_slash(&mut self, _pos: Vector2I, _radius: i32) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::markerSlash
        unported("PLOTTER::markerSlash", PLOTTER_CPP_UNIT)
    }

    /// Protected `void markerBackSlash( const VECTOR2I& pos, int radius )`. Deferred.
    fn marker_back_slash(&mut self, _pos: Vector2I, _radius: i32) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::markerBackSlash
        unported("PLOTTER::markerBackSlash", PLOTTER_CPP_UNIT)
    }

    /// Protected `void markerVBar( const VECTOR2I& pos, int radius )`. Deferred.
    fn marker_v_bar(&mut self, _pos: Vector2I, _radius: i32) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::markerVBar
        unported("PLOTTER::markerVBar", PLOTTER_CPP_UNIT)
    }

    /// Protected `void markerSquare( const VECTOR2I& position, int radius )`. Deferred.
    fn marker_square(&mut self, _position: Vector2I, _radius: i32) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::markerSquare
        unported("PLOTTER::markerSquare", PLOTTER_CPP_UNIT)
    }

    /// Protected `void markerLozenge( const VECTOR2I& position, int radius )`. Deferred.
    fn marker_lozenge(&mut self, _position: Vector2I, _radius: i32) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::markerLozenge
        unported("PLOTTER::markerLozenge", PLOTTER_CPP_UNIT)
    }

    /// Protected `double GetDotMarkLenIU( int aLineWidth ) const`. Deferred.
    fn get_dot_mark_len_iu(&self, _line_width: i32) -> PlotResult<f64> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::GetDotMarkLenIU
        unported("PLOTTER::GetDotMarkLenIU", PLOTTER_CPP_UNIT)
    }

    /// Protected `double GetDashMarkLenIU( int aLineWidth ) const`. Deferred.
    fn get_dash_mark_len_iu(&self, _line_width: i32) -> PlotResult<f64> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::GetDashMarkLenIU
        unported("PLOTTER::GetDashMarkLenIU", PLOTTER_CPP_UNIT)
    }

    /// Protected `double GetDashGapLenIU( int aLineWidth ) const`. Deferred.
    fn get_dash_gap_len_iu(&self, _line_width: i32) -> PlotResult<f64> {
        // UNPORTED(common.plotters.application.ui.p008): PLOTTER::GetDashGapLenIU
        unported("PLOTTER::GetDashGapLenIU", PLOTTER_CPP_UNIT)
    }

    /// `VECTOR2I GetPlotOffsetUserUnits() { return m_plotOffset; }`.
    fn get_plot_offset_user_units(&self) -> Vector2I {
        self.plotter().plot_offset
    }

    /// `double GetPlotScale() const { return m_plotScale; }`.
    fn get_plot_scale(&self) -> f64 {
        self.plotter().plot_scale
    }
}

impl<T: Plotter + ?Sized> PlotterExt for T {}

/// `void PlotDrawingSheet( PLOTTER* plotter, const PROJECT* aProject, const TITLE_BLOCK&
/// aTitleBlock, const PAGE_INFO& aPageInfo, const std::map<wxString, wxString>* aProperties,
/// const wxString& aSheetNumber, int aSheetCount, const wxString& aSheetName, const wxString&
/// aSheetPath, const wxString& aFilename, COLOR4D aColor = COLOR4D::UNSPECIFIED, bool
/// aIsFirstPage = true, const wxString& aVariantName = wxEmptyString, const wxString&
/// aVariantDesc = wxEmptyString )`. Deferred (`common_plot_functions.cpp`).
#[allow(clippy::too_many_arguments)]
pub fn plot_drawing_sheet(
    _plotter: &mut dyn Plotter,
    _project: Option<ProjectHandle>,
    _title_block: &TitleBlock,
    _page_info: &PageInfo,
    _properties: Option<&BTreeMap<WxString, WxString>>,
    _sheet_number: &WxString,
    _sheet_count: i32,
    _sheet_name: &WxString,
    _sheet_path: &WxString,
    _filename: &WxString,
    _color: &Color4D,
    _is_first_page: bool,
    _variant_name: &WxString,
    _variant_desc: &WxString,
) -> PlotResult<()> {
    // UNPORTED(common.plotters.application.ui.p007): PlotDrawingSheet
    unported("PlotDrawingSheet", COMMON_PLOT_FUNCTIONS_UNIT)
}

/// `wxString GetDefaultPlotExtension( PLOT_FORMAT aFormat )`. Deferred
/// (`common_plot_functions.cpp`).
pub fn get_default_plot_extension(_format: PlotFormat) -> PlotResult<WxString> {
    // UNPORTED(common.plotters.application.ui.p007): GetDefaultPlotExtension
    unported("GetDefaultPlotExtension", COMMON_PLOT_FUNCTIONS_UNIT)
}
