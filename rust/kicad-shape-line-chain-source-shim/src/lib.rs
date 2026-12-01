// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `libs.kimath.src.geometry.shape_line_chain.application.ui.p002` (the
//! shape_line_chain.cpp bodies of lines 2028 to 3308). It mirrors
//! `port/oracle/shims/kimath_src_shape_line_chain_p002.cpp`: the same requests, key validation
//! order and messages. Everything else is the port's own result: undefined evaluations are its
//! `invalid_input` refusals and deferrals are reported as `unported` with their owner.
//!
//! The adapter refuses a request as "outside the verified domain" when its guard's walk reaches a
//! call into a body it does not guard (shape_line_chain.cpp p001, shape_poly_set.cpp) outside the
//! domain it verified for that call. This shim makes the same checks in the same order, before
//! the body: the walk's earlier decisions (the point count, the ray's `inside`, the edge test's
//! start) are taken from the ported bodies, which are pure.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
#[path = "../../kicad-math-util-shim/src/kimath_log.rs"]
pub mod kimath_log;

use kicad_math::approximation::ErrorLoc;
use kicad_math::box2::Box2I;
use kicad_math::math_util::KimathLog;
use kicad_math::seg::Seg;
use kicad_math::shape::{Shape, ShapeError, ShapeLineChainBase};
use kicad_math::shape_arc::ShapeArc;
use kicad_math::shape_line_chain::{Intersection, ShapeLineChain, SHAPES_ARE_PT};
use kicad_math::shape_line_chain_source::{
    edge_containing_point_base_with, point_inside_base_with, point_on_edge_base_with,
    PointInsideTracker, UNIT,
};
use kicad_math::shape_poly_set::{ShapePolySet, Tri, TriRef, TriangulatedPolygon};
use kicad_math::{Vector2, Vector2I};
use kimath_log::LogHost;
use serde_json::{json, Map, Value};

const UNDEFINED: &str = "undefined shape_line_chain operation";
const OUTSIDE: &str = "outside the verified domain";
const DOMAIN: i64 = 1 << 20;
const OFFSET_DOMAIN: i64 = 1 << 16;
const CHAINS: usize = 4;
const POINTS: usize = 64;
const ARCS: usize = 4;
const CALLS: usize = 32;
const OPS: usize = 16;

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
type Result<T> = core::result::Result<T, Error>;

// Decoding and encoding ------------------------------------------------------------------------

fn object(v: &Value) -> Result<&Map<String, Value>> {
    Ok(v.as_object().ok_or("expected object")?)
}
fn keys(v: &Value, required: &[&str], optional: &[&str]) -> Result<()> {
    let o = object(v)?;
    if required.iter().any(|f| !o.contains_key(*f))
        || o.keys()
            .any(|k| !required.contains(&k.as_str()) && !optional.contains(&k.as_str()))
    {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn text<'a>(v: &'a Value, name: &str) -> Result<&'a str> {
    Ok(v.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("expected string: {name}"))?)
}
fn boolean_or(v: &Value, name: &str, default: bool) -> Result<bool> {
    match v.get(name) {
        None => Ok(default),
        Some(b) => Ok(b
            .as_bool()
            .ok_or_else(|| format!("expected bool: {name}"))?),
    }
}
fn i64_value(v: &Value) -> Result<i64> {
    Ok(v.as_i64().ok_or("integer out of range")?)
}
fn int_value(v: &Value) -> Result<i32> {
    Ok(i32::try_from(i64_value(v)?).map_err(|_| "integer out of range")?)
}
fn field<'a>(v: &'a Value, name: &str) -> Result<&'a Value> {
    Ok(v.get(name).ok_or("unexpected or missing field")?)
}
fn int(v: &Value, name: &str) -> Result<i32> {
    int_value(field(v, name)?)
}
fn int_or(v: &Value, name: &str, default: i32) -> Result<i32> {
    match v.get(name) {
        None => Ok(default),
        Some(n) => int_value(n),
    }
}
fn u64_field(v: &Value, name: &str) -> Result<u64> {
    Ok(field(v, name)?.as_u64().ok_or("integer out of range")?)
}
fn slot(v: &Value, name: &str, count: usize) -> Result<usize> {
    let s = int(v, name)?;
    usize::try_from(s)
        .ok()
        .filter(|s| *s < count)
        .ok_or_else(|| "invalid slot".into())
}
fn point_value(v: &Value) -> Result<Vector2I> {
    let a = v
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("expected point")?;
    Ok(Vector2::new(int_value(&a[0])?, int_value(&a[1])?))
}
fn point(v: &Value, name: &str) -> Result<Vector2I> {
    point_value(field(v, name)?)
}
fn array<'a>(v: &'a Value, name: &str, limit: usize) -> Result<&'a Vec<Value>> {
    Ok(v.get(name)
        .and_then(Value::as_array)
        .filter(|a| a.len() <= limit)
        .ok_or_else(|| format!("expected array: {name}"))?)
}
fn seg(v: &Value, name: &str) -> Result<Seg> {
    let a = v
        .get(name)
        .and_then(Value::as_array)
        .filter(|a| a.len() == 2)
        .ok_or("expected segment")?;
    let p = point_value(&a[0])?;
    let q = point_value(&a[1])?;
    Ok(Seg::new(p, q))
}
fn pt(p: Vector2I) -> Value {
    json!([p.x, p.y])
}
fn bits(value: f64) -> Value {
    json!(format!("{:016x}", value.to_bits()))
}
fn box_json(b: &Box2I) -> Value {
    let size = b.size();
    json!({"pos": pt(b.position()), "size": [size.x, size.y]})
}
fn chain_state(c: &ShapeLineChain) -> Value {
    let points: Vec<_> = c.cpoints().iter().map(|p| pt(*p)).collect();
    let shapes: Vec<_> = c.cshapes().iter().map(|(a, b)| json!([a, b])).collect();
    let arcs: Vec<_> = c
        .carcs()
        .iter()
        .map(|a| {
            json!({"start": pt(a.get_p0()), "mid": pt(a.get_arc_mid()), "end": pt(a.get_p1()),
                   "width": Shape::get_width(a)})
        })
        .collect();
    let cached = c.get_cached_bbox().map_or(Value::Null, box_json);
    json!({"points": points, "shapes": shapes, "arcs": arcs, "closed": c.is_closed(),
           "width": c.width(), "cached_bbox": cached})
}
fn intersection_json(is: Option<Intersection>) -> Value {
    match is {
        None => Value::Null,
        Some(is) => json!({"p": pt(is.p), "index_our": is.index_our,
            "index_their": is.index_their, "is_corner_our": is.is_corner_our,
            "is_corner_their": is.is_corner_their, "valid": is.valid}),
    }
}

// Chains --------------------------------------------------------------------------------------------

fn build_chain(spec: &Value) -> Result<ShapeLineChain> {
    keys(spec, &["points"], &["shapes", "arcs", "closed", "width"])?;
    let points = array(spec, "points", POINTS)?
        .iter()
        .map(point_value)
        .collect::<Result<Vec<_>>>()?;
    let shapes = if spec.get("shapes").is_some() {
        array(spec, "shapes", POINTS)?
            .iter()
            .map(|s| {
                let pair = s
                    .as_array()
                    .filter(|a| a.len() == 2)
                    .ok_or("expected shape pair")?;
                Ok((i64_value(&pair[0])?, i64_value(&pair[1])?))
            })
            .collect::<Result<Vec<_>>>()?
    } else {
        vec![SHAPES_ARE_PT; points.len()]
    };
    let mut arcs = Vec::new();
    if spec.get("arcs").is_some() {
        for a in array(spec, "arcs", ARCS)? {
            keys(a, &["start", "mid", "end", "width"], &[])?;
            let start = point(a, "start")?;
            let mid = point(a, "mid")?;
            let end = point(a, "end")?;
            let width = int(a, "width")?;
            arcs.push(ShapeArc::from_three_points(start, mid, end, width)?);
        }
    }
    let closed = boolean_or(spec, "closed", false)?;
    let width = int_or(spec, "width", 0)?;
    Ok(ShapeLineChain::from_members(
        points,
        shapes,
        arcs,
        closed,
        width,
        Box2I::default(),
    ))
}

fn within(v: i64, limit: i64) -> bool {
    (-limit..=limit).contains(&v)
}
fn within_point(p: Vector2I, limit: i64) -> bool {
    within(p.x.into(), limit) && within(p.y.into(), limit)
}
/// The adapter's `plainDomain`: an arc-free chain of plain points, one shape pair per point,
/// every point within the limit.
fn plain(c: &ShapeLineChain, limit: i64) -> bool {
    c.arc_count() == 0
        && c.cshapes().len() == c.cpoints().len()
        && c.cshapes().iter().all(|s| *s == SHAPES_ARE_PT)
        && c.cpoints().iter().all(|p| within_point(*p, limit))
}

/// The adapter's `plainDomain` / `pointDomain` check: "outside the verified domain" unless
/// `inside`.
fn require(inside: bool) -> Result<()> {
    if inside {
        Ok(())
    } else {
        Err(OUTSIDE.into())
    }
}

/// `guardEdgeStart`: whether `EdgeContainingPoint` reaches its segment loop (two or more points;
/// `aAccuracy + 1` and the one-point distance are evaluated by the body itself).
fn edge_loop_reached(c: &ShapeLineChain, accuracy: i32) -> bool {
    accuracy.checked_add(1).is_some() && c.get_point_count() >= 2
}

/// The adapter's `guardPointInside` decision on a chain: whether the walk reaches
/// `EdgeContainingPoint`'s segment loop, where it checks the domain. The ray's `inside` comes from
/// the ported base body with accuracy 0 (a pure evaluation; its undefined refusal is the same as
/// the full body's).
fn point_inside_reaches_edges(
    c: &ShapeLineChain,
    p: Vector2I,
    accuracy: i32,
    cache: bool,
    log: &dyn KimathLog,
) -> Result<bool> {
    if cache {
        if let Some(bbox) = c.get_cached_bbox() {
            if !bbox.contains(p).map_err(ShapeError::from)? {
                return Ok(false);
            }
        }
    }
    if !c.is_closed() || c.get_point_count() < 3 {
        return Ok(false);
    }
    if point_inside_base_with(c, p, 0, false, log)? || accuracy <= 1 {
        return Ok(false);
    }
    Ok(edge_loop_reached(c, accuracy))
}

/// Distinct mutable references to the chain at `a` and to the chains at `others` (distinct).
fn split_slots<'c, const N: usize>(
    chains: &'c mut [ShapeLineChain],
    a: usize,
    others: [usize; N],
) -> Result<(&'c ShapeLineChain, [&'c mut ShapeLineChain; N])> {
    let mut this = None;
    let mut found: [Option<&'c mut ShapeLineChain>; N] = [const { None }; N];
    for (i, c) in chains.iter_mut().enumerate() {
        if i == a {
            this = Some(&*c);
        } else if let Some(k) = others.iter().position(|o| *o == i) {
            found[k] = Some(c);
        }
    }
    let this = this.ok_or("invalid slot")?;
    let mut out = Vec::with_capacity(N);
    for f in found {
        out.push(f.ok_or("invalid slot")?);
    }
    let out: [&'c mut ShapeLineChain; N] = out.try_into().map_err(|_| "invalid slot")?;
    Ok((this, out))
}

// POINT_INSIDE_TRACKER -------------------------------------------------------------------------------

fn tracker_state(t: &PointInsideTracker) -> Value {
    let (point, last, first, finished, state, count) = t.members();
    json!({"point": pt(point), "last_point": pt(last), "first_point": pt(first),
           "finished": finished, "state": state, "count": count})
}

fn run_tracker(chains: &[ShapeLineChain], call: &Value) -> Result<Value> {
    keys(call, &["call", "point", "ops"], &[])?;
    let mut tracker = PointInsideTracker::new(point(call, "point")?);
    let mut replies = Vec::new();
    for op in array(call, "ops", OPS)? {
        match text(op, "op")? {
            "add" => {
                keys(op, &["op", "b"], &[])?;
                let polyline = &chains[slot(op, "b", chains.len())?];
                tracker.add_polyline(polyline)?;
                replies.push(Value::Null);
            }
            "is_inside" => {
                keys(op, &["op"], &[])?;
                replies.push(json!(tracker.is_inside()?));
            }
            _ => return Err("unknown op".into()),
        }
    }
    Ok(json!({"replies": replies, "state": tracker_state(&tracker)}))
}

// SHAPE_LINE_CHAIN_BASE on a TRI -------------------------------------------------------------------

fn run_tri(call: &Value, name: &str, log: &dyn KimathLog) -> Result<Value> {
    keys(
        call,
        &["call", "vertices", "point"],
        &["accuracy", "use_bbox_cache"],
    )?;
    let vertices = array(call, "vertices", 3)?;
    if vertices.len() != 3 {
        return Err("expected triangle".into());
    }
    let mut poly = TriangulatedPolygon::new(0);
    for v in vertices {
        poly.add_vertex(point_value(v)?);
    }
    let tri = TriRef::new(Tri::new(0, 1, 2), Some(&poly)).as_shape();
    let p = point(call, "point")?;
    let accuracy = int_or(call, "accuracy", 0)?;
    if name == "tri_point_inside" {
        let cache = boolean_or(call, "use_bbox_cache", false)?;
        return Ok(json!(point_inside_base_with(
            &tri, p, accuracy, cache, log
        )?));
    }
    if call.get("use_bbox_cache").is_some() {
        return Err("unexpected or missing field".into());
    }
    if name == "tri_point_on_edge" {
        return Ok(json!(point_on_edge_base_with(&tri, p, accuracy, log)?));
    }
    Ok(json!(edge_containing_point_base_with(
        &tri, p, accuracy, log
    )?))
}

// Calls on a chain --------------------------------------------------------------------------------

fn chain_call(
    chains: &mut [ShapeLineChain],
    call: &Value,
    name: &str,
    log: &dyn KimathLog,
) -> Result<Value> {
    let a = slot(call, "a", chains.len())?;
    let plain_keys = || keys(call, &["call", "a"], &[]);

    match name {
        "is_shared_pt" | "is_pt_on_arc" | "is_arc_segment" | "is_arc_start" | "is_arc_end" => {
            keys(call, &["call", "a", "index"], &[])?;
            let i = u64_field(call, "index")?;
            let c = &chains[a];
            Ok(json!(match name {
                "is_shared_pt" => c.is_shared_pt_impl(i),
                "is_pt_on_arc" => c.is_pt_on_arc(i),
                "is_arc_segment" => c.is_arc_segment(i)?,
                "is_arc_start" => c.is_arc_start(i)?,
                _ => c.is_arc_end(i)?,
            }))
        }
        "clone" => {
            plain_keys()?;
            let copy = chains[a].clone_shape()?;
            let copy = copy
                .as_ref()
                .and_then(|s| s.as_any().downcast_ref::<ShapeLineChain>())
                .ok_or("clone is not a line chain")?;
            Ok(chain_state(copy))
        }
        "check_clearance" => {
            keys(call, &["call", "a", "point", "dist"], &[])?;
            let p = point(call, "point")?;
            let dist = int(call, "dist")?;
            let c = &chains[a];
            if c.point_count() >= 2 {
                require(plain(c, DOMAIN) && within_point(p, DOMAIN))?;
            }
            Ok(json!(c.check_clearance_with(p, dist, log)?))
        }
        "self_intersecting" => {
            plain_keys()?;
            Ok(intersection_json(chains[a].self_intersecting_with(log)?))
        }
        "self_intersecting_with_arcs" => {
            plain_keys()?;
            let c = &chains[a];
            // ArcIndex( 0 ), then Arc( arci ) before the first NextShape or CSegment: the adapter
            // verified only the plain chain's continuation.
            let arci = c.arc_index(0)?;
            if arci != -1 {
                c.arc(arci as u64)?;
                return Err(OUTSIDE.into());
            }
            require(plain(c, DOMAIN))?;
            Ok(intersection_json(c.self_intersecting_with_arcs_with(log)?))
        }
        "nearest_point" => {
            keys(call, &["call", "a", "point"], &["allow_internal"])?;
            let p = point(call, "point")?;
            let allow = boolean_or(call, "allow_internal", true)?;
            let c = &chains[a];
            if c.point_count() != 0 {
                require(plain(c, DOMAIN) && within_point(p, DOMAIN))?;
            }
            Ok(pt(c.nearest_point_with(p, allow, log)?))
        }
        "nearest_point_seg" => {
            keys(call, &["call", "a", "seg", "dist"], &[])?;
            let s = seg(call, "seg")?;
            let mut dist = int(call, "dist")?;
            let nearest = chains[a].nearest_point_seg(&s, &mut dist)?;
            Ok(json!({"point": pt(nearest), "dist": dist}))
        }
        "nearest_segment" => {
            keys(call, &["call", "a", "point"], &[])?;
            let p = point(call, "point")?;
            let c = &chains[a];
            if c.segment_count() != 0 {
                require(plain(c, DOMAIN) && within_point(p, DOMAIN))?;
            }
            Ok(json!(c.nearest_segment_with(p, log)?))
        }
        "format" => {
            keys(call, &["call", "a"], &["cplusplus"])?;
            Ok(json!(chains[a].format(boolean_or(
                call,
                "cplusplus",
                true
            )?)?))
        }
        "compare_geometry" => {
            keys(call, &["call", "a", "b"], &["cyclical", "epsilon"])?;
            let b = slot(call, "b", chains.len())?;
            let cyclical = boolean_or(call, "cyclical", false)?;
            let epsilon = int_or(call, "epsilon", 0)?;
            Ok(json!(chains[a].compare_geometry_with(
                &chains[b], cyclical, epsilon, log
            )?))
        }
        "intersects" => {
            keys(call, &["call", "a", "b"], &[])?;
            let b = slot(call, "b", chains.len())?;
            let (c, o) = (&chains[a], &chains[b]);
            require(plain(c, DOMAIN))?;
            require(plain(o, DOMAIN))?;
            Ok(json!(c.intersects_chain(o)?))
        }
        "point_along" => {
            keys(call, &["call", "a", "length"], &[])?;
            let length = int(call, "length")?;
            let c = &chains[a];
            // A zero length reads CPoint( 0 ) and a chain without segments its last point; both
            // are the body's own evaluation.
            if length != 0 && c.segment_count() != 0 {
                require(plain(c, DOMAIN))?;
                require(within(length.into(), DOMAIN))?;
            }
            Ok(pt(c.point_along_with(length, log)?))
        }
        "area" => {
            keys(call, &["call", "a"], &["absolute"])?;
            Ok(bits(chains[a].area(boolean_or(call, "absolute", true)?)?))
        }
        "remove_duplicate_points" | "simplify2" => {
            if name == "simplify2" {
                keys(call, &["call", "a"], &["remove_colinear"])?;
            } else {
                plain_keys()?;
            }
            let remove_colinear = boolean_or(call, "remove_colinear", true)?;
            let c = &mut chains[a];
            // Remove( 1 ) on three points with a repeated neighbour: the adapter verified only
            // the plain chain.
            let pts = c.cpoints();
            if pts.len() == 3 && (pts[0] == pts[1] || pts[1] == pts[2]) {
                require(plain(c, DOMAIN))?;
            }
            if name == "simplify2" {
                c.simplify2(remove_colinear)?;
            } else {
                c.remove_duplicate_points()?;
            }
            // Simplify2 returns *this.
            Ok(if name == "simplify2" {
                json!(true)
            } else {
                Value::Null
            })
        }
        "simplify" => {
            keys(call, &["call", "a"], &["tolerance"])?;
            let tolerance = int_or(call, "tolerance", 0)?;
            chains[a].simplify_with(tolerance, log)?;
            Ok(Value::Null)
        }
        "split" => {
            keys(
                call,
                &["call", "a", "start", "end", "pre", "mid", "post"],
                &[],
            )?;
            let start = point(call, "start")?;
            let end = point(call, "end")?;
            let pre = slot(call, "pre", chains.len())?;
            let mid = slot(call, "mid", chains.len())?;
            let post = slot(call, "post", chains.len())?;
            // A harness limit: the Rust borrows cannot alias the chain and its outputs.
            if pre == a || mid == a || post == a || pre == mid || pre == post || mid == post {
                return Err("aliased chains".into());
            }
            let (c, [pre, mid, post]) = split_slots(chains, a, [pre, mid, post])?;
            require(plain(c, DOMAIN))?;
            require(within_point(start, DOMAIN))?;
            require(within_point(end, DOMAIN))?;
            c.split_into_with(start, end, pre, mid, post, log)?;
            Ok(Value::Null)
        }
        "offset_line" => {
            keys(
                call,
                &[
                    "call",
                    "a",
                    "amount",
                    "corner",
                    "max_error",
                    "left",
                    "right",
                ],
                &["simplify"],
            )?;
            let amount = int(call, "amount")?;
            let corner = int(call, "corner")?;
            let max_error = int(call, "max_error")?;
            let left = slot(call, "left", chains.len())?;
            let right = slot(call, "right", chains.len())?;
            let simplify = boolean_or(call, "simplify", false)?;
            if left == a || right == a || left == right {
                return Err("aliased chains".into());
            }
            let (c, [left, right]) = split_slots(chains, a, [left, right])?;
            if c.point_count() >= 2 {
                require(plain(c, OFFSET_DOMAIN))?;
                require(
                    c.point_count() <= 8
                        && (1..=OFFSET_DOMAIN).contains(&amount.into())
                        && (1..=OFFSET_DOMAIN).contains(&max_error.into())
                        && (0..=4).contains(&corner),
                )?;
            }
            Ok(json!(c.offset_line(
                amount, corner, max_error, left, right, simplify
            )?))
        }
        "transform_to_polygon" => {
            keys(call, &["call", "a", "error", "error_loc"], &[])?;
            let error = int(call, "error")?;
            let loc = match text(call, "error_loc")? {
                "outside" => ErrorLoc::ErrorOutside,
                "inside" => ErrorLoc::ErrorInside,
                _ => return Err("unknown error location".into()),
            };
            let mut buffer = ShapePolySet::new();
            // Through SHAPE_LINE_CHAIN_BASE, as a virtual call: the trait dispatches to the
            // chain's override (its body is transform_to_polygon_impl).
            let base: &dyn ShapeLineChainBase = &chains[a];
            base.transform_to_polygon(&mut buffer, error, loc)?;
            Ok(json!({"outline_count": buffer.outline_count()}))
        }
        "base_point_inside" => {
            keys(
                call,
                &["call", "a", "point"],
                &["accuracy", "use_bbox_cache"],
            )?;
            let p = point(call, "point")?;
            let accuracy = int_or(call, "accuracy", 0)?;
            let cache = boolean_or(call, "use_bbox_cache", false)?;
            let c = &chains[a];
            if point_inside_reaches_edges(c, p, accuracy, cache, log)? {
                require(plain(c, DOMAIN) && within_point(p, DOMAIN))?;
            }
            Ok(json!(point_inside_base_with(c, p, accuracy, cache, log)?))
        }
        "base_point_on_edge" | "base_edge_containing_point" => {
            keys(call, &["call", "a", "point"], &["accuracy"])?;
            let p = point(call, "point")?;
            let accuracy = int_or(call, "accuracy", 0)?;
            let c = &chains[a];
            if edge_loop_reached(c, accuracy) {
                require(plain(c, DOMAIN) && within_point(p, DOMAIN))?;
            }
            if name == "base_point_on_edge" {
                Ok(json!(point_on_edge_base_with(c, p, accuracy, log)?))
            } else {
                Ok(json!(edge_containing_point_base_with(c, p, accuracy, log)?))
            }
        }
        "generate_bbox_cache" => {
            plain_keys()?;
            chains[a].generate_bbox_cache()?;
            Ok(Value::Null)
        }
        _ => Err("unknown call".into()),
    }
}

fn run(input: &Value, log: &dyn KimathLog) -> Result<Value> {
    keys(input, &["chains", "calls"], &[])?;
    let specs = array(input, "chains", CHAINS)?;
    let calls = array(input, "calls", CALLS)?;
    if specs.is_empty() {
        return Err("expected array: chains".into());
    }
    let mut chains = specs.iter().map(build_chain).collect::<Result<Vec<_>>>()?;
    let mut replies = Vec::new();
    for call in calls {
        let name = text(call, "call")?;
        replies.push(match name {
            "tracker" => run_tracker(&chains, call)?,
            "tri_point_inside" | "tri_point_on_edge" | "tri_edge_containing_point" => {
                run_tri(call, name, log)?
            }
            _ => chain_call(&mut chains, call, name, log)?,
        });
    }
    let states: Vec<_> = chains.iter().map(chain_state).collect();
    Ok(json!({"replies": replies, "chains": states}))
}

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
    match kimath_log::with_log(host, |log| run(&request["input"], log)) {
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
mod tests;
