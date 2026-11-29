// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `libs.kimath.src.geometry.half_line.application.ui.p001` (the out-of-line
//! `HALF_LINE` members and `VectorsInSameQuadrant` of half_line.cpp). It mirrors
//! `port/oracle/shims/half_line_source_p001.cpp`: points and vectors as JSON integer pairs, a ray
//! as the two points of the segment it is constructed from, one operation per request, and the
//! same refusal, `invalid_input` "undefined half_line operation", where the pinned evaluation
//! reaches signed overflow.
//!
//! Both adapters build each ray with the inline `HALF_LINE( const SEG& )` constructor of
//! `geometry/half_line.h` ([`HalfLine::from_seg`]) and call its members.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::half_line::HalfLine;
use kicad_math::half_line_source::{vectors_in_same_quadrant, UNIT};
use kicad_math::seg::{OptVector2I, Seg, SegError};
use kicad_math::{Vector2, Vector2I};
use serde_json::{json, Map, Value};

const UNDEFINED: &str = "undefined half_line operation";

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
impl From<SegError> for Error {
    fn from(e: SegError) -> Self {
        match e {
            SegError::Undefined => Self::Invalid(UNDEFINED.into()),
            SegError::Unported { upstream, unit } => Self::Unported { upstream, unit },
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
fn pair<'a>(v: &'a Value, what: &str) -> Result<(&'a Value, &'a Value), String> {
    match v.as_array().map(Vec::as_slice) {
        Some([x, y]) => Ok((x, y)),
        _ => Err(format!("expected {what}")),
    }
}
fn read_point(v: &Value) -> Result<Vector2I, String> {
    let (x, y) = pair(v, "point")?;
    Ok(Vector2::new(read_int(x)?, read_int(y)?))
}
/// `SEG( a, b )`: a segment, or the one a `HALF_LINE` is constructed from.
fn read_seg(v: &Value) -> Result<Seg, String> {
    let (a, b) = pair(v, "segment")?;
    Ok(Seg::new(read_point(a)?, read_point(b)?))
}
/// `HALF_LINE( const SEG& )` from the request's segment.
fn read_ray(v: &Value) -> Result<HalfLine, String> {
    Ok(HalfLine::from_seg(read_seg(v)?))
}
fn point(p: Vector2I) -> Value {
    json!([p.x, p.y])
}
fn opt_point(p: OptVector2I) -> Value {
    p.map_or(Value::Null, point)
}

fn run(input: &Value) -> Result<Value, Error> {
    let v = object(input)?;
    let op = text(v, "op")?;
    match op {
        "same_quadrant" => {
            keys(v, &["op", "a", "b"])?;
            let a = read_point(get(v, "a")?)?;
            let b = read_point(get(v, "b")?)?;
            Ok(json!({"same": vectors_in_same_quadrant(a, b)}))
        }
        "intersect_seg" => {
            keys(v, &["op", "ray", "seg"])?;
            let ray = read_ray(get(v, "ray")?)?;
            let seg = read_seg(get(v, "seg")?)?;
            Ok(json!({"point": opt_point(ray.intersect_seg(&seg)?)}))
        }
        "intersect_half_line" => {
            keys(v, &["op", "ray", "other"])?;
            let ray = read_ray(get(v, "ray")?)?;
            let other = read_ray(get(v, "other")?)?;
            Ok(json!({"point": opt_point(ray.intersect_half_line(&other)?)}))
        }
        "contains" | "nearest_point" => {
            keys(v, &["op", "ray", "point"])?;
            let ray = read_ray(get(v, "ray")?)?;
            let p = read_point(get(v, "point")?)?;
            if op == "contains" {
                return Ok(json!({"contains": ray.contains(p)?}));
            }
            Ok(json!({"point": point(ray.nearest_point(p)?)}))
        }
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
    if unit != UNIT {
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
