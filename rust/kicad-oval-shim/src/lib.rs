// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::math_util::{LogEvent, RecordingLog};
use kicad_math::oval_source as oval;
use kicad_math::shape::{Shape, ShapeError, ShapeLineChainBase, ShapeResult};
use kicad_math::shape_segment::ShapeSegment;
use kicad_math::{Vector2, Vector2I};
use serde_json::{json, Value};
pub const UNIT: &str = oval::UNIT;
const UNDEFINED: &str = "undefined oval operation";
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

fn backend(_: &mut dyn FnMut() -> ShapeResult<ShapeSegment>) -> ShapeResult<Box<dyn Shape>> {
    // The borrowed helper input never clones; allocation effects are outside this fixture.
    Err(ShapeError::Allocation)
}
fn integer(v: &Value) -> R<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or("integer out of range".into())
}
fn run(v: &Value) -> R<Value> {
    let op = v
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected string: op")?;
    match op {
        "key_points" => keys(v, &["op", "a", "b", "width", "flags"], &["diagnostic_host"])?,
        "chain" => keys(v, &["op", "a", "b", "width"], &[])?,
        _ => return Err("unknown operation".into()),
    }
    let a = point(&v["a"])?;
    let b = point(&v["b"])?;
    let width = integer(&v["width"])?;
    let shape = ShapeSegment::from_points(a, b, width, backend);
    if op == "chain" {
        let chain = oval::convert_to_chain(&shape)?;
        let bbox = chain
            .get_cached_bbox()
            .map(|b| json!({"pos":[b.position().x,b.position().y],"size":[b.size().x,b.size().y]}));
        return Ok(
            json!({"points":chain.cpoints().iter().map(|p|[p.x,p.y]).collect::<Vec<_>>(),
          "shapes":chain.cshapes(),"arcs":chain.carcs().iter().map(|a|json!({"start":[a.get_p0().x,a.get_p0().y],"mid":[a.get_arc_mid().x,a.get_arc_mid().y],"end":[a.get_p1().x,a.get_p1().y],"width":a.get_width()})).collect::<Vec<_>>(),
          "closed":chain.is_closed(),"width":chain.width(),"cached_bbox":bbox}),
        );
    }
    let flags = v["flags"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or("flags outside uint32")?;
    let diagnostic = match v.get("diagnostic_host") {
        None => false,
        Some(Value::Bool(b)) => *b,
        _ => return Err("expected bool: diagnostic_host".into()),
    };
    let mut events = Vec::new();
    let points = if diagnostic {
        let log = RecordingLog::default();
        let points = oval::get_oval_key_points_with(&shape, flags, &log)?;
        events = log.events();
        points
    } else {
        oval::get_oval_key_points(&shape, flags)?
    };
    let mut result = json!({"points":points.iter().map(|p|json!({"point":[p.point.x,p.point.y],"types":p.types})).collect::<Vec<_>>()});
    if !events.is_empty() {
        result["kimath_log"]=json!(events.iter().filter_map(|e|match e { LogEvent::Assert(c)=>Some(json!({"call":"wxOnAssert","line":c.line,"function":c.function,"condition":c.condition,"message":c.message})),_=>None }).collect::<Vec<_>>());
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
