// SPDX-License-Identifier: GPL-3.0-or-later
//! Genuine-source convex hull protocol; see README.md for fixture and host boundaries.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::convex_hull as hull;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::math_util::{LogEvent, RecordingLog};
use kicad_math::shape::ShapeError;
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::shape_poly_set::ShapePolySet;
use kicad_math::{Vector2, Vector2I};
use serde_json::{json, Value};

pub const UNIT: &str = hull::UNIT;
const UNDEFINED: &str = "undefined convex hull operation";
const MAX_POINTS: usize = 4096;

enum Error {
    Invalid(String),
    Port(ShapeError),
}
impl From<&str> for Error {
    fn from(e: &str) -> Self {
        Self::Invalid(e.into())
    }
}
impl From<ShapeError> for Error {
    fn from(e: ShapeError) -> Self {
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
fn point(v: &Value) -> R<Vector2I> {
    let a = v
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("expected point")?;
    let i = |v: &Value| {
        v.as_i64()
            .and_then(|x| i32::try_from(x).ok())
            .ok_or(Error::from("integer out of range"))
    };
    Ok(Vector2::new(i(&a[0])?, i(&a[1])?))
}
fn points(v: &Value, budget: &mut usize) -> R<Vec<Vector2I>> {
    let a = v.as_array().ok_or("expected points")?;
    *budget = budget.checked_add(a.len()).ok_or("too many points")?;
    if *budget > MAX_POINTS {
        return Err("too many points".into());
    }
    a.iter().map(point).collect()
}
fn angle(v: &Value) -> R<EdaAngle> {
    let s = v
        .as_str()
        .filter(|s| {
            s.len() == 16
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
        .ok_or("invalid hex: angle")?;
    let bits = u64::from_str_radix(s, 16).map_err(|_| Error::from("invalid hex: angle"))?;
    Ok(EdaAngle::degrees(f64::from_bits(bits)))
}
fn run(v: &Value) -> R<Value> {
    let op = v
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected string: op")?;
    match op {
        "points" => keys(v, &["op", "points"], &["initial"])?,
        "in_place" => keys(v, &["op", "initial"], &[])?,
        "polygons" => keys(v, &["op", "polygons"], &["initial"])?,
        "transformed" => keys(
            v,
            &["op", "polygons", "position", "angle"],
            &["initial", "diagnostic_host"],
        )?,
        _ => return Err("unknown operation".into()),
    }
    let mut budget = 0;
    let mut output = if let Some(initial) = v.get("initial") {
        points(initial, &mut budget)?
    } else {
        Vec::new()
    };
    let mut events = Vec::new();
    if op == "in_place" {
        hull::build_convex_hull_in_place(&mut output)?;
    } else if op == "points" {
        let input = points(&v["points"], &mut budget)?;
        hull::build_convex_hull(&mut output, &input)?;
    } else {
        let polygons = v["polygons"]
            .as_array()
            .filter(|a| a.len() <= 64)
            .ok_or("expected polygons (at most 64)")?;
        let mut set = ShapePolySet::new();
        for p in polygons {
            let contours = p
                .as_array()
                .filter(|a| a.len() <= 64)
                .ok_or("expected contours (at most 64)")?;
            let mut polygon = Vec::new();
            for contour in contours {
                let pts = points(contour, &mut budget)?;
                // Member fixture only: no Append/BBox/constructor qualification is claimed.
                polygon.push(ShapeLineChain::from_members(
                    pts,
                    Vec::new(),
                    Vec::new(),
                    false,
                    0,
                    Default::default(),
                ));
            }
            set.harness_polys_mut().push(polygon);
        }
        if op == "polygons" {
            hull::build_convex_hull_polygons(&mut output, &set)?;
        } else {
            let position = point(&v["position"])?;
            let rotation = angle(&v["angle"])?;
            let diagnostic = match v.get("diagnostic_host") {
                None => false,
                Some(v) => v.as_bool().ok_or("expected bool: diagnostic_host")?,
            };
            if diagnostic {
                let log = RecordingLog::default();
                hull::build_convex_hull_transformed_with(
                    &mut output,
                    &set,
                    position,
                    rotation,
                    &log,
                )?;
                events = log.events();
            } else {
                hull::build_convex_hull_transformed(&mut output, &set, position, rotation)?;
            }
        }
    }
    let mut result = json!({"points": output.iter().map(|p| [p.x,p.y]).collect::<Vec<_>>()});
    if !events.is_empty() {
        result["kimath_log"] = json!(events.iter().filter_map(|e| match e {
            LogEvent::Assert(c) => Some(json!({"call":"wxOnAssert","line":c.line,"function":c.function,"condition":c.condition,"message":c.message})),
            _ => None,
        }).collect::<Vec<_>>());
    }
    Ok(result)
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
        Err(Error::Port(ShapeError::Undefined)) => failure(unit, case, "invalid_input", UNDEFINED),
        Err(Error::Port(ShapeError::Allocation)) => {
            failure(unit, case, "internal_error", "allocation failed")
        }
        Err(Error::Port(ShapeError::Unported {
            upstream,
            unit: owner,
        })) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream}})
        }
    }
}
