// SPDX-License-Identifier: GPL-3.0-or-later
//! Request-owned geometry_utils.cpp adapter. The four ClipLine references carry
//! explicit identities; copying values does not erase legal aliasing.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::box2::Box2I;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::geometry_pure_headers_p002::ShapeNull;
use kicad_math::geometry_utils_source::{
    self as geom, ArcRadiusCorrectionState, ClipLineError, ClipLineFrame, ClipScalarRef,
};
use kicad_math::math_util::{LogEvent, RecordingLog};
use kicad_math::shape::{Shape, ShapeError, ShapeResult};
use kicad_math::shape_circle::ShapeCircle;
use kicad_math::shape_compound::ShapeCompound;
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::shape_rect::ShapeRect;
use kicad_math::shape_segment::ShapeSegment;
use kicad_math::shape_simple::ShapeSimple;
use kicad_math::{Vector2, Vector2I};
use serde_json::{json, Value};

pub const UNIT: &str = geom::UNIT;
const UNDEFINED: &str = "undefined geometry utils operation";
const NONTERMINATING: &str = "nonterminating ClipLine operation";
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
impl From<ClipLineError> for Error {
    fn from(e: ClipLineError) -> Self {
        match e {
            ClipLineError::Domain(e) => e.into(),
            ClipLineError::NonTerminating => NONTERMINATING.into(),
        }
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
fn integer(v: &Value) -> R<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
}
fn boolean(v: &Value) -> R<bool> {
    v.as_bool().ok_or_else(|| "expected bool".into())
}
fn array(v: &Value, limit: usize) -> R<&[Value]> {
    let a = v.as_array().ok_or("expected array")?;
    if a.len() > limit {
        return Err("input budget exceeded".into());
    }
    Ok(a)
}
fn point(v: &Value) -> R<Vector2I> {
    let a = v
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("expected point")?;
    Ok(Vector2::new(integer(&a[0])?, integer(&a[1])?))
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
fn read_box(v: &Value) -> R<Box2I> {
    keys(v, &["origin", "size"], &[])?;
    let p = point(&v["origin"])?;
    let s = v["size"]
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("expected size")?;
    let x = s[0].as_i64().ok_or("integer out of range")?;
    let y = s[1].as_i64().ok_or("integer out of range")?;
    // Fixture assignment, without constructor normalization/range checks.
    let mut b = Box2I::default();
    b.set_origin(p);
    b.set_size(Vector2::new(x, y));
    Ok(b)
}
fn box_value(b: Box2I) -> Value {
    json!({"origin":[b.x(),b.y()],"size":[b.width(),b.height()]})
}
fn allocate<T: Shape + 'static>(
    construct: &mut dyn FnMut() -> ShapeResult<T>,
) -> ShapeResult<Box<dyn Shape>> {
    // Native/wasm harness allocation backend, matching the accepted shape adapters.
    Ok(Box::new(construct()?))
}
fn chain(v: &Value, budget: &mut usize) -> R<ShapeLineChain> {
    keys(v, &["points", "closed"], &[])?;
    let p = array(&v["points"], 4096)?;
    *budget = budget.checked_add(p.len()).ok_or("input budget exceeded")?;
    if *budget > 4096 {
        return Err("input budget exceeded".into());
    }
    let p = p.iter().map(point).collect::<R<Vec<_>>>()?;
    let closed = boolean(&v["closed"])?;
    let shapes = vec![kicad_math::shape_line_chain::SHAPES_ARE_PT; p.len()];
    Ok(ShapeLineChain::from_members(
        p,
        shapes,
        Vec::new(),
        closed,
        0,
        Box2I::default(),
    ))
}
fn shape(v: &Value, budget: &mut usize, depth: usize) -> R<Box<dyn Shape>> {
    if depth > 8 || *budget >= 4096 {
        return Err("input budget exceeded".into());
    }
    *budget += 1;
    let kind = v
        .get("kind")
        .and_then(Value::as_str)
        .ok_or("expected string: kind")?;
    Ok(match kind {
        "null" => {
            keys(v, &["kind"], &[])?;
            Box::new(ShapeNull::new(allocate::<ShapeNull>))
        }
        "circle" => {
            keys(v, &["kind", "center", "radius"], &[])?;
            Box::new(ShapeCircle::with_center_radius(
                point(&v["center"])?,
                integer(&v["radius"])?,
            ))
        }
        "segment" => {
            keys(v, &["kind", "a", "b", "width"], &[])?;
            Box::new(ShapeSegment::from_points(
                point(&v["a"])?,
                point(&v["b"])?,
                integer(&v["width"])?,
                allocate::<ShapeSegment>,
            ))
        }
        "rect" => {
            keys(v, &["kind", "box"], &[])?;
            Box::new(ShapeRect::from_box(
                &read_box(&v["box"])?,
                allocate::<ShapeRect>,
            ))
        }
        "chain" => {
            keys(v, &["kind", "chain"], &[])?;
            Box::new(chain(&v["chain"], budget)?)
        }
        "simple" => {
            keys(v, &["kind", "chain"], &[])?;
            Box::new(ShapeSimple::from_chain(
                &chain(&v["chain"], budget)?,
                allocate::<ShapeSimple>,
            )?)
        }
        "compound" => {
            keys(v, &["kind", "children"], &[])?;
            let mut compound = ShapeCompound::new();
            for child in array(&v["children"], 64)? {
                compound.add_shape(if child.is_null() {
                    None
                } else {
                    Some(shape(child, budget, depth + 1)?)
                })?;
            }
            Box::new(compound)
        }
        _ => return Err("unknown shape kind".into()),
    })
}
fn scope(v: &Value) -> R<Value> {
    keys(v, &["op", "steps"], &[])?;
    let state = ArcRadiusCorrectionState::new();
    let mut guards = (0..64).map(|_| None).collect::<Vec<_>>();
    let mut result = Vec::new();
    for step in array(&v["steps"], 256)? {
        let op = step
            .get("op")
            .and_then(Value::as_str)
            .ok_or("expected string: op")?;
        if op == "query" {
            keys(step, &["op", "error"], &[])?;
            result.push(state.get_circle_to_poly_correction(integer(&step["error"])?));
            continue;
        }
        keys(
            step,
            &["op", "id"],
            if op == "copy" || op == "assign" {
                &["source"]
            } else {
                &[]
            },
        )?;
        if (op == "copy" || op == "assign") && step.get("source").is_none() {
            return Err("unexpected or missing field".into());
        }
        let id = usize::try_from(integer(&step["id"])?)
            .ok()
            .filter(|i| *i < 64)
            .ok_or("invalid scope id")?;
        match op {
            "construct" => {
                if guards[id].is_some() {
                    return Err("scope slot occupied".into());
                }
                guards[id] = Some(state.disable());
            }
            "destroy" => {
                if guards[id].is_none() {
                    return Err("scope slot empty".into());
                }
                guards[id] = None;
            }
            "copy" | "assign" => {
                let source = usize::try_from(integer(&step["source"])?)
                    .ok()
                    .filter(|i| *i < 64)
                    .ok_or("invalid scope id")?;
                let copy = guards[source].as_ref().ok_or("scope slot empty")?.clone();
                if op == "copy" {
                    if guards[id].is_some() {
                        return Err("scope slot occupied".into());
                    }
                    guards[id] = Some(copy);
                } else {
                    // Avoid an extra destructor from the harness copy: assignment of
                    // the C++ empty class has no side effect on the static boolean.
                    guards[id]
                        .as_mut()
                        .ok_or("scope slot empty")?
                        .clone_from(&copy);
                    core::mem::forget(copy);
                }
            }
            _ => return Err("unknown scope operation".into()),
        }
    }
    Ok(json!({"values":result}))
}
fn run(v: &Value) -> R<Value> {
    let op = v
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected string: op")?;
    match op {
        "arc_count" | "delta_radius" => {
            keys(
                v,
                if op == "arc_count" {
                    &["op", "radius", "error", "angle"]
                } else {
                    &["op", "radius", "count"]
                },
                &["diagnostic_host"],
            )?;
            let radius = integer(&v["radius"])?;
            let diagnostic = v
                .get("diagnostic_host")
                .map(boolean)
                .transpose()?
                .unwrap_or(false);
            let log = RecordingLog::default();
            let host: &dyn kicad_math::math_util::KimathLog = if diagnostic {
                &log
            } else {
                &kicad_math::math_util::PINNED_LOG
            };
            let value = if op == "arc_count" {
                geom::get_arc_to_segment_count_with(
                    radius,
                    integer(&v["error"])?,
                    angle(&v["angle"])?,
                    host,
                )?
            } else {
                geom::circle_to_end_segment_delta_radius_with(radius, integer(&v["count"])?, host)?
            };
            let mut result = json!({"value":value});
            let events = log.events().iter().filter_map(|e| match e {
                LogEvent::Assert(c) => Some(json!({"call":"wxOnAssert","line":c.line,"function":c.function,"condition":c.condition,"message":c.message})),
                _ => None,
            }).collect::<Vec<_>>();
            if !events.is_empty() {
                result["kimath_log"] = json!(events);
            }
            Ok(result)
        }
        "correction_scope" => scope(v),
        "outcode" => {
            keys(v, &["op", "box", "point"], &[])?;
            let b = read_box(&v["box"])?;
            let p = point(&v["point"])?;
            Ok(json!({"value":geom::clip_out_code(&b, p.x, p.y)?}))
        }
        "clip" => {
            keys(v, &["op", "box", "values", "refs"], &[])?;
            let values = v["values"]
                .as_array()
                .filter(|a| a.len() == 4)
                .ok_or("expected four values")?;
            let refs = v["refs"]
                .as_array()
                .filter(|a| a.len() == 4)
                .ok_or("expected four refs")?;
            let read_ref = |v: &Value| -> R<ClipScalarRef> {
                match v.as_str() {
                    Some("origin_x") => Ok(ClipScalarRef::OriginX),
                    Some("origin_y") => Ok(ClipScalarRef::OriginY),
                    _ => Ok(ClipScalarRef::Value(
                        usize::try_from(integer(v)?)
                            .ok()
                            .filter(|i| *i < 4)
                            .ok_or("invalid reference")?,
                    )),
                }
            };
            let f = ClipLineFrame::new(
                read_box(&v["box"])?,
                [
                    integer(&values[0])?,
                    integer(&values[1])?,
                    integer(&values[2])?,
                    integer(&values[3])?,
                ],
                [
                    read_ref(&refs[0])?,
                    read_ref(&refs[1])?,
                    read_ref(&refs[2])?,
                    read_ref(&refs[3])?,
                ],
            )?;
            let rejected = geom::clip_line_frame(&f)?;
            Ok(
                json!({"rejected":rejected,"coordinates":f.coordinates()?,"values":f.values(),"box":box_value(f.clip_box())}),
            )
        }
        "hit_point" => {
            keys(v, &["op", "point", "box", "accuracy"], &[])?;
            Ok(
                json!({"value":geom::box_hit_test_point(point(&v["point"])?, &read_box(&v["box"])?, integer(&v["accuracy"])?)?}),
            )
        }
        "hit_box" => {
            keys(v, &["op", "hitter", "hittee", "contained", "accuracy"], &[])?;
            Ok(
                json!({"value":geom::box_hit_test_box(&read_box(&v["hitter"])?, &read_box(&v["hittee"])?, boolean(&v["contained"])?, integer(&v["accuracy"])?)?}),
            )
        }
        "hit_chain_box" | "hit_rotated_box" | "hit_shape" => {
            let required: &[&str] = match op {
                "hit_chain_box" => &["op", "hitter", "box", "contained"],
                "hit_rotated_box" => &["op", "hitter", "box", "angle", "center", "contained"],
                _ => &["op", "hitter", "shape", "contained"],
            };
            keys(v, required, &[])?;
            let mut budget = 0;
            let hitter = chain(&v["hitter"], &mut budget)?;
            let contained = boolean(&v["contained"])?;
            let value = if op == "hit_shape" {
                let hittee = shape(&v["shape"], &mut budget, 0)?;
                geom::shape_hit_test(&hitter, hittee.as_ref(), contained)?
            } else {
                let b = read_box(&v["box"])?;
                if op == "hit_chain_box" {
                    geom::box_hit_test_chain(&hitter, &b, contained, allocate::<ShapeRect>)?
                } else {
                    geom::box_hit_test_chain_rotated(
                        &hitter,
                        &b,
                        angle(&v["angle"])?,
                        point(&v["center"])?,
                        contained,
                        allocate::<ShapeRect>,
                        allocate::<ShapeSimple>,
                    )?
                }
            };
            Ok(json!({"value":value}))
        }
        _ => Err("unknown operation".into()),
    }
}

/// One shared-protocol request to exactly one reply, with duplicate-key rejection.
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
