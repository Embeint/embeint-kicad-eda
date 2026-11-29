// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `libs.snap.include.snap.application.pure.p001` (`snap/snap_resolver.h`
//! and `snap/snap_inference.h`). It mirrors `port/oracle/shims/snap_headers_p001.cpp`: one
//! operation per request, every observable member encoded (doubles as their IEEE bits in
//! hexadecimal, enumerations as their underlying `int`), and the same messages for malformed
//! input.
//!
//! - `constants`: `SNAP_SCREEN_RADIUS`, `SNAP_DEFAULT_RANKING_HYSTERESIS` and every
//!   enumerator of the eight enumerations;
//! - `stable_id_compare`: the defaulted `SNAP_STABLE_ID::operator==` and its rewritten `!=`;
//! - `default`: a value-initialized (`T t{}`) or default-initialized (`T t;`) object of a
//!   header type, its member initializers;
//! - `aggregate`: the aggregate initialization of a header struct from its leading members,
//!   the rest from their initializers;
//! - `resolver_clock`: whether the default `SNAP_RESOLVER::m_clock` (the header lambda) reads
//!   the steady clock between two direct readings.
//!
//! A `BOX2I` member is built with the accepted `BOX2I( aPos, aSize )` constructor; its range
//! check and `Normalize` are undefined only where an `int64_t` sum, difference or negation
//! overflows, which both adapters refuse as "undefined box operation".
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_core::profile::TimePoint;
use kicad_core::throttle::SteadyClock;
use kicad_math::half_line::HalfLine;
use kicad_math::intersection::IntersectableGeom;
use kicad_math::line::Line;
use kicad_math::seg_header::Seg;
use kicad_math::{Box2I, Vector2, Vector2D, Vector2I, Vector2L};
use kicad_snap::snap_inference::{
    SnapAlignmentPoint, SnapInferenceProvider, SnapObjectBounds, SnapObjectPath,
};
use kicad_snap::snap_resolver::{
    ResolverClock, SnapCandidate, SnapCandidateSubtype, SnapEditorProfile, SnapGuide,
    SnapGuideStyle, SnapIdKind, SnapPriorityTier, SnapReferenceKind, SnapReferencePreference,
    SnapRelation, SnapResolver, SnapResult, SnapResultStatus, SnapSourceContext, SnapStableId,
    SnapTargetId, SNAP_DEFAULT_RANKING_HYSTERESIS, SNAP_SCREEN_RADIUS,
};
pub use kicad_snap::UNIT;
use serde_json::{json, Map, Value};

#[cfg(test)]
mod tests;

const UNDEFINED_BOX: &str = "undefined box operation";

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
    v.get(name)
        .ok_or_else(|| "unexpected or missing field".to_string())
}
fn read_int(v: &Value) -> Result<i32, String> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
}
fn read_int64(v: &Value) -> Result<i64, String> {
    v.as_i64().ok_or_else(|| "integer out of range".into())
}
fn read_bool(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "expected boolean".into())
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
fn read_target(v: &Value) -> Result<SnapTargetId, String> {
    let items = v
        .as_array()
        .filter(|a| a.len() == 16)
        .ok_or("expected target")?;
    let mut target = SnapTargetId::default();
    for (byte, item) in target.iter_mut().zip(items) {
        *byte = item
            .as_u64()
            .and_then(|n| u8::try_from(n).ok())
            .ok_or("byte out of range")?;
    }
    Ok(target)
}
fn read_opt_target(v: &Value) -> Result<Option<SnapTargetId>, String> {
    if v.is_null() {
        return Ok(None);
    }
    read_target(v).map(Some)
}
fn read_id(v: &Value) -> Result<SnapStableId, String> {
    let o = object(v)?;
    keys(o, &["kind", "target", "feature_index", "solution_branch"])?;
    Ok(SnapStableId {
        kind: SnapIdKind::from_underlying(read_int(get(o, "kind")?)?),
        target: read_target(get(o, "target")?)?,
        feature_index: read_int(get(o, "feature_index")?)?,
        solution_branch: read_int(get(o, "solution_branch")?)?,
    })
}
/// `BOX2I( aPos, aSize )` with an `int64_t` size: refused where the constructor's range check
/// (`ecoord_type( m_Pos ) + m_Size`) or `Normalize` (`-m_Size`, `m_Pos - m_Size`) overflows.
fn read_box(v: &Value) -> Result<Box2I, String> {
    let o = object(v)?;
    keys(o, &["pos", "size"])?;
    read_box_members(o)
}
fn read_box_members(o: &Map<String, Value>) -> Result<Box2I, String> {
    let pos = read_point(get(o, "pos")?)?;
    let (w, h) = pair(get(o, "size")?, "size")?;
    let size = Vector2L::new(read_int64(w)?, read_int64(h)?);
    Box2I::new(pos, size).map_err(|_| UNDEFINED_BOX.to_string())
}
fn read_geometry(v: &Value) -> Result<IntersectableGeom, String> {
    let o = object(v)?;
    let kind = text(o, "type")?;
    let seg = |o: &Map<String, Value>| -> Result<Seg, String> {
        keys(o, &["type", "a", "b"])?;
        Ok(Seg::new(
            read_point(get(o, "a")?)?,
            read_point(get(o, "b")?)?,
        ))
    };
    match kind {
        "LINE" => Ok(IntersectableGeom::Line(Line::from_seg(seg(o)?))),
        "HALF_LINE" => Ok(IntersectableGeom::HalfLine(HalfLine::from_seg(seg(o)?))),
        "SEG" => Ok(IntersectableGeom::Seg(seg(o)?)),
        "BOX2I" => {
            keys(o, &["type", "pos", "size"])?;
            Ok(IntersectableGeom::Box2I(read_box_members(o)?))
        }
        _ => Err("unknown geometry".into()),
    }
}

fn bits(v: f64) -> Value {
    json!(format!("{:016x}", v.to_bits()))
}
fn point(p: Vector2I) -> Value {
    json!([p.x, p.y])
}
fn point_d(p: Vector2D) -> Value {
    json!([bits(p.x), bits(p.y)])
}
fn opt<T>(v: Option<T>, f: impl FnOnce(T) -> Value) -> Value {
    v.map_or(Value::Null, f)
}
fn list<T>(v: &[T], f: impl Fn(&T) -> Value) -> Value {
    Value::Array(v.iter().map(f).collect())
}
fn target(t: &SnapTargetId) -> Value {
    json!(t.to_vec())
}
fn id(v: &SnapStableId) -> Value {
    json!({"kind": v.kind.underlying(), "target": target(&v.target),
        "feature_index": v.feature_index, "solution_branch": v.solution_branch})
}
fn box2(b: &Box2I) -> Value {
    let size = b.size();
    json!({"pos": point(b.position()), "size": [size.x, size.y], "init": b.is_valid()})
}
fn seg(s: &Seg) -> Value {
    json!({"a": point(s.a), "b": point(s.b), "index": s.index()})
}
/// The alternative index of `INTERSECTABLE_GEOM` and the members of the alternatives the
/// adapters construct.
fn geometry(g: &IntersectableGeom) -> Value {
    match g {
        IntersectableGeom::Line(l) => json!({"alternative": 0, "seg": seg(l.get_contained_seg())}),
        IntersectableGeom::HalfLine(l) => {
            json!({"alternative": 1, "seg": seg(l.get_contained_seg())})
        }
        IntersectableGeom::Seg(s) => json!({"alternative": 2, "seg": seg(s)}),
        IntersectableGeom::Circle(_) => json!({"alternative": 3}),
        IntersectableGeom::ShapeArc(_) => json!({"alternative": 4}),
        IntersectableGeom::ShapeEllipse(_) => json!({"alternative": 5}),
        IntersectableGeom::Box2I(b) => json!({"alternative": 6, "box": box2(b)}),
    }
}
fn guide(g: &SnapGuide) -> Value {
    json!({"start": point(g.start), "end": point(g.end), "style": g.style.underlying()})
}
fn preference(p: &SnapReferencePreference) -> Value {
    json!({"kind": p.kind.underlying(), "horizontal_feature": p.horizontal_feature,
        "vertical_feature": p.vertical_feature})
}
fn context(c: &SnapSourceContext) -> Value {
    json!({"profile": c.profile.underlying(), "source_point": point(c.source_point),
        "stationary_source_leg": opt(c.stationary_source_leg, point),
        "moving_features": list(&c.moving_features, id),
        "stationary_self_features": list(&c.stationary_self_features, id),
        "moving_item": opt(c.moving_item.as_ref(), id),
        "moving_bounds": opt(c.moving_bounds.as_ref(), box2),
        "moving_reference_point": opt(c.moving_reference_point, point),
        "reference_preference": preference(&c.reference_preference)})
}
fn candidate(c: &SnapCandidate) -> Value {
    json!({"id": id(&c.id), "priority": c.priority.underlying(),
        "subtype": c.subtype.underlying(), "relation": c.relation.underlying(),
        "origin": point_d(c.origin), "direction": point_d(c.direction),
        "normalized_screen_residual": bits(c.normalized_screen_residual),
        "reference_affinity": c.reference_affinity, "consumed_dof": c.consumed_dof,
        "finite": c.finite, "domain_start": bits(c.domain_start),
        "domain_end": bits(c.domain_end), "guides": list(&c.guides, guide),
        "manifold": opt(c.manifold.as_ref(), geometry)})
}
fn result(r: &SnapResult) -> Value {
    json!({"status": r.status.underlying(), "accepted": list(&r.accepted, id),
        "position": point(r.position), "remaining_dof": r.remaining_dof,
        "quantized_residuals": list(&r.quantized_residuals, |v| bits(*v)),
        "guides": list(&r.guides, guide)})
}
fn resolver(r: &SnapResolver) -> Value {
    json!({"candidates": list(r.candidates(), candidate),
        "retained_candidate": opt(r.retained_candidate(), id),
        "sticky_candidates": list(r.sticky_candidates(), id),
        "ranking_hysteresis": bits(r.ranking_hysteresis()),
        "feasibility_callback": r.has_feasibility_callback(),
        "trace_callback": r.has_trace_callback(),
        // static_cast<bool>( m_clock ): either callable is engaged.
        "clock": matches!(r.clock(), ResolverClock::HeaderDefault | ResolverClock::Custom(_)),
        "deadline_ns": r.deadline().0})
}
fn bounds(b: &SnapObjectBounds) -> Value {
    json!({"id": id(&b.id), "bounds": box2(&b.bounds), "parent": opt(b.parent.as_ref(), target)})
}
fn alignment(p: &SnapAlignmentPoint) -> Value {
    json!({"id": id(&p.id), "position": point(p.position),
        "parent": opt(p.parent.as_ref(), target)})
}
fn path(p: &SnapObjectPath) -> Value {
    json!({"id": id(&p.id), "geometry": geometry(&p.geometry), "intrinsic": p.intrinsic,
        "active_extension": p.active_extension})
}
fn provider(p: &SnapInferenceProvider) -> Value {
    json!({"paths": list(p.paths(), path), "bounds": list(p.bounds(), bounds),
        "alignment_points": list(p.alignment_points(), alignment),
        "active_extensions": list(p.active_extensions(), id)})
}

fn enumerators<T: Copy>(values: &[(&str, T)], underlying: fn(T) -> i32) -> Value {
    let mut map = Map::new();
    for (name, value) in values {
        map.insert((*name).to_string(), json!(underlying(*value)));
    }
    Value::Object(map)
}
fn constants() -> Value {
    json!({"screen_radius": bits(SNAP_SCREEN_RADIUS),
    "default_ranking_hysteresis": bits(SNAP_DEFAULT_RANKING_HYSTERESIS),
    "enums": {
        "SNAP_EDITOR_PROFILE":
            enumerators(SnapEditorProfile::ENUMERATORS, SnapEditorProfile::underlying),
        "SNAP_PRIORITY_TIER":
            enumerators(SnapPriorityTier::ENUMERATORS, SnapPriorityTier::underlying),
        "SNAP_CANDIDATE_SUBTYPE":
            enumerators(SnapCandidateSubtype::ENUMERATORS, SnapCandidateSubtype::underlying),
        "SNAP_RELATION": enumerators(SnapRelation::ENUMERATORS, SnapRelation::underlying),
        "SNAP_RESULT_STATUS":
            enumerators(SnapResultStatus::ENUMERATORS, SnapResultStatus::underlying),
        "SNAP_ID_KIND": enumerators(SnapIdKind::ENUMERATORS, SnapIdKind::underlying),
        "SNAP_GUIDE_STYLE":
            enumerators(SnapGuideStyle::ENUMERATORS, SnapGuideStyle::underlying),
        "SNAP_REFERENCE_KIND":
            enumerators(SnapReferenceKind::ENUMERATORS, SnapReferenceKind::underlying),
    }})
}

/// `T t{}` and `T t;` give the same members for every header type: each member without an
/// initializer has a default constructor (`VECTOR2`, `BOX2`, the standard containers).
fn default_value(kind: &str) -> Result<Value, String> {
    Ok(match kind {
        "SNAP_STABLE_ID" => id(&SnapStableId::default()),
        "SNAP_GUIDE" => guide(&SnapGuide::default()),
        "SNAP_REFERENCE_PREFERENCE" => preference(&SnapReferencePreference::default()),
        "SNAP_SOURCE_CONTEXT" => context(&SnapSourceContext::default()),
        "SNAP_CANDIDATE" => candidate(&SnapCandidate::default()),
        "SNAP_RESULT" => result(&SnapResult::default()),
        "SNAP_OBJECT_BOUNDS" => bounds(&SnapObjectBounds::default()),
        "SNAP_ALIGNMENT_POINT" => alignment(&SnapAlignmentPoint::default()),
        "SNAP_RESOLVER" => resolver(&SnapResolver::default()),
        "SNAP_INFERENCE_PROVIDER" => provider(&SnapInferenceProvider::default()),
        "SNAP_OBJECT_PATH" => return Err("no default constructor".into()),
        _ => return Err("unknown type".into()),
    })
}

/// The fewest and most leading members an aggregate initialization of each struct names; the
/// fewest is 0 except for `SNAP_OBJECT_PATH`, whose geometry has no default.
fn aggregate_arity(kind: &str) -> Result<(usize, usize), String> {
    match kind {
        "SNAP_STABLE_ID" => Ok((0, 4)),
        "SNAP_GUIDE"
        | "SNAP_REFERENCE_PREFERENCE"
        | "SNAP_OBJECT_BOUNDS"
        | "SNAP_ALIGNMENT_POINT" => Ok((0, 3)),
        "SNAP_OBJECT_PATH" => Ok((2, 4)),
        _ => Err("unknown type".into()),
    }
}

fn aggregate(kind: &str, fields: &[Value]) -> Result<Value, String> {
    let (min, max) = aggregate_arity(kind)?;
    if fields.len() > max {
        return Err("too many fields".into());
    }
    if fields.len() < min {
        return Err("too few fields".into());
    }
    let f = |i: usize| fields.get(i);
    Ok(match kind {
        "SNAP_STABLE_ID" => {
            let mut v = SnapStableId::default();
            if let Some(x) = f(0) {
                v.kind = SnapIdKind::from_underlying(read_int(x)?);
            }
            if let Some(x) = f(1) {
                v.target = read_target(x)?;
            }
            if let Some(x) = f(2) {
                v.feature_index = read_int(x)?;
            }
            if let Some(x) = f(3) {
                v.solution_branch = read_int(x)?;
            }
            id(&v)
        }
        "SNAP_GUIDE" => {
            let mut v = SnapGuide::default();
            if let Some(x) = f(0) {
                v.start = read_point(x)?;
            }
            if let Some(x) = f(1) {
                v.end = read_point(x)?;
            }
            if let Some(x) = f(2) {
                v.style = SnapGuideStyle::from_underlying(read_int(x)?);
            }
            guide(&v)
        }
        "SNAP_REFERENCE_PREFERENCE" => {
            let mut v = SnapReferencePreference::default();
            if let Some(x) = f(0) {
                v.kind = SnapReferenceKind::from_underlying(read_int(x)?);
            }
            if let Some(x) = f(1) {
                v.horizontal_feature = read_int(x)?;
            }
            if let Some(x) = f(2) {
                v.vertical_feature = read_int(x)?;
            }
            preference(&v)
        }
        "SNAP_OBJECT_BOUNDS" => {
            let mut v = SnapObjectBounds::default();
            if let Some(x) = f(0) {
                v.id = read_id(x)?;
            }
            if let Some(x) = f(1) {
                v.bounds = read_box(x)?;
            }
            if let Some(x) = f(2) {
                v.parent = read_opt_target(x)?;
            }
            bounds(&v)
        }
        "SNAP_ALIGNMENT_POINT" => {
            let mut v = SnapAlignmentPoint::default();
            if let Some(x) = f(0) {
                v.id = read_id(x)?;
            }
            if let Some(x) = f(1) {
                v.position = read_point(x)?;
            }
            if let Some(x) = f(2) {
                v.parent = read_opt_target(x)?;
            }
            alignment(&v)
        }
        _ => {
            let (Some(i), Some(g)) = (f(0), f(1)) else {
                return Err("too few fields".into());
            };
            let mut v = SnapObjectPath::new(read_id(i)?, read_geometry(g)?);
            if let Some(x) = f(2) {
                v.intrinsic = read_bool(x)?;
            }
            if let Some(x) = f(3) {
                v.active_extension = read_bool(x)?;
            }
            path(&v)
        }
    })
}

/// The host clock of one request: successive readings 1, 2, 3, ...
#[derive(Default)]
pub struct SequenceClock(TimePoint);
impl SteadyClock for SequenceClock {
    fn now(&mut self) -> TimePoint {
        self.0 = self.0.saturating_add(1);
        self.0
    }
}

fn run(input: &Value, clock: &mut dyn SteadyClock) -> Result<Value, String> {
    let v = object(input)?;
    match text(v, "op")? {
        "constants" => {
            keys(v, &["op"])?;
            Ok(constants())
        }
        "stable_id_compare" => {
            keys(v, &["op", "a", "b"])?;
            let a = read_id(get(v, "a")?)?;
            let b = read_id(get(v, "b")?)?;
            Ok(json!({"eq": a == b, "ne": a != b}))
        }
        "default" => {
            keys(v, &["op", "type", "init"])?;
            let kind = text(v, "type")?;
            let init = text(v, "init")?;
            if init != "value" && init != "default" {
                return Err("unknown initialization".into());
            }
            Ok(json!({"value": default_value(kind)?}))
        }
        "aggregate" => {
            keys(v, &["op", "type", "fields"])?;
            let kind = text(v, "type")?;
            let fields = get(v, "fields")?.as_array().ok_or("expected fields")?;
            Ok(json!({"value": aggregate(kind, fields)?}))
        }
        "resolver_clock" => {
            keys(v, &["op"])?;
            let mut r = SnapResolver::default();
            let before = clock.now();
            let reading = r.clock_mut().now(clock);
            let after = clock.now();
            Ok(json!({"steady": before <= reading && reading <= after}))
        }
        _ => Err("unknown operation".into()),
    }
}

/// One request line to one reply value, with each request's own [`SequenceClock`].
pub fn dispatch(line: &str) -> Value {
    dispatch_with(line, &mut SequenceClock::default())
}

/// One request line to one reply value, in the shared shim protocol, reading `clock` as the
/// steady clock.
pub fn dispatch_with(line: &str, clock: &mut dyn SteadyClock) -> Value {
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
    match run(&request["input"], clock) {
        Ok(result) => json!({"case":case,"result":result,"unit":unit}),
        Err(message) => failure(unit, case, "invalid_input", &message),
    }
}
