// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `libs.kimath.src.geometry.transform_trs.application.ui.p001` (the
//! out-of-line `TRANSFORM_TRS` members of transform_trs.cpp). It mirrors
//! `port/oracle/shims/transform_trs_p001.cpp`: integer points as JSON integers, `double` values as
//! exact IEEE bits, angles as the bits of their value in degrees, a transform as `"default"` or
//! its constructor's arguments, one operation per request, and the same refusal, `invalid_input`
//! "undefined transform operation", for `RescaleAround`'s overflowing `int` difference. A
//! saturating `KiROUND` logs through the math util unit's `kimathLogOverflow` on the selected wx
//! host: the recording host (the default, as the oracle adapter registered through
//! `kimath_log::Logged`) returns the saturated value and the reply gains `"kimath_log"`, the
//! calls in order; the production host (`--kimath-log=deferred`) defers at `wxOnAssert`.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
#[path = "../../kicad-math-util-shim/src/kimath_log.rs"]
pub mod kimath_log;
use kicad_math::eda_angle::{AngleUnit, EdaAngle};
use kicad_math::math_util::KimathLog;
use kicad_math::transform_trs::{TransformTrs, TrsError, UNIT};
use kicad_math::{Vector2, Vector2D, Vector2I};
use kimath_log::LogHost;
use serde_json::{json, Map, Value};

const UNDEFINED: &str = "undefined transform operation";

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
impl From<TrsError> for Error {
    fn from(e: TrsError) -> Self {
        match e {
            TrsError::Undefined => Self::Invalid(UNDEFINED.into()),
            TrsError::Unported { upstream, unit } => Self::Unported { upstream, unit },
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
fn pair(v: &Value) -> Result<(&Value, &Value), String> {
    match v.as_array().map(Vec::as_slice) {
        Some([x, y]) => Ok((x, y)),
        _ => Err("expected point".into()),
    }
}
fn read_point_i(v: &Value) -> Result<Vector2I, String> {
    let (x, y) = pair(v)?;
    Ok(Vector2::new(read_int(x)?, read_int(y)?))
}
fn read_point_d(v: &Value) -> Result<Vector2D, String> {
    let (x, y) = pair(v)?;
    Ok(Vector2::new(decode_bits(x)?, decode_bits(y)?))
}
fn point_i(p: Vector2I) -> Value {
    json!([p.x, p.y])
}
fn point_d(p: Vector2D) -> Value {
    json!([bits(p.x), bits(p.y)])
}
/// `"default"` for `TRANSFORM_TRS()`, else `TRANSFORM_TRS( translate, EDA_ANGLE( rotate,
/// DEGREES_T ), scale.x, scale.y )`.
fn read_trs(v: &Value) -> Result<TransformTrs, String> {
    if v.as_str() == Some("default") {
        return Ok(TransformTrs::default());
    }
    let t = object(v)?;
    keys(t, &["translate", "rotate", "scale"])?;
    let scale = read_point_d(get(t, "scale")?)?;
    Ok(TransformTrs::new(
        read_point_i(get(t, "translate")?)?,
        EdaAngle::new(decode_bits(get(t, "rotate")?)?, AngleUnit::Degrees),
        scale.x,
        scale.y,
    ))
}
fn trs(t: &TransformTrs) -> Value {
    json!({"translate": point_i(t.translate()), "rotate": bits(t.rotate().as_degrees()),
           "scale": [bits(t.scale_x()), bits(t.scale_y())]})
}

fn run(input: &Value, log: &dyn KimathLog) -> Result<Value, Error> {
    let v = object(input)?;
    let op = text(v, "op")?;
    match op {
        "apply_d" | "inverse_apply_d" => {
            keys(v, &["op", "trs", "point"])?;
            let t = read_trs(get(v, "trs")?)?;
            let p = read_point_d(get(v, "point")?)?;
            let r = if op == "apply_d" {
                t.apply_d(p)
            } else {
                t.inverse_apply_d(p)
            };
            Ok(json!({"point": point_d(r)}))
        }
        "apply_i" | "inverse_apply_i" => {
            keys(v, &["op", "trs", "point"])?;
            let t = read_trs(get(v, "trs")?)?;
            let p = read_point_i(get(v, "point")?)?;
            let r = if op == "apply_i" {
                t.apply_i_with(p, log)?
            } else {
                t.inverse_apply_i_with(p, log)?
            };
            Ok(json!({"point": point_i(r)}))
        }
        "rescale_around" => {
            keys(v, &["op", "trs", "fixed", "sx", "sy"])?;
            let t = read_trs(get(v, "trs")?)?;
            let fixed = read_point_i(get(v, "fixed")?)?;
            let sx = decode_bits(get(v, "sx")?)?;
            let sy = decode_bits(get(v, "sy")?)?;
            Ok(json!({"trs": trs(&t.rescale_around_with(fixed, sx, sy, log)?)}))
        }
        "is_identity" | "is_uniform_scale" | "has_unit_scale" => {
            keys(v, &["op", "trs"])?;
            let t = read_trs(get(v, "trs")?)?;
            let value = match op {
                "is_identity" => t.is_identity(),
                "is_uniform_scale" => t.is_uniform_scale(),
                _ => t.has_unit_scale(),
            };
            Ok(json!({"value": value}))
        }
        "apply_linear_scale" | "inverse_apply_linear_scale" => {
            keys(v, &["op", "trs", "length"])?;
            let t = read_trs(get(v, "trs")?)?;
            let length = decode_bits(get(v, "length")?)?;
            let r = if op == "apply_linear_scale" {
                t.apply_linear_scale(length)
            } else {
                t.inverse_apply_linear_scale(length)
            };
            Ok(json!({"value": bits(r)}))
        }
        "eq" => {
            keys(v, &["op", "a", "b"])?;
            let a = read_trs(get(v, "a")?)?;
            let b = read_trs(get(v, "b")?)?;
            Ok(json!({"value": a == b}))
        }
        "default" => {
            keys(v, &["op"])?;
            Ok(json!({"trs": trs(&TransformTrs::default())}))
        }
        _ => Err("unknown operation".into()),
    }
}

/// One request line to one reply value, in the shared shim protocol.
pub fn dispatch(line: &str) -> Value {
    dispatch_with(line, LogHost::default())
}

/// [`dispatch`] with the selected util.cpp logging host.
pub fn dispatch_with(line: &str, host: LogHost) -> Value {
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
    match kimath_log::with_log(host, |log| run(&request["input"], log)) {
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
