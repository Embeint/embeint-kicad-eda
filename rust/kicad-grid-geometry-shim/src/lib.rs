// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `libs.kimath.src.geometry.grid_geometry.application.ui.p001` (the
//! out-of-line `GRID_GEOMETRY` members of grid_geometry.cpp). It mirrors
//! `port/oracle/shims/grid_geometry_p001.cpp`: `double` values as exact IEEE bits, a grid as the
//! underlying `int` of its `KIND` and its double members, one operation per request, and the same
//! refusal, `invalid_input` "undefined grid operation", where `Snap`'s pinned evaluation is
//! undefined.
//!
//! Each result carries the `wxOnAssert` calls the operation made. The production `wxOnAssert`
//! (reached by an unnamed `KIND`) is a typed `unported` deferral; `--assert-host=returning`
//! instead supplies a recording handler that returns, as wx's default handler does in the
//! reference process, so the continuation after the assertion is compared too.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::eda_angle::{GeometryError, GeometryResult};
use kicad_math::geometry_headers::{GridGeometry, GridKind};
use kicad_math::grid_geometry::{deferred_assert, GridError, WxFail, UNIT};
use kicad_math::{Vector2, Vector2D};
use serde_json::{json, Map, Value};

const UNDEFINED: &str = "undefined grid operation";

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
    calls: Vec<WxFail>,
}

impl Assertions {
    fn on_assert(&mut self, fail: &WxFail) -> GeometryResult<()> {
        match self.host {
            AssertHost::Deferred => deferred_assert(fail),
            AssertHost::Returning => {
                self.calls.push(*fail);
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
impl From<GridError> for Error {
    fn from(e: GridError) -> Self {
        match e {
            GridError::Undefined => Self::Invalid(UNDEFINED.into()),
            GridError::Unported { upstream, unit } => Self::Unported { upstream, unit },
        }
    }
}
impl From<GeometryError> for Error {
    fn from(e: GeometryError) -> Self {
        // Contains and Area are defined for every input: only a deferral can fail them.
        match e {
            GeometryError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            _ => Self::Invalid(UNDEFINED.into()),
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
fn read_int(v: &Value) -> Result<i32, String> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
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
    json!(format!("{:016x}", v.to_bits()))
}
fn read_point(v: &Value) -> Result<Vector2D, String> {
    match v.as_array().map(Vec::as_slice) {
        Some([x, y]) => Ok(Vector2::new(decode_bits(x)?, decode_bits(y)?)),
        _ => Err("expected point".into()),
    }
}
fn point(p: Vector2D) -> Value {
    json!([bits(p.x), bits(p.y)])
}
/// A grid: the underlying `int` of its `KIND` and every double member; `priority` keeps its
/// default, which the out-of-line bodies never read.
fn read_grid(v: &Value) -> Result<GridGeometry, String> {
    let g = object(v)?;
    keys(g, &["kind", "origin", "pitch", "orientation", "extent"])?;
    Ok(GridGeometry {
        kind: GridKind::from_underlying(read_int(get(g, "kind")?)?),
        origin: read_point(get(g, "origin")?)?,
        pitch: read_point(get(g, "pitch")?)?,
        orientation: decode_bits(get(g, "orientation")?)?,
        extent: read_point(get(g, "extent")?)?,
        ..GridGeometry::default()
    })
}

fn run(input: &Value, options: Options) -> Result<Value, Error> {
    let v = object(input)?;
    let op = text(v, "op")?;
    let mut assertions = Assertions {
        host: options.assert_host,
        calls: Vec::new(),
    };
    let mut result = match op {
        "snap" => {
            keys(v, &["op", "grid", "point"])?;
            let grid = read_grid(get(v, "grid")?)?;
            let p = read_point(get(v, "point")?)?;
            let snapped = grid.snap_with(p, &mut |f: &WxFail| assertions.on_assert(f))?;
            json!({"point": point(snapped)})
        }
        "contains" | "contains_default" => {
            let defaulted = op == "contains_default";
            if defaulted {
                keys(v, &["op", "grid", "point"])?;
            } else {
                keys(v, &["op", "grid", "point", "tolerance"])?;
            }
            let grid = read_grid(get(v, "grid")?)?;
            let p = read_point(get(v, "point")?)?;
            // `Contains( aPoint )` takes the default `aTolerance = 0.0`.
            let tolerance = if defaulted {
                0.0
            } else {
                decode_bits(get(v, "tolerance")?)?
            };
            let value =
                grid.contains_with(p, tolerance, &mut |f: &WxFail| assertions.on_assert(f))?;
            json!({"value": value})
        }
        "area" => {
            keys(v, &["op", "grid"])?;
            let grid = read_grid(get(v, "grid")?)?;
            let area = grid.area_with(&mut |f: &WxFail| assertions.on_assert(f))?;
            json!({"area": bits(area)})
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
