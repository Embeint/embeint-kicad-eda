// SPDX-License-Identifier: GPL-3.0-or-later
//! Exact protocol for vector_utils.cpp on canonical segment/vector types.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::seg::{Seg, SegError};
use kicad_math::vector_utils_source as source;
use kicad_math::{Vector2, Vector2I};
use serde_json::{json, Value};
pub const UNIT: &str = source::UNIT;
const UNDEFINED: &str = "undefined vector utils operation";
enum Error {
    Invalid(String),
    Port(SegError),
}
impl From<&str> for Error {
    fn from(e: &str) -> Self {
        Self::Invalid(e.into())
    }
}
impl From<SegError> for Error {
    fn from(e: SegError) -> Self {
        Self::Port(e)
    }
}
type R<T> = Result<T, Error>;
fn keys(v: &Value, required: &[&str], optional: &[&str]) -> R<()> {
    let o = v.as_object().ok_or("expected object")?;
    if required.iter().any(|k| !o.contains_key(*k))
        || o.keys()
            .any(|k| !required.contains(&k.as_str()) && !optional.contains(&k.as_str()))
    {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn int(v: &Value) -> R<i32> {
    v.as_i64()
        .and_then(|x| i32::try_from(x).ok())
        .ok_or("integer out of range".into())
}
fn point(v: &Value) -> R<Vector2I> {
    let a = v
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("expected point")?;
    Ok(Vector2::new(int(&a[0])?, int(&a[1])?))
}
fn run(v: &Value) -> R<Value> {
    let op = v
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected string: op")?;
    if matches!(op, "round_grid" | "round_nw" | "round_se") {
        keys(v, &["op", "point", "grid"], &[])?;
        let p = point(&v["point"])?;
        let g = int(&v["grid"])?;
        let r = match op {
            "round_grid" => source::round_grid(p, g)?,
            "round_nw" => source::round_nw(p, g)?,
            _ => source::round_se(p, g)?,
        };
        return Ok(json!({"point":[r.x,r.y]}));
    }
    if !matches!(
        op,
        "direction" | "projects" | "length_ratio" | "projected_ratio" | "nearest_endpoint"
    ) {
        return Err("unknown operation".into());
    }
    keys(v, &["op", "segment", "point"], &[])?;
    let a = v["segment"]
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("expected segment")?;
    let seg = Seg::new(point(&a[0])?, point(&a[1])?);
    let p = point(&v["point"])?;
    Ok(match op {
        "direction" => json!({"value":source::seg_is_in_direction(&seg,p)?}),
        "projects" => json!({"value":source::point_projects_onto_segment(p,&seg)?}),
        "length_ratio" => {
            json!({"bits":format!("{:016x}",source::get_length_ratio_from_start(p,&seg)?.to_bits())})
        }
        "projected_ratio" => {
            json!({"bits":format!("{:016x}",source::get_projected_point_length_ratio(p,&seg)?.to_bits())})
        }
        _ => {
            let r = source::get_nearest_endpoint(&seg, p)?;
            json!({"point":[r.x,r.y],"endpoint":if core::ptr::eq(r,&seg.a){"a"}else{"b"}})
        }
    })
}

/// One shared-protocol request to one reply, with duplicate-key rejection.
pub fn dispatch(line: &str) -> Value {
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let request = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return failure(
                Value::Null,
                Value::Null,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    let unit = request
        .get("unit")
        .filter(|v| v.is_string())
        .cloned()
        .unwrap_or(Value::Null);
    let case = request
        .get("case")
        .filter(|v| v.is_string())
        .cloned()
        .unwrap_or(Value::Null);
    if keys(&request, &["unit", "case", "input"], &[]).is_err()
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
        Ok(result) => json!({"unit":unit,"case":case,"result":result}),
        Err(Error::Invalid(message)) => failure(unit, case, "invalid_input", &message),
        Err(Error::Port(SegError::Undefined)) => failure(unit, case, "invalid_input", UNDEFINED),
        Err(Error::Port(SegError::Unported {
            upstream,
            unit: owner,
        })) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream}})
        }
    }
}
