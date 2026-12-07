// SPDX-License-Identifier: GPL-3.0-or-later
//! Exact header operations on canonical types. Native hosts stay outside portable code.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::approximation::ErrorLoc;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::geometry_pure_headers_p002::{self as header, RoundRect, SegmentIndex, ShapeNull};
use kicad_math::point_types::*;
use kicad_math::seg::Seg;
use kicad_math::shape::{Shape, ShapeError};
use kicad_math::shape_file_io::{CFile, CStdio, IoMode, ShapeFileIo, DEFAULT_NAME};
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::shape_poly_set::ShapePolySet;
use kicad_math::shape_rect::ShapeRect;
use kicad_math::transform_trs::TransformTrs;
use kicad_math::vector::VectorDomainError;
use kicad_math::vertex_set::{Vertex, VertexArena, VertexError, VertexId, VertexSet};
use kicad_math::{Vector2, Vector2I};
use kicad_rtree_cow_packed::Error as TreeError;
use serde_json::{json, Value};

pub const UNIT: &str = "libs.kimath.include.geometry.application.pure.p002";
const DOMAIN: &str = "undefined geometry header operation";
enum Error {
    Invalid(String),
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}
impl From<&str> for Error {
    fn from(v: &str) -> Self {
        Self::Invalid(v.into())
    }
}
impl From<ShapeError> for Error {
    fn from(e: ShapeError) -> Self {
        match e {
            ShapeError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            ShapeError::Allocation => Self::Invalid("allocation failed".into()),
            _ => DOMAIN.into(),
        }
    }
}
impl From<VectorDomainError> for Error {
    fn from(e: VectorDomainError) -> Self {
        match e {
            VectorDomainError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            _ => DOMAIN.into(),
        }
    }
}
impl From<VertexError> for Error {
    fn from(e: VertexError) -> Self {
        match e {
            VertexError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            VertexError::NonTerminating => "nonterminating vertex traversal".into(),
            VertexError::Allocation => "allocation failed".into(),
            VertexError::Ordering(e) => e.into(),
            _ => DOMAIN.into(),
        }
    }
}
impl From<TreeError> for Error {
    fn from(e: TreeError) -> Self {
        match e {
            TreeError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            TreeError::ResourceLimit | TreeError::NodeBudget => "allocation failed".into(),
            _ => DOMAIN.into(),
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
fn int(v: &Value) -> R<i32> {
    v.as_i64()
        .and_then(|x| i32::try_from(x).ok())
        .ok_or("integer out of range".into())
}
fn arr(v: &Value, limit: usize) -> R<&[Value]> {
    let a = v.as_array().ok_or("expected array")?;
    if a.len() > limit {
        return Err("input budget exceeded".into());
    }
    Ok(a)
}
fn point(v: &Value) -> R<Vector2I> {
    let a = arr(v, 2)?;
    if a.len() != 2 {
        return Err("expected point".into());
    }
    Ok(Vector2::new(int(&a[0])?, int(&a[1])?))
}
fn float(v: &Value) -> R<f64> {
    let s = v.as_str().ok_or("expected binary64 hex")?;
    if s.len() != 16 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("expected binary64 hex".into());
    }
    Ok(f64::from_bits(
        u64::from_str_radix(s, 16).map_err(|_| Error::from("expected binary64 hex"))?,
    ))
}
fn string(v: &Value) -> R<&str> {
    v.as_str().ok_or("expected string".into())
}
fn boolean(v: &Value) -> R<bool> {
    v.as_bool().ok_or("expected bool".into())
}
fn bits(x: f64) -> Value {
    json!(format!("{:016x}", x.to_bits()))
}
fn pt(p: Vector2I) -> Value {
    json!([p.x, p.y])
}
fn bbox(b: &kicad_math::box2::Box2I) -> Value {
    json!({"pos":pt(b.position()),"size":[b.size().x,b.size().y],"initialized":b.is_valid()})
}
fn seg(v: &Value) -> R<Seg> {
    let a = arr(v, 2)?;
    if a.len() != 2 {
        return Err("expected segment".into());
    }
    Ok(Seg::new(point(&a[0])?, point(&a[1])?))
}
fn rect_alloc(
    f: &mut dyn FnMut() -> Result<ShapeRect, ShapeError>,
) -> Result<Box<dyn Shape>, ShapeError> {
    let mut slot = Box::new(ShapeRect::new(rect_alloc));
    *slot = f()?;
    Ok(slot)
}
fn null_alloc(
    f: &mut dyn FnMut() -> Result<ShapeNull, ShapeError>,
) -> Result<Box<dyn Shape>, ShapeError> {
    let mut slot = Box::new(ShapeNull::new(null_alloc));
    *slot = f()?;
    Ok(slot)
}
fn chain(v: &Value) -> R<ShapeLineChain> {
    let mut c = ShapeLineChain::new();
    for p in arr(v, 64)? {
        c.append(point(p)?, true)?;
    }
    Ok(c)
}
fn id(v: &Value) -> R<Option<VertexId>> {
    if v.is_null() {
        return Ok(None);
    }
    Ok(Some(VertexId(
        usize::try_from(int(v)?).map_err(|_| Error::from(DOMAIN))?,
    )))
}
fn id_value(v: Option<VertexId>) -> Value {
    v.map_or(Value::Null, |x| json!(x.0))
}
fn vertex_state(a: &VertexArena) -> Value {
    json!(a.vertices().iter().map(|v|json!({"i":v.index(),"x":bits(v.x()),"y":bits(v.y()),"parent":v.parent,"user":v.get_user_data(),"prev":id_value(v.prev),"next":id_value(v.next),"z":v.z,"prev_z":id_value(v.prev_z),"next_z":id_value(v.next_z),"blocker":id_value(v.ear_blocker),"reflex":v.in_reflex_index})).collect::<Vec<_>>())
}
fn vertices(v: &Value) -> R<Value> {
    keys(
        v,
        &["op", "vertices", "action", "start"],
        &["end", "other", "triangle", "level"],
    )?;
    let mut a = VertexArena::new();
    // The native header fixture uses two genuine source parents with these
    // bounding boxes. updateOrder now reaches that canonical source context.
    for (level, origin, size) in [
        (0, Vector2::new(-100, -100), Vector2::new(200_i64, 200)),
        (1, Vector2::new(-10, -20), Vector2::new(20_i64, 40)),
    ] {
        let mut parent = VertexSet::new(level);
        parent.set_bounding_box(
            kicad_math::box2::Box2I::new(origin, size).map_err(|_| Error::from(DOMAIN))?,
        );
        a.add_parent(parent)?;
    }
    for row in arr(&v["vertices"], 128)? {
        keys(
            row,
            &["i", "x", "y"],
            &[
                "parent", "user", "prev", "next", "z", "prev_z", "next_z", "blocker", "reflex",
            ],
        )?;
        let parent = match row.get("parent") {
            None | Some(Value::Null) => None,
            Some(p) => Some(usize::try_from(int(p)?).map_err(|_| Error::from("invalid parent"))?),
        };
        if parent.is_some_and(|p| p >= 2) {
            return Err("invalid parent".into());
        }
        let user = match row.get("user") {
            None | Some(Value::Null) => None,
            Some(u) => Some(u.as_u64().ok_or("invalid user token")?),
        };
        let mut x = Vertex::new(
            int(&row["i"])?,
            float(&row["x"])?,
            float(&row["y"])?,
            parent,
            user,
        );
        for (name, dst) in [
            ("prev", &mut x.prev),
            ("next", &mut x.next),
            ("prev_z", &mut x.prev_z),
            ("next_z", &mut x.next_z),
            ("blocker", &mut x.ear_blocker),
        ] {
            if let Some(p) = row.get(name) {
                *dst = id(p)?;
            }
        }
        if let Some(z) = row.get("z") {
            x.z = z
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or("invalid z")?;
        }
        if let Some(r) = row.get("reflex") {
            x.in_reflex_index = boolean(r)?;
        }
        a.allocate(x)?;
    }
    for vertex in a.vertices() {
        for target in [
            vertex.prev,
            vertex.next,
            vertex.prev_z,
            vertex.next_z,
            vertex.ear_blocker,
        ]
        .into_iter()
        .flatten()
        {
            a.get(target)?;
        }
    }
    let start = id(&v["start"])?.ok_or(DOMAIN)?;
    a.get(start)?;
    let action = string(&v["action"])?;
    let mut answer = Value::Null;
    match action {
        "construct" => {}
        "equal" => {
            let other = id(v.get("other").ok_or("unexpected or missing field")?)?.ok_or(DOMAIN)?;
            answer = json!(a.get(start)? == a.get(other)?);
        }
        "triangle" => {
            let t = arr(v.get("triangle").ok_or("unexpected or missing field")?, 3)?;
            if t.len() != 3 {
                return Err("expected triangle".into());
            }
            let x = id(&t[0])?.ok_or(DOMAIN)?;
            let y = id(&t[1])?.ok_or(DOMAIN)?;
            let z = id(&t[2])?.ok_or(DOMAIN)?;
            answer = json!(a.get(start)?.in_triangle(a.get(x)?, a.get(y)?, a.get(z)?));
        }
        "remove" => a.remove(start)?,
        "z_sort" => a.z_sort(start)?,
        "area" => {
            let end = v.get("end").map(id).transpose()?.flatten();
            if let Some(end) = end {
                a.get(end)?;
            }
            answer = bits(a.area(start, end)?);
        }
        "update_list" => a.update_list(start)?,
        _ => return Err("unknown vertex action".into()),
    }
    let level = v.get("level").map(int).transpose()?.unwrap_or(0);
    let set = VertexSet::new(level);
    Ok(
        json!({"vertices":vertex_state(&a),"value":answer,"set":{"bbox":bbox(&set.bbox),"simplification":set.simplification_level,"vertices":set.vertices.len(),"reflex_entries":set.reflex_index.len(),"reflex_valid":set.reflex_index_valid}}),
    )
}
#[derive(Default)]
struct Stdio {
    bytes: Vec<u8>,
    flushes: usize,
    closes: usize,
}
impl CStdio for Stdio {
    fn stdout(&self) -> CFile {
        CFile(0)
    }
    fn fopen(&mut self, _: &[u8], _: &'static str) -> Option<CFile> {
        Some(CFile(1))
    }
    fn fprintf(&mut self, _: CFile, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }
    fn fflush(&mut self, _: CFile) {
        self.flushes += 1;
    }
    fn fclose(&mut self, _: CFile) {
        self.closes += 1;
    }
}
fn run(v: &Value) -> R<Value> {
    let op = string(v.get("op").ok_or("unexpected or missing field")?)?;
    match op {
        "typed" => {
            keys(
                v,
                &["op", "point", "types", "other_point", "other_types"],
                &["point_type"],
            )?;
            let a = TypedPoint2I::new(point(&v["point"])?, int(&v["types"])?);
            let b = TypedPoint2I::new(point(&v["other_point"])?, int(&v["other_types"])?);
            let mut result = json!({"point":pt(a.point),"types":a.types,"equal":a==b,"constants":[PT_NONE,PT_CENTER,PT_END,PT_MID,PT_QUADRANT,PT_CORNER,PT_INTERSECTION,PT_ON_ELEMENT]});
            if let Some(value) = v.get("point_type") {
                result["enum"] = json!(PointType::from_value(int(value)?).ok_or(DOMAIN)?.value());
            }
            Ok(result)
        }
        "direction" => {
            keys(v, &["op", "scalar", "a", "b", "from", "same"], &[])?;
            let same = boolean(&v["same"])?;
            let result = match string(&v["scalar"])? {
                "i32" => {
                    let (a, b, f) = (point(&v["a"])?, point(&v["b"])?, point(&v["from"])?);
                    if same {
                        header::points_are_in_same_direction(a, b, f)?
                    } else {
                        header::point_is_in_direction(a, b, f)?
                    }
                }
                "f64" => {
                    let p = |v: &Value| -> R<_> {
                        let a = arr(v, 2)?;
                        if a.len() != 2 {
                            return Err("expected point".into());
                        }
                        Ok(Vector2::new(float(&a[0])?, float(&a[1])?))
                    };
                    let (a, b, f) = (p(&v["a"])?, p(&v["b"])?, p(&v["from"])?);
                    if same {
                        header::points_are_in_same_direction(a, b, f)?
                    } else {
                        header::point_is_in_direction(a, b, f)?
                    }
                }
                _ => return Err("unknown scalar".into()),
            };
            Ok(json!({"value":result}))
        }
        "roundrect" => {
            keys(v, &["op"], &["rect", "radius", "normalize"])?;
            let r = if let Some(rect) = v.get("rect") {
                let a = arr(rect, 4)?;
                if a.len() != 4 {
                    return Err("expected rectangle".into());
                }
                let rect = ShapeRect::from_coords(
                    int(&a[0])?,
                    int(&a[1])?,
                    int(&a[2])?,
                    int(&a[3])?,
                    rect_alloc,
                );
                RoundRect::from_rect(
                    rect,
                    int(v.get("radius").ok_or("unexpected or missing field")?)?,
                    v.get("normalize")
                        .map(boolean)
                        .transpose()?
                        .unwrap_or(false),
                )?
            } else {
                RoundRect::new(rect_alloc)
            };
            let rect = r.get_rect();
            Ok(
                json!({"position":pt(r.get_position()),"width":r.get_width(),"height":r.get_height(),"radius":r.get_round_radius(),"rect_type":rect.shape_type() as i32,"rect_radius":rect.get_radius(),"bbox":bbox(&r.bbox()?)}),
            )
        }
        "null" => {
            keys(
                v,
                &[
                    "op",
                    "move",
                    "angle",
                    "center",
                    "clearance",
                    "segment",
                    "actual",
                    "location",
                    "polygon",
                    "error_loc",
                ],
                &[],
            )?;
            let mut s = ShapeNull::new(null_alloc);
            s.move_by(point(&v["move"])?)?;
            s.rotate(EdaAngle::degrees(float(&v["angle"])?), point(&v["center"])?)?;
            let mut actual = int(&v["actual"])?;
            let mut location = point(&v["location"])?;
            let collide = s.collide_seg(
                &seg(&v["segment"])?,
                int(&v["clearance"])?,
                Some(&mut actual),
                Some(&mut location),
            )?;
            let c = chain(&v["polygon"])?;
            let mut poly = ShapePolySet::new();
            poly.harness_polys_mut().push(vec![c]);
            let loc = match int(&v["error_loc"])? {
                0 => ErrorLoc::ErrorOutside,
                1 => ErrorLoc::ErrorInside,
                _ => return Err(DOMAIN.into()),
            };
            let base: &dyn Shape = &s;
            base.transform_to_polygon(&mut poly, int(&v["clearance"])?, loc)?;
            let cloned = s.clone_shape()?.ok_or(DOMAIN)?;
            let outline = poly.outline(0).map_err(|_| Error::from(DOMAIN))?;
            Ok(
                json!({"type":s.shape_type() as i32,"solid":s.is_solid()?,"null":s.is_null(),"bbox":bbox(&s.bbox(int(&v["clearance"])?)?),"collide":collide,"actual":actual,"location":pt(location),"clone_type":cloned.shape_type() as i32,"clone_distinct":!core::ptr::eq(s.as_any(),cloned.as_any()),"polygon":outline.cpoints().iter().map(|p|pt(*p)).collect::<Vec<_>>()}),
            )
        }
        "transform" => {
            keys(
                v,
                &[
                    "op",
                    "translate",
                    "rotate",
                    "scales",
                    "set_translate",
                    "set_rotate",
                    "set_scales",
                    "point",
                ],
                &[],
            )?;
            let scales = arr(&v["scales"], 2)?;
            let set_scales = arr(&v["set_scales"], 2)?;
            if scales.len() != 2 || set_scales.len() != 2 {
                return Err("expected scales".into());
            }
            let mut t = TransformTrs::new(
                point(&v["translate"])?,
                EdaAngle::degrees(float(&v["rotate"])?),
                float(&scales[0])?,
                float(&scales[1])?,
            );
            let old = t;
            t.set_translate(point(&v["set_translate"])?);
            t.set_rotate(EdaAngle::degrees(float(&v["set_rotate"])?));
            t.set_scale(float(&set_scales[0])?, float(&set_scales[1])?);
            let p = point(&v["point"])?;
            let d = t.apply_d(Vector2::new(f64::from(p.x), f64::from(p.y)));
            Ok(
                json!({"translate":pt(t.translate()),"rotate":bits(t.rotate().as_degrees()),"scales":[bits(t.scale_x()),bits(t.scale_y())],"unequal":t!=old,"applied":[bits(d.x),bits(d.y)]}),
            )
        }
        "segments" => {
            keys(v, &["op", "segments", "queries", "lookup"], &[])?;
            let segments = arr(&v["segments"], 256)?
                .iter()
                .map(seg)
                .collect::<R<Vec<_>>>()?;
            let index = SegmentIndex::new(segments)?;
            let lookup = if v["lookup"].is_null() {
                Value::Null
            } else {
                let s = index.segment(int(&v["lookup"])?)?;
                json!([pt(s.a), pt(s.b)])
            };
            let mut queries = Vec::new();
            for q in arr(&v["queries"], 64)? {
                keys(q, &["segment", "padding", "stop"], &[])?;
                let stop = q["stop"].as_u64().ok_or("invalid stop")?;
                let mut ids = Vec::new();
                index.visit_candidates(&seg(&q["segment"])?, int(&q["padding"])?, |i| {
                    ids.push(i);
                    stop == 0 || (ids.len() as u64) < stop
                })?;
                queries.push(ids);
            }
            Ok(json!({"size":index.size(),"lookup":lookup,"queries":queries}))
        }
        "write" => {
            keys(v, &["op", "points", "closed"], &["name", "group"])?;
            let mut shape = chain(&v["points"])?;
            shape.set_closed(boolean(&v["closed"])?)?;
            let name = v
                .get("name")
                .map(string)
                .transpose()?
                .map(str::as_bytes)
                .unwrap_or(DEFAULT_NAME);
            if name.len() > 64 {
                return Err("input budget exceeded".into());
            }
            let mut host = Stdio::default();
            let mut io = ShapeFileIo::open(&mut host, b"trace", IoMode::WRITE)?;
            if let Some(group) = v.get("group") {
                let group = string(group)?.as_bytes();
                if group.len() > 64 {
                    return Err("input budget exceeded".into());
                }
                io.begin_group(&mut host, group);
            }
            io.write_reference(&mut host, &shape, name)?;
            let state = json!({"group_active":io.group_active(),"mode":io.mode().value()});
            io.destroy(&mut host);
            Ok(json!({"bytes":host.bytes,"state":state}))
        }
        "vertices" => vertices(v),
        _ => Err("unknown operation".into()),
    }
}

pub fn dispatch(line: &str) -> Value {
    let invalid = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let r = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return invalid(
                Value::Null,
                Value::Null,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    let unit = r
        .get("unit")
        .filter(|x| x.is_string())
        .cloned()
        .unwrap_or(Value::Null);
    let case = r
        .get("case")
        .filter(|x| x.is_string())
        .cloned()
        .unwrap_or(Value::Null);
    if keys(&r, &["unit", "case", "input"], &[]).is_err()
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !r["input"].is_object()
    {
        return invalid(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return invalid(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&r["input"]) {
        Ok(result) => json!({"unit":unit,"case":case,"result":result}),
        Err(Error::Invalid(s)) => invalid(unit, case, "invalid_input", &s),
        Err(Error::Unported {
            upstream,
            unit: owner,
        }) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","upstream":upstream,"unit":owner}})
        }
    }
}
