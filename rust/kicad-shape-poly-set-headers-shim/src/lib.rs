// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `libs.kimath.include.geometry.application.ui.p005` (the inline bodies of
//! shape_poly_set.h and shape_poly_tri_index.h). It mirrors
//! `port/oracle/shims/kimath_include_geometry_p005.cpp`: a program of steps over three polygon
//! sets, three free-standing triangulated polygons and four vertex and four segment iterators,
//! the replies of every step and the final state, with the `wxOnAssert` calls of `TRI`.
//!
//! Where the pinned evaluation is undefined the reply is the adapter's refusal, `invalid_input`
//! "undefined p005 operation"; a call into an unported unit is an `unported` reply. The C++
//! adapter accepts the out-of-line calls the port defers only inside a verified domain and
//! refuses the rest as "outside the verified domain"; this adapter makes the same checks at the
//! same points, so both refuse such a request alike.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::approximation::ErrorLoc;
use kicad_math::box2::Box2I;
use kicad_math::corner_strategy::CornerStrategy;
use kicad_math::eda_angle::ANGLE_90;
use kicad_math::seg::Seg;
use kicad_math::shape::{Shape, ShapeError, ShapeLineChainBase};
use kicad_math::shape_circle::ShapeCircle;
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::shape_poly_set::{
    PolyIteratorState, PolySegmentIteratorState, PolySetError, ShapePolySet, Tri, TriRef,
    TriangulatedPolygon, VertexIndex, WxCheck, UNIT,
};
use kicad_math::shape_poly_tri_index::{
    any_triangle_hit_point, any_triangle_hit_shape, visit_triangle_candidates,
};
use kicad_math::{Vector2, Vector2I};
use serde_json::{json, Map, Value};

const UNDEFINED: &str = "undefined p005 operation";
const OUTSIDE: &str = "outside the verified domain";
const DOMAIN: i64 = 1 << 20;
/// `SquaredDistance( aPoint )`'s sufficient coordinate bound on arc-free chains.
const DIST_BOUND: i64 = (1 << 30) - 1;
const SETS: i64 = 3;
const TPS: i64 = 3;
const ITERS: i64 = 4;
const STEPS: usize = 128;
const ITEMS: usize = 64;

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
impl From<PolySetError> for Error {
    fn from(e: PolySetError) -> Self {
        match e {
            PolySetError::Undefined => Self::Invalid(UNDEFINED.into()),
            PolySetError::Allocation => Self::Allocation,
            PolySetError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            // Handled where the C++ catches std::out_of_range; elsewhere a harness fault.
            PolySetError::OutOfRange(what) => {
                Self::Invalid(format!("uncaught out_of_range: {what}"))
            }
            PolySetError::Tree(e) => Self::Invalid(format!("tree failure: {e:?}")),
        }
    }
}
impl From<ShapeError> for Error {
    fn from(e: ShapeError) -> Self {
        PolySetError::from(e).into()
    }
}
type R<T> = Result<T, Error>;

fn undefined<T>() -> R<T> {
    Err(UNDEFINED.into())
}
fn outside<T>() -> R<T> {
    Err(OUTSIDE.into())
}

// Decoding, with the C++ adapter's messages and order. ------------------------------------------

fn object(v: &Value) -> R<&Map<String, Value>> {
    v.as_object().ok_or_else(|| "expected object".into())
}
fn keys(v: &Value, required: &[&str], optional: &[&str]) -> R<()> {
    let o = object(v)?;
    if required.iter().any(|f| !o.contains_key(*f))
        || o.keys()
            .any(|k| !required.contains(&k.as_str()) && !optional.contains(&k.as_str()))
    {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
/// The exact-size check of the C++ `keys` lambdas: every name present and nothing else.
fn exact(v: &Value, names: &[&str]) -> R<()> {
    let o = object(v)?;
    if o.len() != names.len() || names.iter().any(|n| !o.contains_key(*n)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn has(v: &Value, name: &str) -> bool {
    v.as_object().is_some_and(|o| o.contains_key(name))
}
fn text<'a>(v: &'a Value, name: &str) -> R<&'a str> {
    v.get(name)
        .filter(|_| v.is_object())
        .and_then(Value::as_str)
        .ok_or_else(|| format!("expected string: {name}").into())
}
fn boolean(v: &Value, name: &str) -> R<bool> {
    v.get(name)
        .filter(|_| v.is_object())
        .and_then(Value::as_bool)
        .ok_or_else(|| format!("expected bool: {name}").into())
}
fn int_value(v: &Value) -> R<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
}
fn field<'a>(v: &'a Value, name: &str) -> R<&'a Value> {
    v.get(name)
        .filter(|_| v.is_object())
        .ok_or_else(|| "unexpected or missing field".into())
}
fn int(v: &Value, name: &str) -> R<i32> {
    int_value(field(v, name)?)
}
fn slot(v: &Value, name: &str, count: i64) -> R<usize> {
    let s = int(v, name)?;
    if s < 0 || i64::from(s) >= count {
        return Err("invalid slot".into());
    }
    Ok(s as usize)
}
fn point_value(v: &Value) -> R<Vector2I> {
    match v.as_array().map(Vec::as_slice) {
        Some([x, y]) => Ok(Vector2::new(int_value(x)?, int_value(y)?)),
        _ => Err("expected point".into()),
    }
}
fn point(v: &Value, name: &str) -> R<Vector2I> {
    point_value(field(v, name)?)
}
fn array<'a>(v: &'a Value, name: &str, limit: usize) -> R<&'a Vec<Value>> {
    v.get(name)
        .filter(|_| v.is_object())
        .and_then(Value::as_array)
        .filter(|a| a.len() <= limit)
        .ok_or_else(|| format!("expected array: {name}").into())
}
fn points(v: &Value, name: &str) -> R<Vec<Vector2I>> {
    array(v, name, ITEMS)?.iter().map(point_value).collect()
}
fn tri_value(v: &Value) -> R<Tri> {
    match v.as_array().map(Vec::as_slice) {
        Some([a, b, c]) => Ok(Tri::new(int_value(a)?, int_value(b)?, int_value(c)?)),
        _ => Err("expected triangle".into()),
    }
}
fn tris(v: &Value, name: &str) -> R<Vec<Tri>> {
    array(v, name, ITEMS)?.iter().map(tri_value).collect()
}
fn read_box(v: &Value, name: &str) -> R<Box2I> {
    let b = field(v, name)?;
    keys(b, &["pos", "size"], &[])?;
    let pos = point(b, "pos")?;
    let size = point(b, "size")?;
    Box2I::new(pos, Vector2::new(i64::from(size.x), i64::from(size.y)))
        .map_err(|e| PolySetError::from(e).into())
}

fn pt(p: Vector2I) -> Value {
    json!([p.x, p.y])
}
fn bits(v: f64) -> Value {
    Value::String(format!("{:016x}", v.to_bits()))
}
fn seg_json(s: &Seg) -> Value {
    json!({"a": pt(s.a), "b": pt(s.b), "index": s.index()})
}
fn chain_json(c: &ShapeLineChain) -> Value {
    json!({"points": c.cpoints().iter().map(|p| pt(*p)).collect::<Vec<_>>(),
           "closed": c.is_closed()})
}
fn polygon_json(p: &[ShapeLineChain]) -> Value {
    Value::Array(p.iter().map(chain_json).collect())
}
fn tpoly_json(p: &TriangulatedPolygon) -> Value {
    json!({
        "source": p.get_source_outline_index(),
        "vertices": p.vertices().iter().map(|v| pt(*v)).collect::<Vec<_>>(),
        "triangles": p.triangles().iter().map(|t| json!([t.a, t.b, t.c])).collect::<Vec<_>>(),
    })
}
fn set_json(s: &ShapePolySet) -> Value {
    json!({
        "polys": s.cpolygons().iter().map(|p| polygon_json(p)).collect::<Vec<_>>(),
        "triangulation": s.harness_triangulated_polys().iter().map(tpoly_json).collect::<Vec<_>>(),
        "index": s.triangulation_index().is_some(),
    })
}
fn index_json(i: VertexIndex) -> Value {
    json!([i.polygon, i.contour, i.vertex])
}

fn within(v: i64) -> bool {
    (-DOMAIN..=DOMAIN).contains(&v)
}
fn within_point(p: Vector2I) -> bool {
    within(i64::from(p.x)) && within(i64::from(p.y))
}

// Program state. ---------------------------------------------------------------------------------

struct SetSlot {
    set: ShapePolySet,
    generation: u64,
}

#[derive(Clone, Copy)]
struct IterSlot {
    it: Option<(PolyIteratorState, bool)>,
    set: usize,
    generation: u64,
}

#[derive(Clone, Copy)]
struct SegSlot {
    it: Option<(PolySegmentIteratorState, bool)>,
    set: usize,
    generation: u64,
}

struct State {
    sets: Vec<SetSlot>,
    tps: Vec<Option<TriangulatedPolygon>>,
    its: [IterSlot; ITERS as usize],
    sis: [SegSlot; ITERS as usize],
    assertions: Vec<Value>,
}

impl State {
    fn set_mut(&mut self, i: usize) -> R<&mut ShapePolySet> {
        Ok(&mut self.sets.get_mut(i).ok_or("invalid slot")?.set)
    }
    fn tp(&self, step: &Value, name: &str) -> R<usize> {
        let t = slot(step, name, TPS)?;
        match self.tps.get(t) {
            Some(Some(_)) => Ok(t),
            _ => Err("empty slot".into()),
        }
    }
    fn tp_ref(&self, t: usize) -> R<&TriangulatedPolygon> {
        self.tps
            .get(t)
            .and_then(Option::as_ref)
            .ok_or_else(|| "empty slot".into())
    }
    fn tp_mut(&mut self, t: usize) -> R<&mut TriangulatedPolygon> {
        self.tps
            .get_mut(t)
            .and_then(Option::as_mut)
            .ok_or_else(|| "empty slot".into())
    }
    /// The iterator's set, unless it was destroyed (its `m_poly` would dangle).
    fn iter_set(&self, set: usize, generation: u64) -> R<&ShapePolySet> {
        let s = self.sets.get(set).ok_or("invalid slot")?;
        if s.generation != generation {
            return undefined();
        }
        Ok(&s.set)
    }
}

/// The returning host assertion handler: records each call, as the oracle's recorder does.
fn record(assertions: &mut Vec<Value>) -> impl FnMut(&WxCheck) -> Result<(), PolySetError> + '_ {
    move |c: &WxCheck| {
        assertions.push(json!({"line": c.line, "function": c.function,
                               "condition": c.condition, "message": ""}));
        Ok(())
    }
}

fn make_chain(pts: &[Vector2I], closed: bool) -> R<ShapeLineChain> {
    let mut chain = ShapeLineChain::new();
    for p in pts {
        chain.append(*p, false)?;
    }
    if closed {
        if chain.point_count() > 1 && chain.cpoint(0)? == chain.clast_point()? {
            return outside();
        }
        chain.set_closed(true)?;
    }
    Ok(chain)
}

fn read_polygon(step: &Value) -> R<Vec<ShapeLineChain>> {
    let mut polygon = Vec::new();
    for c in array(step, "contours", 8)? {
        keys(c, &["points"], &["closed"])?;
        let closed = if has(c, "closed") {
            boolean(c, "closed")?
        } else {
            false
        };
        polygon.push(make_chain(&points(c, "points")?, closed)?);
    }
    Ok(polygon)
}

// TRI. --------------------------------------------------------------------------------------------

fn tri_call(tri: TriRef<'_>, step: &Value, base: &[&str], assertions: &mut Vec<Value>) -> R<Value> {
    let call = text(step, "call")?;
    let with = |extra: &[&str]| -> R<()> {
        let mut all: Vec<&str> = base.to_vec();
        all.push("call");
        all.extend_from_slice(extra);
        exact(step, &all)
    };
    let mut tri = tri;
    match call {
        "get_point" => {
            with(&["i"])?;
            let i = int(step, "i")?;
            Ok(pt(tri.get_point_with(i, &mut record(assertions))?))
        }
        "get_segment" => {
            with(&["i"])?;
            let i = int(step, "i")?;
            Ok(seg_json(&tri.get_segment_with(i, &mut record(assertions))?))
        }
        "area" => {
            with(&[])?;
            Ok(bits(tri.area()?))
        }
        "counts" => {
            with(&[])?;
            Ok(json!({
                "points": tri.get_point_count(),
                "segments": tri.get_segment_count(),
                "solid": tri.is_solid(),
                "closed": tri.is_closed(),
                "type": tri.shape_type() as i32,
            }))
        }
        "rotate" => {
            with(&["center"])?;
            tri.rotate(ANGLE_90, point(step, "center")?);
            Ok(json!([tri.tri.a, tri.tri.b, tri.tri.c]))
        }
        "move" => {
            with(&["vector"])?;
            tri.move_by(point(step, "vector")?);
            Ok(json!([tri.tri.a, tri.tri.b, tri.tri.c]))
        }
        "bbox" => {
            with(&[])?;
            // The C++ guard: each vertex dereferenced (undefined), then the domain of TRI::BBox.
            for p in tri.as_shape().points {
                match p {
                    None => return undefined(),
                    Some(p) if !within_point(p) => return outside(),
                    Some(_) => {}
                }
            }
            let b = tri.bbox(0)?;
            let size = b.size();
            Ok(json!({"pos": pt(b.position()), "size": [size.x, size.y]}))
        }
        _ => Err("unknown call".into()),
    }
}

// Iterators. --------------------------------------------------------------------------------------

struct Factory<'a> {
    name: &'a str,
    first: i32,
    last: i32,
    holes: bool,
    has_holes: bool,
}

fn read_factory<'a>(step: &'a Value, segments: bool, is_const: bool) -> R<Factory<'a>> {
    let name = text(step, "factory")?;
    let mut f = Factory {
        name,
        first: 0,
        last: 0,
        holes: false,
        has_holes: false,
    };
    let base = ["op", "it", "set", "const", "factory"];
    let with = |extra: &[&str]| -> R<()> {
        let mut all: Vec<&str> = base.to_vec();
        all.extend_from_slice(extra);
        exact(step, &all)
    };
    match name {
        "range" => {
            if has(step, "holes") {
                with(&["first", "last", "holes"])?;
                f.holes = boolean(step, "holes")?;
                f.has_holes = true;
            } else {
                with(&["first", "last"])?;
            }
            f.first = int(step, "first")?;
            f.last = int(step, "last")?;
        }
        "one" | "one_holes" => {
            with(&["index"])?;
            f.first = int(step, "index")?;
        }
        "from_vertex" if !segments && !is_const => {
            with(&["index"])?;
            f.first = int(step, "index")?;
        }
        "all" | "all_holes" => with(&[])?,
        _ => return Err("unknown factory".into()),
    }
    Ok(f)
}

fn make_iterator(state: &mut State, step: &Value) -> R<Value> {
    let it = slot(step, "it", ITERS)?;
    let s = slot(step, "set", SETS)?;
    let is_const = boolean(step, "const")?;
    let f = read_factory(step, false, is_const)?;
    let generation = state.sets.get(s).ok_or("invalid slot")?.generation;
    let set = &state.sets.get(s).ok_or("invalid slot")?.set;
    let made = match (f.name, is_const) {
        ("range", false) => set.iterate(f.first, f.last, f.holes),
        ("range", true) => set.citerate(f.first, f.last, f.holes),
        ("one", false) => set.iterate_outline(f.first),
        ("one", true) => set.citerate_outline(f.first),
        ("one_holes", false) => set.iterate_with_holes_outline(f.first),
        ("one_holes", true) => set.citerate_with_holes_outline(f.first),
        ("all", false) => set.iterate_all(),
        ("all", true) => set.citerate_all(),
        ("all_holes", false) => set.iterate_with_holes(),
        ("all_holes", true) => set.citerate_with_holes(),
        _ => set.iterate_from_vertex_with_holes(f.first),
    };
    let slot = state.its.get_mut(it).ok_or("invalid slot")?;
    slot.set = s;
    slot.generation = generation;
    match made {
        Ok(iter) => {
            slot.it = Some((iter.detach(), is_const));
            Ok(Value::Null)
        }
        Err(PolySetError::OutOfRange(what)) => {
            slot.it = None;
            Ok(json!({"exception": "std::out_of_range", "what": what}))
        }
        Err(e) => Err(e.into()),
    }
}

fn make_segment_iterator(state: &mut State, step: &Value) -> R<Value> {
    let it = slot(step, "it", ITERS)?;
    let s = slot(step, "set", SETS)?;
    let is_const = boolean(step, "const")?;
    let f = read_factory(step, true, is_const)?;
    let generation = state.sets.get(s).ok_or("invalid slot")?.generation;
    let set = &state.sets.get(s).ok_or("invalid slot")?.set;
    // `has_holes` only selects the C++ overload; the default is false either way.
    let _ = f.has_holes;
    let made = match (f.name, is_const) {
        ("range", false) => set.iterate_segments(f.first, f.last, f.holes)?,
        ("range", true) => set.citerate_segments(f.first, f.last, f.holes)?,
        ("one", false) => set.iterate_segments_polygon(f.first)?,
        ("one", true) => set.citerate_segments_polygon(f.first)?,
        ("one_holes", false) => set.iterate_segments_with_holes_outline(f.first)?,
        ("one_holes", true) => set.citerate_segments_with_holes_outline(f.first)?,
        ("all", false) => set.iterate_segments_all()?,
        ("all", true) => set.citerate_segments_all()?,
        (_, false) => set.iterate_segments_with_holes()?,
        (_, true) => set.citerate_segments_with_holes()?,
    };
    let slot = state.sis.get_mut(it).ok_or("invalid slot")?;
    slot.set = s;
    slot.generation = generation;
    slot.it = Some((made.detach(), is_const));
    Ok(Value::Null)
}

fn vertex_iter_call(state: &mut State, it: usize, call: &str) -> R<Value> {
    let slot = *state.its.get(it).ok_or("invalid slot")?;
    let (iter_state, _) = slot.it.ok_or("empty slot")?;
    if call == "index" || call == "is_last_polygon" {
        // No dereference of m_poly: the indices alone.
        let probe = ShapePolySet::new();
        let iter = iter_state.attach(&probe);
        return Ok(if call == "index" {
            index_json(iter.get_index())
        } else {
            json!(iter.is_last_polygon())
        });
    }
    if call == "bool" && iter_state.before_last_polygon() {
        // operator bool returns here without reading m_poly: defined even after the set died.
        return Ok(json!(true));
    }
    let set = state.iter_set(slot.set, slot.generation)?;
    let mut iter = iter_state.attach(set);
    let reply = match call {
        "is_end_contour" => json!(iter.is_end_contour()?),
        "bool" => json!(iter.to_bool()?),
        "advance" => {
            iter.advance()?;
            Value::Null
        }
        "post" => {
            iter.post_increment()?;
            Value::Null
        }
        "pre" => {
            iter.pre_increment()?;
            Value::Null
        }
        "get" | "deref" | "arrow" => pt(iter.get()?),
        _ => return Err("unknown call".into()),
    };
    let detached = iter.detach();
    if let Some(s) = state.its.get_mut(it) {
        s.it = Some((detached, slot.it.is_some_and(|(_, c)| c)));
    }
    Ok(reply)
}

fn segment_iter_call(state: &mut State, it: usize, call: &str) -> R<Value> {
    let slot = *state.sis.get(it).ok_or("invalid slot")?;
    let (iter_state, is_const) = slot.it.ok_or("empty slot")?;
    if call == "index" || call == "is_last_polygon" || call == "bool" {
        let probe = ShapePolySet::new();
        let iter = iter_state.attach(&probe);
        return Ok(match call {
            "index" => index_json(iter.get_index()),
            "bool" => json!(iter.to_bool()),
            _ => json!(iter.is_last_polygon()),
        });
    }
    let set = state.iter_set(slot.set, slot.generation)?;
    let mut iter = iter_state.attach(set);
    let reply = match call {
        "advance" => {
            iter.advance()?;
            Value::Null
        }
        "post" => {
            iter.post_increment()?;
            Value::Null
        }
        "pre" => {
            iter.pre_increment()?;
            Value::Null
        }
        "get" | "deref" => {
            // The contour (undefined outside the set), then Segment's verified domain.
            let i = iter.get_index();
            let chain = set.cpolygon(i.polygon).and_then(|p| {
                usize::try_from(i.contour)
                    .ok()
                    .and_then(|c| p.get(c))
                    .ok_or(PolySetError::Undefined)
            })?;
            let count = chain.segment_count();
            let index = if i.vertex < 0 {
                i.vertex.wrapping_add(count)
            } else {
                i.vertex
            };
            if index < 0 || index >= count {
                return outside();
            }
            seg_json(&iter.get()?)
        }
        _ => return Err("unknown call".into()),
    };
    let detached = iter.detach();
    if let Some(s) = state.sis.get_mut(it) {
        s.it = Some((detached, is_const));
    }
    Ok(reply)
}

fn seg_adjacent(state: &State, step: &Value) -> R<Value> {
    keys(step, &["op", "it", "other"], &[])?;
    let a = *state
        .sis
        .get(slot(step, "it", ITERS)?)
        .ok_or("invalid slot")?;
    let b = *state
        .sis
        .get(slot(step, "other", ITERS)?)
        .ok_or("invalid slot")?;
    let ((sa, ca), (sb, cb)) = match (a.it, b.it) {
        (Some(x), Some(y)) => (x, y),
        _ => return Err("empty slot".into()),
    };
    if ca != cb {
        return Err("iterator kinds differ".into());
    }
    let generation = |i: usize| state.sets.get(i).map_or(u64::MAX, |s| s.generation);
    let same_poly = a.set == b.set && a.generation == b.generation;
    if !same_poly && (generation(a.set) != a.generation || generation(b.set) != b.generation) {
        return outside();
    }
    let probe = ShapePolySet::new();
    let (ia, ib) = (sa.attach(&probe).get_index(), sb.attach(&probe).get_index());
    if same_poly && ia.polygon == ib.polygon && ia.contour == ib.contour {
        // Only here is m_poly dereferenced.
        let set = state.iter_set(a.set, a.generation)?;
        return Ok(json!(sa.attach(set).is_adjacent(sb.attach(set))?));
    }
    // The pointers differ (distinct live sets) or the indices do: no dereference.
    let set_a = &state.sets.get(a.set).ok_or("invalid slot")?.set;
    let set_b = &state.sets.get(b.set).ok_or("invalid slot")?.set;
    Ok(json!(sa.attach(set_a).is_adjacent(sb.attach(set_b))?))
}

fn iter_step(state: &mut State, op: &str, step: &Value) -> R<Value> {
    match op {
        "iter_make" => make_iterator(state, step),
        "seg_make" => make_segment_iterator(state, step),
        "iter_copy" | "seg_copy" => {
            keys(step, &["op", "it", "src"], &[])?;
            let it = slot(step, "it", ITERS)?;
            let src = slot(step, "src", ITERS)?;
            if op == "iter_copy" {
                let s = *state.its.get(src).ok_or("invalid slot")?;
                if s.it.is_none() {
                    return Err("empty slot".into());
                }
                *state.its.get_mut(it).ok_or("invalid slot")? = s;
            } else {
                let s = *state.sis.get(src).ok_or("invalid slot")?;
                if s.it.is_none() {
                    return Err("empty slot".into());
                }
                *state.sis.get_mut(it).ok_or("invalid slot")? = s;
            }
            Ok(Value::Null)
        }
        "iter" | "seg" => {
            keys(step, &["op", "it", "call"], &[])?;
            let it = slot(step, "it", ITERS)?;
            let call = text(step, "call")?;
            if op == "iter" {
                vertex_iter_call(state, it, call)
            } else {
                segment_iter_call(state, it, call)
            }
        }
        "seg_adjacent" => seg_adjacent(state, step),
        "vertex_index" => {
            keys(step, &["op"], &[])?;
            Ok(index_json(VertexIndex::default()))
        }
        _ => Err("unknown step".into()),
    }
}

// Sets. -------------------------------------------------------------------------------------------

fn triangle_count(polys: &[TriangulatedPolygon]) -> usize {
    polys
        .iter()
        .map(TriangulatedPolygon::get_triangle_count)
        .sum()
}

/// The C++ `triangulationDomain`: every vertex within 2^20, every index valid.
fn triangulation_domain(polys: &[TriangulatedPolygon]) -> R<()> {
    for poly in polys {
        if poly.vertices().iter().any(|v| !within_point(*v)) {
            return outside();
        }
        for t in poly.triangles() {
            for i in [t.a, t.b, t.c] {
                if i < 0 || i as usize >= poly.get_vertex_count() {
                    return outside();
                }
            }
        }
    }
    Ok(())
}

fn polys_domain(set: &ShapePolySet) -> R<()> {
    for poly in set.cpolygons() {
        for chain in poly {
            if chain.cpoints().iter().any(|p| !within_point(*p)) {
                return outside();
            }
        }
    }
    Ok(())
}

/// The domain of `SquaredDistance( aPoint )`. Without polygons nothing is read. Every polygon
/// is visited and reads its outline `m_polys[i][0]` (undefined without contours); a contour
/// without segments reaches `Segment`'s defined wxCHECK fallback. Every coordinate of the set
/// and the query within 2^30 - 1 keeps the int differences, `rescale`'s int64 numerator and the
/// SEG dot products and squared norms (below 8 * B^2 < 2^63) in range.
fn distance_domain(set: &ShapePolySet, query: Vector2I) -> R<()> {
    let polys = set.cpolygons();
    if polys.is_empty() {
        return Ok(());
    }
    if polys.iter().any(|poly| poly.is_empty()) {
        return undefined();
    }
    let bounded =
        |p: &Vector2I| i64::from(p.x).abs() <= DIST_BOUND && i64::from(p.y).abs() <= DIST_BOUND;
    let mut points = polys
        .iter()
        .flatten()
        .flat_map(|chain| chain.cpoints().iter());
    if !bounded(&query) || points.any(|p| !bounded(p)) {
        return outside();
    }
    Ok(())
}

/// The domain of `CacheTriangulation( aSimplify )` on a nonempty set: an outline it triangulates
/// constructs a `POLYGON_TRIANGULATION`, which reads `ADVANCED_CFG` (absent from the oracle).
/// Only simplification can leave no outline: `splitCollinearOutlines` reads each polygon's
/// outline (undefined without contours) and splits nothing of at most two points, and the
/// Clipper2 union of contours of at most two points encloses nothing. Polygons in that order.
fn cache_domain(set: &ShapePolySet, simplify: bool) -> R<()> {
    let polys = set.cpolygons();
    if polys.is_empty() {
        return Ok(());
    }
    if !simplify {
        return outside();
    }
    for poly in polys {
        if poly.is_empty() {
            return undefined();
        }
        for chain in poly {
            if chain.point_count() > 2 || chain.cpoints().iter().any(|p| !within_point(*p)) {
                return outside();
            }
        }
    }
    Ok(())
}

fn read_shape(step: &Value) -> R<Box<dyn Shape>> {
    let v = field(step, "shape")?;
    let kind = text(v, "kind")?;
    match kind {
        "circle" => {
            keys(v, &["kind", "center", "radius"], &[])?;
            let center = point(v, "center")?;
            let radius = int(v, "radius")?;
            Ok(Box::new(ShapeCircle::with_center_radius(center, radius)))
        }
        "chain" => {
            keys(v, &["kind", "points"], &[])?;
            Ok(Box::new(make_chain(&points(v, "points")?, false)?))
        }
        _ => Err("unknown shape".into()),
    }
}

fn shape_domain(shape: &dyn Shape) -> R<()> {
    if let Some(c) = shape.as_any().downcast_ref::<ShapeCircle>() {
        if !within_point(c.get_center()) || c.get_radius() < 0 || i64::from(c.get_radius()) > DOMAIN
        {
            return outside();
        }
        return Ok(());
    }
    let chain = shape
        .as_any()
        .downcast_ref::<ShapeLineChain>()
        .ok_or("unexpected shape")?;
    if chain.point_count() == 0 || chain.cpoints().iter().any(|p| !within_point(*p)) {
        return outside();
    }
    Ok(())
}

fn set_step(state: &mut State, op: &str, step: &Value) -> R<Value> {
    let s = slot(step, "set", SETS)?;
    let plain = || keys(step, &["op", "set"], &[]);
    match op {
        "set_new" => {
            plain()?;
            let slot = state.sets.get_mut(s).ok_or("invalid slot")?;
            slot.set = ShapePolySet::new();
            slot.generation += 1;
            return Ok(Value::Null);
        }
        "add_polygon" => {
            keys(step, &["op", "set", "contours"], &[])?;
            let polygon = read_polygon(step)?;
            state.set_mut(s)?.harness_polys_mut().push(polygon);
            return Ok(Value::Null);
        }
        "transform_to_polygon" => {
            keys(step, &["op", "set", "buffer", "error", "error_loc"], &[])?;
            let b = slot(step, "buffer", SETS)?;
            let error = int(step, "error")?;
            let loc = int(step, "error_loc")?;
            if b == s {
                return Err("aliased buffer".into());
            }
            let error_loc = match loc {
                0 => ErrorLoc::ErrorOutside,
                1 => ErrorLoc::ErrorInside,
                _ => return Err("unknown error location".into()),
            };
            // Two distinct slots: take the buffer out to hold both.
            let mut buffer = core::mem::take(state.set_mut(b)?);
            let result = state
                .sets
                .get(s)
                .ok_or("invalid slot")?
                .set
                .transform_to_polygon(&mut buffer, error, error_loc);
            *state.set_mut(b)? = buffer;
            result?;
            return Ok(Value::Null);
        }
        _ => {}
    }

    let assertions = &mut state.assertions;
    let set = &mut state.sets.get_mut(s).ok_or("invalid slot")?.set;
    match op {
        "outline_count" => plain().map(|_| json!(set.outline_count())),
        "is_empty" => plain().map(|_| json!(set.is_empty())),
        "is_solid" => plain().map(|_| json!(set.is_solid())),
        "triangulated_poly_count" => plain().map(|_| json!(set.triangulated_poly_count())),
        "has_index" => plain().map(|_| json!(set.triangulation_index().is_some())),
        "type" => plain().map(|_| json!(set.shape_type() as i32)),
        "cpolygons" => {
            plain()?;
            Ok(Value::Array(
                set.cpolygons().iter().map(|p| polygon_json(p)).collect(),
            ))
        }
        "hole_count" => {
            keys(step, &["op", "set", "outline"], &[])?;
            Ok(json!(set.hole_count(int(step, "outline")?)))
        }
        "outline" | "outline_const" | "coutline" => {
            keys(step, &["op", "set", "index"], &[])?;
            let i = int(step, "index")?;
            Ok(chain_json(match op {
                "outline" => set.outline_mut(i)?,
                "outline_const" => set.outline(i)?,
                _ => set.coutline(i)?,
            }))
        }
        "hole" | "chole" => {
            keys(step, &["op", "set", "outline", "hole"], &[])?;
            let o = int(step, "outline")?;
            let h = int(step, "hole")?;
            Ok(chain_json(if op == "hole" {
                set.hole_mut(o, h)?
            } else {
                set.chole(o, h)?
            }))
        }
        "polygon" | "polygon_const" | "cpolygon" => {
            keys(step, &["op", "set", "index"], &[])?;
            let i = int(step, "index")?;
            Ok(polygon_json(match op {
                "polygon" => set.polygon_mut(i)?,
                "polygon_const" => set.polygon(i)?,
                _ => set.cpolygon(i)?,
            }))
        }
        "outline_append" | "hole_append" => {
            let hole = op == "hole_append";
            if hole {
                keys(step, &["op", "set", "outline", "hole", "point"], &[])?;
            } else {
                keys(step, &["op", "set", "index", "point"], &[])?;
            }
            let o = int(step, if hole { "outline" } else { "index" })?;
            let h = if hole { Some(int(step, "hole")?) } else { None };
            // aHole + 1, undefined on overflow, before the point is read.
            if h.is_some_and(|h| h == i32::MAX) {
                return undefined();
            }
            let p = point(step, "point")?;
            let chain = match h {
                Some(h) => set.hole_mut(o, h)?,
                None => set.outline_mut(o)?,
            };
            chain.append(p, false)?;
            Ok(json!(chain.point_count()))
        }
        "polygon_push" => {
            keys(step, &["op", "set", "index", "points"], &["closed"])?;
            let i = int(step, "index")?;
            let closed = if has(step, "closed") {
                boolean(step, "closed")?
            } else {
                false
            };
            let pts = points(step, "points")?;
            // The polygon is selected (undefined outside the set) before the chain is built.
            set.polygon(i)?;
            let chain = make_chain(&pts, closed)?;
            let poly = set.polygon_mut(i)?;
            poly.push(chain);
            Ok(json!(poly.len() as i32))
        }
        "polygon_pop" => {
            keys(step, &["op", "set", "index"], &[])?;
            let i = int(step, "index")?;
            let poly = set.polygon_mut(i)?;
            if poly.pop().is_none() {
                return undefined();
            }
            Ok(json!(poly.len() as i32))
        }
        "unit_set" => {
            keys(step, &["op", "set", "index"], &[])?;
            let unit = set.unit_set(int(step, "index")?)?;
            Ok(set_json(&unit))
        }
        "deflate" => {
            keys(step, &["op", "set", "amount", "strategy", "max_error"], &[])?;
            let amount = int(step, "amount")?;
            let strategy = int(step, "strategy")?;
            let max_error = int(step, "max_error")?;
            let strategy = match strategy {
                0 => CornerStrategy::AllowAcuteCorners,
                1 => CornerStrategy::ChamferAcuteCorners,
                2 => CornerStrategy::RoundAcuteCorners,
                3 => CornerStrategy::ChamferAllCorners,
                4 => CornerStrategy::RoundAllCorners,
                _ => return Err("unknown strategy".into()),
            };
            // Negating INT_MIN is undefined before Inflate's domain is reached.
            if amount != i32::MIN {
                if !within(i64::from(amount)) || max_error < 1 || i64::from(max_error) > DOMAIN {
                    return outside();
                }
                polys_domain(set)?;
            }
            set.deflate(amount, strategy, max_error)?;
            Ok(Value::Null)
        }
        "squared_distance" => {
            keys(step, &["op", "set", "point"], &["outline_only"])?;
            let p = point(step, "point")?;
            let only = if has(step, "outline_only") {
                boolean(step, "outline_only")?
            } else {
                false
            };
            distance_domain(set, p)?;
            Ok(json!(set.squared_distance(p, only)?))
        }
        "cache_triangulation" => {
            keys(step, &["op", "set"], &["simplify", "build_indexes"])?;
            let simplify = if has(step, "simplify") {
                boolean(step, "simplify")?
            } else {
                false
            };
            let build = if has(step, "build_indexes") {
                boolean(step, "build_indexes")?
            } else {
                false
            };
            cache_domain(set, simplify)?;
            set.cache_triangulation(simplify, None, build)?;
            Ok(Value::Null)
        }
        "set_triangulation" => {
            keys(step, &["op", "set", "polys"], &[])?;
            let mut polys = Vec::new();
            for p in array(step, "polys", 8)? {
                keys(p, &["source", "vertices", "triangles"], &[])?;
                let mut poly = TriangulatedPolygon::new(int(p, "source")?);
                let vertices = points(p, "vertices")?;
                let triangles = tris(p, "triangles")?;
                poly.set_vertices(&vertices);
                poly.set_triangles(&triangles);
                polys.push(poly);
            }
            set.harness_set_triangulation(polys);
            Ok(Value::Null)
        }
        "build_index" => {
            plain()?;
            triangulation_domain(set.harness_triangulated_polys())?;
            set.harness_build_index()?;
            Ok(Value::Null)
        }
        "drop_index" => {
            plain()?;
            set.harness_drop_index();
            Ok(Value::Null)
        }
        "triangulated_polygon" => {
            keys(step, &["op", "set", "index"], &[])?;
            Ok(tpoly_json(set.triangulated_polygon(int(step, "index")?)?))
        }
        "set_tri" => {
            let p = int(step, "poly")?;
            let t = int(step, "tri")?;
            let poly = set.triangulated_polygon(p)?;
            let tri = usize::try_from(t)
                .ok()
                .and_then(|t| poly.tri(t))
                .ok_or(UNDEFINED)?;
            tri_call(tri, step, &["op", "set", "poly", "tri"], assertions)
        }
        "index_query" => {
            keys(step, &["op", "set", "box"], &["stop"])?;
            let bbox = read_box(step, "box")?;
            let stop = if has(step, "stop") {
                int(step, "stop")?
            } else {
                -1
            };
            let index = match set.triangulation_index() {
                Some(index) => index,
                None => return undefined(),
            };
            let polys = set.harness_triangulated_polys();
            let mut visited = Vec::new();
            index.query(polys, &bbox, visit_recorder(polys, &mut visited, stop))?;
            Ok(Value::Array(visited))
        }
        "visit" => {
            keys(step, &["op", "set", "use_index", "box"], &["stop"])?;
            let use_index = boolean(step, "use_index")?;
            let bbox = read_box(step, "box")?;
            let stop = if has(step, "stop") {
                int(step, "stop")?
            } else {
                -1
            };
            let index = if use_index {
                set.triangulation_index()
            } else {
                None
            };
            let polys = set.harness_triangulated_polys();
            let mut visited = Vec::new();
            let returned = visit_triangle_candidates(
                index,
                polys,
                &bbox,
                visit_recorder(polys, &mut visited, stop),
            )?;
            Ok(json!({"returned": returned, "visited": visited}))
        }
        "hit_point" => {
            keys(step, &["op", "set", "use_index", "point"], &[])?;
            let use_index = boolean(step, "use_index")?;
            let p = point(step, "point")?;
            let polys = set.harness_triangulated_polys();
            if triangle_count(polys) > 0 {
                if !within_point(p) {
                    return outside();
                }
                triangulation_domain(polys)?;
            }
            let index = if use_index {
                set.triangulation_index()
            } else {
                None
            };
            Ok(json!(any_triangle_hit_point(index, polys, p)?))
        }
        "hit_shape" => {
            keys(
                step,
                &["op", "set", "use_index", "shape"],
                &["clearance", "actual", "location"],
            )?;
            let use_index = boolean(step, "use_index")?;
            let shape = read_shape(step)?;
            let has_clearance = has(step, "clearance");
            let clearance = if has_clearance {
                int(step, "clearance")?
            } else {
                0
            };
            let has_actual = has(step, "actual");
            let has_location = has(step, "location");
            let mut actual = if has_actual { int(step, "actual")? } else { 0 };
            let mut location = if has_location {
                point(step, "location")?
            } else {
                Vector2::default()
            };
            let polys = set.harness_triangulated_polys();
            if triangle_count(polys) > 0 {
                shape_domain(shape.as_ref())?;
                if clearance < 0 || i64::from(clearance) > DOMAIN {
                    return outside();
                }
                triangulation_domain(polys)?;
            }
            let index = if use_index {
                set.triangulation_index()
            } else {
                None
            };
            let returned = any_triangle_hit_shape(
                index,
                polys,
                shape.as_ref(),
                clearance,
                has_actual.then_some(&mut actual),
                has_location.then_some(&mut location),
            )?;
            Ok(json!({
                "returned": returned,
                "actual": if has_actual { json!(actual) } else { Value::Null },
                "location": if has_location { pt(location) } else { Value::Null },
            }))
        }
        _ => Err("unknown step".into()),
    }
}

/// The C++ `RECORDER`: each visited triangle as `[polygon, position]` (the C++ finds the
/// address; here the polygon is the parent and the position the triangle's own), continuing
/// while fewer than `stop` were visited (a negative stop never stops).
fn visit_recorder<'p>(
    polys: &'p [TriangulatedPolygon],
    visited: &'p mut Vec<Value>,
    stop: i32,
) -> impl FnMut(TriRef<'p>) -> Result<bool, PolySetError> + 'p {
    move |tri: TriRef<'p>| {
        let id = tri.position.ok_or(PolySetError::Undefined)?;
        let p = polys
            .iter()
            .position(|poly| tri.parent.is_some_and(|parent| core::ptr::eq(parent, poly)))
            .ok_or(PolySetError::Undefined)?;
        visited.push(json!([p, id]));
        Ok(stop < 0 || (visited.len() as i64) < i64::from(stop))
    }
}

// Free-standing triangulated polygons and triangles. ----------------------------------------------

fn tp_step(state: &mut State, op: &str, step: &Value) -> R<Value> {
    let t = slot(step, "tp", TPS)?;
    let plain = || keys(step, &["op", "tp"], &[]);
    match op {
        "tp_new" => {
            keys(step, &["op", "tp", "source"], &[])?;
            let source = int(step, "source")?;
            *state.tps.get_mut(t).ok_or("invalid slot")? = Some(TriangulatedPolygon::new(source));
            return Ok(Value::Null);
        }
        "tp_copy" => {
            keys(step, &["op", "tp", "src"], &[])?;
            let src = state.tp(step, "src")?;
            let copy = TriangulatedPolygon::copy_of(state.tp_ref(src)?)?;
            *state.tps.get_mut(t).ok_or("invalid slot")? = Some(copy);
            return Ok(Value::Null);
        }
        _ => {}
    }
    state.tp(step, "tp")?;
    match op {
        "tp_clear" => {
            plain()?;
            state.tp_mut(t)?.clear();
            Ok(Value::Null)
        }
        "tp_get_triangle" => {
            keys(step, &["op", "tp", "index"], &[])?;
            let i = int(step, "index")?;
            let (a, b, c) = state.tp_ref(t)?.get_triangle(i)?;
            Ok(json!([pt(a), pt(b), pt(c)]))
        }
        "tp_move_assign" | "tp_assign" => {
            keys(step, &["op", "tp", "src"], &[])?;
            let src = state.tp(step, "src")?;
            if op == "tp_assign" {
                if src == t {
                    // Self copy assignment: the out-of-line body still runs.
                    let mut probe = TriangulatedPolygon::new(0);
                    probe.assign_from(state.tp_ref(src)?)?;
                    return Ok(Value::Null);
                }
                let mut target = state
                    .tps
                    .get_mut(t)
                    .and_then(Option::take)
                    .ok_or("empty slot")?;
                let result = target.assign_from(state.tp_ref(src)?);
                *state.tps.get_mut(t).ok_or("invalid slot")? = Some(target);
                result?;
                return Ok(Value::Null);
            }
            if src == t {
                // this == &aOther: nothing.
                return Ok(Value::Null);
            }
            let mut source = state
                .tps
                .get_mut(src)
                .and_then(Option::take)
                .ok_or("empty slot")?;
            state.tp_mut(t)?.move_assign_from(&mut source);
            *state.tps.get_mut(src).ok_or("invalid slot")? = Some(source);
            Ok(Value::Null)
        }
        "tp_add_vertex" => {
            keys(step, &["op", "tp", "point"], &[])?;
            let p = point(step, "point")?;
            state.tp_mut(t)?.add_vertex(p);
            Ok(Value::Null)
        }
        "tp_add_triangle" => {
            keys(step, &["op", "tp", "tri"], &[])?;
            let tri = tri_value(field(step, "tri")?)?;
            state.tp_mut(t)?.add_triangle(tri.a, tri.b, tri.c)?;
            Ok(Value::Null)
        }
        "tp_triangle_count" => {
            plain().and_then(|_| Ok(json!(state.tp_ref(t)?.get_triangle_count())))
        }
        "tp_vertex_count" => plain().and_then(|_| Ok(json!(state.tp_ref(t)?.get_vertex_count()))),
        "tp_source" => plain().and_then(|_| Ok(json!(state.tp_ref(t)?.get_source_outline_index()))),
        "tp_set_source" => {
            keys(step, &["op", "tp", "index"], &[])?;
            let i = int(step, "index")?;
            state.tp_mut(t)?.set_source_outline_index(i);
            Ok(Value::Null)
        }
        "tp_triangles" | "tp_vertices" => {
            plain()?;
            let state_json = tpoly_json(state.tp_ref(t)?);
            Ok(state_json[if op == "tp_triangles" {
                "triangles"
            } else {
                "vertices"
            }]
            .clone())
        }
        "tp_set_triangles" => {
            if has(step, "from") {
                keys(step, &["op", "tp", "from"], &[])?;
                let from = state.tp(step, "from")?;
                if from == t {
                    state.tp_mut(t)?.set_triangles_from_self();
                } else {
                    let source: Vec<Tri> = state.tp_ref(from)?.triangles().to_vec();
                    state.tp_mut(t)?.set_triangles(&source);
                }
            } else {
                keys(step, &["op", "tp", "triangles"], &[])?;
                let triangles = tris(step, "triangles")?;
                state.tp_mut(t)?.set_triangles(&triangles);
            }
            Ok(Value::Null)
        }
        "tp_set_vertices" => {
            if has(step, "from") {
                keys(step, &["op", "tp", "from"], &[])?;
                let from = state.tp(step, "from")?;
                let source: Vec<Vector2I> = state.tp_ref(from)?.vertices().to_vec();
                state.tp_mut(t)?.set_vertices(&source);
            } else {
                keys(step, &["op", "tp", "vertices"], &[])?;
                let vertices = points(step, "vertices")?;
                state.tp_mut(t)?.set_vertices(&vertices);
            }
            Ok(Value::Null)
        }
        "tp_move" => {
            keys(step, &["op", "tp", "vector"], &[])?;
            let v = point(step, "vector")?;
            state.tp_mut(t)?.move_by(v)?;
            Ok(Value::Null)
        }
        "tp_refine" => {
            plain()?;
            let tp = state.tp_mut(t)?;
            if tp.get_triangle_count() > 1 {
                return outside();
            }
            tp.refine()?;
            Ok(Value::Null)
        }
        "tp_tri" => {
            let i = int(step, "index")?;
            let assertions = &mut state.assertions;
            let tp = state
                .tps
                .get(t)
                .and_then(Option::as_ref)
                .ok_or("empty slot")?;
            let tri = usize::try_from(i)
                .ok()
                .and_then(|i| tp.tri(i))
                .ok_or(UNDEFINED)?;
            tri_call(tri, step, &["op", "tp", "index"], assertions)
        }
        _ => Err("unknown step".into()),
    }
}

fn free_tri(state: &mut State, step: &Value) -> R<Value> {
    // The triangle's shape, then the parent, then its indices, in the C++ order.
    let v = field(step, "tri")?;
    if v.as_array().is_none_or(|a| a.len() != 3) {
        return Err("expected triangle".into());
    }
    let parent = if field(step, "parent")?.is_null() {
        None
    } else {
        Some(state.tp(step, "parent")?)
    };
    let tri = tri_value(v)?;
    let assertions = &mut state.assertions;
    let parent = match parent {
        Some(p) => Some(
            state
                .tps
                .get(p)
                .and_then(Option::as_ref)
                .ok_or("empty slot")?,
        ),
        None => None,
    };
    tri_call(
        TriRef::new(tri, parent),
        step,
        &["op", "tri", "parent"],
        assertions,
    )
}

fn run(input: &Value) -> R<Value> {
    keys(input, &["steps"], &[])?;
    let steps = array(input, "steps", STEPS)?;
    let empty_iter = IterSlot {
        it: None,
        set: 0,
        generation: 0,
    };
    let empty_seg = SegSlot {
        it: None,
        set: 0,
        generation: 0,
    };
    let mut state = State {
        sets: (0..SETS)
            .map(|_| SetSlot {
                set: ShapePolySet::new(),
                generation: 0,
            })
            .collect(),
        tps: (0..TPS).map(|_| None).collect(),
        its: [empty_iter; ITERS as usize],
        sis: [empty_seg; ITERS as usize],
        assertions: Vec::new(),
    };
    let mut replies = Vec::with_capacity(steps.len());
    for step in steps {
        let op = text(step, "op")?;
        let reply = if op == "tri" {
            if !has(step, "tri") || !has(step, "parent") {
                return Err("unexpected or missing field".into());
            }
            free_tri(&mut state, step)?
        } else if op.starts_with("tp_") {
            tp_step(&mut state, op, step)?
        } else if op.starts_with("iter") || op.starts_with("seg") || op == "vertex_index" {
            iter_step(&mut state, op, step)?
        } else {
            set_step(&mut state, op, step)?
        };
        replies.push(reply);
    }
    Ok(json!({
        "replies": replies,
        "sets": state.sets.iter().map(|s| set_json(&s.set)).collect::<Vec<_>>(),
        "tps": state.tps.iter().map(|t| t.as_ref().map_or(Value::Null, tpoly_json)).collect::<Vec<_>>(),
        "assertions": state.assertions,
    }))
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
