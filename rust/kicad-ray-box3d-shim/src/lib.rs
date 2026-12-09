// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_ray_box3d::{BoundingBox, Classification, Error, Ray, Vec3, UNIT};
use serde_json::{json, Value};
type Result<T> = core::result::Result<T, String>;
fn fields(v: &Value, names: &[&str]) -> Result<()> {
    let v = v.as_object().ok_or("expected object")?;
    if v.len() != names.len() || names.iter().any(|n| !v.contains_key(*n)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn scalar(v: &Value) -> Result<f32> {
    let s = v.as_str().ok_or("expected binary32 bits")?;
    if s.len() != 8
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err("invalid binary32 bits".into());
    }
    Ok(f32::from_bits(
        u32::from_str_radix(s, 16).map_err(|_| "invalid binary32 bits")?,
    ))
}
fn bits(v: f32) -> Value {
    json!(format!("{:08x}", v.to_bits()))
}
fn vector(v: &Value) -> Result<Vec3> {
    let a = v.as_array().ok_or("expected vector")?;
    let [x, y, z] = a.as_slice() else {
        return Err("expected vector".into());
    };
    Ok(Vec3 {
        x: scalar(x)?,
        y: scalar(y)?,
        z: scalar(z)?,
    })
}
fn vector_json(v: &Vec3) -> Value {
    json!([bits(v.x), bits(v.y), bits(v.z)])
}
fn integer(v: &Value, min: i64, max: i64) -> Result<i64> {
    v.as_i64()
        .filter(|v| *v >= min && *v <= max)
        .ok_or_else(|| "integer out of range".into())
}
fn unsigned(v: &Value) -> Result<u32> {
    integer(v, 0, i64::from(u32::MAX)).map(|v| v as u32)
}
fn six(v: &Value) -> Result<[f32; 6]> {
    let a = v.as_array().ok_or("expected six scalars")?;
    let [a, b, c, d, e, f] = a.as_slice() else {
        return Err("expected six scalars".into());
    };
    Ok([
        scalar(a)?,
        scalar(b)?,
        scalar(c)?,
        scalar(d)?,
        scalar(e)?,
        scalar(f)?,
    ])
}
fn ray(v: &Value) -> Result<Ray> {
    fields(
        v,
        &[
            "origin",
            "direction",
            "inverse",
            "classification",
            "ray_id",
            "negative",
            "slopes",
            "offsets",
        ],
    )?;
    let neg = v["negative"].as_array().ok_or("expected three flags")?;
    let [a, b, c] = neg.as_slice() else {
        return Err("expected three flags".into());
    };
    Ok(Ray {
        origin: vector(&v["origin"])?,
        direction: vector(&v["direction"])?,
        inverse: vector(&v["inverse"])?,
        classification: Classification(integer(
            &v["classification"],
            i64::from(i32::MIN),
            i64::from(i32::MAX),
        )? as i32),
        ray_id: unsigned(&v["ray_id"])?,
        negative: [unsigned(a)?, unsigned(b)?, unsigned(c)?],
        slopes: six(&v["slopes"])?,
        offsets: six(&v["offsets"])?,
    })
}
fn ray_json(v: &Ray) -> Value {
    json!({"origin":vector_json(&v.origin),"direction":vector_json(&v.direction),"inverse":vector_json(&v.inverse),"classification":v.classification.0,"ray_id":v.ray_id,"negative":v.negative,"slopes":v.slopes.map(bits),"offsets":v.offsets.map(bits)})
}
fn run(v: &Value) -> Result<Value> {
    fields(v, &["box", "ray", "ops"])?;
    fields(&v["box"], &["min", "max"])?;
    let mut box_ = BoundingBox::from_fixture(vector(&v["box"]["min"])?, vector(&v["box"]["max"])?);
    let mut ray = ray(&v["ray"])?;
    let ops = v["ops"].as_array().ok_or("expected array")?;
    if ops.len() > 256 {
        return Err("too many operations".into());
    }
    let mut steps = Vec::new();
    for op in ops {
        if !op.is_object() {
            return Err("expected object".into());
        }
        let name = op
            .get("op")
            .and_then(Value::as_str)
            .ok_or("expected op string")?;
        let value = match name {
            "bounds" => {
                fields(op, &["op"])?;
                json!({"min":vector_json(box_.min()),"max":vector_json(box_.max()),"distinct_storage":!core::ptr::eq(box_.min(),box_.max())})
            }
            "intersect" => {
                fields(op, &["op"])?;
                json!(box_.intersect(&ray))
            }
            "ray" => {
                fields(op, &["op"])?;
                ray_json(&ray)
            }
            "distance" => {
                fields(op, &["op", "out"])?;
                if op["out"].is_object() {
                    fields(&op["out"], &["field"])?;
                    let name = op["out"]["field"].as_str().ok_or("expected output field")?;
                    let (_, field) = kicad_ray_box3d::OUTPUT_FIELDS
                        .iter()
                        .find(|(n, _)| *n == name)
                        .ok_or("unknown output field")?;
                    let (hit, out) = box_
                        .intersect_distance_aliased(&mut ray, *field)
                        .map_err(|_| "invalid generated specification")?;
                    json!({"hit":hit,"out":bits(out)})
                } else {
                    let mut out = if op["out"].is_null() {
                        None
                    } else {
                        Some(scalar(&op["out"])?)
                    };
                    let hit = box_
                        .intersect_distance(&ray, out.as_mut())
                        .map_err(|e| match e {
                            Error::UndefinedNullOutput => "undefined ray box operation",
                            Error::InvalidSpecification => "invalid generated specification",
                        })?;
                    json!({"hit":hit,"out":out.map(bits)})
                }
            }
            _ => return Err("unknown operation".into()),
        };
        steps.push(value);
    }
    Ok(
        json!({"steps":steps,"bounds":{"min":vector_json(box_.min()),"max":vector_json(box_.max())},"ray":ray_json(&ray)}),
    )
}
pub fn dispatch(line: &str) -> Value {
    let mut unit = Value::Null;
    let mut case = Value::Null;
    let error = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let v = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return error(
                unit,
                case,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    if v["unit"].is_string() {
        unit = v["unit"].clone();
    }
    if v["case"].is_string() {
        case = v["case"].clone();
    }
    if fields(&v, &["unit", "case", "input"]).is_err()
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !v["input"].is_object()
    {
        return error(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return error(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&v["input"]) {
        Ok(result) => json!({"unit":unit,"case":case,"result":result}),
        Err(message) => error(unit, case, "invalid_input", &message),
    }
}
