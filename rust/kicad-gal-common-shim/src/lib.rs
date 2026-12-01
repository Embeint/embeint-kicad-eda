// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `common.gal.application.ui.p001` (the `common/gal/color4d.cpp` bodies here;
//! `gal_display_options.cpp`, `bitmap_texture.cpp` and `cursors.cpp` in `rest.rs`). It
//! mirrors `port/oracle/shims/common_gal_p001.cpp`: `double` values as exact IEEE bits, a colour
//! as its four components assigned to a default-constructed `COLOR4D` plus `m_text` (null or its
//! `wchar_t` units), strings as units, byte strings as lower-case hex, one body per request.
//!
//! Hosts, as the reference process behaves:
//!
//! - `wxColour::FromString` replays the request's `"wx_colour"` script (null: false; channels:
//!   true with them) and records each string it is given (`"wx_calls"`), as the oracle's
//!   `--wrap` fake does;
//! - `KiROUND`'s overflow report is recorded and returns (`"kimath_log"`), or defers with
//!   `--kimath-log=deferred` (the production host);
//! - the strict UTF-8 assertion of `operator<<` is recorded and returns (`"assertions"`), or
//!   defers with `--assert-host=deferred` (the production host).
//!
//! An input whose C++ evaluation is undefined is refused with `undefined: <operation>`; a hue
//! above the port's loop bound with `harness limit: <operation>`.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use std::rc::Rc;

#[path = "../../kicad-math-util-shim/src/kimath_log.rs"]
pub mod kimath_log;

mod rest;

use kicad_font::wx_conv::{deferred_assert, WxAssert};
use kicad_font::FontError;
use kicad_gal::color4d_source::{JsonValue, StreamInsertError, WxColourHost, COLOR_REFS};
use kicad_gal::{Color4D, EdaColor, GalError, GalResult};
use kicad_kiplatform_wxgtk::host::Colour;
use kicad_map_helpers::wx_string::{WChar, WxString};
use kicad_math::math_util::KimathLog;
use kicad_wx_stl_compat::ostream::{
    BadAlloc, CallContext, InsertError, IoState, OStream, StreamBuf, StreamHost,
};
use kimath_log::LogHost;
use serde_json::{json, Map, Value};

/// This unit.
pub const UNIT: &str = kicad_gal::color4d_source::UNIT;

const MAX_UNITS: usize = 4096;
const MAX_WIDTH: i64 = 4096;
const MAX_CAPACITY: i64 = 4096;

/// Which `wxOnAssert` callee `operator<<`'s conversion uses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssertHost {
    /// Record the call and return, as wx 3.2's default handler does without a `wxApp`.
    #[default]
    Returning,
    /// The production callee: a typed `unported` deferral.
    Deferred,
}

/// Shim options.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// The `KiROUND` overflow host.
    pub log: LogHost,
    /// The conversion assertion host.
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
impl From<GalError> for Error {
    fn from(e: GalError) -> Self {
        match e {
            GalError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            GalError::Undefined { operation } => Self::Invalid(format!("undefined: {operation}")),
            GalError::Limit { operation } => Self::Invalid(format!("harness limit: {operation}")),
            GalError::Alloc => Self::Invalid("allocation refused".into()),
            GalError::Length { what } => Self::Invalid(format!("unexpected length_error: {what}")),
        }
    }
}
impl From<FontError> for Error {
    fn from(e: FontError) -> Self {
        match e {
            FontError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            other => Self::Invalid(format!("unexpected conversion outcome: {other}")),
        }
    }
}
type Result<T> = core::result::Result<T, Error>;

// Request fields --------------------------------------------------------------------------------

fn keys(v: &Value, fields: &[&str]) -> Result<()> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn field<'a>(v: &'a Value, name: &str) -> Result<&'a Value> {
    v.get(name)
        .ok_or_else(|| Error::Invalid("unexpected or missing field".into()))
}
fn text(v: &Value, name: &str) -> Result<String> {
    v.get(name)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("expected string: {name}").into())
}
fn boolean(v: &Value, name: &str) -> Result<bool> {
    field(v, name)?
        .as_bool()
        .ok_or_else(|| format!("expected boolean: {name}").into())
}
fn decode_bits(v: &Value) -> Result<f64> {
    let s = v.as_str().ok_or("expected hex")?;
    if s.len() != 16 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err("invalid hex".into());
    }
    u64::from_str_radix(s, 16)
        .map(f64::from_bits)
        .map_err(|_| "invalid hex".into())
}
fn bits(v: f64) -> Value {
    json!(format!("{:016x}", v.to_bits()))
}
fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
/// A JSON integer within `[min, max]`.
fn integer(v: &Value, min: i64, max: i64, name: &str) -> Result<i64> {
    let message = || Error::Invalid(format!("integer out of range: {name}"));
    if let Some(u) = v.as_u64() {
        return i64::try_from(u)
            .ok()
            .filter(|&n| n <= max && n >= min)
            .ok_or_else(message);
    }
    v.as_i64()
        .filter(|&n| n >= min && n <= max)
        .ok_or_else(message)
}
fn int32(v: &Value, name: &str) -> Result<i32> {
    i32::try_from(integer(v, i64::from(i32::MIN), i64::from(i32::MAX), name)?)
        .map_err(|_| format!("integer out of range: {name}").into())
}
fn read_units(v: &Value, name: &str) -> Result<WxString> {
    let list = v
        .as_array()
        .filter(|a| a.len() <= MAX_UNITS)
        .ok_or_else(|| format!("expected units: {name}"))?;
    let units = list
        .iter()
        .map(|u| int32(u, name))
        .collect::<Result<Vec<WChar>>>()?;
    WxString::from_units(&units).map_err(|_| "allocation refused".into())
}
fn units_of(s: &WxString) -> Value {
    json!(s.units())
}
fn read_color(v: &Value) -> Result<Color4D> {
    keys(v, &["r", "g", "b", "a", "text"])?;
    let mut color = Color4D::new();
    color.r = decode_bits(field(v, "r")?)?;
    color.g = decode_bits(field(v, "g")?)?;
    color.b = decode_bits(field(v, "b")?)?;
    color.a = decode_bits(field(v, "a")?)?;
    let t = field(v, "text")?;
    if !t.is_null() {
        color.m_text = Some(Rc::new(read_units(t, "text")?));
    }
    Ok(color)
}
fn color_json(c: &Color4D) -> Value {
    json!({"r": bits(c.r), "g": bits(c.g), "b": bits(c.b), "a": bits(c.a),
           "text": c.m_text.as_deref().map_or(Value::Null, units_of)})
}
fn read_channels(v: &Value, name: &str) -> Result<Colour> {
    if !v.is_object() {
        return Err(format!("expected channels: {name}").into());
    }
    keys(v, &["r", "g", "b", "a"])?;
    let channel = |key: &str| -> Result<u8> {
        u8::try_from(integer(field(v, key)?, 0, 255, name)?)
            .map_err(|_| format!("integer out of range: {name}").into())
    };
    Ok(Colour {
        red: channel("r")?,
        green: channel("g")?,
        blue: channel("b")?,
        alpha: channel("a")?,
    })
}
fn colour_json(c: &Colour) -> Value {
    json!({"r": c.red, "g": c.green, "b": c.blue, "a": c.alpha})
}

// Hosts -----------------------------------------------------------------------------------------

/// The request's `wxColour::FromString` script, recording each call.
struct ScriptedColour {
    reply: Option<Colour>,
    calls: Vec<Value>,
}

impl ScriptedColour {
    fn read(v: &Value) -> Result<Self> {
        let reply = if v.is_null() {
            None
        } else {
            Some(read_channels(v, "wx_colour")?)
        };
        Ok(Self {
            reply,
            calls: Vec::new(),
        })
    }
}

impl WxColourHost for ScriptedColour {
    fn wx_colour_from_string(&mut self, text: &WxString) -> GalResult<Option<Colour>> {
        self.calls.push(units_of(text));
        Ok(self.reply)
    }
}

/// The `wxOnAssert` calls of one insertion.
struct Assertions {
    host: AssertHost,
    calls: Vec<WxAssert>,
}

impl Assertions {
    fn on_assert(&mut self, at: &WxAssert) -> core::result::Result<(), FontError> {
        match self.host {
            AssertHost::Deferred => deferred_assert(at),
            AssertHost::Returning => {
                self.calls.push(*at);
                Ok(())
            }
        }
    }

    fn json(&self) -> Value {
        Value::Array(
            self.calls
                .iter()
                .map(|a| {
                    json!({"line": a.line, "function": a.function,
                           "condition": a.condition, "message": a.message})
                })
                .collect(),
        )
    }
}

/// The adapter's `SINK`, or no buffer at all (`std::ostream( nullptr )`).
struct Sink(Option<StreamBuf>);

impl StreamHost for Sink {
    type Exception = BadAlloc;

    fn has_rdbuf(&self) -> bool {
        self.0.is_some()
    }
    fn overflow(&mut self, byte: u8) -> core::result::Result<bool, BadAlloc> {
        match &mut self.0 {
            Some(buffer) => buffer.overflow(byte),
            None => Ok(false),
        }
    }
    fn sync(&mut self) -> core::result::Result<i32, BadAlloc> {
        match &mut self.0 {
            Some(buffer) => buffer.sync(),
            None => Ok(0),
        }
    }
    fn capacity_left(&self) -> Option<usize> {
        match &self.0 {
            Some(buffer) => buffer.capacity_left(),
            None => Some(0),
        }
    }
}

fn state(v: &Value) -> Result<IoState> {
    keys(v, &["bad", "eof", "fail"])?;
    Ok(IoState {
        bad: boolean(v, "bad")?,
        eof: boolean(v, "eof")?,
        fail: boolean(v, "fail")?,
    })
}

fn state_json(s: IoState) -> Value {
    json!({"bad": s.bad, "eof": s.eof, "fail": s.fail})
}

fn json_value(v: &Value) -> JsonValue<'_> {
    match v {
        Value::Null => JsonValue::Null,
        Value::Bool(_) => JsonValue::Boolean,
        Value::Number(n) if n.is_u64() => JsonValue::NumberUnsigned,
        Value::Number(n) if n.is_i64() => JsonValue::NumberInteger,
        Value::Number(_) => JsonValue::NumberFloat,
        Value::String(s) => JsonValue::String(s.as_bytes()),
        Value::Array(_) => JsonValue::Array,
        Value::Object(_) => JsonValue::Object,
    }
}

// Operations ------------------------------------------------------------------------------------

fn run_insert(v: &Value, options: Options) -> Result<Value> {
    keys(v, &["op", "color", "stream"])?;
    let color = read_color(field(v, "color")?)?;
    let spec = field(v, "stream")?;
    keys(
        spec,
        &["state", "exceptions", "flags", "width", "fill", "buffer"],
    )?;
    let initial = state(field(spec, "state")?)?;
    let mask = state(field(spec, "exceptions")?)?;
    let list = field(spec, "flags")?
        .as_array()
        .filter(|a| a.len() <= 3)
        .ok_or("expected flags")?;
    let mut flags = [false; 3];
    for flag in list {
        let index = match flag.as_str() {
            Some("left") => 0,
            Some("right") => 1,
            Some("internal") => 2,
            _ => return Err("expected flags".into()),
        };
        let slot = flags.get_mut(index).ok_or("expected flags")?;
        if *slot {
            return Err("expected flags".into());
        }
        *slot = true;
    }
    let [left, right, internal] = flags;
    let width = integer(field(spec, "width")?, -MAX_WIDTH, MAX_WIDTH, "width")?;
    let fill = u8::try_from(integer(field(spec, "fill")?, 0, 255, "fill")?)
        .map_err(|_| "integer out of range: fill")?;
    let buffer = field(spec, "buffer")?;
    let mut capacity = None;
    if !buffer.is_null() {
        keys(buffer, &["capacity"])?;
        let c = field(buffer, "capacity")?;
        if !c.is_null() {
            capacity = Some(
                usize::try_from(integer(c, 0, MAX_CAPACITY, "capacity")?)
                    .map_err(|_| "integer out of range: capacity")?,
            );
        }
    }
    let sink = if buffer.is_null() {
        Sink(None)
    } else {
        Sink(Some(
            StreamBuf::new(capacity, false).map_err(|_| "stream buffer refused")?,
        ))
    };
    let mut out = OStream::new(sink);
    out.flags.left = left;
    out.flags.right = right;
    out.flags.internal = internal;
    out.width = width;
    out.fill = fill;
    // The mask is still empty, so clear() cannot throw.
    let _ = out.clear(initial);
    let setup_threw = out.set_exceptions(mask).is_err();
    let mut assertions = Assertions {
        host: options.assert_host,
        calls: Vec::new(),
    };
    let mut on_assert = |at: &WxAssert| assertions.on_assert(at);
    let outcome =
        match Color4D::stream_insert(&mut out, &color, CallContext::NORMAL, &mut on_assert) {
            Ok(()) => "returned",
            Err(StreamInsertError::Stream(kicad_font::font_stream::FontStreamError::Stream(
                InsertError::Failure,
            ))) => "failure",
            Err(StreamInsertError::Gal(error)) => return Err(error.into()),
            Err(StreamInsertError::Stream(kicad_font::font_stream::FontStreamError::Font(
                error,
            ))) => return Err(error.into()),
            Err(other) => return Err(format!("unexpected stream outcome: {other:?}").into()),
        };
    let bytes = match &out.host().0 {
        Some(buffer) => hex_bytes(buffer.bytes()),
        None => String::new(),
    };
    Ok(json!({
        "bytes": bytes,
        "state": state_json(out.rdstate()),
        "width": out.width,
        "outcome": outcome,
        "setup_threw": setup_threw,
        "assertions": assertions.json(),
    }))
}

fn run(v: &Value, options: Options, log: &dyn KimathLog) -> Result<Value> {
    let op = text(v, "op")?;
    if let Some(reply) = rest::run_rest(&op, v, log) {
        return reply;
    }
    let other = || read_color(field(v, "other")?);
    Ok(match op.as_str() {
        "color_refs" => {
            keys(v, &["op"])?;
            let entries: Vec<Value> = COLOR_REFS
                .iter()
                .map(|c| {
                    json!([
                        c.m_blue,
                        c.m_green,
                        c.m_red,
                        c.m_numcolor.underlying(),
                        c.m_color_name,
                        c.m_light_color.underlying()
                    ])
                })
                .collect();
            json!({ "entries": entries })
        }
        "statics" => {
            keys(v, &["op"])?;
            json!({"unspecified": color_json(&Color4D::unspecified()),
                   "white": color_json(&Color4D::white()),
                   "black": color_json(&Color4D::black()),
                   "clear": color_json(&Color4D::clear())})
        }
        "from_eda_color" => {
            keys(v, &["op", "value"])?;
            let value = int32(field(v, "value")?, "value")?;
            let color =
                EdaColor::from_underlying(value).ok_or("undefined: static_cast<EDA_COLOR_T>")?;
            json!({"color": color_json(&Color4D::from_eda_color(color))})
        }
        "from_wx_colour" => {
            keys(v, &["op", "colour"])?;
            let c = read_channels(field(v, "colour")?, "colour")?;
            json!({"color": color_json(&Color4D::from_wx_colour(&c))})
        }
        "from_wx_string" => {
            keys(v, &["op", "text", "wx_colour"])?;
            let s = read_units(field(v, "text")?, "text")?;
            let mut host = ScriptedColour::read(field(v, "wx_colour")?)?;
            let color = Color4D::from_wx_string(&s, &mut host)?;
            json!({"color": color_json(&color), "wx_calls": host.calls})
        }
        "set_from_wx_string" => {
            keys(v, &["op", "color", "text", "wx_colour"])?;
            let mut color = read_color(field(v, "color")?)?;
            let s = read_units(field(v, "text")?, "text")?;
            let mut host = ScriptedColour::read(field(v, "wx_colour")?)?;
            let returned = color.set_from_wx_string(&s, &mut host)?;
            json!({"color": color_json(&color), "returned": returned, "wx_calls": host.calls})
        }
        "set_from_hex_string" => {
            keys(v, &["op", "color", "text"])?;
            let mut color = read_color(field(v, "color")?)?;
            let s = read_units(field(v, "text")?, "text")?;
            let returned = color.set_from_hex_string(&s)?;
            json!({"color": color_json(&color), "returned": returned})
        }
        "to_css_string" | "to_hex_string" | "to_colour" => {
            keys(v, &["op", "color"])?;
            let color = read_color(field(v, "color")?)?;
            match op.as_str() {
                "to_hex_string" => json!({"text": units_of(&color.to_hex_string_with(log)?)}),
                "to_css_string" => json!({"text": units_of(&color.to_css_string()?)}),
                _ => json!({"colour": colour_json(&color.to_colour()?)}),
            }
        }
        "legacy_mix" => {
            keys(v, &["op", "color", "other"])?;
            let color = read_color(field(v, "color")?)?;
            let with = other()?;
            json!({"color": color_json(&color.legacy_mix(&with)?)})
        }
        "to_hsl" => {
            keys(v, &["op", "color"])?;
            let (h, s, l) = read_color(field(v, "color")?)?.to_hsl()?;
            json!({"h": bits(h), "s": bits(s), "l": bits(l)})
        }
        "from_hsl" => {
            keys(v, &["op", "color", "h", "s", "l"])?;
            let mut color = read_color(field(v, "color")?)?;
            let h = decode_bits(field(v, "h")?)?;
            let s = decode_bits(field(v, "s")?)?;
            let l = decode_bits(field(v, "l")?)?;
            color.from_hsl(h, s, l);
            json!({"color": color_json(&color)})
        }
        "to_hsv" => {
            keys(v, &["op", "color", "always"])?;
            let color = read_color(field(v, "color")?)?;
            let always = boolean(v, "always")?;
            let (h, s, value) = color.to_hsv(always);
            json!({"h": bits(h), "s": bits(s), "v": bits(value)})
        }
        "from_hsv" => {
            keys(v, &["op", "color", "h", "s", "v"])?;
            let mut color = read_color(field(v, "color")?)?;
            let h = decode_bits(field(v, "h")?)?;
            let s = decode_bits(field(v, "s")?)?;
            let value = decode_bits(field(v, "v")?)?;
            color.from_hsv(h, s, value)?;
            json!({"color": color_json(&color)})
        }
        "saturate" => {
            keys(v, &["op", "color", "factor"])?;
            let mut color = read_color(field(v, "color")?)?;
            let factor = decode_bits(field(v, "factor")?)?;
            let operand: *const Color4D = &color;
            let returned: *const Color4D = color.saturate(factor)?;
            json!({"color": color_json(&color), "self": std::ptr::eq(operand, returned)})
        }
        "desaturate" => {
            keys(v, &["op", "color"])?;
            let mut color = read_color(field(v, "color")?)?;
            let operand: *const Color4D = &color;
            let returned: *const Color4D = color.desaturate()?;
            json!({"color": color_json(&color), "self": std::ptr::eq(operand, returned)})
        }
        "distance" | "relative_luminance" | "contrast_ratio" => {
            if op == "relative_luminance" {
                keys(v, &["op", "color"])?;
                let color = read_color(field(v, "color")?)?;
                json!({"value": bits(color.relative_luminance())})
            } else {
                keys(v, &["op", "color", "other"])?;
                let color = read_color(field(v, "color")?)?;
                let with = other()?;
                let value = if op == "distance" {
                    color.distance(&with)
                } else {
                    Color4D::contrast_ratio(&color, &with)
                };
                json!({ "value": bits(value) })
            }
        }
        "find_nearest" => {
            keys(v, &["op", "r", "g", "b"])?;
            let r = int32(field(v, "r")?, "r")?;
            let g = int32(field(v, "g")?, "g")?;
            let b = int32(field(v, "b")?, "b")?;
            let found = Color4D::find_nearest_legacy_color(r, g, b)?;
            json!({"value": found.underlying()})
        }
        "from_css_rgba" => {
            keys(v, &["op", "color", "r", "g", "b", "alpha"])?;
            let mut color = read_color(field(v, "color")?)?;
            let r = int32(field(v, "r")?, "r")?;
            let g = int32(field(v, "g")?, "g")?;
            let b = int32(field(v, "b")?, "b")?;
            let alpha = decode_bits(field(v, "alpha")?)?;
            let operand: *const Color4D = &color;
            let returned: *const Color4D = color.from_css_rgba(r, g, b, alpha);
            json!({"color": color_json(&color), "self": std::ptr::eq(operand, returned)})
        }
        "compare" | "equals" | "not_equals" | "less" => {
            keys(v, &["op", "color", "other"])?;
            let color = read_color(field(v, "color")?)?;
            let with = other()?;
            match op.as_str() {
                "compare" => json!({"value": color.compare(&with)}),
                "equals" => json!({"value": Color4D::equals(&color, &with)}),
                "not_equals" => json!({"value": Color4D::not_equals(&color, &with)}),
                _ => json!({"value": Color4D::less_than(&color, &with)}),
            }
        }
        "insert" => run_insert(v, options)?,
        "to_json" => {
            keys(v, &["op", "color"])?;
            let color = read_color(field(v, "color")?)?;
            json!({"bytes": hex_bytes(&color.to_json()?)})
        }
        "from_json" => {
            keys(v, &["op", "color", "json", "wx_colour"])?;
            let mut color = read_color(field(v, "color")?)?;
            let input = field(v, "json")?;
            let mut host = ScriptedColour::read(field(v, "wx_colour")?)?;
            let outcome = Color4D::from_json(&json_value(input), &mut color, &mut host)?;
            let mut result = Map::new();
            if let Err(error) = outcome {
                result.insert(
                    "type_error".into(),
                    json!({"id": error.id, "what": error.what}),
                );
            }
            result.insert("color".into(), color_json(&color));
            result.insert("wx_calls".into(), Value::Array(host.calls));
            Value::Object(result)
        }
        _ => return Err("unknown operation".into()),
    })
}

/// One request line to one reply value, with the reference process's hosts.
pub fn dispatch(line: &str) -> Value {
    dispatch_with(line, Options::default())
}

/// One request line to one reply value, in the shared shim protocol.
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
    let shaped = keys(&request, &["unit", "case", "input"]).is_ok();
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
    if unit != UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match kimath_log::with_log(options.log, |log| run(&request["input"], options, log)) {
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
