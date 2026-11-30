// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/plotters/plotter_png.h`: the PNG resolution constants and `PNG_PLOTTER`, the Cairo
//! rasterising plotter.
//!
//! # Ported bodies
//!
//! The header's inline bodies: `GetPlotterType`, `GetDefaultFileExtension`, `SetResolution`,
//! `GetResolution`, `SetPixelSize`, `GetPixelWidth`, `GetPixelHeight`, `SetBackgroundColor`,
//! `GetBackgroundColor`, `SetAntialias`, `GetAntialias`, `SetYAxisReversed` and
//! `GetYAxisReversed`, and the three `constexpr` constants.
//!
//! # Deferrals
//!
//! Everything defined in `common/plotters/PNG_plotter.cpp`, the constructor and destructor
//! included, returns [`PlotError::Unported`] naming [`crate::PNG_PLOTTER_CPP_UNIT`]. The Cairo
//! surface and context are host objects, held as handles.

use kicad_gal::Color4D;
use kicad_map_helpers::wx_string::WxString;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::vector::{Vector2D, Vector2I};

use kicad_math::shape_poly_set::ShapePolySet;

use crate::deferred::WxImage;
use crate::plotter::{FillT, LineStyle, PlotData, PlotFormat, Plotter, PlotterState};
use crate::{ascii_text, PlotError, PlotResult, PNG_PLOTTER_CPP_UNIT};

/// `constexpr int DEFAULT_PNG_DPI = 300`.
pub const DEFAULT_PNG_DPI: i32 = 300;
/// `constexpr int MIN_PNG_DPI = 72`.
pub const MIN_PNG_DPI: i32 = 72;
/// `constexpr int MAX_PNG_DPI = 2400`.
pub const MAX_PNG_DPI: i32 = 2400;

/// A `cairo_surface_t*` the host created.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CairoSurfaceHandle(pub u64);

/// A `cairo_t*` the host created.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CairoContextHandle(pub u64);

/// A deferral of a `PNG_plotter.cpp` body.
fn png_unported<T>(upstream: &'static str) -> PlotResult<T> {
    Err(PlotError::Unported {
        upstream,
        unit: PNG_PLOTTER_CPP_UNIT,
    })
}

/// `PNG_PLOTTER`: the base members and its private members, in declaration order. The fields
/// are public so the later `PNG_plotter.cpp` port and fixtures can build them; the header gives
/// callers access only through the accessors.
#[derive(Debug)]
pub struct PngPlotter {
    /// The `PLOTTER` base.
    pub base: PlotterState,
    /// `m_surface` (`None` is `nullptr`).
    pub surface: Option<CairoSurfaceHandle>,
    /// `m_context` (`None` is `nullptr`).
    pub context: Option<CairoContextHandle>,
    /// `m_dpi`.
    pub dpi: i32,
    /// `m_width`.
    pub width: i32,
    /// `m_height`.
    pub height: i32,
    /// `m_antialias`.
    pub antialias: bool,
    /// `m_backgroundColor`.
    pub background_color: Color4D,
    /// `m_currentColor`.
    pub current_color: Color4D,
}

impl PngPlotter {
    /// `PNG_PLOTTER()`. Deferred (`PNG_plotter.cpp`).
    pub fn new() -> PlotResult<Self> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::PNG_PLOTTER
        png_unported("PNG_PLOTTER::PNG_PLOTTER")
    }

    /// `static wxString GetDefaultFileExtension() { return wxString( wxT( "png" ) ); }`.
    pub fn get_default_file_extension() -> PlotResult<WxString> {
        ascii_text(b"png", "PNG_PLOTTER::GetDefaultFileExtension")
    }

    /// `void SetResolution( int aDPI ) { m_dpi = aDPI; }`.
    pub fn set_resolution(&mut self, dpi: i32) {
        self.dpi = dpi;
    }

    /// `int GetResolution() const { return m_dpi; }`.
    pub fn get_resolution(&self) -> i32 {
        self.dpi
    }

    /// `void SetPixelSize( int aWidth, int aHeight ) { m_width = aWidth; m_height = aHeight; }`.
    pub fn set_pixel_size(&mut self, width: i32, height: i32) {
        self.width = width;
        self.height = height;
    }

    /// `int GetPixelWidth() const { return m_width; }`.
    pub fn get_pixel_width(&self) -> i32 {
        self.width
    }

    /// `int GetPixelHeight() const { return m_height; }`.
    pub fn get_pixel_height(&self) -> i32 {
        self.height
    }

    /// `void SetBackgroundColor( const COLOR4D& aColor ) { m_backgroundColor = aColor; }` (a copy
    /// shares the colour's text, as the `shared_ptr` copy does).
    pub fn set_background_color(&mut self, color: &Color4D) {
        self.background_color = color.clone();
    }

    /// `COLOR4D GetBackgroundColor() const { return m_backgroundColor; }`.
    pub fn get_background_color(&self) -> Color4D {
        self.background_color.clone()
    }

    /// `void SetAntialias( bool aEnable ) { m_antialias = aEnable; }`.
    pub fn set_antialias(&mut self, enable: bool) {
        self.antialias = enable;
    }

    /// `bool GetAntialias() const { return m_antialias; }`.
    pub fn get_antialias(&self) -> bool {
        self.antialias
    }

    /// `void SetYAxisReversed( bool aReversed ) { m_yaxisReversed = aReversed; }` (the base
    /// member).
    pub fn set_y_axis_reversed(&mut self, reversed: bool) {
        self.base.yaxis_reversed = reversed;
    }

    /// `bool GetYAxisReversed() const { return m_yaxisReversed; }`.
    pub fn get_y_axis_reversed(&self) -> bool {
        self.base.yaxis_reversed
    }

    /// `void SetClearCompositing( bool aClear )`. Deferred.
    pub fn set_clear_compositing(&mut self, _clear: bool) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::SetClearCompositing
        png_unported("PNG_PLOTTER::SetClearCompositing")
    }

    /// `bool SaveFile( const wxString& aPath )`. Deferred.
    pub fn save_file(&mut self, _path: &WxString) -> PlotResult<bool> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::SaveFile
        png_unported("PNG_PLOTTER::SaveFile")
    }

    /// Private `void fillRect( double aX, double aY, double aWidth, double aHeight )`. Deferred.
    pub fn fill_rect(&mut self, _x: f64, _y: f64, _width: f64, _height: f64) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::fillRect
        png_unported("PNG_PLOTTER::fillRect")
    }

    /// Private `void strokeRect( double aX, double aY, double aWidth, double aHeight )`.
    /// Deferred.
    pub fn stroke_rect(&mut self, _x: f64, _y: f64, _width: f64, _height: f64) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::strokeRect
        png_unported("PNG_PLOTTER::strokeRect")
    }

    /// Private `void fillCircle( double aCx, double aCy, double aRadius )`. Deferred.
    pub fn fill_circle(&mut self, _cx: f64, _cy: f64, _radius: f64) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::fillCircle
        png_unported("PNG_PLOTTER::fillCircle")
    }

    /// Private `void strokeCircle( double aCx, double aCy, double aRadius )`. Deferred.
    pub fn stroke_circle(&mut self, _cx: f64, _cy: f64, _radius: f64) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::strokeCircle
        png_unported("PNG_PLOTTER::strokeCircle")
    }
}

impl Plotter for PngPlotter {
    fn plotter(&self) -> &PlotterState {
        &self.base
    }

    fn plotter_mut(&mut self) -> &mut PlotterState {
        &mut self.base
    }

    /// `PLOT_FORMAT GetPlotterType() const override { return PLOT_FORMAT::PNG; }`.
    fn get_plotter_type(&self) -> PlotFormat {
        PlotFormat::PNG
    }

    fn open_file(&mut self, _full_filename: &WxString) -> PlotResult<bool> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::OpenFile
        png_unported("PNG_PLOTTER::OpenFile")
    }

    fn start_plot(&mut self, _page_number: &WxString) -> PlotResult<bool> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::StartPlot
        png_unported("PNG_PLOTTER::StartPlot")
    }

    fn end_plot(&mut self) -> PlotResult<bool> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::EndPlot
        png_unported("PNG_PLOTTER::EndPlot")
    }

    fn set_current_line_width(&mut self, _width: i32, _data: PlotData<'_>) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::SetCurrentLineWidth
        png_unported("PNG_PLOTTER::SetCurrentLineWidth")
    }

    fn set_color(&mut self, _color: &Color4D) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::SetColor
        png_unported("PNG_PLOTTER::SetColor")
    }

    fn set_dash(&mut self, _line_width: i32, _line_style: LineStyle) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::SetDash
        png_unported("PNG_PLOTTER::SetDash")
    }

    fn set_viewport(
        &mut self,
        _offset: Vector2I,
        _ius_per_decimil: f64,
        _scale: f64,
        _mirror: bool,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::SetViewport
        png_unported("PNG_PLOTTER::SetViewport")
    }

    fn rect(
        &mut self,
        _p1: Vector2I,
        _p2: Vector2I,
        _fill: FillT,
        _width: i32,
        _corner_radius: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::Rect
        png_unported("PNG_PLOTTER::Rect")
    }

    fn circle(
        &mut self,
        _center: Vector2I,
        _diameter: i32,
        _fill: FillT,
        _width: i32,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::Circle
        png_unported("PNG_PLOTTER::Circle")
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
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::Arc
        png_unported("PNG_PLOTTER::Arc")
    }

    fn pen_to(&mut self, _pos: Vector2I, _plume: i8) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::PenTo
        png_unported("PNG_PLOTTER::PenTo")
    }

    fn plot_poly(
        &mut self,
        _corner_list: &[Vector2I],
        _fill: FillT,
        _width: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::PlotPoly
        png_unported("PNG_PLOTTER::PlotPoly")
    }

    fn plot_image(
        &mut self,
        _image: &WxImage,
        _pos: Vector2I,
        _scale_factor: f64,
        _alpha: f64,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::PlotImage
        png_unported("PNG_PLOTTER::PlotImage")
    }

    fn flash_pad_circle(
        &mut self,
        _pad_pos: Vector2I,
        _diameter: i32,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::FlashPadCircle
        png_unported("PNG_PLOTTER::FlashPadCircle")
    }

    fn flash_pad_oval(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _pad_orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::FlashPadOval
        png_unported("PNG_PLOTTER::FlashPadOval")
    }

    fn flash_pad_rect(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _pad_orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::FlashPadRect
        png_unported("PNG_PLOTTER::FlashPadRect")
    }

    fn flash_pad_round_rect(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _corner_radius: i32,
        _orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::FlashPadRoundRect
        png_unported("PNG_PLOTTER::FlashPadRoundRect")
    }

    fn flash_pad_custom(
        &mut self,
        _pad_pos: Vector2I,
        _size: Vector2I,
        _pad_orient: &EdaAngle,
        _polygons: Option<&mut ShapePolySet>,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::FlashPadCustom
        png_unported("PNG_PLOTTER::FlashPadCustom")
    }

    fn flash_pad_trapez(
        &mut self,
        _pad_pos: Vector2I,
        _corners: &[Vector2I; 4],
        _pad_orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::FlashPadTrapez
        png_unported("PNG_PLOTTER::FlashPadTrapez")
    }

    fn flash_regular_polygon(
        &mut self,
        _shape_pos: Vector2I,
        _diameter: i32,
        _corner_count: i32,
        _orient: &EdaAngle,
        _data: PlotData<'_>,
    ) -> PlotResult<()> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::FlashRegularPolygon
        png_unported("PNG_PLOTTER::FlashRegularPolygon")
    }

    fn user_to_device_coordinates(&mut self, _coordinate: Vector2I) -> PlotResult<Vector2D> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::userToDeviceCoordinates
        png_unported("PNG_PLOTTER::userToDeviceCoordinates")
    }

    fn user_to_device_size_vector(&mut self, _size: Vector2I) -> PlotResult<Vector2D> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::userToDeviceSize
        png_unported("PNG_PLOTTER::userToDeviceSize")
    }

    fn user_to_device_size(&self, _size: f64) -> PlotResult<f64> {
        // UNPORTED(common.plotters.application.ui.p005): PNG_PLOTTER::userToDeviceSize
        png_unported("PNG_PLOTTER::userToDeviceSize")
    }
}
