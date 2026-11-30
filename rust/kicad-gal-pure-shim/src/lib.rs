// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.gal.application.pure.p001` (`include/gal/bitmap_texture.h`,
//! `compositor.h`, `cursors.h`, `definitions.h`, `gal.h`, `gal_display_options.h` and
//! `gal_print.h`). It mirrors `port/oracle/shims/gal_pure_p001.cpp` request for request, with
//! the same validation order and messages:
//!
//! - `constants`: `BITMAP_CACHE_MAX_BYTES`, `MAX_LAYERS_FOR_VIEW` and every enumerator;
//! - `enum`: `static_cast` of an `int` to one of the enumerations, read back, and the
//!   enumerator it equals; a `RENDER_TARGET` value outside `0..=7` is refused as undefined;
//! - `compositor`: a recording [`Compositor`] host over [`CompositorBase::new`], a program of
//!   pure virtual calls and protected member reads and writes, then destruction through the
//!   trait object;
//! - `display_options`: [`GalDisplayOptions`] built from every member (the oracle assigns the
//!   same members after the genuine constructor, which the port defers), `SetCursorMode`,
//!   `GetCursorMode` and member snapshots, then destruction;
//! - `observer`: a recording [`GalDisplayOptionsObserver`] constructed and destroyed;
//! - `print`: recording [`GalPrint`] and [`PrintContext`] hosts, a program of their calls, then
//!   destruction through the trait object; a `PRINT_CONTEXT` call after `GetPrintCtx()`
//!   returned `nullptr` is refused as undefined;
//! - `cursor_default`: [`CursorStoreApi::get_cursor_default`] on a recording store.
//!
//! Doubles are their IEEE bits as 16 lower-case hex digits.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use kicad_core::observable::{ArenaId, ObservableArena};
use kicad_gal::bitmap_texture::BITMAP_CACHE_MAX_BYTES;
use kicad_gal::compositor::{Compositor, CompositorBase};
use kicad_gal::cursors::{CursorStoreApi, KiCursor, WxCursor, WxStockCursor};
use kicad_gal::definitions::{RenderTarget, MAX_LAYERS_FOR_VIEW};
use kicad_gal::gal_display_options::{
    CrossHairMode, GalAntialiasingMode, GalDisplayOptions, GalDisplayOptionsMembers,
    GalDisplayOptionsObserver, GridSnapping, GridStyle,
};
use kicad_gal::gal_print::{GalId, GalPrint, PrintContext};
use kicad_gal::{Color4D, HeaderError, HeaderResult, HEADERS_UNIT};
use kicad_math::Vector2D;
use serde_json::{json, Map, Value};

/// Most steps in one program (shared with the C++ adapter).
pub const LIMIT: usize = 4096;
const UNDEFINED: &str = "undefined gal operation";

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
impl From<HeaderError> for Error {
    fn from(e: HeaderError) -> Self {
        match e {
            HeaderError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            HeaderError::Undefined { .. } => Self::Invalid(UNDEFINED.into()),
        }
    }
}

type Obj = Map<String, Value>;

fn keys(v: &Obj, fields: &[&str]) -> Result<(), String> {
    if v.len() != fields.len() || fields.iter().any(|f| !v.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn object(v: &Value) -> Result<&Obj, String> {
    v.as_object().ok_or_else(|| "expected object".to_string())
}
fn get<'a>(v: &'a Obj, name: &str) -> Result<&'a Value, String> {
    v.get(name)
        .ok_or_else(|| "unexpected or missing field".to_string())
}
fn op(v: &Obj) -> Result<&str, String> {
    v.get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "expected op string".to_string())
}
fn int(v: &Value) -> Result<i32, String> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
}
fn unsigned(v: &Value) -> Result<u32, String> {
    v.as_i64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
}
fn boolean(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "expected bool".into())
}
fn array(v: &Value) -> Result<&Vec<Value>, String> {
    v.as_array().ok_or_else(|| "expected array".into())
}
fn decode_bits(v: &Value) -> Result<f64, String> {
    let s = v.as_str().ok_or("expected hex")?;
    if s.len() != 16 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("invalid hex".into());
    }
    u64::from_str_radix(s, 16)
        .map(f64::from_bits)
        .map_err(|_| "invalid hex".into())
}
fn bits(v: f64) -> Value {
    Value::String(format!("{:016x}", v.to_bits()))
}
fn steps(v: &Value) -> Result<&Vec<Value>, String> {
    let steps = array(v)?;
    if steps.len() > LIMIT {
        return Err("too many steps".into());
    }
    Ok(steps)
}
fn read_size(v: &Value) -> Result<Vector2D, String> {
    let v = array(v)?;
    let [x, y] = v.as_slice() else {
        return Err("expected two components".into());
    };
    let x = decode_bits(x)?;
    let y = decode_bits(y)?;
    Ok(Vector2D::new(x, y))
}
fn read_color(v: &Value) -> Result<Color4D, String> {
    let v = array(v)?;
    let [r, g, b, a] = v.as_slice() else {
        return Err("expected four components".into());
    };
    // A default COLOR4D whose public members are then assigned, in the adapter's order.
    let (r, g, b, a) = (
        decode_bits(r)?,
        decode_bits(g)?,
        decode_bits(b)?,
        decode_bits(a)?,
    );
    Ok(Color4D {
        r,
        g,
        b,
        a,
        ..Color4D::default()
    })
}

// ---------------------------------------------------------------------------------------------
// Enumerations.

const ENUMS: [&str; 6] = [
    "RENDER_TARGET",
    "KICURSOR",
    "GRID_STYLE",
    "GAL_ANTIALIASING_MODE",
    "GRID_SNAPPING",
    "CROSS_HAIR_MODE",
];

fn enumerators(name: &str) -> Result<Vec<(&'static str, i32)>, String> {
    fn values<T: Copy>(
        named: &[(&'static str, T)],
        value: fn(T) -> i32,
    ) -> Vec<(&'static str, i32)> {
        named.iter().map(|&(n, v)| (n, value(v))).collect()
    }
    Ok(match name {
        "RENDER_TARGET" => values(&RenderTarget::NAMED, RenderTarget::value),
        "KICURSOR" => values(KiCursor::NAMED, KiCursor::value),
        "GRID_STYLE" => values(GridStyle::NAMED, GridStyle::value),
        "GAL_ANTIALIASING_MODE" => values(GalAntialiasingMode::NAMED, GalAntialiasingMode::value),
        "GRID_SNAPPING" => values(GridSnapping::NAMED, GridSnapping::value),
        "CROSS_HAIR_MODE" => values(CrossHairMode::NAMED, CrossHairMode::value),
        _ => return Err("unknown enumeration".into()),
    })
}

fn constants() -> Result<Value, Error> {
    let mut enums = Map::new();
    for name in ENUMS {
        let values: Map<String, Value> = enumerators(name)?
            .into_iter()
            .map(|(n, v)| (n.to_string(), json!(v)))
            .collect();
        enums.insert(name.into(), Value::Object(values));
    }
    Ok(json!({
        "bitmap_cache_max_bytes": BITMAP_CACHE_MAX_BYTES,
        "max_layers_for_view": MAX_LAYERS_FOR_VIEW,
        "enums": enums,
    }))
}

fn run_enum(input: &Obj) -> Result<Value, Error> {
    keys(input, &["op", "enum", "value"])?;
    let name = get(input, "enum")?
        .as_str()
        .ok_or("expected enumeration name")?;
    let named = enumerators(name)?;
    let value = int(get(input, "value")?)?;
    let result = match name {
        "RENDER_TARGET" => RenderTarget::new(value)?.value(),
        "KICURSOR" => KiCursor::new(value).value(),
        "GRID_STYLE" => GridStyle::new(value).value(),
        "GAL_ANTIALIASING_MODE" => GalAntialiasingMode::new(value).value(),
        "GRID_SNAPPING" => GridSnapping::new(value).value(),
        _ => CrossHairMode::new(value).value(),
    };
    let matched = named
        .iter()
        .find(|(_, v)| *v == result)
        .map_or(Value::Null, |(n, _)| json!(n));
    Ok(json!({ "value": result, "named": matched }))
}

// ---------------------------------------------------------------------------------------------
// COMPOSITOR.

type Calls = Rc<RefCell<Vec<Value>>>;

fn record(calls: &Calls, call: Value) {
    calls.borrow_mut().push(call);
}

/// The recording toolkit host behind `COMPOSITOR` (the oracle's `TEST_COMPOSITOR`).
struct TestCompositor {
    base: CompositorBase,
    calls: Calls,
    reply: u32,
}

impl TestCompositor {
    fn size(&self) -> Value {
        json!([self.base.m_width, self.base.m_height])
    }
}

impl Drop for TestCompositor {
    fn drop(&mut self) {
        record(&self.calls, json!(["~TEST_COMPOSITOR"]));
    }
}

impl Compositor for TestCompositor {
    fn base(&self) -> &CompositorBase {
        &self.base
    }
    fn base_mut(&mut self) -> &mut CompositorBase {
        &mut self.base
    }
    fn initialize(&mut self) {
        record(&self.calls, json!(["initialize"]));
    }
    fn resize(&mut self, width: u32, height: u32) {
        record(&self.calls, json!(["resize", width, height]));
    }
    fn create_buffer(&mut self) -> u32 {
        record(&self.calls, json!(["create_buffer"]));
        self.reply
    }
    fn get_buffer(&self) -> u32 {
        record(&self.calls, json!(["get_buffer"]));
        self.reply
    }
    fn set_buffer(&mut self, buffer_handle: u32) {
        record(&self.calls, json!(["set_buffer", buffer_handle]));
    }
    fn clear_buffer(&mut self, color: &Color4D) {
        record(
            &self.calls,
            json!([
                "clear_buffer",
                bits(color.r),
                bits(color.g),
                bits(color.b),
                bits(color.a)
            ]),
        );
    }
    fn begin(&mut self) {
        record(&self.calls, json!(["begin"]));
    }
    fn draw_buffer(&mut self, buffer_handle: u32) {
        record(&self.calls, json!(["draw_buffer", buffer_handle]));
    }
    fn present(&mut self) {
        record(&self.calls, json!(["present"]));
    }
}

fn run_compositor(input: &Obj) -> Result<Value, Error> {
    keys(input, &["op", "steps"])?;
    let program = steps(get(input, "steps")?)?;
    let calls: Calls = Rc::default();
    let mut out = Vec::new();
    let mut test = Box::new(TestCompositor {
        base: CompositorBase::new(),
        calls: Rc::clone(&calls),
        reply: 0,
    });
    let initial = test.size();
    for raw in program {
        let step = object(raw)?;
        let value = match op(step)? {
            "size" => {
                keys(step, &["op"])?;
                test.size()
            }
            "set_size" => {
                keys(step, &["op", "width", "height"])?;
                let w = unsigned(get(step, "width")?)?;
                let h = unsigned(get(step, "height")?)?;
                let base = test.base_mut();
                base.m_width = w;
                base.m_height = h;
                Value::Null
            }
            name @ ("initialize" | "begin" | "present") => {
                keys(step, &["op"])?;
                let base: &mut dyn Compositor = &mut *test;
                match name {
                    "initialize" => base.initialize(),
                    "begin" => base.begin(),
                    _ => base.present(),
                }
                Value::Null
            }
            "resize" => {
                keys(step, &["op", "width", "height"])?;
                let w = unsigned(get(step, "width")?)?;
                let h = unsigned(get(step, "height")?)?;
                (&mut *test as &mut dyn Compositor).resize(w, h);
                Value::Null
            }
            name @ ("create_buffer" | "get_buffer") => {
                keys(step, &["op", "reply"])?;
                test.reply = unsigned(get(step, "reply")?)?;
                if name == "create_buffer" {
                    json!((&mut *test as &mut dyn Compositor).create_buffer())
                } else {
                    json!((&*test as &dyn Compositor).get_buffer())
                }
            }
            name @ ("set_buffer" | "draw_buffer") => {
                keys(step, &["op", "handle"])?;
                let handle = unsigned(get(step, "handle")?)?;
                let base: &mut dyn Compositor = &mut *test;
                if name == "set_buffer" {
                    base.set_buffer(handle);
                } else {
                    base.draw_buffer(handle);
                }
                Value::Null
            }
            "clear_buffer" => {
                keys(step, &["op", "color"])?;
                let color = read_color(get(step, "color")?)?;
                (&mut *test as &mut dyn Compositor).clear_buffer(&color);
                Value::Null
            }
            _ => return Err("unknown operation".into()),
        };
        out.push(value);
    }
    // Destruction through the trait object: the implementation's own destructor runs.
    let owned: Box<dyn Compositor> = test;
    drop(owned);
    let calls = calls.take();
    Ok(json!({ "initial": initial, "steps": out, "calls": calls }))
}

// ---------------------------------------------------------------------------------------------
// GAL_DISPLAY_OPTIONS.

fn snapshot(m: &GalDisplayOptionsMembers) -> Value {
    json!({
        "antialiasing_mode": m.antialiasing_mode.value(),
        "grid_style": m.m_grid_style.value(),
        "grid_snapping": m.m_grid_snapping.value(),
        "grid_line_width": bits(m.m_grid_line_width),
        "grid_min_spacing": bits(m.m_grid_min_spacing),
        "grid_show_major": m.m_grid_show_major,
        "axes_enabled": m.m_axes_enabled,
        "cross_hair_mode": m.m_cross_hair_mode.value(),
        "force_display_cursor": m.m_force_display_cursor,
        "scale_factor": bits(m.m_scale_factor),
    })
}

fn member<'a>(m: &'a Obj, name: &str) -> Result<&'a Value, String> {
    get(m, name)
}

fn run_display_options(input: &Obj) -> Result<Value, Error> {
    keys(input, &["op", "members", "steps"])?;
    let m = object(get(input, "members")?)?;
    keys(
        m,
        &[
            "antialiasing_mode",
            "grid_style",
            "grid_snapping",
            "grid_line_width",
            "grid_min_spacing",
            "grid_show_major",
            "axes_enabled",
            "cross_hair_mode",
            "force_display_cursor",
            "scale_factor",
        ],
    )?;
    // Every member is read before the object is built, in the adapter's order.
    let antialiasing = int(member(m, "antialiasing_mode")?)?;
    let grid_style = int(member(m, "grid_style")?)?;
    let grid_snapping = int(member(m, "grid_snapping")?)?;
    let grid_line_width = decode_bits(member(m, "grid_line_width")?)?;
    let grid_min_spacing = decode_bits(member(m, "grid_min_spacing")?)?;
    let grid_show_major = boolean(member(m, "grid_show_major")?)?;
    let axes_enabled = boolean(member(m, "axes_enabled")?)?;
    let cross_hair = int(member(m, "cross_hair_mode")?)?;
    let force_cursor = boolean(member(m, "force_display_cursor")?)?;
    let scale_factor = decode_bits(member(m, "scale_factor")?)?;
    let program = steps(get(input, "steps")?)?;

    let mut arena = ObservableArena::new(ArenaId(0));
    let mut options = GalDisplayOptions::from_members(GalDisplayOptionsMembers {
        antialiasing_mode: GalAntialiasingMode::new(antialiasing),
        m_grid_style: GridStyle::new(grid_style),
        m_grid_snapping: GridSnapping::new(grid_snapping),
        m_grid_line_width: grid_line_width,
        m_grid_min_spacing: grid_min_spacing,
        m_grid_show_major: grid_show_major,
        m_axes_enabled: axes_enabled,
        m_cross_hair_mode: CrossHairMode::new(cross_hair),
        m_force_display_cursor: force_cursor,
        m_scale_factor: scale_factor,
    });
    let mut out = Vec::new();
    let result = (|| -> Result<(), Error> {
        for raw in program {
            let step = object(raw)?;
            let value = match op(step)? {
                "set_cursor_mode" => {
                    keys(step, &["op", "mode"])?;
                    options.set_cursor_mode(CrossHairMode::new(int(get(step, "mode")?)?));
                    Value::Null
                }
                "get_cursor_mode" => {
                    keys(step, &["op"])?;
                    json!(options.get_cursor_mode().value())
                }
                "snapshot" => {
                    keys(step, &["op"])?;
                    snapshot(&options.members())
                }
                _ => return Err("unknown operation".into()),
            };
            out.push(value);
        }
        Ok(())
    })();
    let last = snapshot(&options.members());
    // ~GAL_DISPLAY_OPTIONS on every path, as the oracle's unique_ptr does.
    options
        .destroy(&mut arena)
        .map_err(|e| Error::Invalid(format!("observable: {e:?}")))?;
    result?;
    Ok(json!({ "steps": out, "members": last }))
}

/// The recording `GAL_DISPLAY_OPTIONS_OBSERVER` (the oracle's `TEST_OBSERVER`).
struct TestObserver {
    calls: Calls,
}

impl Drop for TestObserver {
    fn drop(&mut self) {
        record(&self.calls, json!(["~TEST_OBSERVER"]));
    }
}

impl GalDisplayOptionsObserver for TestObserver {
    fn on_gal_display_options_changed(&mut self, _options: &GalDisplayOptions) {
        record(&self.calls, json!(["on_gal_display_options_changed"]));
    }
}

fn run_observer(input: &Obj) -> Result<Value, Error> {
    keys(input, &["op"])?;
    let calls: Calls = Rc::default();
    drop(TestObserver {
        calls: Rc::clone(&calls),
    });
    let calls = calls.take();
    Ok(json!({ "calls": calls }))
}

// ---------------------------------------------------------------------------------------------
// GAL_PRINT and PRINT_CONTEXT.

/// The recording `PRINT_CONTEXT` (the oracle's `TEST_PRINT_CONTEXT`).
struct TestPrintContext {
    calls: Calls,
    dpi: Rc<Cell<f64>>,
    rotation: Rc<Cell<bool>>,
}

impl Drop for TestPrintContext {
    fn drop(&mut self) {
        record(&self.calls, json!(["~TEST_PRINT_CONTEXT"]));
    }
}

impl PrintContext for TestPrintContext {
    fn get_native_dpi(&self) -> f64 {
        record(&self.calls, json!(["get_native_dpi"]));
        self.dpi.get()
    }
    fn has_native_landscape_rotation(&self) -> bool {
        record(&self.calls, json!(["has_native_landscape_rotation"]));
        self.rotation.get()
    }
}

/// The recording `GAL_PRINT` (the oracle's `TEST_GAL_PRINT`), owning its context.
struct TestGalPrint {
    calls: Calls,
    context: Option<Box<dyn PrintContext>>,
}

impl Drop for TestGalPrint {
    // The body runs first; the owned context is destroyed with the fields afterwards, as the
    // oracle's std::unique_ptr<PRINT_CONTEXT> member is after ~TEST_GAL_PRINT's body.
    fn drop(&mut self) {
        record(&self.calls, json!(["~TEST_GAL_PRINT"]));
    }
}

impl GalPrint for TestGalPrint {
    fn get_gal(&mut self) -> Option<GalId> {
        record(&self.calls, json!(["get_gal"]));
        None
    }
    fn get_print_ctx(&self) -> Option<&dyn PrintContext> {
        record(&self.calls, json!(["get_print_ctx"]));
        self.context.as_deref()
    }
    fn set_native_paper_size(&mut self, size: &Vector2D, rotate_if_landscape: bool) {
        record(
            &self.calls,
            json!([
                "set_native_paper_size",
                bits(size.x),
                bits(size.y),
                rotate_if_landscape
            ]),
        );
    }
    fn set_sheet_size(&mut self, size: &Vector2D) {
        record(
            &self.calls,
            json!(["set_sheet_size", bits(size.x), bits(size.y)]),
        );
    }
}

fn run_print(input: &Obj) -> Result<Value, Error> {
    keys(input, &["op", "context", "steps"])?;
    let with_context = boolean(get(input, "context")?)?;
    let program = steps(get(input, "steps")?)?;
    let calls: Calls = Rc::default();
    let dpi = Rc::new(Cell::new(0.0));
    let rotation = Rc::new(Cell::new(false));
    let context: Option<Box<dyn PrintContext>> = if with_context {
        Some(Box::new(TestPrintContext {
            calls: Rc::clone(&calls),
            dpi: Rc::clone(&dpi),
            rotation: Rc::clone(&rotation),
        }))
    } else {
        None
    };
    let mut print: Box<dyn GalPrint> = Box::new(TestGalPrint {
        calls: Rc::clone(&calls),
        context,
    });
    let mut out = Vec::new();
    let result = (|| -> Result<(), Error> {
        for raw in program {
            let step = object(raw)?;
            let value = match op(step)? {
                "get_gal" => {
                    keys(step, &["op"])?;
                    print.get_gal().map_or(Value::Null, |_| json!("gal"))
                }
                "get_print_ctx" => {
                    keys(step, &["op"])?;
                    json!(print.get_print_ctx().is_some())
                }
                "get_native_dpi" => {
                    keys(step, &["op", "reply"])?;
                    let reply = decode_bits(get(step, "reply")?)?;
                    let ctx = print.get_print_ctx().ok_or(UNDEFINED)?;
                    dpi.set(reply);
                    bits(ctx.get_native_dpi())
                }
                "has_native_landscape_rotation" => {
                    keys(step, &["op", "reply"])?;
                    let reply = boolean(get(step, "reply")?)?;
                    let ctx = print.get_print_ctx().ok_or(UNDEFINED)?;
                    rotation.set(reply);
                    json!(ctx.has_native_landscape_rotation())
                }
                "set_native_paper_size" => {
                    keys(step, &["op", "size", "rotate"])?;
                    let size = read_size(get(step, "size")?)?;
                    let rotate = boolean(get(step, "rotate")?)?;
                    print.set_native_paper_size(&size, rotate);
                    Value::Null
                }
                "set_sheet_size" => {
                    keys(step, &["op", "size"])?;
                    let size = read_size(get(step, "size")?)?;
                    print.set_sheet_size(&size);
                    Value::Null
                }
                _ => return Err("unknown operation".into()),
            };
            out.push(value);
        }
        Ok(())
    })();
    drop(print);
    result?;
    let calls = calls.take();
    Ok(json!({ "steps": out, "calls": calls }))
}

// ---------------------------------------------------------------------------------------------
// CURSOR_STORE::GetCursor's default argument.

/// A recording `CURSOR_STORE` (the oracle's renamed probe class).
#[derive(Default)]
struct RecordingStore {
    cursor: i32,
    hidpi: bool,
    calls: i32,
}

impl CursorStoreApi for RecordingStore {
    fn get_cursor(&mut self, cursor_type: KiCursor, hidpi: bool) -> HeaderResult<WxCursor> {
        self.cursor = cursor_type.value();
        self.hidpi = hidpi;
        self.calls = self.calls.saturating_add(1);
        Ok(WxCursor(0))
    }
    fn get_stock_cursor(&mut self, _cursor_type: KiCursor) -> HeaderResult<WxStockCursor> {
        Err(HeaderError::Undefined {
            operation: "the probe defines no GetStockCursor",
        })
    }
}

fn run_cursor_default(input: &Obj) -> Result<Value, Error> {
    keys(input, &["op", "cursor"])?;
    let cursor = int(get(input, "cursor")?)?;
    let mut store = RecordingStore::default();
    store.get_cursor_default(KiCursor::new(cursor))?;
    Ok(json!({ "cursor": store.cursor, "hidpi": store.hidpi, "calls": store.calls }))
}

fn run(input: &Value) -> Result<Value, Error> {
    let v = object(input)?;
    match op(v)? {
        "constants" => {
            keys(v, &["op"])?;
            constants()
        }
        "enum" => run_enum(v),
        "compositor" => run_compositor(v),
        "display_options" => run_display_options(v),
        "observer" => run_observer(v),
        "print" => run_print(v),
        "cursor_default" => run_cursor_default(v),
        _ => Err("unknown operation".into()),
    }
}

/// One request line to one reply value, in the shared shim protocol.
pub fn dispatch(line: &str) -> Value {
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
    let shaped = request
        .as_object()
        .is_some_and(|o| keys(o, &["unit", "case", "input"]).is_ok());
    if !shaped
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
    if unit != HEADERS_UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&request["input"]) {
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
