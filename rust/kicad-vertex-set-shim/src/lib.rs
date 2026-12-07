// SPDX-License-Identifier: GPL-3.0-or-later
//! Request-owned canonical vertex graphs, with source operations and identity snapshots.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::box2::Box2I;
use kicad_math::shape_line_chain::{ShapeLineChain, SHAPES_ARE_PT};
use kicad_math::vertex_set::{ReflexEntry, Vertex, VertexArena, VertexError, VertexId, VertexSet};
use kicad_math::{Vector2, Vector2I};
use serde_json::{json, Value};
pub const UNIT: &str = "libs.kimath.src.geometry.vertex_set.application.pure.p001";
const DOMAIN: &str = "undefined vertex source operation";
enum Error {
    Invalid(String),
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}
impl From<&str> for Error {
    fn from(s: &str) -> Self {
        Self::Invalid(s.into())
    }
}
impl From<VertexError> for Error {
    fn from(e: VertexError) -> Self {
        match e {
            VertexError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            VertexError::NonTerminating => "nonterminating vertex traversal".into(),
            VertexError::Allocation => "allocation failed".into(),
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

fn parent(v: &Value, n: usize) -> R<usize> {
    let i = usize::try_from(int(v)?).map_err(|_| Error::from("invalid parent"))?;
    if i >= n {
        return Err("invalid parent".into());
    }
    Ok(i)
}
fn uint(v: &Value) -> R<u32> {
    v.as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("invalid z".into())
}
fn user(v: Option<&Value>) -> R<Option<u64>> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(v) => Ok(Some(v.as_u64().ok_or("invalid user token")?)),
    }
}
fn bbox(v: &Value) -> R<Box2I> {
    if v.is_null() {
        return Ok(Box2I::default());
    }
    let rows = arr(v, 4)?;
    if rows.len() != 4 {
        return Err("expected box".into());
    }
    let mut b = Box2I::default();
    b.set_origin(Vector2::new(int(&rows[0])?, int(&rows[1])?));
    let size = |v: &Value| -> R<i64> { v.as_i64().ok_or("box size out of range".into()) };
    b.set_size(Vector2::new(size(&rows[2])?, size(&rows[3])?));
    Ok(b)
}
fn box_state(b: Box2I) -> Value {
    json!({"origin":[b.x(),b.y()],"size":[b.width(),b.height()],"valid":b.is_valid()})
}
fn snapshot(a: &VertexArena) -> Value {
    json!({"vertices":vertex_state(a),"parents":a.parent_sets().iter().map(|p|json!({
 "bbox":box_state(p.bbox),"simplification":p.simplification_level,
 "owned":p.vertices.iter().map(|id|id.0).collect::<Vec<_>>(),"valid":p.reflex_index_valid,
 "index":p.reflex_index.iter().map(|e|json!({"z":e.z,"x":bits(e.x),"y":bits(e.y),"v":e.vertex.0})).collect::<Vec<_>>()
 })).collect::<Vec<_>>()})
}
fn required(v: &Value) -> R<VertexId> {
    id(v)?.ok_or(DOMAIN.into())
}
fn run(v: &Value) -> R<Value> {
    keys(v, &["parents", "vertices", "steps"], &[])?;
    let mut a = VertexArena::new();
    let parents = arr(&v["parents"], 4)?;
    for p in parents {
        keys(p, &["level", "bbox"], &["valid", "index"])?;
        let mut set = VertexSet::new(int(&p["level"])?);
        set.set_bounding_box(bbox(&p["bbox"])?);
        a.add_parent(set)?;
    }
    for row in arr(&v["vertices"], 128)? {
        keys(
            row,
            &["i", "x", "y"],
            &[
                "parent", "user", "prev", "next", "z", "prev_z", "next_z", "blocker", "reflex",
            ],
        )?;
        let par = match row.get("parent") {
            None | Some(Value::Null) => None,
            Some(p) => Some(parent(p, parents.len())?),
        };
        let mut vert = Vertex::new(
            int(&row["i"])?,
            float(&row["x"])?,
            float(&row["y"])?,
            par,
            user(row.get("user"))?,
        );
        for (name, dst) in [
            ("prev", &mut vert.prev),
            ("next", &mut vert.next),
            ("prev_z", &mut vert.prev_z),
            ("next_z", &mut vert.next_z),
            ("blocker", &mut vert.ear_blocker),
        ] {
            if let Some(v) = row.get(name) {
                *dst = id(v)?;
            }
        }
        if let Some(z) = row.get("z") {
            vert.z = uint(z)?;
        }
        if let Some(r) = row.get("reflex") {
            vert.in_reflex_index = boolean(r)?;
        }
        a.allocate(vert)?;
    }
    for vert in a.vertices() {
        for i in [
            vert.prev,
            vert.next,
            vert.prev_z,
            vert.next_z,
            vert.ear_blocker,
        ]
        .into_iter()
        .flatten()
        {
            a.get(i)?;
        }
    }
    for (i, p) in parents.iter().enumerate() {
        let mut entries = Vec::new();
        if let Some(rows) = p.get("index") {
            for e in arr(rows, 128)? {
                keys(e, &["z", "x", "y", "v"], &[])?;
                let id = required(&e["v"])?;
                a.get(id)?;
                entries.push(ReflexEntry {
                    z: uint(&e["z"])?,
                    x: float(&e["x"])?,
                    y: float(&e["y"])?,
                    vertex: id,
                });
            }
        }
        a.set_reflex_fixture(
            i,
            entries,
            p.get("valid").map(boolean).transpose()?.unwrap_or(false),
        )?;
    }
    let mut results = Vec::new();
    for s in arr(&v["steps"], 64)? {
        let op = string(s.get("op").ok_or("unexpected or missing field")?)?;
        let p = |a: &VertexArena| -> R<usize> {
            parent(
                s.get("parent").unwrap_or(&Value::from(0)),
                a.parent_sets().len(),
            )
        };
        let mut answer = Value::Null;
        match op {
            "bbox" => {
                keys(s, &["op", "box"], &["parent"])?;
                a.set_bounding_box(p(&a)?, bbox(&s["box"])?)?;
            }
            "z_order" => {
                keys(s, &["op", "x", "y"], &["parent"])?;
                answer = json!(a
                    .parent_set(p(&a)?)?
                    .z_order(float(&s["x"])?, float(&s["y"])?)?);
            }
            "insert" => {
                keys(s, &["op", "i", "point", "last"], &["parent", "user"])?;
                answer = id_value(Some(a.insert_vertex(
                    p(&a)?,
                    int(&s["i"])?,
                    point(&s["point"])?,
                    id(&s["last"])?,
                    user(s.get("user"))?,
                )?));
            }
            "create" => {
                keys(s, &["op", "points", "tail"], &["parent", "user"])?;
                let points = arr(&s["points"], 64)?
                    .iter()
                    .map(point)
                    .collect::<R<Vec<_>>>()?;
                let shapes = vec![SHAPES_ARE_PT; points.len()];
                let c = ShapeLineChain::from_members(
                    points,
                    shapes,
                    vec![],
                    false,
                    0,
                    Box2I::default(),
                );
                answer =
                    id_value(a.create_list(p(&a)?, &c, id(&s["tail"])?, user(s.get("user"))?)?);
            }
            "split" => {
                keys(s, &["op", "a", "b"], &[])?;
                answer = id_value(Some(a.split_vertex(required(&s["a"])?, id(&s["b"])?)?));
            }
            "update_order" => {
                keys(s, &["op", "v"], &[])?;
                a.update_order(required(&s["v"])?)?;
            }
            "area" => {
                keys(s, &["op", "a", "b", "c"], &["parent"])?;
                answer = bits(a.triangle_area(
                    p(&a)?,
                    required(&s["a"])?,
                    required(&s["b"])?,
                    required(&s["c"])?,
                )?);
            }
            "build_reflex" => {
                keys(s, &["op", "v"], &["parent"])?;
                a.build_reflex_index(p(&a)?, required(&s["v"])?)?;
            }
            "same" => {
                keys(s, &["op", "a", "b"], &["parent"])?;
                p(&a)?;
                let (x, y) = (id(&s["a"])?, id(&s["b"])?);
                // Non-null fixture tokens must name an actual native object,
                // even when the member's null short circuit avoids its fields.
                for id in [x, y].into_iter().flatten() {
                    a.get(id)?;
                }
                answer = json!(a.same_point(x, y)?);
            }
            "next" | "prev" => {
                keys(s, &["op", "v"], &["parent"])?;
                let i = required(&s["v"])?;
                answer = id_value(if op == "next" {
                    a.next_outline_vertex(p(&a)?, i)?
                } else {
                    a.prev_outline_vertex(p(&a)?, i)?
                });
            }
            "locally_inside" | "middle_inside" => {
                keys(s, &["op", "a", "b"], &["parent"])?;
                let x = required(&s["a"])?;
                let y = required(&s["b"])?;
                answer = json!(if op == "locally_inside" {
                    a.locally_inside(p(&a)?, x, y)?
                } else {
                    a.middle_inside(p(&a)?, x, y)?
                });
            }
            "is_ear" => {
                keys(s, &["op", "v"], &["matching"])?;
                answer = json!(a.is_ear(
                    required(&s["v"])?,
                    s.get("matching").map(boolean).transpose()?.unwrap_or(false)
                )?);
            }
            "remove" | "update_list" | "z_sort" => {
                keys(s, &["op", "v"], &[])?;
                let i = required(&s["v"])?;
                match op {
                    "remove" => a.remove(i)?,
                    "update_list" => a.update_list(i)?,
                    _ => a.z_sort(i)?,
                }
            }
            _ => return Err("unknown vertex action".into()),
        }
        results.push(json!({"answer":answer,"state":snapshot(&a)}));
    }
    Ok(json!({"steps":results,"state":snapshot(&a)}))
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
