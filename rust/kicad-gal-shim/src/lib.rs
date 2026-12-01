// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.gal.application.ui.p001` (the `include/gal/color4d.h` bodies).
//! It mirrors `port/oracle/shims/color4d_p001.cpp`: `double` values as exact IEEE bits, a colour
//! as its four components assigned to a default-constructed `COLOR4D` plus whether `m_text` is
//! set, one body per request. Every body is defined for every input, so only malformed requests
//! are refused.
//!
//! Each result carries the `wxOnAssert` calls the body made. The production `wxOnAssert`
//! (reached by a factor, alpha or constructed component outside `[0.0, 1.0]` or NaN) is a typed
//! `unported` deferral; `--assert-host=returning` instead supplies a recording handler that
//! returns, as wx's default handler does in the reference process, so the continuation after
//! each assertion is compared too.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use std::rc::Rc;

use kicad_gal::color4d::EDA_COLORS;
use kicad_gal::{deferred_assert, Color4D, GalError, GalResult, WxAssert, UNIT};
use kicad_hash::StdHash;
use kicad_map_helpers::wx_string::WxString;
use serde_json::{json, Map, Value};

/// Shim options.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// The `wxOnAssert` callee.
    pub assert_host: AssertHost,
}

/// Which `wxOnAssert` callee the shim supplies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssertHost {
    /// The production callee: a typed `unported` deferral.
    #[default]
    Deferred,
    /// A handler that records the call's arguments and returns, as wx 3.2's default handler does
    /// without a `wxApp`: the C++ continuation follows. Diagnostic comparison only.
    Returning,
}

/// The `wxOnAssert` calls one operation made, and the callee it uses.
struct Assertions {
    host: AssertHost,
    calls: Vec<WxAssert>,
}

impl Assertions {
    fn on_assert(&mut self, at: &WxAssert) -> GalResult<()> {
        match self.host {
            AssertHost::Deferred => deferred_assert(at),
            AssertHost::Returning => {
                self.calls.push(*at);
                Ok(())
            }
        }
    }

    /// The recorded calls, as the oracle reports them.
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
            // The header bodies are defined for every input and allocate nothing; only the
            // out-of-line members (another unit's shim) return these.
            GalError::Undefined { operation } | GalError::Limit { operation } => {
                Self::Invalid(format!("unexpected refusal: {operation}"))
            }
            GalError::Alloc => Self::Invalid("allocation refused".into()),
            GalError::Length { what } => Self::Invalid(format!("unexpected length_error: {what}")),
        }
    }
}

fn keys(v: &Map<String, Value>, fields: &[&str]) -> Result<(), String> {
    if v.len() != fields.len() || fields.iter().any(|f| !v.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn object(v: &Value) -> Result<&Map<String, Value>, String> {
    v.as_object().ok_or_else(|| "expected object".to_string())
}
fn text<'a>(v: &'a Map<String, Value>, name: &str) -> Result<&'a str, String> {
    v.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("expected string: {name}"))
}
fn get<'a>(v: &'a Map<String, Value>, name: &str) -> Result<&'a Value, String> {
    v.get(name).ok_or_else(|| format!("missing: {name}"))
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
fn hex64(v: u64) -> Value {
    json!(format!("{v:016x}"))
}
fn bits(v: f64) -> Value {
    hex64(v.to_bits())
}
/// A colour: the four components assigned to a default-constructed `COLOR4D`, and `m_text` set
/// to a new string when `text` is true.
fn read_color(v: &Value) -> Result<Color4D, String> {
    let c = object(v)?;
    keys(c, &["r", "g", "b", "a", "text"])?;
    let texted = get(c, "text")?.as_bool().ok_or("expected boolean: text")?;
    let mut color = Color4D::new();
    color.r = decode_bits(get(c, "r")?)?;
    color.g = decode_bits(get(c, "g")?)?;
    color.b = decode_bits(get(c, "b")?)?;
    color.a = decode_bits(get(c, "a")?)?;
    if texted {
        color.m_text = Some(Rc::new(WxString::default()));
    }
    Ok(color)
}
fn color(c: &Color4D) -> Value {
    json!({"r": bits(c.r), "g": bits(c.g), "b": bits(c.b), "a": bits(c.a),
           "text": c.m_text.is_some()})
}

fn run(input: &Value, options: Options) -> Result<Value, Error> {
    let v = object(input)?;
    let op = text(v, "op")?;
    let mut assertions = Assertions {
        host: options.assert_host,
        calls: Vec::new(),
    };
    let mut host = |at: &WxAssert| assertions.on_assert(at);
    let mut result = match op {
        "default" => {
            keys(v, &["op"])?;
            json!({"color": color(&Color4D::new())})
        }
        "construct" => {
            keys(v, &["op", "r", "g", "b", "a"])?;
            let r = decode_bits(get(v, "r")?)?;
            let g = decode_bits(get(v, "g")?)?;
            let b = decode_bits(get(v, "b")?)?;
            let a = decode_bits(get(v, "a")?)?;
            json!({"color": color(&Color4D::from_rgba_with(r, g, b, a, &mut host)?)})
        }
        "brighten" | "darken" => {
            keys(v, &["op", "color", "factor"])?;
            let mut c = read_color(get(v, "color")?)?;
            let factor = decode_bits(get(v, "factor")?)?;
            let operand: *const Color4D = &c;
            let returned: *const Color4D = if op == "brighten" {
                c.brighten_with(factor, &mut host)?
            } else {
                c.darken_with(factor, &mut host)?
            };
            json!({"color": color(&c), "self": std::ptr::eq(operand, returned)})
        }
        "invert" => {
            keys(v, &["op", "color"])?;
            let mut c = read_color(get(v, "color")?)?;
            let operand: *const Color4D = &c;
            let returned: *const Color4D = c.invert();
            json!({"color": color(&c), "self": std::ptr::eq(operand, returned)})
        }
        "brightened" | "darkened" | "with_alpha" => {
            let name = if op == "with_alpha" {
                "alpha"
            } else {
                "factor"
            };
            keys(v, &["op", "color", name])?;
            let c = read_color(get(v, "color")?)?;
            let value = decode_bits(get(v, name)?)?;
            let out = match op {
                "brightened" => c.brightened_with(value, &mut host)?,
                "darkened" => c.darkened_with(value, &mut host)?,
                _ => c.with_alpha_with(value, &mut host)?,
            };
            json!({"color": color(&out)})
        }
        "mix" => {
            keys(v, &["op", "color", "other", "factor"])?;
            let c = read_color(get(v, "color")?)?;
            let other = read_color(get(v, "other")?)?;
            let factor = decode_bits(get(v, "factor")?)?;
            json!({"color": color(&c.mix_with(&other, factor, &mut host)?)})
        }
        "inverted" => {
            keys(v, &["op", "color"])?;
            let c = read_color(get(v, "color")?)?;
            json!({"color": color(&c.inverted_with(&mut host)?)})
        }
        "brightness" => {
            keys(v, &["op", "color"])?;
            let c = read_color(get(v, "color")?)?;
            json!({"value": bits(c.get_brightness())})
        }
        "hash" => {
            keys(v, &["op", "color"])?;
            let c = read_color(get(v, "color")?)?;
            json!({"hash": hex64(c.std_hash())})
        }
        "eda_colors" => {
            keys(v, &["op"])?;
            let values: Vec<Value> = EDA_COLORS
                .iter()
                .map(|(name, value)| json!([name, value.underlying()]))
                .collect();
            json!({"values": values})
        }
        _ => return Err("unknown operation".into()),
    };
    result["assertions"] = assertions.json();
    Ok(result)
}

/// One request line to one reply value, with the production (deferring) `wxOnAssert`.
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
