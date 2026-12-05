// SPDX-License-Identifier: GPL-3.0-or-later
//! Host JSONL adapter for the pinned p006 shape headers. Host fixed-size allocation is
//! intentionally here, outside the portable implementation. All constructor backends reserve
//! the boxed slot before invoking the supplied constructor, and drop it on construction error.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::eda_angle::EdaAngle;
use kicad_math::seg::Seg;
use kicad_math::shape::{Shape, ShapeError, ShapeLineChainBase, ShapeResult};
use kicad_math::shape_header_alloc::ShapeAllocator;
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::shape_line_chain_source::WxAssert;
use kicad_math::shape_line_chain_source_p001::SlcHost;
use kicad_math::shape_rect::{ShapeRect, UNIT};
use kicad_math::shape_segment::ShapeSegment;
use kicad_math::shape_simple::ShapeSimple;
use kicad_math::{Box2I, Vector2I};
use serde_json::{json, Value};

const UNDEFINED: &str = "undefined p006 operation";
enum Error {
    Invalid(String),
    Shape(ShapeError),
}
impl From<&str> for Error {
    fn from(s: &str) -> Self {
        Self::Invalid(s.into())
    }
}
impl From<String> for Error {
    fn from(s: String) -> Self {
        Self::Invalid(s)
    }
}
impl From<ShapeError> for Error {
    fn from(e: ShapeError) -> Self {
        Self::Shape(e)
    }
}
type R<T> = Result<T, Error>;

/// The harness budget/failure backend is genuinely unable to allocate any object. It must
/// never execute the constructor. It is selected explicitly by the request, not inferred OOM.
fn no_allocation<T>(_: &mut dyn FnMut() -> ShapeResult<T>) -> ShapeResult<Box<dyn Shape>> {
    Err(ShapeError::Allocation)
}
fn rect_alloc(
    construct: &mut dyn FnMut() -> ShapeResult<ShapeRect>,
) -> ShapeResult<Box<dyn Shape>> {
    let mut slot = Box::new(ShapeRect::new(rect_alloc));
    *slot = construct()?;
    Ok(slot)
}
fn segment_alloc(
    construct: &mut dyn FnMut() -> ShapeResult<ShapeSegment>,
) -> ShapeResult<Box<dyn Shape>> {
    let mut slot = Box::new(ShapeSegment::new(segment_alloc));
    *slot = construct()?;
    Ok(slot)
}
fn simple_alloc(
    construct: &mut dyn FnMut() -> ShapeResult<ShapeSimple>,
) -> ShapeResult<Box<dyn Shape>> {
    let mut slot = Box::new(ShapeSimple::new(simple_alloc)?);
    *slot = construct()?;
    Ok(slot)
}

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
fn text<'a>(v: &'a Value, name: &str) -> R<&'a str> {
    v.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("expected string: {name}").into())
}
fn iv(v: &Value) -> R<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
}
fn int(v: &Value, name: &str) -> R<i32> {
    iv(v.get(name).ok_or("unexpected or missing field")?)
}
fn opt_int(v: &Value, name: &str, default: i32) -> R<i32> {
    v.get(name).map_or(Ok(default), iv)
}
fn boolean(v: &Value, name: &str, default: bool) -> R<bool> {
    v.get(name).map_or(Ok(default), |v| {
        v.as_bool()
            .ok_or_else(|| format!("expected bool: {name}").into())
    })
}
fn pv(v: &Value) -> R<Vector2I> {
    match v.as_array().map(Vec::as_slice) {
        Some([x, y]) => Ok(Vector2I::new(iv(x)?, iv(y)?)),
        _ => Err("expected point".into()),
    }
}
fn point(v: &Value, name: &str) -> R<Vector2I> {
    pv(v.get(name).ok_or("unexpected or missing field")?)
}
fn seg(v: &Value) -> R<Seg> {
    keys(v, &["a", "b"], &["index"])?;
    Ok(Seg::with_index(
        point(v, "a")?,
        point(v, "b")?,
        opt_int(v, "index", -1)?,
    ))
}
fn angle(v: &Value) -> R<EdaAngle> {
    let s = text(v, "angle")?;
    if s.len() != 16 || !s.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f')) {
        return Err("invalid hex: angle".into());
    }
    let bits = u64::from_str_radix(s, 16).map_err(|_| "invalid hex: angle")?;
    Ok(EdaAngle::degrees(f64::from_bits(bits)))
}
fn pt(v: Vector2I) -> Value {
    json!([v.x, v.y])
}
fn sj(s: &Seg) -> Value {
    json!({"a":pt(s.a),"b":pt(s.b),"index":s.index()})
}
fn bj(b: Box2I) -> Value {
    json!({"pos":pt(b.position()),"size":[b.size().x,b.size().y]})
}

struct Host;
impl SlcHost for Host {
    fn log(&self) -> &dyn kicad_math::math_util::KimathLog {
        &kicad_math::math_util::PINNED_LOG
    }
    fn on_assert(&mut self, _: &WxAssert) -> ShapeResult<()> {
        Ok(())
    }
}

fn chain(v: &Value) -> R<ShapeLineChain> {
    keys(
        v,
        &["points"],
        &["closed", "width", "arc_fixture", "arc_state_fixture"],
    )?;
    let ps = v["points"].as_array().ok_or("expected points array")?;
    if ps.len() > 256 {
        return Err("harness allocation budget exceeded".into());
    }
    let mut c = if boolean(v, "arc_fixture", false)? {
        if !ps.is_empty() {
            return Err("arc fixture requires empty points".into());
        }
        let arc = kicad_math::shape_arc::ShapeArc::from_three_points(
            Vector2I::new(0, 0),
            Vector2I::new(10, 10),
            Vector2I::new(20, 0),
            7,
        )?;
        ShapeLineChain::from_arc_with(&arc, false, Some(10), &mut Host)?
    } else {
        ShapeLineChain::new()
    };
    for p in ps {
        c.append(pv(p)?, true)?;
    }
    if boolean(v, "arc_state_fixture", false)? {
        if !ps.is_empty() || boolean(v, "arc_fixture", false)? {
            return Err("arc fixture requires empty points".into());
        }
        let arc = kicad_math::shape_arc::ShapeArc::from_three_points(
            Vector2I::new(0, 0),
            Vector2I::new(10, 10),
            Vector2I::new(20, 0),
            7,
        )?;
        c = ShapeLineChain::from_members(
            vec![
                Vector2I::new(0, 0),
                Vector2I::new(10, 10),
                Vector2I::new(20, 0),
            ],
            vec![(0, -1), (0, -1), (-1, -1)],
            vec![arc],
            false,
            0,
            Box2I::new(Vector2I::new(0, 0), kicad_math::Vector2::new(20, 10))
                .map_err(ShapeError::from)?,
        );
    }
    c.set_width(opt_int(v, "width", 0)?);
    c.set_closed_with(boolean(v, "closed", false)?, &mut Host)?;
    Ok(c)
}

enum Built {
    Rect(ShapeRect),
    Segment(ShapeSegment),
    Simple(ShapeSimple),
}
impl Built {
    fn shape(&self) -> &dyn Shape {
        match self {
            Self::Rect(r) => r,
            Self::Segment(s) => s,
            Self::Simple(s) => s,
        }
    }
    fn shape_mut(&mut self) -> &mut dyn Shape {
        match self {
            Self::Rect(r) => r,
            Self::Segment(s) => s,
            Self::Simple(s) => s,
        }
    }
}
fn build(v: &Value, depth: usize) -> R<Built> {
    if depth > 8 {
        return Err("harness constructor nesting budget exceeded".into());
    }
    let kind = text(v, "kind")?;
    let ctor = text(v, "ctor")?;
    let fail = boolean(v, "allocation_failure", false)?;
    let result = match kind {
        "rect" => {
            let alloc: ShapeAllocator<ShapeRect> = if fail { no_allocation } else { rect_alloc };
            let r = match ctor {
                "default" => {
                    keys(v, &["kind", "ctor"], &["allocation_failure"])?;
                    ShapeRect::new(alloc)
                }
                "size" | "coords" => {
                    keys(
                        v,
                        &["kind", "ctor", "position", "size"],
                        &["allocation_failure"],
                    )?;
                    let p = point(v, "position")?;
                    let s = point(v, "size")?;
                    if ctor == "coords" {
                        ShapeRect::from_coords(p.x, p.y, s.x, s.y, alloc)
                    } else {
                        ShapeRect::with_size(p, s.x, s.y, alloc)
                    }
                }
                "corners" => {
                    keys(v, &["kind", "ctor", "a", "b"], &["allocation_failure"])?;
                    ShapeRect::by_corners(point(v, "a")?, point(v, "b")?, alloc)?
                }
                "box" => {
                    keys(
                        v,
                        &["kind", "ctor", "position", "size"],
                        &["allocation_failure"],
                    )?;
                    let size = v["size"]
                        .as_array()
                        .filter(|a| a.len() == 2)
                        .ok_or("expected point")?;
                    let n = |i: usize| {
                        size.get(i)
                            .and_then(Value::as_i64)
                            .ok_or("integer out of range")
                    };
                    let b = Box2I::new(
                        point(v, "position")?,
                        kicad_math::Vector2::new(n(0)?, n(1)?),
                    )
                    .map_err(ShapeError::from)?;
                    ShapeRect::from_box(&b, alloc)
                }
                "copy" => {
                    keys(v, &["kind", "ctor", "source"], &["allocation_failure"])?;
                    let source = build(&v["source"], depth + 1)?;
                    ShapeRect::copy_of(
                        source
                            .shape()
                            .as_any()
                            .downcast_ref()
                            .ok_or("wrong source type")?,
                    )
                }
                _ => return Err("unknown constructor".into()),
            };
            Built::Rect(r)
        }
        "segment" => {
            let alloc: ShapeAllocator<ShapeSegment> =
                if fail { no_allocation } else { segment_alloc };
            let s = match ctor {
                "default" => {
                    keys(v, &["kind", "ctor"], &["allocation_failure"])?;
                    ShapeSegment::new(alloc)
                }
                "points" => {
                    keys(
                        v,
                        &["kind", "ctor", "a", "b"],
                        &["width", "allocation_failure"],
                    )?;
                    ShapeSegment::from_points(
                        point(v, "a")?,
                        point(v, "b")?,
                        opt_int(v, "width", 0)?,
                        alloc,
                    )
                }
                "seg" => {
                    keys(
                        v,
                        &["kind", "ctor", "seg"],
                        &["width", "allocation_failure"],
                    )?;
                    ShapeSegment::from_seg(&seg(&v["seg"])?, opt_int(v, "width", 0)?, alloc)
                }
                _ => return Err("unknown constructor".into()),
            };
            Built::Segment(s)
        }
        "simple" => {
            let alloc: ShapeAllocator<ShapeSimple> =
                if fail { no_allocation } else { simple_alloc };
            let s = match ctor {
                "default" => {
                    keys(v, &["kind", "ctor"], &["allocation_failure"])?;
                    ShapeSimple::new(alloc)?
                }
                "chain" => {
                    keys(v, &["kind", "ctor", "chain"], &["allocation_failure"])?;
                    ShapeSimple::from_chain_with(&chain(&v["chain"])?, alloc, &mut Host)?
                }
                "copy" => {
                    keys(v, &["kind", "ctor", "source"], &["allocation_failure"])?;
                    let source = build(&v["source"], depth + 1)?;
                    ShapeSimple::copy_of(
                        source
                            .shape()
                            .as_any()
                            .downcast_ref()
                            .ok_or("wrong source type")?,
                    )?
                }
                _ => return Err("unknown constructor".into()),
            };
            Built::Simple(s)
        }
        _ => return Err("unknown shape".into()),
    };
    Ok(result)
}

fn state(s: &dyn Shape) -> R<Value> {
    let common = json!({"type":s.shape_type().value(),"name":s.type_name(),"solid":s.is_solid()?,
        "width":s.get_width(),"start":pt(s.get_start()),"end":pt(s.get_end())});
    let data = if let Some(r) = s.as_any().downcast_ref::<ShapeRect>() {
        json!({"position":pt(*r.get_position()),"size":pt(r.get_size()),"height":r.get_height(),"radius":r.get_radius(),
            "major":r.major_dimension(),"minor":r.minor_dimension()})
    } else if let Some(s) = s.as_any().downcast_ref::<ShapeSegment>() {
        sj(s.get_seg())
    } else if let Some(s) = s.as_any().downcast_ref::<ShapeSimple>() {
        let c = s.vertices();
        json!({"points":c.cpoints().iter().copied().map(pt).collect::<Vec<_>>(),"inner_closed":c.is_closed(),
            "inner_width":c.width(),"arcs":c.carcs().iter().map(|a|json!({"start":pt(a.get_p0()),"mid":pt(a.get_arc_mid()),"end":pt(a.get_p1()),"width":a.get_width()})).collect::<Vec<_>>(),"shapes":c.cshapes(),"point_count":s.point_count(),"get_point_count":s.get_point_count(),
            "segment_count":s.get_segment_count(),"closed":s.is_closed(),"cache":bj(*c.get_cached_bbox().ok_or("missing cache")?)})
    } else {
        return Err("unknown shape".into());
    };
    Ok(json!({"common":common,"data":data}))
}

fn call(s: &mut Built, v: &Value) -> R<Value> {
    let name = text(v, "call")?;
    match name {
        "arc_rect_fixture" => {
            keys(v, &["call"], &[])?;
            let mut rect = ShapeRect::with_size(Vector2I::new(10, 20), 30, 40, rect_alloc);
            rect.move_by(Vector2I::new(3, -7))?;
            rect.rotate(EdaAngle::degrees(90.0), Vector2I::new(5, 2))?;
            let arc = kicad_math::shape_arc::ShapeArc::new();
            let mut a = Vector2I::new(11, 12);
            let mut b = Vector2I::new(13, 14);
            let mut distance = 99;
            let hit = arc.nearest_points_rect(&rect, &mut a, &mut b, &mut distance)?;
            rect.move_by(Vector2I::new(1, 2))?;
            return Ok(
                json!({"hit":hit,"a":pt(a),"b":pt(b),"distance":distance,"rect":state(&rect)?}),
            );
        }
        "state" => {
            keys(v, &["call"], &[])?;
            return state(s.shape());
        }
        "clone" | "clone_mutate" | "clone_failure" => {
            if name == "clone_mutate" {
                keys(v, &["call", "vector"], &[])?;
            } else {
                keys(v, &["call"], &[])?;
            }
            let before = state(s.shape())?;
            let cloned = s.shape().clone_shape();
            if name == "clone_failure" {
                return match cloned {
                    Err(ShapeError::Allocation) => {
                        Ok(json!({"allocation_failed":true,"source":state(s.shape())?}))
                    }
                    Err(e) => Err(e.into()),
                    Ok(_) => Err("allocation unexpectedly succeeded".into()),
                };
            }
            let mut copy = cloned?.ok_or("null clone")?;
            if name == "clone_mutate" {
                copy.move_by(point(v, "vector")?)?;
            }
            let out = json!({"copy":state(copy.as_ref())?,"source":before,"distinct":!core::ptr::eq(s.shape(),copy.as_ref())});

            return Ok(out);
        }
        "bbox" => {
            keys(v, &["call"], &["clearance"])?;
            return Ok(bj(s.shape().bbox(opt_int(v, "clearance", 0)?)?));
        }
        "move" => {
            keys(v, &["call", "vector"], &[])?;
            s.shape_mut().move_by(point(v, "vector")?)?;
            return Ok(Value::Null);
        }
        "rotate" => {
            keys(v, &["call", "angle"], &["center"])?;
            let center = v.get("center").map(pv).transpose()?.unwrap_or_default();
            s.shape_mut().rotate(angle(v)?, center)?;
            return Ok(Value::Null);
        }
        "set_width" => {
            keys(v, &["call", "width"], &[])?;
            s.shape_mut().set_width(int(v, "width")?);
            return Ok(Value::Null);
        }
        "collide_empty" | "collide_empty_mtv" => {
            keys(v, &["call"], &["clearance", "actual", "location"])?;
            let other = kicad_math::shape_compound::ShapeCompound::new();
            let mut actual = opt_int(v, "actual", 0)?;
            let mut location = v.get("location").map(pv).transpose()?.unwrap_or_default();
            let hit = if name == "collide_empty_mtv" {
                s.shape().collide_shape_mtv(
                    &other,
                    opt_int(v, "clearance", 0)?,
                    v.get("location").map(|_| &mut location),
                )?
            } else {
                s.shape().collide_shape(
                    &other,
                    opt_int(v, "clearance", 0)?,
                    v.get("actual").map(|_| &mut actual),
                    v.get("location").map(|_| &mut location),
                )?
            };
            return Ok(
                json!({"hit":hit,"actual":v.get("actual").map(|_|actual),"location":v.get("location").map(|_|pt(location))}),
            );
        }
        "collide_point" | "collide_seg" => {
            if matches!(s, Built::Rect(_)) {
                return Err("unknown call".into());
            }
            let field = if name == "collide_point" {
                "point"
            } else {
                "seg"
            };
            keys(v, &["call", field], &["clearance", "actual", "location"])?;
            let mut a = opt_int(v, "actual", 0)?;
            let mut p = v.get("location").map(pv).transpose()?.unwrap_or_default();
            let ap = v.get("actual").map(|_| &mut a);
            let pp = v.get("location").map(|_| &mut p);
            let hit = if name == "collide_point" {
                s.shape()
                    .collide_point(point(v, field)?, opt_int(v, "clearance", 0)?, ap, pp)?
            } else {
                s.shape()
                    .collide_seg(&seg(&v[field])?, opt_int(v, "clearance", 0)?, ap, pp)?
            };
            return Ok(
                json!({"hit":hit,"actual":v.get("actual").map(|_|a),"location":v.get("location").map(|_|pt(p))}),
            );
        }
        _ => {}
    }
    if let Some(r) = s.shape().as_any().downcast_ref::<ShapeRect>() {
        match name {
            "diagonal" => {
                keys(v, &["call"], &[])?;
                return Ok(json!(r.diagonal()?));
            }
            "inflate" => {
                keys(v, &["call", "offset"], &[])?;
                *s = Built::Rect(r.get_inflated(int(v, "offset")?)?);
                return Ok(Value::Null);
            }
            _ => {}
        }
    }
    // Concrete-only mutations access the enum-owned object in place, preserving member
    // lifetime and partial mutation order without adding copy constructors.
    if let Built::Rect(r) = s {
        if name == "set_radius" {
            keys(v, &["call", "radius"], &[])?;
            r.set_radius(int(v, "radius")?);
            return Ok(Value::Null);
        }
    }
    if let Built::Segment(g) = s {
        match name {
            "center" => {
                keys(v, &["call"], &[])?;
                return Ok(pt(g.get_center()?));
            }
            "angle" => {
                keys(v, &["call"], &[])?;
                return Ok(json!(format!(
                    "{:016x}",
                    g.get_angle()?.as_degrees().to_bits()
                )));
            }
            "length" => {
                keys(v, &["call"], &[])?;
                return Ok(json!(g.get_total_length()?));
            }
            "set_seg" => {
                keys(v, &["call", "seg"], &[])?;
                g.set_seg(&seg(&v["seg"])?);
                return Ok(Value::Null);
            }
            _ => {}
        }
    }
    if let Built::Simple(p) = s {
        match name {
            "point" | "dpoint" | "segment" => {
                keys(v, &["call", "index"], &[])?;
                let index = int(v, "index")?;
                return Ok(match name {
                    "point" => {
                        let a = p.cpoint(index)?;
                        let b = p.vertices().cpoints().iter().find(|q| core::ptr::eq(*q, a));
                        json!({"point":pt(*a),"same_reference":b.is_some(),"virtual":pt(p.get_point(index)?)})
                    }
                    "dpoint" => {
                        let a = p.cdpoint(index)?;
                        json!([
                            format!("{:016x}", a.x.to_bits()),
                            format!("{:016x}", a.y.to_bits())
                        ])
                    }
                    _ => sj(&p.get_segment_with(index, &mut Host)?),
                });
            }
            "append" | "append_xy" | "clear" => {
                if name == "clear" {
                    keys(v, &["call"], &[])?;
                } else {
                    keys(v, &["call", "point"], &[])?;
                }
                if name == "clear" {
                    p.clear();
                } else {
                    let q = point(v, "point")?;
                    if name == "append" {
                        p.append(q)?;
                    } else {
                        p.append_xy(q.x, q.y)?;
                    }
                }
                return Ok(Value::Null);
            }
            _ => {}
        }
    }
    Err("unknown call".into())
}
fn run(v: &Value) -> R<Value> {
    keys(v, &["shape", "calls"], &[])?;
    let calls = v["calls"].as_array().ok_or("expected calls array")?;
    if calls.len() > 256 {
        return Err("harness call budget exceeded".into());
    }
    let mut shape = build(&v["shape"], 0)?;
    let mut replies = Vec::new();
    for c in calls {
        replies.push(call(&mut shape, c)?);
    }
    Ok(json!({"replies":replies,"state":state(shape.shape())?}))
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
        Err(Error::Shape(ShapeError::Allocation)) => {
            failure(unit, case, "resource_error", "allocation failed")
        }
        Err(Error::Shape(ShapeError::Undefined)) => failure(unit, case, "invalid_input", UNDEFINED),
        Err(Error::Invalid(message)) => failure(unit, case, "invalid_input", &message),
        Err(Error::Shape(ShapeError::Unported {
            upstream,
            unit: owner,
        })) => {
            json!({"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream},"unit":unit})
        }
    }
}

#[cfg(test)]
mod tests;
