// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `libs.kimath.src.geometry.shape_line_chain.application.ui.p001` (the
//! shape_line_chain.cpp bodies of lines 1 to 2027). It mirrors
//! `port/oracle/shims/kimath_src_shape_line_chain_p001.cpp`: the same requests, key validation
//! order and messages, and the same harness limits ("aliased chains" for appending a chain to
//! itself; "outside the verified domain" for an Intersect chain box whose edges are not ints).
//! Everything else is the port's own result: undefined evaluations are its `invalid_input`
//! refusals and deferrals are reported as `unported` with their owner. A failed `wxCHECK` or
//! `wxASSERT` reaches the production `wxOnAssert`, which defers.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
#[path = "../../kicad-math-util-shim/src/kimath_log.rs"]
pub mod kimath_log;

use kicad_math::box2::Box2I;
use kicad_math::eda_angle::{AngleUnit, EdaAngle};
use kicad_math::math_util::KimathLog;
use kicad_math::mirror::FlipDirection;
use kicad_math::seg::Seg;
use kicad_math::shape::{Shape, ShapeError};
use kicad_math::shape_arc::ShapeArc;
use kicad_math::shape_line_chain::{ClipperZValue, Intersection, ShapeLineChain, SHAPES_ARE_PT};
use kicad_math::shape_line_chain_source::WxAssert;
use kicad_math::shape_line_chain_source_p001::{
    collide_point_base_with, collide_seg_base_with, deferred_assert,
    get_arc_polygonization_max_error, squared_distance_base_with, ClipperPathError, ClipperPoint64,
    SlcHost, UNIT,
};
use kicad_math::shape_poly_set::{Tri, TriRef, TriangulatedPolygon};
use kicad_math::{Vector2, Vector2I};
use kimath_log::LogHost;
use serde_json::{json, Map, Value};

const UNDEFINED: &str = "undefined shape_line_chain operation";
const OUTSIDE: &str = "outside the verified domain";
const CHAINS: usize = 4;
const POINTS: usize = 64;
const ARCS: usize = 4;
const CALLS: usize = 32;
const VALUES: usize = 128;
const INTERSECTIONS: usize = 16;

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

/// The adapter's hosts: the request's util.cpp log and the production `wxOnAssert`.
struct Host<'l> {
    log: &'l dyn KimathLog,
}

impl SlcHost for Host<'_> {
    fn log(&self) -> &dyn KimathLog {
        self.log
    }

    fn on_assert(&mut self, assert: &WxAssert) -> kicad_math::shape::ShapeResult<()> {
        deferred_assert(assert)
    }
}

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
fn i64_field(v: &Value, name: &str) -> Result<i64> {
    i64_value(field(v, name)?)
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
fn points(v: &Value, name: &str) -> Result<Vec<Vector2I>> {
    array(v, name, POINTS)?.iter().map(point_value).collect()
}
fn seg(v: &Value, name: &str) -> Result<Seg> {
    let a = field(v, name)?
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("expected segment")?;
    let p = point_value(&a[0])?;
    let q = point_value(&a[1])?;
    Ok(Seg::new(p, q))
}
fn bits(v: &Value, name: &str) -> Result<f64> {
    let t = text(v, name)?;
    if t.len() != 16
        || !t
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(format!("expected bits: {name}").into());
    }
    let raw = u64::from_str_radix(t, 16).map_err(|_| format!("expected bits: {name}"))?;
    Ok(f64::from_bits(raw))
}
fn pair_value(v: &Value) -> Result<(i64, i64)> {
    let a = v
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("expected shape pair")?;
    Ok((i64_value(&a[0])?, i64_value(&a[1])?))
}
fn arc_value(spec: &Value) -> Result<ShapeArc> {
    keys(spec, &["start", "mid", "end", "width"], &[])?;
    let start = point(spec, "start")?;
    let mid = point(spec, "mid")?;
    let end = point(spec, "end")?;
    let width = int(spec, "width")?;
    Ok(ShapeArc::from_three_points(start, mid, end, width)?)
}
fn arcs(v: &Value, name: &str) -> Result<Vec<ShapeArc>> {
    match v.get(name) {
        None => Ok(Vec::new()),
        Some(_) => array(v, name, ARCS)?.iter().map(arc_value).collect(),
    }
}
fn z_values(v: &Value, name: &str) -> Result<Vec<ClipperZValue>> {
    match v.get(name) {
        None => Ok(Vec::new()),
        Some(_) => array(v, name, POINTS)?
            .iter()
            .map(|p| {
                let (first, second) = pair_value(p)?;
                Ok(ClipperZValue {
                    first_arc_idx: first,
                    second_arc_idx: second,
                })
            })
            .collect(),
    }
}
fn max_error(v: &Value) -> Result<i32> {
    int_or(v, "max_error", get_arc_polygonization_max_error())
}

fn pt(p: Vector2I) -> Value {
    json!([p.x, p.y])
}
fn box_json(b: &Box2I) -> Value {
    let size = b.size();
    json!({"pos": pt(b.position()), "size": [size.x, size.y]})
}
fn arc_json(a: &ShapeArc) -> Value {
    json!({"start": pt(a.get_p0()), "mid": pt(a.get_arc_mid()), "end": pt(a.get_p1()),
           "width": Shape::get_width(a)})
}
fn chain_state(c: &ShapeLineChain) -> Value {
    use kicad_math::shape::ShapeLineChainBase;
    let points: Vec<_> = c.cpoints().iter().map(|p| pt(*p)).collect();
    let shapes: Vec<_> = c.cshapes().iter().map(|(a, b)| json!([a, b])).collect();
    let arcs: Vec<_> = c.carcs().iter().map(arc_json).collect();
    let cached = c.get_cached_bbox().map_or(Value::Null, box_json);
    json!({"points": points, "shapes": shapes, "arcs": arcs, "closed": c.is_closed(),
           "width": c.width(), "cached_bbox": cached})
}
fn seg_json(s: &Seg) -> Value {
    json!({"a": pt(s.a), "b": pt(s.b), "index": s.index()})
}
fn intersection_json(is: &Intersection) -> Value {
    json!({"p": pt(is.p), "index_our": is.index_our, "index_their": is.index_their,
           "is_corner_our": is.is_corner_our, "is_corner_their": is.is_corner_their,
           "valid": is.valid})
}
fn intersections(v: &Value) -> Result<Vec<Intersection>> {
    let mut ip = Vec::new();
    if v.get("ip").is_none() {
        return Ok(ip);
    }
    for e in array(v, "ip", INTERSECTIONS)? {
        keys(
            e,
            &[
                "p",
                "index_our",
                "index_their",
                "is_corner_our",
                "is_corner_their",
                "valid",
            ],
            &[],
        )?;
        let p = point(e, "p")?;
        let index_our = int(e, "index_our")?;
        let index_their = int(e, "index_their")?;
        let is_corner_our = boolean_or(e, "is_corner_our", false)?;
        let is_corner_their = boolean_or(e, "is_corner_their", false)?;
        let valid = boolean_or(e, "valid", false)?;
        ip.push(Intersection {
            p,
            index_our,
            index_their,
            is_corner_our,
            is_corner_their,
            valid,
        });
    }
    Ok(ip)
}
fn intersections_json(ip: &[Intersection]) -> Value {
    Value::Array(ip.iter().map(intersection_json).collect())
}

/// The optional out-parameters of `Collide`: the value to start from, or absent (`nullptr`).
struct Outs {
    actual: Option<i32>,
    location: Option<Vector2I>,
}
fn outs(v: &Value) -> Result<Outs> {
    let actual = match v.get("actual") {
        None => None,
        Some(_) => Some(int(v, "actual")?),
    };
    let location = match v.get("location") {
        None => None,
        Some(_) => Some(point(v, "location")?),
    };
    Ok(Outs { actual, location })
}
fn outs_json(hit: bool, o: &Outs) -> Value {
    json!({"hit": hit, "actual": o.actual.map_or(Value::Null, |a| json!(a)),
           "location": o.location.map_or(Value::Null, pt)})
}

// Chains --------------------------------------------------------------------------------------------

fn build_chain(spec: &Value) -> Result<ShapeLineChain> {
    keys(spec, &["points"], &["shapes", "arcs", "closed", "width"])?;
    let points = points(spec, "points")?;
    let shapes = if spec.get("shapes").is_some() {
        array(spec, "shapes", POINTS)?
            .iter()
            .map(pair_value)
            .collect::<Result<Vec<_>>>()?
    } else {
        vec![SHAPES_ARE_PT; points.len()]
    };
    let arcs = arcs(spec, "arcs")?;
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

/// Distinct references to the chain at `a` (mutable) and at `b`.
fn pair_mut(
    chains: &mut [ShapeLineChain],
    a: usize,
    b: usize,
) -> Result<(&mut ShapeLineChain, &ShapeLineChain)> {
    if a == b {
        return Err("aliased chains".into());
    }
    if a < b {
        let (lo, hi) = chains.split_at_mut(b);
        Ok((&mut lo[a], &hi[0]))
    } else {
        let (lo, hi) = chains.split_at_mut(a);
        Ok((&mut hi[0], &lo[b]))
    }
}

// Calls on a TRI --------------------------------------------------------------------------------------

fn run_tri(call: &Value, name: &str, log: &dyn KimathLog) -> Result<Value> {
    let vertices = array(call, "vertices", 3)?;
    if vertices.len() != 3 {
        return Err("expected triangle".into());
    }
    let mut poly = TriangulatedPolygon::new(0);
    for v in vertices {
        poly.add_vertex(point_value(v)?);
    }
    let tri = TriRef::new(Tri::new(0, 1, 2), Some(&poly)).as_shape();

    match name {
        "tri_squared_distance" => {
            keys(call, &["call", "vertices", "point"], &["outline_only"])?;
            let p = point(call, "point")?;
            let outline = boolean_or(call, "outline_only", false)?;
            Ok(json!(squared_distance_base_with(&tri, p, outline, log)?))
        }
        "tri_collide_point" => {
            keys(
                call,
                &["call", "vertices", "point", "clearance"],
                &["actual", "location"],
            )?;
            let p = point(call, "point")?;
            let clearance = int(call, "clearance")?;
            let mut o = outs(call)?;
            let hit = collide_point_base_with(
                &tri,
                p,
                clearance,
                o.actual.as_mut(),
                o.location.as_mut(),
                log,
            )?;
            Ok(outs_json(hit, &o))
        }
        _ => {
            keys(
                call,
                &["call", "vertices", "seg", "clearance"],
                &["actual", "location"],
            )?;
            let s = seg(call, "seg")?;
            let clearance = int(call, "clearance")?;
            let mut o = outs(call)?;
            let hit = collide_seg_base_with(
                &tri,
                &s,
                clearance,
                o.actual.as_mut(),
                o.location.as_mut(),
                log,
            )?;
            Ok(outs_json(hit, &o))
        }
    }
}

// Static calls on point lists -------------------------------------------------------------------------

fn run_static(call: &Value, name: &str) -> Result<Value> {
    if name == "closest_segments_static" {
        keys(
            call,
            &[
                "call",
                "my_prev",
                "my",
                "other_prev",
                "other",
                "pt0",
                "pt1",
                "dist",
            ],
            &[],
        )?;
        let my_prev = point(call, "my_prev")?;
        let my = points(call, "my")?;
        let other_prev = point(call, "other_prev")?;
        let other = points(call, "other")?;
        let mut pt0 = point(call, "pt0")?;
        let mut pt1 = point(call, "pt1")?;
        let mut dist = i64_field(call, "dist")?;
        let found = ShapeLineChain::closest_segments(
            my_prev, &my, other_prev, &other, &mut pt0, &mut pt1, &mut dist,
        )?;
        return Ok(json!({"found": found, "pt0": pt(pt0), "pt1": pt(pt1), "dist": dist}));
    }
    keys(call, &["call", "my", "other", "pt0", "pt1", "dist"], &[])?;
    let my = points(call, "my")?;
    let other = points(call, "other")?;
    let mut pt0 = point(call, "pt0")?;
    let mut pt1 = point(call, "pt1")?;
    let mut dist = i64_field(call, "dist")?;
    let found = ShapeLineChain::closest_points_ranges(&my, &other, &mut pt0, &mut pt1, &mut dist)?;
    Ok(json!({"found": found, "pt0": pt(pt0), "pt1": pt(pt1), "dist": dist}))
}

// Constructors into a slot ------------------------------------------------------------------------------

fn construct(
    chains: &mut [ShapeLineChain],
    call: &Value,
    name: &str,
    host: &mut Host<'_>,
) -> Result<Value> {
    let a = slot(call, "a", chains.len())?;

    match name {
        "from_ints" => {
            keys(call, &["call", "a", "values"], &[])?;
            let values = array(call, "values", VALUES)?
                .iter()
                .map(int_value)
                .collect::<Result<Vec<_>>>()?;
            chains[a] = ShapeLineChain::from_ints(&values)?;
            Ok(Value::Null)
        }
        "from_points" => {
            keys(call, &["call", "a", "points"], &["closed"])?;
            let pts = points(call, "points")?;
            let closed = boolean_or(call, "closed", false)?;
            chains[a] = ShapeLineChain::from_points_with(&pts, closed, host)?;
            Ok(Value::Null)
        }
        "from_arc" => {
            keys(call, &["call", "a", "arc"], &["closed", "max_error"])?;
            let arc = arc_value(field(call, "arc")?)?;
            let closed = boolean_or(call, "closed", false)?;
            let max = call.get("max_error").map(|_| max_error(call)).transpose()?;
            chains[a] = ShapeLineChain::from_arc_with(&arc, closed, max, host)?;
            Ok(Value::Null)
        }
        _ => {
            keys(call, &["call", "a", "path"], &["z_values", "arcs"])?;
            let mut path = Vec::new();
            for p in array(call, "path", POINTS)? {
                let v = p
                    .as_array()
                    .filter(|v| v.len() == 3)
                    .ok_or("expected path point")?;
                path.push(ClipperPoint64 {
                    x: i64_value(&v[0])?,
                    y: i64_value(&v[1])?,
                    z: i64_value(&v[2])?,
                });
            }
            let z = z_values(call, "z_values")?;
            let arc_buffer = arcs(call, "arcs")?;
            match ShapeLineChain::from_clipper_path_with(&path, &z, &arc_buffer, host) {
                Ok(chain) => {
                    chains[a] = chain;
                    Ok(Value::Null)
                }
                Err(ClipperPathError::OutOfRange) => Ok(json!({"threw": "out_of_range"})),
                Err(ClipperPathError::Shape(e)) => Err(e.into()),
            }
        }
    }
}

// Calls on a chain --------------------------------------------------------------------------------

fn chain_call(
    chains: &mut [ShapeLineChain],
    call: &Value,
    name: &str,
    host: &mut Host<'_>,
) -> Result<Value> {
    let a = slot(call, "a", chains.len())?;
    let plain_keys = || keys(call, &["call", "a"], &[]);

    match name {
        "convert_to_clipper2" => {
            keys(call, &["call", "a", "orientation"], &["z_values", "arcs"])?;
            let orientation = boolean_or(call, "orientation", false)?;
            let mut z = z_values(call, "z_values")?;
            let mut arc_buffer = arcs(call, "arcs")?;
            let path = chains[a].convert_to_clipper2(orientation, &mut z, &mut arc_buffer)?;
            let path: Vec<_> = path.iter().map(|p| json!([p.x, p.y, p.z])).collect();
            let z: Vec<_> = z
                .iter()
                .map(|v| json!([v.first_arc_idx, v.second_arc_idx]))
                .collect();
            let arcs: Vec<_> = arc_buffer.iter().map(arc_json).collect();
            Ok(json!({"path": path, "z_values": z, "arcs": arcs}))
        }
        "fix_indices_rotation" => {
            plain_keys()?;
            chains[a].fix_indices_rotation_with(host)?;
            Ok(Value::Null)
        }
        "merge_first_last_point" => {
            plain_keys()?;
            chains[a].merge_first_last_point_if_needed_with(host)?;
            Ok(Value::Null)
        }
        "set_closed" => {
            keys(call, &["call", "a", "closed"], &[])?;
            let closed = boolean_or(call, "closed", false)?;
            chains[a].set_closed_with(closed, host)?;
            Ok(Value::Null)
        }
        "convert_arc" => {
            keys(call, &["call", "a", "index"], &[])?;
            let index = i64_field(call, "index")?;
            chains[a].convert_arc(index)?;
            Ok(Value::Null)
        }
        "amend_arc" => {
            keys(call, &["call", "a", "index", "start", "end"], &[])?;
            let index = u64_field(call, "index")?;
            let start = point(call, "start")?;
            let end = point(call, "end")?;
            chains[a].amend_arc_with(index, start, end, host)?;
            Ok(Value::Null)
        }
        "split_arc" => {
            keys(call, &["call", "a", "index"], &["coincident"])?;
            let index = i64_field(call, "index")?;
            let coincident = boolean_or(call, "coincident", false)?;
            chains[a].split_arc_with(index, coincident, host)?;
            Ok(Value::Null)
        }
        "collide_point" | "base_collide_point" => {
            keys(
                call,
                &["call", "a", "point", "clearance"],
                &["actual", "location"],
            )?;
            let p = point(call, "point")?;
            let clearance = int(call, "clearance")?;
            let mut o = outs(call)?;
            let c = &chains[a];
            let hit = if name == "base_collide_point" {
                collide_point_base_with(
                    c,
                    p,
                    clearance,
                    o.actual.as_mut(),
                    o.location.as_mut(),
                    host.log,
                )?
            } else {
                c.collide_point_with(p, clearance, o.actual.as_mut(), o.location.as_mut(), host)?
            };
            Ok(outs_json(hit, &o))
        }
        "collide_seg" | "base_collide_seg" => {
            keys(
                call,
                &["call", "a", "seg", "clearance"],
                &["actual", "location"],
            )?;
            let s = seg(call, "seg")?;
            let clearance = int(call, "clearance")?;
            let mut o = outs(call)?;
            let c = &chains[a];
            let hit = if name == "base_collide_seg" {
                collide_seg_base_with(
                    c,
                    &s,
                    clearance,
                    o.actual.as_mut(),
                    o.location.as_mut(),
                    host.log,
                )?
            } else {
                c.collide_seg_with(&s, clearance, o.actual.as_mut(), o.location.as_mut(), host)?
            };
            Ok(outs_json(hit, &o))
        }
        "rotate" => {
            keys(call, &["call", "a", "angle"], &["center"])?;
            let angle = EdaAngle::new(bits(call, "angle")?, AngleUnit::Degrees);
            let center = if call.get("center").is_some() {
                point(call, "center")?
            } else {
                Vector2::new(0, 0)
            };
            chains[a].rotate_with(angle, center, host.log)?;
            Ok(Value::Null)
        }
        "closest_segments_fast" | "closest_points" => {
            keys(call, &["call", "a", "b", "pt0", "pt1"], &[])?;
            let b = slot(call, "b", chains.len())?;
            let mut pt0 = point(call, "pt0")?;
            let mut pt1 = point(call, "pt1")?;
            let (c, o) = (&chains[a], &chains[b]);
            let found = if name == "closest_segments_fast" {
                c.closest_segments_fast(o, &mut pt0, &mut pt1)?
            } else {
                c.closest_points(o, &mut pt0, &mut pt1)?
            };
            Ok(json!({"found": found, "pt0": pt(pt0), "pt1": pt(pt1)}))
        }
        "reverse" => {
            plain_keys()?;
            Ok(chain_state(&chains[a].reverse()?))
        }
        "clear_arcs" => {
            plain_keys()?;
            chains[a].clear_arcs()?;
            Ok(Value::Null)
        }
        "length" => {
            plain_keys()?;
            Ok(json!(chains[a].length_with(host)?))
        }
        "mirror" => {
            keys(call, &["call", "a", "ref", "direction"], &[])?;
            let reference = point(call, "ref")?;
            let direction = match text(call, "direction")? {
                "left_right" => FlipDirection::LeftRight,
                "top_bottom" => FlipDirection::TopBottom,
                _ => return Err("unknown direction".into()),
            };
            chains[a].mirror(reference, direction)?;
            Ok(Value::Null)
        }
        "mirror_seg" => {
            keys(call, &["call", "a", "seg"], &[])?;
            let axis = seg(call, "seg")?;
            chains[a].mirror_seg(&axis)?;
            Ok(Value::Null)
        }
        "replace_point" => {
            keys(call, &["call", "a", "start", "end", "point"], &[])?;
            let start = int(call, "start")?;
            let end = int(call, "end")?;
            let p = point(call, "point")?;
            chains[a].replace_point_with(start, end, p, host)?;
            Ok(Value::Null)
        }
        "replace_chain" => {
            keys(call, &["call", "a", "start", "end", "b"], &[])?;
            let start = int(call, "start")?;
            let end = int(call, "end")?;
            let b = slot(call, "b", chains.len())?;
            // Replace copies the line before reading it, so a chain may replace with itself.
            let line = ShapeLineChain::copy_of(&chains[b])?;
            chains[a].replace_chain_with(start, end, &line, host)?;
            Ok(Value::Null)
        }
        "remove" => {
            keys(call, &["call", "a", "start", "end"], &[])?;
            let start = int(call, "start")?;
            let end = int(call, "end")?;
            chains[a].remove_range_with(start, end, host)?;
            Ok(Value::Null)
        }
        "squared_distance" => {
            keys(call, &["call", "a", "point"], &["outline_only"])?;
            let p = point(call, "point")?;
            let outline = boolean_or(call, "outline_only", false)?;
            Ok(json!(squared_distance_base_with(
                &chains[a], p, outline, host.log
            )?))
        }
        "split" => {
            keys(call, &["call", "a", "point"], &["exact"])?;
            let p = point(call, "point")?;
            let exact = boolean_or(call, "exact", false)?;
            Ok(json!(chains[a].split_at_point_with(p, exact, host)?))
        }
        "find" => {
            keys(call, &["call", "a", "point"], &["threshold"])?;
            let p = point(call, "point")?;
            let threshold = int_or(call, "threshold", 0)?;
            Ok(json!(chains[a].find(p, threshold)?))
        }
        "find_segment" => {
            keys(call, &["call", "a", "point"], &["threshold"])?;
            let p = point(call, "point")?;
            let threshold = int_or(call, "threshold", 1)?;
            Ok(json!(chains[a].find_segment_with(p, threshold, host)?))
        }
        "shape_count" => {
            plain_keys()?;
            Ok(json!(chains[a].shape_count_with(host)?))
        }
        "segment" => {
            keys(call, &["call", "a", "index"], &[])?;
            let index = int(call, "index")?;
            Ok(seg_json(&chains[a].segment_with(index, host)?))
        }
        "next_shape" => {
            keys(call, &["call", "a", "index"], &[])?;
            let index = int(call, "index")?;
            Ok(json!(chains[a].next_shape_with(index, host)?))
        }
        "set_point" => {
            keys(call, &["call", "a", "index", "point"], &[])?;
            let index = int(call, "index")?;
            let p = point(call, "point")?;
            chains[a].set_point(index, p)?;
            Ok(Value::Null)
        }
        "remove_shape" => {
            keys(call, &["call", "a", "index"], &[])?;
            let index = int(call, "index")?;
            chains[a].remove_shape_with(index, host)?;
            Ok(Value::Null)
        }
        "slice" => {
            keys(call, &["call", "a", "start", "end"], &["max_error"])?;
            let start = int(call, "start")?;
            let end = int(call, "end")?;
            let max = max_error(call)?;
            Ok(chain_state(
                &chains[a].slice_with_error_with(start, end, max, host)?,
            ))
        }
        "append_chain" => {
            keys(call, &["call", "a", "b"], &[])?;
            let b = slot(call, "b", chains.len())?;
            // A harness limit: the Rust borrows cannot alias the chain with itself.
            let (c, other) = pair_mut(chains, a, b)?;
            c.append_chain_with(other, host)?;
            Ok(Value::Null)
        }
        "append_arc" => {
            keys(call, &["call", "a", "arc"], &["max_error"])?;
            let arc = arc_value(field(call, "arc")?)?;
            let max = max_error(call)?;
            chains[a].append_arc_with_error_with(&arc, max, host)?;
            Ok(Value::Null)
        }
        "insert_point" => {
            keys(call, &["call", "a", "vertex", "point"], &[])?;
            let vertex = u64_field(call, "vertex")?;
            let p = point(call, "point")?;
            chains[a].insert_point_with(vertex, p, host)?;
            Ok(Value::Null)
        }
        "insert_arc" => {
            keys(call, &["call", "a", "vertex", "arc"], &["max_error"])?;
            let vertex = u64_field(call, "vertex")?;
            let arc = arc_value(field(call, "arc")?)?;
            let max = max_error(call)?;
            chains[a].insert_arc_with_error_with(vertex, &arc, max, host)?;
            Ok(Value::Null)
        }
        "intersect_seg" => {
            keys(call, &["call", "a", "seg"], &["ip"])?;
            let s = seg(call, "seg")?;
            let mut ip = intersections(call)?;
            let count = chains[a].intersect_seg(&s, &mut ip)?;
            Ok(json!({"count": count, "ip": intersections_json(&ip)}))
        }
        "intersects_seg" => {
            keys(call, &["call", "a", "seg"], &[])?;
            let s = seg(call, "seg")?;
            Ok(json!(chains[a].intersects_seg(&s)?))
        }
        "intersect_chain" => {
            keys(call, &["call", "a", "b"], &["exclude", "bbox", "ip"])?;
            let b = slot(call, "b", chains.len())?;
            let exclude = boolean_or(call, "exclude", false)?;
            let mut ip = intersections(call)?;
            let bbox = match call.get("bbox") {
                None => None,
                Some(spec) => {
                    keys(spec, &["pos", "size"], &[])?;
                    let pos = point(spec, "pos")?;
                    let size = point(spec, "size")?;
                    let edge = |p: i32, s: i32| i32::try_from(i64::from(p) + i64::from(s)).is_ok();
                    if !(edge(pos.x, size.x) && edge(pos.y, size.y)) {
                        return Err(OUTSIDE.into());
                    }
                    Some(
                        Box2I::new(pos, Vector2::new(i64::from(size.x), i64::from(size.y)))
                            .map_err(ShapeError::from)?,
                    )
                }
            };
            let (c, o) = (&chains[a], &chains[b]);
            let count = c.intersect_chain_with(o, &mut ip, exclude, bbox.as_ref(), host.log)?;
            Ok(json!({"count": count, "ip": intersections_json(&ip)}))
        }
        "path_length" => {
            keys(call, &["call", "a", "point"], &["index"])?;
            let p = point(call, "point")?;
            let index = int_or(call, "index", -1)?;
            Ok(json!(chains[a].path_length_with(p, index, host)?))
        }
        "point_inside" => {
            keys(
                call,
                &["call", "a", "point"],
                &["accuracy", "use_bbox_cache"],
            )?;
            let p = point(call, "point")?;
            let accuracy = int_or(call, "accuracy", 0)?;
            let cache = boolean_or(call, "use_bbox_cache", false)?;
            Ok(json!(
                chains[a].point_inside_chain_with(p, accuracy, cache, host.log)?
            ))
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
    let mut host = Host { log };
    let mut replies = Vec::new();
    for call in calls {
        let name = text(call, "call")?;
        replies.push(match name {
            "from_ints" | "from_points" | "from_arc" | "from_clipper" => {
                construct(&mut chains, call, name, &mut host)?
            }
            "tri_collide_point" | "tri_collide_seg" | "tri_squared_distance" => {
                run_tri(call, name, log)?
            }
            "closest_segments_static" | "closest_points_static" => run_static(call, name)?,
            "arc_polygonization_max_error" => {
                keys(call, &["call"], &[])?;
                json!(get_arc_polygonization_max_error())
            }
            _ => chain_call(&mut chains, call, name, &mut host)?,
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
