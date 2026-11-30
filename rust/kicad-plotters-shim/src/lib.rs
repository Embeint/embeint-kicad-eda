// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.plotters.application.ui.p001` (the inline bodies of `plotter.h`,
//! `plotter_dxf.h`, `plotter_gerber.h` and `plotter_png.h`). It mirrors
//! `port/oracle/shims/include_plotters_p001.cpp`: the same requests, validation order and
//! messages, and the same "undefined plotter operation" refusal.
//!
//! Requests (`input` objects):
//!
//! - `{"op": "constants"}`: every enumerator and constant value and the static file extensions.
//! - `{"op": "plot_params", "calls": [NAME...]}`: `GetDXFPlotMode` (whose `wxFAIL` reaches the
//!   assertion host) and `GetTextMode` of a default `PLOT_PARAMS`, through `PLOT_PARAMS&`.
//! - `{"op": "plotter", "kind": KIND, "state": STATE, "calls": [CALL...]}`: a fixture plotter of
//!   `KIND` (`base`, `dxf`, `gerber`, `png`) whose members are set from `STATE` (the constructors
//!   are deferred, so the fixture stands in for them), then each call (virtual ones through the
//!   `PLOTTER&` / `dyn Plotter`), with the observable state after each. The `base` fixture
//!   overrides only the pure virtual functions; its `PenTo` records the calls, and the others
//!   have no KiCad body (a harness limit, refused as "call not available"). A call that is no
//!   member of the fixture's static type is refused as "call not a member". A call reaching a
//!   format plotter's out-of-line override (its `PenTo`, `SetDash`, `SetColor`,
//!   `SetCurrentLineWidth`, the Gerber polarity, coordinate format and blocks) returns that
//!   member's typed `Unported` deferral; the oracle reports the same member at the boundary.
//! - `{"op": "dxf_construct"}`: the `DXF_PLOTTER()` constructor, deferred at `PLOTTER()`.
//! - `{"op": "null_plotter", "kind": KIND, "call": CALL}`: a call through a null pointer
//!   (refused).
//!
//! Texts are arrays of signed 32-bit `wchar_t` units, `std::string`s lower-case hex of their
//! bytes, `double`s the 16 lower-case hex digits of their bits, host pointers `null` or handles
//! 0 to 3. See `AUDIT.md`.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use std::collections::BTreeSet;
use std::rc::Rc;

use kicad_common::layer_ids::PcbLayerId;
use kicad_gal::Color4D;
use kicad_map_helpers::wx_string::{WChar, WxString};
use kicad_math::box2::Box2I;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::shape_poly_set::ShapePolySet;
use kicad_math::vector::{Vector2D, Vector2I};
use kicad_plotters::deferred::AperMacroFreepolyList;
use kicad_plotters::dxf::{DxfColor, DxfLayout, DxfPlotter, DXF_COLOR_NAMES};
use kicad_plotters::gerber::GerberPlotter;
use kicad_plotters::page_info::{PageInfo, PageSizeType, WxPaperSize};
use kicad_plotters::plotter::{
    deferred_assert, DefaultPlotParams, DxfLayerOutputMode, DxfOutlineMode, DxfUnits, FillT,
    FootprintHandle, LineStyle, PlotData, PlotFormat, PlotParams, PlotTextMode, Plotter,
    PlotterExt, PlotterState, ProjectHandle, RenderSettingsHandle, WxAssert, DO_NOT_SET_LINE_WIDTH,
    MARKER_COUNT, USE_DEFAULT_LINE_WIDTH,
};
use kicad_plotters::png::{PngPlotter, DEFAULT_PNG_DPI, MAX_PNG_DPI, MIN_PNG_DPI};
use kicad_plotters::{PlotError, PlotResult, UNIT};
use serde_json::{json, Map, Value};

const UNDEFINED: &str = "undefined plotter operation";
const MAX_UNITS: usize = 4096;
const MAX_LIST: usize = 64;
const MAX_BYTES: usize = 256;
const MAX_CALLS: usize = 64;
const HANDLES: i64 = 4;
const BOX_LIMIT: i64 = 1 << 20;

/// Which `wxOnAssert` the shim models.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssertHost {
    /// The production host: deferred (no unit ports the wx assertion handler).
    #[default]
    Deferred,
    /// A handler that records the call and returns, as wx 3.2.4's default handler does without
    /// a `wxApp`: the continuation is compared.
    Returning,
}

/// Shim options.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    pub assert_host: AssertHost,
}

enum Error {
    Invalid(String),
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

impl From<String> for Error {
    fn from(v: String) -> Self {
        Self::Invalid(v)
    }
}

impl From<&str> for Error {
    fn from(v: &str) -> Self {
        Self::Invalid(v.into())
    }
}

impl From<PlotError> for Error {
    fn from(e: PlotError) -> Self {
        match e {
            PlotError::Alloc { upstream } => {
                Self::Invalid(format!("allocation refused: {upstream}"))
            }
            PlotError::Undefined { .. } => Self::Invalid(UNDEFINED.into()),
            PlotError::Unported { upstream, unit } => Self::Unported { upstream, unit },
        }
    }
}

type Result<T> = core::result::Result<T, Error>;

// Decoding ---------------------------------------------------------------------------------------

/// An object with exactly the given fields.
fn keys(v: &Value, fields: &[&str]) -> Result<()> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}

/// An object with exactly `fields`, or those and `optional`; whether `optional` is present.
fn keys_optional(v: &Value, fields: &[&str], optional: &str) -> Result<bool> {
    let o = v.as_object().ok_or("expected object")?;
    let has = o.contains_key(optional);
    let expected = fields.len() + usize::from(has);
    if o.len() != expected || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(has)
}

fn field<'a>(v: &'a Value, name: &str) -> Result<&'a Value> {
    Ok(v.get(name).ok_or("unexpected or missing field")?)
}

fn text<'a>(v: &'a Map<String, Value>, name: &str) -> Result<&'a str> {
    Ok(v.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("expected string: {name}"))?)
}

fn boolean(v: &Value, name: &str) -> Result<bool> {
    Ok(v.as_bool()
        .ok_or_else(|| format!("expected bool: {name}"))?)
}

/// A JSON integer token within `[min, max]`, else `message`.
fn integer(v: &Value, min: i64, max: i64, message: &str) -> Result<i64> {
    let value = v
        .as_number()
        .and_then(serde_json::Number::as_i64)
        .filter(|n| (min..=max).contains(n));
    Ok(value.ok_or(message)?)
}

fn int32(v: &Value, name: &str) -> Result<i32> {
    let n = integer(
        v,
        i64::from(i32::MIN),
        i64::from(i32::MAX),
        &format!("integer out of range: {name}"),
    )?;
    Ok(i32::try_from(n).map_err(|_| format!("integer out of range: {name}"))?)
}

fn uint32(v: &Value, name: &str) -> Result<u32> {
    let n = integer(
        v,
        0,
        i64::from(u32::MAX),
        &format!("integer out of range: {name}"),
    )?;
    Ok(u32::try_from(n).map_err(|_| format!("integer out of range: {name}"))?)
}

fn uint64(v: &Value, name: &str) -> Result<u64> {
    Ok(v.as_number()
        .and_then(serde_json::Number::as_u64)
        .ok_or_else(|| format!("integer out of range: {name}"))?)
}

fn units(v: &Value, name: &str) -> Result<Vec<WChar>> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_UNITS)
        .ok_or_else(|| format!("expected units: {name}"))?;
    items.iter().map(|unit| int32(unit, name)).collect()
}

fn wx_text(v: &Value, name: &str) -> Result<WxString> {
    let units = units(v, name)?;
    WxString::from_units(&units).map_err(|_| Error::Invalid("string allocation refused".into()))
}

fn units_json(text: &WxString) -> Value {
    Value::Array(text.units().iter().map(|&u| json!(u)).collect())
}

fn list<'a>(v: &'a Value, name: &str) -> Result<&'a Vec<Value>> {
    Ok(v.as_array()
        .filter(|a| a.len() <= MAX_LIST)
        .ok_or_else(|| format!("expected list: {name}"))?)
}

fn hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        _ => None,
    }
}

/// A `std::string` as lower-case hex of its bytes.
fn bytes(v: &Value, name: &str) -> Result<Vec<u8>> {
    let message = format!("invalid hex: {name}");
    let hex = v.as_str().ok_or_else(|| message.clone())?.as_bytes();
    if hex.len() % 2 != 0 || hex.len() > 2 * MAX_BYTES {
        return Err(message.into());
    }
    hex.chunks(2)
        .map(|pair| match pair {
            [high, low] => match (hex_digit(*high), hex_digit(*low)) {
                (Some(h), Some(l)) => Ok(h * 16 + l),
                _ => Err(Error::Invalid(message.clone())),
            },
            _ => Err(Error::Invalid(message.clone())),
        })
        .collect()
}

fn bytes_json(bytes: &[u8]) -> Value {
    Value::String(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// A `double` as the 16 lower-case hex digits of its bits.
fn double(v: &Value, name: &str) -> Result<f64> {
    let message = format!("invalid hex: {name}");
    let hex = v.as_str().ok_or_else(|| message.clone())?;
    if hex.len() != 16 || !hex.bytes().all(|b| hex_digit(b).is_some()) {
        return Err(message.into());
    }
    let bits = u64::from_str_radix(hex, 16).map_err(|_| message.clone())?;
    Ok(f64::from_bits(bits))
}

fn bits(value: f64) -> Value {
    Value::String(format!("{:016x}", value.to_bits()))
}

fn point(v: &Value, name: &str) -> Result<Vector2I> {
    let message = format!("expected point: {name}");
    match v.as_array().map(Vec::as_slice) {
        Some([x, y]) => Ok(Vector2I::new(int32(x, name)?, int32(y, name)?)),
        _ => Err(message.into()),
    }
}

fn point_json(p: Vector2I) -> Value {
    json!([p.x, p.y])
}

/// null or a handle 0 to 3.
fn handle(v: &Value, name: &str) -> Result<Option<u64>> {
    if v.is_null() {
        return Ok(None);
    }
    let n = integer(v, 0, HANDLES - 1, &format!("expected handle: {name}"))?;
    Ok(Some(
        u64::try_from(n).map_err(|_| format!("expected handle: {name}"))?,
    ))
}

fn handle_json(h: Option<u64>) -> Value {
    h.map_or(Value::Null, |h| json!(h))
}

/// `{"r", "g", "b", "a", "text"}`: the bits of the components assigned to a default-constructed
/// COLOR4D, and whether `m_text` holds a string (the text "text").
fn color(v: &Value) -> Result<Color4D> {
    keys(v, &["r", "g", "b", "a", "text"])?;
    let mut c = Color4D::new();
    c.r = double(field(v, "r")?, "r")?;
    c.g = double(field(v, "g")?, "g")?;
    c.b = double(field(v, "b")?, "b")?;
    c.a = double(field(v, "a")?, "a")?;
    if boolean(field(v, "text")?, "text")? {
        let label: Vec<WChar> = "text".bytes().map(WChar::from).collect();
        let label = WxString::from_units(&label)
            .map_err(|_| Error::Invalid("string allocation refused".into()))?;
        c.m_text = Some(Rc::new(label));
    }
    Ok(c)
}

fn color_json(c: &Color4D) -> Value {
    json!({"r": bits(c.r), "g": bits(c.g), "b": bits(c.b), "a": bits(c.a), "text": c.m_text.is_some()})
}

/// `{"type", "size", "paper_id", "description"}`: the protected `PAGE_INFO` constructor.
fn page(v: &Value) -> Result<PageInfo> {
    keys(v, &["type", "size", "paper_id", "description"])?;
    let page_type = PageSizeType(int32(field(v, "type")?, "type")?);
    let size = match field(v, "size")?.as_array().map(Vec::as_slice) {
        Some([x, y]) => Vector2D::new(double(x, "size")?, double(y, "size")?),
        _ => return Err("expected size".into()),
    };
    let paper = integer(
        field(v, "paper_id")?,
        i64::from(WxPaperSize::MIN),
        i64::from(WxPaperSize::MAX),
        "integer out of range: paper_id",
    )?;
    let paper_id = i32::try_from(paper)
        .ok()
        .and_then(WxPaperSize::from_underlying)
        .ok_or("integer out of range: paper_id")?;
    let description = wx_text(field(v, "description")?, "description")?;
    Ok(PageInfo::from_parts(
        size,
        page_type,
        paper_id,
        &description,
    )?)
}

fn page_json(p: &PageInfo) -> Value {
    json!({
        "type": p.get_type().0,
        "size": [bits(p.get_width_mils()), bits(p.get_height_mils())],
        "portrait": p.is_portrait(),
        "paper_id": p.get_paper_id().underlying(),
        "description": units_json(p.get_page_format_description()),
    })
}

/// `{"pos": [x, y], "size": [w, h]}`, each within +/-2^20: `BOX2I( pos, size )`.
fn box2(v: &Value) -> Result<Box2I> {
    keys(v, &["pos", "size"])?;
    let mut values = [0i64; 4];
    let pairs = [field(v, "pos")?, field(v, "size")?];
    for (i, pair) in pairs.iter().enumerate() {
        match pair.as_array().map(Vec::as_slice) {
            Some([a, b]) => {
                for (j, item) in [a, b].iter().enumerate() {
                    let n = integer(item, -BOX_LIMIT, BOX_LIMIT, "integer out of range: box")?;
                    if let Some(slot) = values.get_mut(i * 2 + j) {
                        *slot = n;
                    }
                }
            }
            _ => return Err("expected box".into()),
        }
    }
    let [x, y, w, h] = values;
    let pos = Vector2I::new(
        i32::try_from(x).map_err(|_| "integer out of range: box")?,
        i32::try_from(y).map_err(|_| "integer out of range: box")?,
    );
    Box2I::new(pos, kicad_math::vector::Vector2::new(w, h))
        .map_err(|_| Error::Invalid("box refused".into()))
}

// Fixture plotters --------------------------------------------------------------------------------

/// The `base` fixture: overrides only the pure virtual functions; `PenTo` records its calls.
struct Recording {
    base: PlotterState,
    pen: Vec<(Vector2I, i8)>,
}

/// A pure virtual function no request reaches on the recording fixture.
fn unscripted<T>() -> PlotResult<T> {
    Err(PlotError::Undefined {
        upstream: "oracle fixture: unscripted pure virtual function",
    })
}

impl Plotter for Recording {
    fn plotter(&self) -> &PlotterState {
        &self.base
    }
    fn plotter_mut(&mut self) -> &mut PlotterState {
        &mut self.base
    }
    fn get_plotter_type(&self) -> PlotFormat {
        PlotFormat::UNDEFINED
    }
    fn start_plot(&mut self, _: &WxString) -> PlotResult<bool> {
        unscripted()
    }
    fn end_plot(&mut self) -> PlotResult<bool> {
        unscripted()
    }
    fn set_current_line_width(&mut self, _: i32, _: PlotData<'_>) -> PlotResult<()> {
        unscripted()
    }
    fn set_color(&mut self, _: &Color4D) -> PlotResult<()> {
        unscripted()
    }
    fn set_dash(&mut self, _: i32, _: LineStyle) -> PlotResult<()> {
        unscripted()
    }
    fn set_viewport(&mut self, _: Vector2I, _: f64, _: f64, _: bool) -> PlotResult<()> {
        unscripted()
    }
    fn rect(&mut self, _: Vector2I, _: Vector2I, _: FillT, _: i32, _: i32) -> PlotResult<()> {
        unscripted()
    }
    fn circle(&mut self, _: Vector2I, _: i32, _: FillT, _: i32) -> PlotResult<()> {
        unscripted()
    }
    fn pen_to(&mut self, pos: Vector2I, plume: i8) -> PlotResult<()> {
        self.pen.push((pos, plume));
        Ok(())
    }
    fn plot_poly(&mut self, _: &[Vector2I], _: FillT, _: i32, _: PlotData<'_>) -> PlotResult<()> {
        unscripted()
    }
    fn flash_pad_circle(&mut self, _: Vector2I, _: i32, _: PlotData<'_>) -> PlotResult<()> {
        unscripted()
    }
    fn flash_pad_oval(
        &mut self,
        _: Vector2I,
        _: Vector2I,
        _: &EdaAngle,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        unscripted()
    }
    fn flash_pad_rect(
        &mut self,
        _: Vector2I,
        _: Vector2I,
        _: &EdaAngle,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        unscripted()
    }
    fn flash_pad_round_rect(
        &mut self,
        _: Vector2I,
        _: Vector2I,
        _: i32,
        _: &EdaAngle,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        unscripted()
    }
    fn flash_pad_custom(
        &mut self,
        _: Vector2I,
        _: Vector2I,
        _: &EdaAngle,
        _: Option<&mut ShapePolySet>,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        unscripted()
    }
    fn flash_pad_trapez(
        &mut self,
        _: Vector2I,
        _: &[Vector2I; 4],
        _: &EdaAngle,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        unscripted()
    }
    fn flash_regular_polygon(
        &mut self,
        _: Vector2I,
        _: i32,
        _: i32,
        _: &EdaAngle,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        unscripted()
    }
}

/// The fixture of one kind.
enum Fixture {
    Base(Recording),
    Dxf(DxfPlotter),
    Gerber(GerberPlotter),
    Png(PngPlotter),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Base,
    Dxf,
    Gerber,
    Png,
}

fn kind(v: &Map<String, Value>) -> Result<Kind> {
    match text(v, "kind")? {
        "base" => Ok(Kind::Base),
        "dxf" => Ok(Kind::Dxf),
        "gerber" => Ok(Kind::Gerber),
        "png" => Ok(Kind::Png),
        _ => Err("unknown kind".into()),
    }
}

const BASE_FIELDS: [&str; 26] = [
    "plot_scale",
    "ius_per_decimil",
    "iu_per_device_unit",
    "plot_offset",
    "plot_mirror",
    "mirror_is_horizontal",
    "yaxis_reversed",
    "color_mode",
    "negative_mode",
    "current_pen_width",
    "pen_state",
    "pen_lastpos",
    "creator",
    "filename",
    "title",
    "author",
    "subject",
    "page",
    "paper_size",
    "header_extra_lines",
    "render_settings",
    "project",
    "layers_to_export",
    "layer",
    "plotted_footprints",
    "output_file",
];

fn layers(v: &Value, name: &str) -> Result<Vec<(PcbLayerId, WxString)>> {
    list(v, name)?
        .iter()
        .map(|item| match item.as_array().map(Vec::as_slice) {
            Some([layer, text]) => Ok((PcbLayerId(int32(layer, name)?), wx_text(text, name)?)),
            _ => Err(Error::Invalid(format!("expected layer: {name}"))),
        })
        .collect()
}

fn layers_json(layers: &[(PcbLayerId, WxString)]) -> Value {
    Value::Array(
        layers
            .iter()
            .map(|(layer, name)| json!([layer.0, units_json(name)]))
            .collect(),
    )
}

/// The base members from `{"base": {...}}`, decoded in `BASE_FIELDS` order.
fn base_state(v: &Value) -> Result<PlotterState> {
    keys(v, &BASE_FIELDS)?;
    let f = |name| field(v, name);
    let plot_scale = double(f("plot_scale")?, "plot_scale")?;
    let ius_per_decimil = double(f("ius_per_decimil")?, "ius_per_decimil")?;
    let iu_per_device_unit = double(f("iu_per_device_unit")?, "iu_per_device_unit")?;
    let plot_offset = point(f("plot_offset")?, "plot_offset")?;
    let plot_mirror = boolean(f("plot_mirror")?, "plot_mirror")?;
    let mirror_is_horizontal = boolean(f("mirror_is_horizontal")?, "mirror_is_horizontal")?;
    let yaxis_reversed = boolean(f("yaxis_reversed")?, "yaxis_reversed")?;
    let color_mode = boolean(f("color_mode")?, "color_mode")?;
    let negative_mode = boolean(f("negative_mode")?, "negative_mode")?;
    let current_pen_width = int32(f("current_pen_width")?, "current_pen_width")?;
    let pen_state = integer(
        f("pen_state")?,
        -128,
        127,
        "integer out of range: pen_state",
    )?;
    let pen_lastpos = point(f("pen_lastpos")?, "pen_lastpos")?;
    let creator = wx_text(f("creator")?, "creator")?;
    let filename = wx_text(f("filename")?, "filename")?;
    let title = wx_text(f("title")?, "title")?;
    let author = wx_text(f("author")?, "author")?;
    let subject = wx_text(f("subject")?, "subject")?;
    let page_info = page(f("page")?)?;
    let paper_size = point(f("paper_size")?, "paper_size")?;
    let header_extra_lines = list(f("header_extra_lines")?, "header_extra_lines")?
        .iter()
        .map(|line| wx_text(line, "header_extra_lines"))
        .collect::<Result<Vec<_>>>()?;
    let render_settings = handle(f("render_settings")?, "render_settings")?;
    let project = handle(f("project")?, "project")?;
    let layers_to_export = layers(f("layers_to_export")?, "layers_to_export")?;
    let layer = int32(f("layer")?, "layer")?;
    let mut plotted_footprints = BTreeSet::new();
    for item in list(f("plotted_footprints")?, "plotted_footprints")? {
        plotted_footprints.insert(handle(item, "plotted_footprints")?.map(FootprintHandle));
    }
    if !f("output_file")?.is_null() {
        return Err("expected null: output_file".into());
    }
    Ok(PlotterState {
        plot_scale,
        ius_per_decimil,
        iu_per_device_unit,
        plot_offset,
        plot_mirror,
        mirror_is_horizontal,
        yaxis_reversed,
        output_file: None,
        color_mode,
        negative_mode,
        current_pen_width,
        pen_state: i8::try_from(pen_state).map_err(|_| "integer out of range: pen_state")?,
        pen_lastpos,
        creator,
        filename,
        title,
        author,
        subject,
        page_info,
        paper_size,
        header_extra_lines,
        render_settings: render_settings.map(RenderSettingsHandle),
        project: project.map(ProjectHandle),
        layers_to_export,
        layer: PcbLayerId(layer),
        plotted_footprints,
    })
}

fn base_json(s: &PlotterState) -> Value {
    json!({
        "plot_scale": bits(s.plot_scale),
        "ius_per_decimil": bits(s.ius_per_decimil),
        "iu_per_device_unit": bits(s.iu_per_device_unit),
        "plot_offset": point_json(s.plot_offset),
        "plot_mirror": s.plot_mirror,
        "mirror_is_horizontal": s.mirror_is_horizontal,
        "yaxis_reversed": s.yaxis_reversed,
        "output_file": handle_json(s.output_file.map(|h| h.0)),
        "color_mode": s.color_mode,
        "negative_mode": s.negative_mode,
        "current_pen_width": s.current_pen_width,
        "pen_state": s.pen_state,
        "pen_lastpos": point_json(s.pen_lastpos),
        "creator": units_json(&s.creator),
        "filename": units_json(&s.filename),
        "title": units_json(&s.title),
        "author": units_json(&s.author),
        "subject": units_json(&s.subject),
        "page": page_json(&s.page_info),
        "paper_size": point_json(s.paper_size),
        "header_extra_lines": Value::Array(s.header_extra_lines.iter().map(units_json).collect()),
        "render_settings": handle_json(s.render_settings.map(|h| h.0)),
        "project": handle_json(s.project.map(|h| h.0)),
        "layers_to_export": layers_json(&s.layers_to_export),
        "layer": s.layer.0,
        "plotted_footprints": Value::Array(
            s.plotted_footprints.iter().map(|h| handle_json(h.map(|h| h.0))).collect()),
    })
}

const DXF_FIELDS: [&str; 14] = [
    "text_as_lines",
    "current_color",
    "current_line_type",
    "plot_units",
    "unit_scaling_factor",
    "measurement_directive",
    "ins_units",
    "handle",
    "model_space_handle",
    "dxf_layouts",
    "named_object_dict_handle",
    "layout_dict_handle",
    "plot_style_name_dict_handle",
    "plot_style_normal_handle",
];

fn dxf_layout(layout: &Value) -> Result<DxfLayout> {
    keys(
        layout,
        &[
            "name",
            "block_name",
            "block_record_handle",
            "layout_handle",
            "is_paper_space",
        ],
    )?;
    let f = |name| field(layout, name);
    Ok(DxfLayout {
        name: bytes(f("name")?, "name")?,
        block_name: bytes(f("block_name")?, "block_name")?,
        block_record_handle: bytes(f("block_record_handle")?, "block_record_handle")?,
        layout_handle: bytes(f("layout_handle")?, "layout_handle")?,
        is_paper_space: boolean(f("is_paper_space")?, "is_paper_space")?,
    })
}

/// The DXF members, decoded in `DXF_FIELDS` order.
fn dxf_state(base: PlotterState, v: &Value) -> Result<DxfPlotter> {
    keys(v, &DXF_FIELDS)?;
    let f = |name| field(v, name);
    Ok(DxfPlotter {
        base,
        text_as_lines: boolean(f("text_as_lines")?, "text_as_lines")?,
        current_color: color(f("current_color")?)?,
        current_line_type: LineStyle(int32(f("current_line_type")?, "current_line_type")?),
        plot_units: DxfUnits(int32(f("plot_units")?, "plot_units")?),
        unit_scaling_factor: double(f("unit_scaling_factor")?, "unit_scaling_factor")?,
        measurement_directive: uint32(f("measurement_directive")?, "measurement_directive")?,
        ins_units: uint32(f("ins_units")?, "ins_units")?,
        handle: uint64(f("handle")?, "handle")?,
        model_space_handle: bytes(f("model_space_handle")?, "model_space_handle")?,
        dxf_layouts: list(f("dxf_layouts")?, "dxf_layouts")?
            .iter()
            .map(dxf_layout)
            .collect::<Result<Vec<_>>>()?,
        named_object_dict_handle: bytes(
            f("named_object_dict_handle")?,
            "named_object_dict_handle",
        )?,
        layout_dict_handle: bytes(f("layout_dict_handle")?, "layout_dict_handle")?,
        plot_style_name_dict_handle: bytes(
            f("plot_style_name_dict_handle")?,
            "plot_style_name_dict_handle",
        )?,
        plot_style_normal_handle: bytes(
            f("plot_style_normal_handle")?,
            "plot_style_normal_handle",
        )?,
    })
}

fn dxf_json(p: &DxfPlotter) -> Value {
    json!({
        "text_as_lines": p.text_as_lines,
        "current_color": color_json(&p.current_color),
        "current_line_type": p.current_line_type.0,
        "plot_units": p.plot_units.0,
        "unit_scaling_factor": bits(p.unit_scaling_factor),
        "measurement_directive": p.measurement_directive,
        "ins_units": p.ins_units,
        "handle": p.handle,
        "model_space_handle": bytes_json(&p.model_space_handle),
        "dxf_layouts": Value::Array(p.dxf_layouts.iter().map(|l| json!({
            "name": bytes_json(&l.name),
            "block_name": bytes_json(&l.block_name),
            "block_record_handle": bytes_json(&l.block_record_handle),
            "layout_handle": bytes_json(&l.layout_handle),
            "is_paper_space": l.is_paper_space,
        })).collect()),
        "named_object_dict_handle": bytes_json(&p.named_object_dict_handle),
        "layout_dict_handle": bytes_json(&p.layout_dict_handle),
        "plot_style_name_dict_handle": bytes_json(&p.plot_style_name_dict_handle),
        "plot_style_normal_handle": bytes_json(&p.plot_style_normal_handle),
    })
}

const GERBER_FIELDS: [&str; 14] = [
    "object_attributes_dictionary",
    "aperture_attribute",
    "work_filename",
    "current_aperture_idx",
    "has_aperture_round_rect",
    "has_aperture_rot_oval",
    "has_aperture_rot_rect",
    "has_aperture_outline_4p",
    "has_aperture_chamfered_rect",
    "gerber_unit_inch",
    "gerber_unit_fmt",
    "gerber_disable_apert_macros",
    "use_x2_format",
    "use_net_attributes",
];

fn gerber_state(base: PlotterState, v: &Value) -> Result<GerberPlotter> {
    keys(v, &GERBER_FIELDS)?;
    let f = |name| field(v, name);
    let b = |name: &str| -> Result<bool> { boolean(field(v, name)?, name) };
    Ok(GerberPlotter {
        base,
        object_attributes_dictionary: bytes(
            f("object_attributes_dictionary")?,
            "object_attributes_dictionary",
        )?,
        aperture_attribute: int32(f("aperture_attribute")?, "aperture_attribute")?,
        work_file: None,
        final_file: None,
        work_filename: wx_text(f("work_filename")?, "work_filename")?,
        apertures: Vec::new(),
        current_aperture_idx: int32(f("current_aperture_idx")?, "current_aperture_idx")?,
        has_aperture_round_rect: b("has_aperture_round_rect")?,
        has_aperture_rot_oval: b("has_aperture_rot_oval")?,
        has_aperture_rot_rect: b("has_aperture_rot_rect")?,
        has_aperture_outline_4p: b("has_aperture_outline_4p")?,
        has_aperture_chamfered_rect: b("has_aperture_chamfered_rect")?,
        gerber_unit_inch: b("gerber_unit_inch")?,
        gerber_unit_fmt: int32(f("gerber_unit_fmt")?, "gerber_unit_fmt")?,
        gerber_disable_apert_macros: b("gerber_disable_apert_macros")?,
        use_x2_format: b("use_x2_format")?,
        use_net_attributes: b("use_net_attributes")?,
        am_freepoly_list: AperMacroFreepolyList::default(),
    })
}

fn gerber_json(p: &GerberPlotter) -> Value {
    json!({
        "object_attributes_dictionary": bytes_json(&p.object_attributes_dictionary),
        "aperture_attribute": p.aperture_attribute,
        "work_file": handle_json(p.work_file.map(|h| h.0)),
        "final_file": handle_json(p.final_file.map(|h| h.0)),
        "work_filename": units_json(&p.work_filename),
        "apertures": p.apertures.len(),
        "current_aperture_idx": p.current_aperture_idx,
        "has_aperture_round_rect": p.has_aperture_round_rect,
        "has_aperture_rot_oval": p.has_aperture_rot_oval,
        "has_aperture_rot_rect": p.has_aperture_rot_rect,
        "has_aperture_outline_4p": p.has_aperture_outline_4p,
        "has_aperture_chamfered_rect": p.has_aperture_chamfered_rect,
        "gerber_unit_inch": p.gerber_unit_inch,
        "gerber_unit_fmt": p.gerber_unit_fmt,
        "gerber_disable_apert_macros": p.gerber_disable_apert_macros,
        "use_x2_format": p.use_x2_format,
        "use_net_attributes": p.use_net_attributes,
        "am_freepoly_list": p.am_freepoly_list.am_list.len(),
    })
}

fn png_state(base: PlotterState, v: &Value) -> Result<PngPlotter> {
    keys(
        v,
        &[
            "dpi",
            "width",
            "height",
            "antialias",
            "background_color",
            "current_color",
        ],
    )?;
    let f = |name| field(v, name);
    Ok(PngPlotter {
        base,
        surface: None,
        context: None,
        dpi: int32(f("dpi")?, "dpi")?,
        width: int32(f("width")?, "width")?,
        height: int32(f("height")?, "height")?,
        antialias: boolean(f("antialias")?, "antialias")?,
        background_color: color(f("background_color")?)?,
        current_color: color(f("current_color")?)?,
    })
}

/// The PNG members are private in C++: those the header's accessors read through them, the
/// current colour and the Cairo handles (identities, `null` when none) directly.
fn png_json(p: &PngPlotter) -> Value {
    json!({
        "resolution": p.get_resolution(),
        "pixel_width": p.get_pixel_width(),
        "pixel_height": p.get_pixel_height(),
        "antialias": p.get_antialias(),
        "background_color": color_json(&p.get_background_color()),
        "y_axis_reversed": p.get_y_axis_reversed(),
        "current_color": color_json(&p.current_color),
        "surface": handle_json(p.surface.map(|h| h.0)),
        "context": handle_json(p.context.map(|h| h.0)),
    })
}

fn fixture(kind: Kind, v: &Value) -> Result<Fixture> {
    let o = v.as_object().ok_or("expected object")?;
    let extra = match kind {
        Kind::Base => None,
        Kind::Dxf => Some("dxf"),
        Kind::Gerber => Some("gerber"),
        Kind::Png => Some("png"),
    };
    match extra {
        None => keys(v, &["base"])?,
        Some(name) => keys(v, &["base", name])?,
    }
    let base = base_state(o.get("base").ok_or("unexpected or missing field")?)?;
    Ok(match (kind, extra) {
        (Kind::Base, _) => Fixture::Base(Recording {
            base,
            pen: Vec::new(),
        }),
        (Kind::Dxf, Some(name)) => Fixture::Dxf(dxf_state(base, field(v, name)?)?),
        (Kind::Gerber, Some(name)) => Fixture::Gerber(gerber_state(base, field(v, name)?)?),
        (Kind::Png, Some(name)) => Fixture::Png(png_state(base, field(v, name)?)?),
        _ => return Err("unknown kind".into()),
    })
}

impl Fixture {
    fn plotter(&mut self) -> &mut dyn Plotter {
        match self {
            Self::Base(p) => p,
            Self::Dxf(p) => p,
            Self::Gerber(p) => p,
            Self::Png(p) => p,
        }
    }

    fn state(&mut self) -> Value {
        let base = base_json(self.plotter().plotter());
        match self {
            Self::Base(_) => json!({"base": base}),
            Self::Dxf(p) => json!({"base": base, "dxf": dxf_json(p)}),
            Self::Gerber(p) => json!({"base": base, "gerber": gerber_json(p)}),
            Self::Png(p) => json!({"base": base, "png": png_json(p)}),
        }
    }

    fn take_pen(&mut self) -> Value {
        match self {
            Self::Base(p) => Value::Array(
                p.pen
                    .drain(..)
                    .map(|(pos, plume)| json!([pos.x, pos.y, plume]))
                    .collect(),
            ),
            _ => Value::Array(Vec::new()),
        }
    }
}

// Calls --------------------------------------------------------------------------------------------

/// The calls every kind accepts: the base class's non-virtual members and virtual defaults no
/// format plotter overrides out-of-line.
const COMMON: [&str; 34] = [
    "set_negative",
    "set_color_mode",
    "get_color_mode",
    "set_render_settings",
    "render_settings",
    "set_page_settings",
    "page_settings",
    "set_plot_mirrored",
    "get_plot_mirrored",
    "get_current_line_width",
    "set_creator",
    "set_title",
    "set_author",
    "set_subject",
    "add_line_to_header",
    "clear_header_lines_list",
    "set_layers_to_export",
    "get_layer",
    "set_layer",
    "mark_footprint_plotted",
    "was_footprint_plotted",
    "clear_plotted_footprints",
    "get_ius_per_decimil",
    "get_plotter_arc_low_def",
    "get_plotter_arc_high_def",
    "hyperlink_box",
    "hyperlink_menu",
    "bookmark",
    "set_text_mode",
    "set_svg_coordinates_format",
    "set_plot_bbox",
    "get_plot_offset_user_units",
    "get_plot_scale",
    "get_plotter_type",
];

/// `PLOTTER`'s pure virtual functions among the calls (with `get_plotter_type` in `COMMON`).
const PURE_VIRTUAL: [&str; 3] = ["set_current_line_width", "set_dash", "set_color"];

/// Whether `name` is a member of `kind`'s static type (`PLOTTER` for the base fixture).
fn member(kind: Kind, name: &str) -> bool {
    let plotter = [
        "move_to",
        "line_to",
        "finish_to",
        "pen_finish",
        "set_layer_polarity",
        "set_gerber_coordinates_format",
        "start_block",
        "end_block",
    ];
    if COMMON.contains(&name) || plotter.contains(&name) || PURE_VIRTUAL.contains(&name) {
        return true;
    }
    match kind {
        Kind::Base => false,
        Kind::Dxf => [
            "get_units",
            "get_unit_scaling",
            "get_measurement_directive",
            "get_ins_units",
        ]
        .contains(&name),
        Kind::Gerber => [
            "use_x2_format",
            "use_x2_net_attributes",
            "disable_apert_macros",
        ]
        .contains(&name),
        Kind::Png => [
            "set_resolution",
            "get_resolution",
            "set_pixel_size",
            "get_pixel_width",
            "get_pixel_height",
            "set_background_color",
            "get_background_color",
            "set_antialias",
            "get_antialias",
            "set_y_axis_reversed",
            "get_y_axis_reversed",
        ]
        .contains(&name),
    }
}

/// Refuses a call this harness cannot run on a fixture of `kind`: one that is no member of its
/// static type (malformed), or a pure virtual function of the base fixture, which has no KiCad
/// body (a harness limit). A call reaching a format plotter's out-of-line override runs into
/// that member's `Unported` deferral.
fn check_call(kind: Kind, name: &str) -> Result<()> {
    if !member(kind, name) {
        return Err(format!("call not a member: {name}").into());
    }
    if kind == Kind::Base && (name == "get_plotter_type" || PURE_VIRTUAL.contains(&name)) {
        return Err(format!("call not available: {name}").into());
    }
    Ok(())
}

/// A decoded call.
enum Arg {
    None,
    Bool(bool),
    Int(i32),
    Uint(u32),
    Handle(Option<u64>),
    Text(WxString),
    Page(PageInfo),
    Layers(Vec<(PcbLayerId, WxString)>),
    Point(Vector2I),
    BoxText(Box2I, WxString),
    BoxTexts(Box2I, Vec<WxString>),
    Bookmark(Box2I, WxString, Option<WxString>),
    Box(Box2I),
    Gerber(i32, Option<bool>),
    Width(i32, Option<Option<u64>>),
    Dash(i32, LineStyle),
    Color(Color4D),
    Size(i32, i32),
}

struct Call {
    name: String,
    arg: Arg,
}

const NO_ARGS: [&str; 25] = [
    "get_color_mode",
    "render_settings",
    "page_settings",
    "get_plot_mirrored",
    "get_current_line_width",
    "clear_header_lines_list",
    "get_layer",
    "clear_plotted_footprints",
    "get_ius_per_decimil",
    "get_plotter_arc_low_def",
    "get_plotter_arc_high_def",
    "pen_finish",
    "get_plot_offset_user_units",
    "get_plot_scale",
    "get_plotter_type",
    "get_units",
    "get_unit_scaling",
    "get_measurement_directive",
    "get_ins_units",
    "get_resolution",
    "get_pixel_width",
    "get_pixel_height",
    "get_background_color",
    "get_antialias",
    "get_y_axis_reversed",
];

const BOOL_ARGS: [&str; 9] = [
    "set_negative",
    "set_color_mode",
    "set_plot_mirrored",
    "set_layer_polarity",
    "use_x2_format",
    "use_x2_net_attributes",
    "disable_apert_macros",
    "set_antialias",
    "set_y_axis_reversed",
];

const TEXT_ARGS: [&str; 5] = [
    "set_creator",
    "set_title",
    "set_author",
    "set_subject",
    "add_line_to_header",
];

fn call(v: &Value) -> Result<Call> {
    let o = v.as_object().ok_or("expected object")?;
    let name = text(o, "call")?.to_string();
    let n = name.as_str();
    let arg = if NO_ARGS.contains(&n) {
        keys(v, &["call"])?;
        Arg::None
    } else if BOOL_ARGS.contains(&n) {
        keys(v, &["call", "value"])?;
        Arg::Bool(boolean(field(v, "value")?, "value")?)
    } else if TEXT_ARGS.contains(&n) {
        keys(v, &["call", "text"])?;
        Arg::Text(wx_text(field(v, "text")?, "text")?)
    } else {
        match n {
            "set_render_settings"
            | "mark_footprint_plotted"
            | "was_footprint_plotted"
            | "start_block"
            | "end_block" => {
                let key = if n.ends_with("block") {
                    "data"
                } else {
                    "handle"
                };
                keys(v, &["call", key])?;
                Arg::Handle(handle(field(v, key)?, key)?)
            }
            "set_page_settings" => {
                keys(v, &["call", "page"])?;
                Arg::Page(page(field(v, "page")?)?)
            }
            "set_layers_to_export" => {
                keys(v, &["call", "layers"])?;
                Arg::Layers(layers(field(v, "layers")?, "layers")?)
            }
            "set_layer" => {
                keys(v, &["call", "layer"])?;
                Arg::Int(int32(field(v, "layer")?, "layer")?)
            }
            "set_text_mode" => {
                keys(v, &["call", "mode"])?;
                Arg::Int(int32(field(v, "mode")?, "mode")?)
            }
            "set_resolution" => {
                keys(v, &["call", "dpi"])?;
                Arg::Int(int32(field(v, "dpi")?, "dpi")?)
            }
            "set_svg_coordinates_format" => {
                keys(v, &["call", "precision"])?;
                Arg::Uint(uint32(field(v, "precision")?, "precision")?)
            }
            "move_to" | "line_to" | "finish_to" => {
                keys(v, &["call", "pos"])?;
                Arg::Point(point(field(v, "pos")?, "pos")?)
            }
            "hyperlink_box" => {
                keys(v, &["call", "box", "url"])?;
                Arg::BoxText(box2(field(v, "box")?)?, wx_text(field(v, "url")?, "url")?)
            }
            "hyperlink_menu" => {
                keys(v, &["call", "box", "urls"])?;
                let target = box2(field(v, "box")?)?;
                let urls = list(field(v, "urls")?, "urls")?
                    .iter()
                    .map(|u| wx_text(u, "urls"))
                    .collect::<Result<Vec<_>>>()?;
                Arg::BoxTexts(target, urls)
            }
            "bookmark" => {
                let has_group = keys_optional(v, &["call", "box", "name"], "group")?;
                let target = box2(field(v, "box")?)?;
                let label = wx_text(field(v, "name")?, "name")?;
                let group = if has_group {
                    Some(wx_text(field(v, "group")?, "group")?)
                } else {
                    None
                };
                Arg::Bookmark(target, label, group)
            }
            "set_plot_bbox" => {
                keys(v, &["call", "box"])?;
                Arg::Box(box2(field(v, "box")?)?)
            }
            "set_gerber_coordinates_format" => {
                let has_inches = keys_optional(v, &["call", "resolution"], "inches")?;
                let resolution = int32(field(v, "resolution")?, "resolution")?;
                let inches = if has_inches {
                    Some(boolean(field(v, "inches")?, "inches")?)
                } else {
                    None
                };
                Arg::Gerber(resolution, inches)
            }
            "set_current_line_width" => {
                let has_data = keys_optional(v, &["call", "width"], "data")?;
                let width = int32(field(v, "width")?, "width")?;
                let data = if has_data {
                    Some(handle(field(v, "data")?, "data")?)
                } else {
                    None
                };
                Arg::Width(width, data)
            }
            "set_dash" => {
                keys(v, &["call", "width", "style"])?;
                Arg::Dash(
                    int32(field(v, "width")?, "width")?,
                    LineStyle(int32(field(v, "style")?, "style")?),
                )
            }
            "set_color" | "set_background_color" => {
                keys(v, &["call", "color"])?;
                Arg::Color(color(field(v, "color")?)?)
            }
            "set_pixel_size" => {
                keys(v, &["call", "width", "height"])?;
                Arg::Size(
                    int32(field(v, "width")?, "width")?,
                    int32(field(v, "height")?, "height")?,
                )
            }
            _ => return Err("unknown call".into()),
        }
    };
    Ok(Call { name, arg })
}

fn calls(v: &Value) -> Result<Vec<Call>> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_CALLS)
        .ok_or("expected calls")?;
    items.iter().map(call).collect()
}

/// Auxiliary data stands for the handle's object; the default bodies ignore it.
struct DataObject(#[allow(dead_code)] u64);

fn data_arg(handle: Option<u64>) -> Option<DataObject> {
    handle.map(DataObject)
}

/// A mismatch between a decoded call and its argument shape (never reached).
fn shape() -> Error {
    Error::Invalid("decoded call has no invocation".into())
}

/// One call on the fixture; returns its observable value.
fn invoke(fixture: &mut Fixture, c: &Call) -> Result<Value> {
    let n = c.name.as_str();
    // Format plotter members first (static binding), then PLOTTER members through dyn Plotter.
    match (&mut *fixture, n, &c.arg) {
        (Fixture::Dxf(p), "get_units", Arg::None) => return Ok(json!(p.get_units().0)),
        (Fixture::Dxf(p), "get_unit_scaling", Arg::None) => return Ok(bits(p.get_unit_scaling())),
        (Fixture::Dxf(p), "get_measurement_directive", Arg::None) => {
            return Ok(json!(p.get_measurement_directive()))
        }
        (Fixture::Dxf(p), "get_ins_units", Arg::None) => return Ok(json!(p.get_ins_units())),
        (Fixture::Gerber(p), "use_x2_format", Arg::Bool(b)) => {
            p.use_x2_format(*b);
            return Ok(Value::Null);
        }
        (Fixture::Gerber(p), "use_x2_net_attributes", Arg::Bool(b)) => {
            p.use_x2_net_attributes(*b);
            return Ok(Value::Null);
        }
        (Fixture::Gerber(p), "disable_apert_macros", Arg::Bool(b)) => {
            p.disable_apert_macros(*b);
            return Ok(Value::Null);
        }
        (Fixture::Png(p), "set_resolution", Arg::Int(dpi)) => {
            p.set_resolution(*dpi);
            return Ok(Value::Null);
        }
        (Fixture::Png(p), "get_resolution", Arg::None) => return Ok(json!(p.get_resolution())),
        (Fixture::Png(p), "set_pixel_size", Arg::Size(w, h)) => {
            p.set_pixel_size(*w, *h);
            return Ok(Value::Null);
        }
        (Fixture::Png(p), "get_pixel_width", Arg::None) => return Ok(json!(p.get_pixel_width())),
        (Fixture::Png(p), "get_pixel_height", Arg::None) => return Ok(json!(p.get_pixel_height())),
        (Fixture::Png(p), "set_background_color", Arg::Color(color)) => {
            p.set_background_color(color);
            return Ok(Value::Null);
        }
        (Fixture::Png(p), "get_background_color", Arg::None) => {
            return Ok(color_json(&p.get_background_color()))
        }
        (Fixture::Png(p), "set_antialias", Arg::Bool(b)) => {
            p.set_antialias(*b);
            return Ok(Value::Null);
        }
        (Fixture::Png(p), "get_antialias", Arg::None) => return Ok(json!(p.get_antialias())),
        (Fixture::Png(p), "set_y_axis_reversed", Arg::Bool(b)) => {
            p.set_y_axis_reversed(*b);
            return Ok(Value::Null);
        }
        (Fixture::Png(p), "get_y_axis_reversed", Arg::None) => {
            return Ok(json!(p.get_y_axis_reversed()))
        }
        _ => {}
    }
    let p = fixture.plotter();
    let empty = WxString::new();
    Ok(match (n, &c.arg) {
        ("set_negative", Arg::Bool(b)) => {
            p.set_negative(*b)?;
            Value::Null
        }
        ("set_color_mode", Arg::Bool(b)) => {
            p.set_color_mode(*b)?;
            Value::Null
        }
        ("get_color_mode", Arg::None) => json!(p.get_color_mode()),
        ("set_render_settings", Arg::Handle(h)) => {
            p.set_render_settings(h.map(RenderSettingsHandle));
            Value::Null
        }
        ("render_settings", Arg::None) => handle_json(p.render_settings().map(|h| h.0)),
        ("set_page_settings", Arg::Page(page)) => {
            p.set_page_settings(page)?;
            Value::Null
        }
        ("page_settings", Arg::None) => page_json(p.page_settings()),
        ("set_plot_mirrored", Arg::Bool(b)) => {
            p.set_plot_mirrored(*b);
            Value::Null
        }
        ("get_plot_mirrored", Arg::None) => json!(p.get_plot_mirrored()),
        ("get_current_line_width", Arg::None) => json!(p.get_current_line_width()),
        ("set_creator", Arg::Text(t)) => {
            p.set_creator(t)?;
            Value::Null
        }
        ("set_title", Arg::Text(t)) => {
            p.set_title(t)?;
            Value::Null
        }
        ("set_author", Arg::Text(t)) => {
            p.set_author(t)?;
            Value::Null
        }
        ("set_subject", Arg::Text(t)) => {
            p.set_subject(t)?;
            Value::Null
        }
        ("add_line_to_header", Arg::Text(t)) => {
            p.add_line_to_header(t)?;
            Value::Null
        }
        ("clear_header_lines_list", Arg::None) => {
            p.clear_header_lines_list();
            Value::Null
        }
        ("set_layers_to_export", Arg::Layers(layers)) => {
            p.set_layers_to_export(layers)?;
            Value::Null
        }
        ("get_layer", Arg::None) => json!(p.get_layer().0),
        ("set_layer", Arg::Int(layer)) => {
            p.set_layer(PcbLayerId(*layer));
            Value::Null
        }
        ("mark_footprint_plotted", Arg::Handle(h)) => {
            p.mark_footprint_plotted(h.map(FootprintHandle));
            Value::Null
        }
        ("was_footprint_plotted", Arg::Handle(h)) => {
            json!(p.was_footprint_plotted(h.map(FootprintHandle)))
        }
        ("clear_plotted_footprints", Arg::None) => {
            p.clear_plotted_footprints();
            Value::Null
        }
        ("get_ius_per_decimil", Arg::None) => bits(p.get_ius_per_decimil()),
        ("get_plotter_arc_low_def", Arg::None) => json!(p.get_plotter_arc_low_def()?),
        ("get_plotter_arc_high_def", Arg::None) => json!(p.get_plotter_arc_high_def()?),
        ("move_to", Arg::Point(pos)) => {
            p.move_to(*pos)?;
            Value::Null
        }
        ("line_to", Arg::Point(pos)) => {
            p.line_to(*pos)?;
            Value::Null
        }
        ("finish_to", Arg::Point(pos)) => {
            p.finish_to(*pos)?;
            Value::Null
        }
        ("pen_finish", Arg::None) => {
            p.pen_finish()?;
            Value::Null
        }
        ("hyperlink_box", Arg::BoxText(target, url)) => {
            p.hyperlink_box(target, url)?;
            Value::Null
        }
        ("hyperlink_menu", Arg::BoxTexts(target, urls)) => {
            p.hyperlink_menu(target, urls)?;
            Value::Null
        }
        ("bookmark", Arg::Bookmark(target, label, group)) => {
            p.bookmark(target, label, group.as_ref().unwrap_or(&empty))?;
            Value::Null
        }
        ("set_layer_polarity", Arg::Bool(b)) => {
            p.set_layer_polarity(*b)?;
            Value::Null
        }
        ("set_text_mode", Arg::Int(mode)) => {
            p.set_text_mode(PlotTextMode(*mode))?;
            Value::Null
        }
        ("set_gerber_coordinates_format", Arg::Gerber(resolution, inches)) => {
            // The default argument of the static type PLOTTER: aUseInches = false.
            p.set_gerber_coordinates_format(*resolution, inches.unwrap_or(false))?;
            Value::Null
        }
        ("set_svg_coordinates_format", Arg::Uint(precision)) => {
            p.set_svg_coordinates_format(*precision)?;
            Value::Null
        }
        ("set_plot_bbox", Arg::Box(target)) => {
            p.set_plot_bbox(target)?;
            Value::Null
        }
        ("start_block", Arg::Handle(h)) => {
            let mut data = data_arg(*h);
            p.start_block(data.as_mut().map(|d| d as &mut dyn std::any::Any))?;
            Value::Null
        }
        ("end_block", Arg::Handle(h)) => {
            let mut data = data_arg(*h);
            p.end_block(data.as_mut().map(|d| d as &mut dyn std::any::Any))?;
            Value::Null
        }
        ("get_plot_offset_user_units", Arg::None) => point_json(p.get_plot_offset_user_units()),
        ("get_plot_scale", Arg::None) => bits(p.get_plot_scale()),
        ("get_plotter_type", Arg::None) => json!(p.get_plotter_type().0),
        ("set_current_line_width", Arg::Width(width, data)) => {
            // The default argument aData = nullptr.
            let mut data = data_arg(data.flatten());
            p.set_current_line_width(*width, data.as_mut().map(|d| d as &mut dyn std::any::Any))?;
            Value::Null
        }
        ("set_dash", Arg::Dash(width, style)) => {
            p.set_dash(*width, *style)?;
            Value::Null
        }
        ("set_color", Arg::Color(color)) => {
            p.set_color(color)?;
            Value::Null
        }
        _ => return Err(shape()),
    })
}

fn pairs(names: &[(&str, i32)]) -> Value {
    Value::Array(names.iter().map(|(n, v)| json!([n, v])).collect())
}

fn extension(text: PlotResult<WxString>) -> Result<Value> {
    Ok(units_json(&text?))
}

fn constants() -> Result<Value> {
    let dxf_colors: Vec<Value> = DXF_COLOR_NAMES
        .iter()
        .zip(0i32..)
        .map(|(name, value)| json!([name, value]))
        .collect();
    Ok(json!({
        "plot_format": pairs(&[
            ("UNDEFINED", PlotFormat::UNDEFINED.0), ("FIRST_FORMAT", PlotFormat::FIRST_FORMAT.0),
            ("HPGL", PlotFormat::HPGL.0), ("GERBER", PlotFormat::GERBER.0),
            ("POST", PlotFormat::POST.0), ("DXF", PlotFormat::DXF.0), ("PDF", PlotFormat::PDF.0),
            ("SVG", PlotFormat::SVG.0), ("PNG", PlotFormat::PNG.0),
            ("LAST_FORMAT", PlotFormat::LAST_FORMAT.0)]),
        "dxf_units": pairs(&[("INCH", DxfUnits::INCH.0), ("MM", DxfUnits::MM.0)]),
        "dxf_outline_mode": pairs(&[("SKETCH", DxfOutlineMode::Sketch as i32),
                                    ("FILLED", DxfOutlineMode::Filled as i32)]),
        "plot_text_mode": pairs(&[
            ("STROKE", PlotTextMode::STROKE.0), ("NATIVE", PlotTextMode::NATIVE.0),
            ("PHANTOM", PlotTextMode::PHANTOM.0), ("DEFAULT", PlotTextMode::DEFAULT.0)]),
        "dxf_layer_output_mode": pairs(&[
            ("Layer_Name", DxfLayerOutputMode::LAYER_NAME.0),
            ("Layer_Color_Name", DxfLayerOutputMode::LAYER_COLOR_NAME.0),
            ("Current_Layer_Name", DxfLayerOutputMode::CURRENT_LAYER_NAME.0),
            ("Current_Layer_Color_Name", DxfLayerOutputMode::CURRENT_LAYER_COLOR_NAME.0)]),
        "dxf_color": Value::Array(dxf_colors),
        "dxf_color_bounds": [DxfColor::BLACK.0, DxfColor::NBCOLORS.0],
        "line_style": pairs(&[
            ("DEFAULT", LineStyle::DEFAULT.0), ("SOLID", LineStyle::SOLID.0),
            ("FIRST_TYPE", LineStyle::FIRST_TYPE.0), ("DASH", LineStyle::DASH.0),
            ("DOT", LineStyle::DOT.0), ("DASHDOT", LineStyle::DASHDOT.0),
            ("DASHDOTDOT", LineStyle::DASHDOTDOT.0), ("LAST_TYPE", LineStyle::LAST_TYPE.0)]),
        "fill_t": pairs(&[
            ("NO_FILL", FillT::NO_FILL.0), ("FILLED_SHAPE", FillT::FILLED_SHAPE.0),
            ("FILLED_WITH_BG_BODYCOLOR", FillT::FILLED_WITH_BG_BODYCOLOR.0),
            ("FILLED_WITH_COLOR", FillT::FILLED_WITH_COLOR.0), ("HATCH", FillT::HATCH.0),
            ("REVERSE_HATCH", FillT::REVERSE_HATCH.0), ("CROSS_HATCH", FillT::CROSS_HATCH.0)]),
        "page_size_type": pairs(&[
            ("A5", PageSizeType::A5.0), ("A4", PageSizeType::A4.0), ("A3", PageSizeType::A3.0),
            ("A2", PageSizeType::A2.0), ("A1", PageSizeType::A1.0), ("A0", PageSizeType::A0.0),
            ("A", PageSizeType::A.0), ("B", PageSizeType::B.0), ("C", PageSizeType::C.0),
            ("D", PageSizeType::D.0), ("E", PageSizeType::E.0),
            ("GERBER", PageSizeType::GERBER.0), ("USLetter", PageSizeType::US_LETTER.0),
            ("USLegal", PageSizeType::US_LEGAL.0), ("USLedger", PageSizeType::US_LEDGER.0),
            ("User", PageSizeType::USER.0)]),
        "plotter": {"do_not_set_line_width": DO_NOT_SET_LINE_WIDTH,
                    "use_default_line_width": USE_DEFAULT_LINE_WIDTH,
                    "marker_count": MARKER_COUNT},
        "png": {"default_dpi": DEFAULT_PNG_DPI, "min_dpi": MIN_PNG_DPI, "max_dpi": MAX_PNG_DPI},
        "extensions": {
            "dxf": extension(DxfPlotter::get_default_file_extension())?,
            "gerber": extension(GerberPlotter::get_default_file_extension())?,
            "png": extension(PngPlotter::get_default_file_extension())?,
        },
    }))
}

fn assert_json(a: &WxAssert) -> Value {
    json!({"line": a.line, "function": a.function, "condition": a.condition, "message": a.message})
}

fn plot_params(v: &Value, options: Options) -> Result<Value> {
    let items = v
        .as_array()
        .filter(|a| a.len() <= MAX_CALLS)
        .ok_or("expected calls")?;
    let names = items
        .iter()
        .map(|item| match item.as_str() {
            Some(name @ ("get_dxf_plot_mode" | "get_text_mode")) => Ok(name),
            _ => Err(Error::Invalid("unknown call".into())),
        })
        .collect::<Result<Vec<_>>>()?;
    let params: &dyn PlotParams = &DefaultPlotParams;
    let mut replies = Vec::new();
    for name in names {
        let mut assertions = Vec::new();
        let value = if name == "get_dxf_plot_mode" {
            let mode = match options.assert_host {
                AssertHost::Deferred => params.get_dxf_plot_mode(&mut deferred_assert)?,
                AssertHost::Returning => {
                    let mut record = |a: &WxAssert| -> PlotResult<()> {
                        assertions.push(assert_json(a));
                        Ok(())
                    };
                    params.get_dxf_plot_mode(&mut record)?
                }
            };
            json!(mode as i32)
        } else {
            json!(params.get_text_mode().0)
        };
        replies.push(json!({"call": name, "value": value, "assertions": assertions}));
    }
    Ok(json!({ "calls": replies }))
}

fn run(input: &Value, options: Options) -> Result<Value> {
    let o = input.as_object().ok_or("expected object")?;
    match text(o, "op")? {
        "constants" => {
            keys(input, &["op"])?;
            constants()
        }
        "plot_params" => {
            keys(input, &["op", "calls"])?;
            plot_params(field(input, "calls")?, options)
        }
        "plotter" => {
            keys(input, &["op", "kind", "state", "calls"])?;
            let kind = kind(o)?;
            let mut fixture = fixture(kind, field(input, "state")?)?;
            let calls = calls(field(input, "calls")?)?;
            for c in &calls {
                check_call(kind, &c.name)?;
            }
            let initial = fixture.state();
            let mut replies = Vec::new();
            for c in &calls {
                let value = invoke(&mut fixture, c)?;
                let pen = fixture.take_pen();
                replies.push(json!({"call": c.name, "value": value, "pen": pen,
                                    "state": fixture.state()}));
            }
            Ok(json!({"initial": initial, "calls": replies}))
        }
        "dxf_construct" => {
            keys(input, &["op"])?;
            let plotter = DxfPlotter::new()?;
            Ok(json!({"text_as_lines": plotter.text_as_lines}))
        }
        "null_plotter" => {
            keys(input, &["op", "kind", "call"])?;
            let kind = kind(o)?;
            let c = call(field(input, "call")?)?;
            // Every member reached through a null pointer of the static type is undefined.
            if !member(kind, &c.name) {
                return Err(format!("call not a member: {}", c.name).into());
            }
            Err(UNDEFINED.into())
        }
        _ => Err("unknown operation".into()),
    }
}

/// One request line with the production assertion host.
pub fn dispatch(line: &str) -> Value {
    dispatch_with(line, Options::default())
}

/// One request line.
pub fn dispatch_with(line: &str, options: Options) -> Value {
    let mut unit = Value::Null;
    let mut case = Value::Null;
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"case":case,"error":{"kind":kind,"message":message},"unit":unit});
    let request = match kicad_difftest::request::parse(line) {
        Ok(request) => request,
        Err(_) => {
            return failure(
                unit,
                case,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    if let Some(value) = request.get("unit").filter(|v| v.is_string()) {
        unit = value.clone();
    }
    if let Some(value) = request.get("case").filter(|v| v.is_string()) {
        case = value.clone();
    }
    if keys(&request, &["unit", "case", "input"]).is_err()
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !request["input"].is_object()
    {
        return failure(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&request["input"], options) {
        Ok(result) => json!({"case":case,"result":result,"unit":unit}),
        Err(Error::Invalid(message)) => failure(unit, case, "invalid_input", &message),
        Err(Error::Unported {
            upstream,
            unit: owner,
        }) => {
            json!({"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream},"unit":unit})
        }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
