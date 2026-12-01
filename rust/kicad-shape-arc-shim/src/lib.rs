// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `libs.kimath.src.geometry.shape_arc.application.ui.p001` (the out-of-line
//! `SHAPE_ARC` members of shape_arc.cpp). It mirrors `port/oracle/shims/kimath_src_shape_arc.cpp`:
//! an arc is built from a specification, the calls are applied in order, and the replies, the
//! final state (with the private calculated members) and the `wxOnAssert` calls of shape_arc.cpp
//! are returned. Points are JSON integer pairs, doubles 16 lower-case hex digits of their bits.
//! Where the pinned evaluation is undefined the reply is the adapter's refusal, `invalid_input`
//! "undefined shape_arc operation"; a call into an unported unit is an `unported` reply.
//!
//! The host `wxOnAssert` of the two-segment constructor records each call and returns, as the
//! oracle's recorder does around wx's default handler.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::box2::Box2I;
use kicad_math::circle::Circle;
use kicad_math::eda_angle::{AngleUnit, EdaAngle};
use kicad_math::mirror::FlipDirection;
use kicad_math::seg::Seg;
use kicad_math::shape::{Shape, ShapeError, ShapeLineChainBase};
use kicad_math::shape_arc::ShapeArc;
use kicad_math::shape_arc_source::{WxAssert, UNIT};
use kicad_math::shape_circle::ShapeCircle;
use kicad_math::{StreamInsert, StreamState, Vector2, Vector2I};
use serde_json::{json, Map, Value};

const UNDEFINED: &str = "undefined shape_arc operation";
/// `SHAPE_ARC::DefaultAccuracyForPCB()`.
const DEFAULT_ACCURACY: i32 = ShapeArc::default_accuracy_for_pcb();

enum Error {
    Allocation,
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
impl From<ShapeError> for Error {
    fn from(e: ShapeError) -> Self {
        match e {
            ShapeError::Undefined => Self::Invalid(UNDEFINED.into()),
            ShapeError::Allocation => Self::Allocation,
            ShapeError::Unported { upstream, unit } => Self::Unported { upstream, unit },
        }
    }
}
type R<T> = Result<T, Error>;

// Decoding, with the C++ adapter's messages and order. ------------------------------------------

fn object(v: &Value) -> R<&Map<String, Value>> {
    v.as_object().ok_or_else(|| "expected object".into())
}
fn keys<'a>(v: &'a Value, required: &[&str], optional: &[&str]) -> R<&'a Map<String, Value>> {
    let o = object(v)?;
    if required.iter().any(|f| !o.contains_key(*f))
        || o.keys()
            .any(|k| !required.contains(&k.as_str()) && !optional.contains(&k.as_str()))
    {
        return Err("unexpected or missing field".into());
    }
    Ok(o)
}
fn text<'a>(v: &'a Map<String, Value>, name: &str) -> R<&'a str> {
    v.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("expected string: {name}").into())
}
fn read_bool(v: &Map<String, Value>, name: &str) -> R<bool> {
    v.get(name)
        .and_then(Value::as_bool)
        .ok_or_else(|| format!("expected bool: {name}").into())
}
fn int_value(v: &Value) -> R<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
}
fn read_int(v: &Map<String, Value>, name: &str) -> R<i32> {
    int_value(v.get(name).ok_or("unexpected or missing field")?)
}
fn read_i64(v: &Map<String, Value>, name: &str) -> R<i64> {
    v.get(name)
        .ok_or("unexpected or missing field")?
        .as_i64()
        .ok_or_else(|| "integer out of range".into())
}
fn read_bits(v: &Map<String, Value>, name: &str) -> R<f64> {
    let s = text(v, name)?;
    if s.len() != 16 || !s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return Err(format!("invalid hex: {name}").into());
    }
    let n = u64::from_str_radix(s, 16).map_err(|_| format!("invalid hex: {name}"))?;
    Ok(f64::from_bits(n))
}
fn point_value(v: &Value) -> R<Vector2I> {
    match v.as_array().map(Vec::as_slice) {
        Some([x, y]) => Ok(Vector2::new(int_value(x)?, int_value(y)?)),
        _ => Err("expected point".into()),
    }
}
fn read_point(v: &Map<String, Value>, name: &str) -> R<Vector2I> {
    point_value(v.get(name).ok_or("unexpected or missing field")?)
}
fn read_seg(v: &Map<String, Value>, name: &str) -> R<Seg> {
    match v.get(name).and_then(Value::as_array).map(Vec::as_slice) {
        Some([a, b]) => {
            let a = point_value(a)?;
            let b = point_value(b)?;
            Ok(Seg::new(a, b))
        }
        _ => Err("expected segment".into()),
    }
}
fn read_prefill(v: &Map<String, Value>) -> R<Vec<Vector2I>> {
    match v.get("prefill").and_then(Value::as_array) {
        Some(items) if items.len() <= 4 => items.iter().map(point_value).collect(),
        _ => Err("expected prefill".into()),
    }
}
fn degrees(v: &Map<String, Value>, name: &str) -> R<EdaAngle> {
    Ok(EdaAngle::new(read_bits(v, name)?, AngleUnit::Degrees))
}

fn point(p: Vector2I) -> Value {
    json!([p.x, p.y])
}
fn points(ps: &[Vector2I]) -> Value {
    Value::Array(ps.iter().map(|p| point(*p)).collect())
}
fn bits(v: f64) -> Value {
    Value::String(format!("{:016x}", v.to_bits()))
}
fn box_json(b: &Box2I) -> Value {
    let size = b.size();
    json!({"pos": point(b.position()), "size": [size.x, size.y]})
}
fn state(arc: &ShapeArc) -> Value {
    json!({
        "start": point(arc.get_p0()),
        "mid": point(arc.get_arc_mid()),
        "end": point(arc.get_p1()),
        "width": arc.get_width(),
        "center": point(arc.get_center()),
        "radius": bits(arc.get_radius()),
        "bbox": box_json(&arc.harness_bbox_member()),
    })
}

// Construction and calls. ---------------------------------------------------------------------

/// The host `wxOnAssert`: records the call and returns.
struct Recorder(Vec<Value>);

impl Recorder {
    fn record(&mut self, a: &WxAssert) -> Result<(), ShapeError> {
        self.0.push(json!({"line": a.line, "function": a.function,
                           "condition": a.condition, "message": a.message}));
        Ok(())
    }
}

fn build_arc(spec: &Value, recorder: &mut Recorder) -> R<ShapeArc> {
    let o = object(spec);
    let ctor = match o {
        Ok(o) => text(o, "ctor")?,
        Err(_) => return Err("expected string: ctor".into()),
    };
    match ctor {
        "default" => {
            keys(spec, &["ctor"], &[])?;
            Ok(ShapeArc::new())
        }
        "three_point" => {
            let v = keys(spec, &["ctor", "start", "mid", "end", "width"], &[])?;
            let start = read_point(v, "start")?;
            let mid = read_point(v, "mid")?;
            let end = read_point(v, "end")?;
            let width = read_int(v, "width")?;
            Ok(ShapeArc::from_three_points(start, mid, end, width)?)
        }
        "center_angle" => {
            let v = keys(spec, &["ctor", "center", "start", "angle", "width"], &[])?;
            let center = read_point(v, "center")?;
            let start = read_point(v, "start")?;
            let angle = degrees(v, "angle")?;
            let width = read_int(v, "width")?;
            Ok(ShapeArc::from_center_start_angle(
                center, start, angle, width,
            )?)
        }
        "segments" => {
            let v = keys(spec, &["ctor", "seg_a", "seg_b", "radius", "width"], &[])?;
            let seg_a = read_seg(v, "seg_a")?;
            let seg_b = read_seg(v, "seg_b")?;
            let radius = read_int(v, "radius")?;
            let width = read_int(v, "width")?;
            let mut host = |a: &WxAssert| recorder.record(a);
            Ok(ShapeArc::from_segments_with(
                &seg_a, &seg_b, radius, width, &mut host,
            )?)
        }
        "copy" | "copy_width" => {
            let v = if ctor == "copy" {
                keys(spec, &["ctor", "source"], &[])?
            } else {
                keys(spec, &["ctor", "source", "width"], &[])?
            };
            let source_spec = v
                .get("source")
                .filter(|s| s.is_object())
                .ok_or("expected object")?;
            let source = build_arc(source_spec, recorder)?;
            if ctor == "copy" {
                return Ok(ShapeArc::copy_of(&source)?);
            }
            Ok(ShapeArc::copy_with_width(&source, read_int(v, "width")?))
        }
        _ => Err("unknown constructor".into()),
    }
}

fn build_arc_field(v: &Map<String, Value>, name: &str, recorder: &mut Recorder) -> R<ShapeArc> {
    let spec = v
        .get(name)
        .filter(|s| s.is_object())
        .ok_or("expected object")?;
    build_arc(spec, recorder)
}

fn collide(arc: &ShapeArc, call: &Value, is_point: bool) -> R<Value> {
    let optional = ["clearance", "actual", "location"];
    let v = if is_point {
        keys(call, &["call", "point"], &optional)?
    } else {
        keys(call, &["call", "seg"], &optional)?
    };
    let p = if is_point {
        read_point(v, "point")?
    } else {
        Vector2I::default()
    };
    let seg = if is_point {
        Seg::default()
    } else {
        read_seg(v, "seg")?
    };
    let has_actual = v.contains_key("actual");
    let has_location = v.contains_key("location");
    let clearance = if v.contains_key("clearance") {
        read_int(v, "clearance")?
    } else {
        0
    };
    let mut actual = if has_actual {
        read_int(v, "actual")?
    } else {
        0
    };
    let mut location = if has_location {
        read_point(v, "location")?
    } else {
        Vector2I::default()
    };
    let a = has_actual.then_some(&mut actual);
    let l = has_location.then_some(&mut location);
    let returned = if is_point {
        arc.collide_point(p, clearance, a, l)?
    } else {
        arc.collide_seg(&seg, clearance, a, l)?
    };
    Ok(json!({
        "returned": returned,
        "actual": if has_actual { json!(actual) } else { Value::Null },
        "location": if has_location { point(location) } else { Value::Null },
    }))
}

fn nearest_points(arc: &ShapeArc, call: &Value, kind: &str, recorder: &mut Recorder) -> R<Value> {
    let (mut a, mut b, mut dist);
    let returned = match kind {
        "circle" => {
            let v = keys(call, &["call", "center", "radius", "a", "b", "dist"], &[])?;
            let circle =
                ShapeCircle::with_center_radius(read_point(v, "center")?, read_int(v, "radius")?);
            a = read_point(v, "a")?;
            b = read_point(v, "b")?;
            dist = read_i64(v, "dist")?;
            arc.nearest_points_circle(&circle, &mut a, &mut b, &mut dist)?
        }
        "seg" => {
            let v = keys(call, &["call", "seg", "a", "b", "dist"], &[])?;
            let seg = read_seg(v, "seg")?;
            a = read_point(v, "a")?;
            b = read_point(v, "b")?;
            dist = read_i64(v, "dist")?;
            arc.nearest_points_seg(&seg, &mut a, &mut b, &mut dist)?
        }
        _ => {
            let v = keys(call, &["call", "arc", "a", "b", "dist"], &[])?;
            let other = build_arc_field(v, "arc", recorder)?;
            a = read_point(v, "a")?;
            b = read_point(v, "b")?;
            dist = read_i64(v, "dist")?;
            arc.nearest_points_arc(&other, &mut a, &mut b, &mut dist)?
        }
    };
    Ok(json!({"returned": returned, "a": point(a), "b": point(b), "dist": dist}))
}

fn intersect(arc: &ShapeArc, call: &Value, kind: &str, recorder: &mut Recorder) -> R<Value> {
    let (count, buffer) = match kind {
        "line" => {
            let v = keys(call, &["call", "seg", "prefill"], &[])?;
            let seg = read_seg(v, "seg")?;
            let mut buffer = read_prefill(v)?;
            (arc.intersect_line(&seg, &mut buffer)?, buffer)
        }
        "circle" => {
            let v = keys(call, &["call", "center", "radius", "prefill"], &[])?;
            let circle =
                Circle::with_center_radius(read_point(v, "center")?, read_int(v, "radius")?);
            let mut buffer = read_prefill(v)?;
            (arc.intersect_circle(&circle, &mut buffer)?, buffer)
        }
        _ => {
            let v = keys(call, &["call", "arc", "prefill"], &[])?;
            let other = build_arc_field(v, "arc", recorder)?;
            let mut buffer = read_prefill(v)?;
            (arc.intersect_arc(&other, &mut buffer)?, buffer)
        }
    };
    Ok(json!({"count": count, "buffer": points(&buffer)}))
}

fn apply_call(arc: &mut ShapeArc, call: &Value, recorder: &mut Recorder) -> R<Value> {
    let o = object(call)?;
    let name = text(o, "call")?;
    let plain = || keys(call, &["call"], &[]).map(|_| ());
    match name {
        "construct_start_end_angle" => {
            let v = keys(call, &["call", "start", "end", "angle", "width"], &[])?;
            let start = read_point(v, "start")?;
            let end = read_point(v, "end")?;
            let angle = degrees(v, "angle")?;
            let width = read_bits(v, "width")?;
            arc.construct_from_start_end_angle(start, end, angle, width)?;
            Ok(json!(true))
        }
        "construct_start_end_center" => {
            let v = keys(
                call,
                &["call", "start", "end", "center", "clockwise", "width"],
                &[],
            )?;
            let start = read_point(v, "start")?;
            let end = read_point(v, "end")?;
            let center = read_point(v, "center")?;
            let clockwise = read_bool(v, "clockwise")?;
            let width = read_bits(v, "width")?;
            arc.construct_from_start_end_center(start, end, center, clockwise, width)?;
            Ok(json!(true))
        }
        "is_effective_line" => {
            plain()?;
            Ok(json!(arc.is_effective_line()?))
        }
        "collide_seg" => collide(arc, call, false),
        "collide_point" => collide(arc, call, true),
        "intersect_line" => intersect(arc, call, "line", recorder),
        "intersect_circle" => intersect(arc, call, "circle", recorder),
        "intersect_arc" => intersect(arc, call, "arc", recorder),
        "bbox" => {
            let v = keys(call, &["call"], &["clearance"])?;
            let clearance = if v.contains_key("clearance") {
                read_int(v, "clearance")?
            } else {
                0
            };
            Ok(box_json(&arc.bbox(clearance)?))
        }
        "nearest_point" => {
            let v = keys(call, &["call", "point"], &[])?;
            let p = read_point(v, "point")?;
            Ok(point(arc.nearest_point(p)?))
        }
        "nearest_points_circle" => nearest_points(arc, call, "circle", recorder),
        "nearest_points_seg" => nearest_points(arc, call, "seg", recorder),
        "nearest_points_arc" => nearest_points(arc, call, "arc", recorder),
        "start_angle" => {
            plain()?;
            Ok(bits(arc.get_start_angle()?.as_degrees()))
        }
        "end_angle" => {
            plain()?;
            Ok(bits(arc.get_end_angle()?.as_degrees()))
        }
        "center" => {
            plain()?;
            Ok(point(arc.get_center()))
        }
        "radius" => {
            plain()?;
            Ok(bits(arc.get_radius()))
        }
        "central_angle" => {
            plain()?;
            Ok(bits(arc.get_central_angle()?.as_degrees()))
        }
        "length" => {
            plain()?;
            Ok(bits(arc.get_length()?))
        }
        "convert_to_polyline" => {
            let v = keys(call, &["call"], &["max_error", "actual"])?;
            let max_error = if v.contains_key("max_error") {
                read_int(v, "max_error")?
            } else {
                DEFAULT_ACCURACY
            };
            let has_actual = v.contains_key("actual");
            let mut actual = if has_actual {
                read_int(v, "actual")?
            } else {
                0
            };
            let chain = arc.convert_to_polyline(max_error, has_actual.then_some(&mut actual))?;
            Ok(json!({
                "points": points(chain.cpoints()),
                "closed": chain.is_closed(),
                "width": chain.width(),
                "actual": if has_actual { json!(actual) } else { Value::Null },
            }))
        }
        "move" => {
            let v = keys(call, &["call", "vector"], &[])?;
            arc.move_by(read_point(v, "vector")?)?;
            Ok(Value::Null)
        }
        "rotate" => {
            let v = keys(call, &["call", "angle"], &["center"])?;
            let angle = degrees(v, "angle")?;
            // A missing centre is SHAPE::Rotate's default { 0, 0 }.
            let center = if v.contains_key("center") {
                read_point(v, "center")?
            } else {
                Vector2::new(0, 0)
            };
            arc.rotate(angle, center)?;
            Ok(Value::Null)
        }
        "mirror" => {
            let v = keys(call, &["call", "vector", "direction"], &[])?;
            let vector = read_point(v, "vector")?;
            let direction = match text(v, "direction")? {
                "left_right" => FlipDirection::LeftRight,
                "top_bottom" => FlipDirection::TopBottom,
                _ => return Err("unknown direction".into()),
            };
            arc.mirror(vector, direction)?;
            Ok(Value::Null)
        }
        "mirror_seg" => {
            let v = keys(call, &["call", "seg"], &[])?;
            arc.mirror_seg(&read_seg(v, "seg")?)?;
            Ok(Value::Null)
        }
        "reverse" => {
            plain()?;
            arc.reverse();
            Ok(Value::Null)
        }
        "reversed" => {
            plain()?;
            Ok(state(&arc.reversed()?))
        }
        "slice_contains_point" => {
            let v = keys(call, &["call", "point"], &[])?;
            let p = read_point(v, "point")?;
            Ok(json!(arc.harness_slice_contains_point(p)?))
        }
        "stream" => {
            plain()?;
            let mut s = StreamState::default();
            let out = arc
                .insert(&mut s)
                .map_err(|_| Error::Invalid("stream error".into()))?;
            Ok(Value::String(out))
        }
        "clone" => {
            plain()?;
            let copy = arc.clone_shape()?.ok_or("null clone")?;
            let copy = copy
                .as_any()
                .downcast_ref::<ShapeArc>()
                .ok_or("clone is not an arc")?;
            Ok(state(copy))
        }
        _ => Err("unknown call".into()),
    }
}

fn run(input: &Value) -> R<Value> {
    keys(input, &["arc", "calls"], &[])?;
    let calls = match (&input["arc"], input["calls"].as_array()) {
        (Value::Object(_), Some(calls)) if calls.len() <= 64 => calls,
        _ => return Err("expected arc object and calls array".into()),
    };
    let mut recorder = Recorder(Vec::new());
    let mut arc = build_arc(&input["arc"], &mut recorder)?;
    let mut replies = Vec::with_capacity(calls.len());
    for call in calls {
        if !call.is_object() {
            return Err("expected object".into());
        }
        replies.push(apply_call(&mut arc, call, &mut recorder)?);
    }
    Ok(json!({"replies": replies, "state": state(&arc), "assertions": recorder.0}))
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
    let shaped = request.as_object().is_some_and(|o| {
        o.len() == 3 && ["unit", "case", "input"].iter().all(|k| o.contains_key(*k))
    });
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
        Err(Error::Allocation) => failure(unit, case, "resource_error", "allocation failed"),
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
