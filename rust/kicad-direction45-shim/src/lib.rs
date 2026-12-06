// SPDX-License-Identifier: GPL-3.0-or-later
//! Native/wasm protocol for genuine DIRECTION_45::BuildInitialTrace comparisons.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::direction45::Direction45;
use kicad_math::math_util::{KimathLog, LogEvent, RecordingLog};
use kicad_math::shape::{Shape, ShapeError, ShapeLineChainBase};
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::shape_line_chain_source::WxAssert;
use kicad_math::shape_line_chain_source_p001::SlcHost;
use kicad_math::{Vector2, Vector2I};
use serde_json::{json, Value};
pub const UNIT: &str = "libs.kimath.src.geometry.direction_45.application.ui.p001";
enum Error {
    Invalid(String),
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}
impl From<&str> for Error {
    fn from(e: &str) -> Self {
        Self::Invalid(e.into())
    }
}
impl From<ShapeError> for Error {
    fn from(e: ShapeError) -> Self {
        match e {
            ShapeError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            ShapeError::Allocation => Self::Invalid("allocation failed".into()),
            ShapeError::Undefined => Self::Invalid("undefined initial trace operation".into()),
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
        .and_then(|i| i32::try_from(i).ok())
        .ok_or("integer out of range".into())
}
fn point(v: &Value) -> R<Vector2I> {
    let a = v
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("expected point")?;
    Ok(Vector2::new(integer(&a[0])?, integer(&a[1])?))
}
fn boolean(v: &Value, k: &str) -> R<bool> {
    match v.get(k) {
        None => Ok(false),
        Some(v) => v
            .as_bool()
            .ok_or(Error::Invalid(format!("expected bool: {k}"))),
    }
}
fn pt(p: Vector2I) -> Value {
    json!([p.x, p.y])
}
fn state(c: &ShapeLineChain) -> Value {
    let bbox = c
        .get_cached_bbox()
        .map(|b| json!({"pos":pt(b.position()),"size":[b.size().x,b.size().y]}));
    let arcs:Vec<_>=c.carcs().iter().map(|a|json!({"start":pt(a.get_p0()),"mid":pt(a.get_arc_mid()),"end":pt(a.get_p1()),"width":Shape::get_width(a),"center":pt(a.get_center()),"radius":format!("{:016x}",a.get_radius().to_bits())})).collect();
    json!({"points":c.cpoints().iter().map(|p|pt(*p)).collect::<Vec<_>>(),"shapes":c.cshapes().iter().map(|(a,b)|json!([a,b])).collect::<Vec<_>>(),"arcs":arcs,"closed":c.is_closed(),"width":c.width(),"cached_bbox":bbox})
}
struct DiagnosticHost<'a> {
    log: &'a RecordingLog,
}
impl SlcHost for DiagnosticHost<'_> {
    fn log(&self) -> &dyn KimathLog {
        self.log
    }
    fn on_assert(&mut self, c: &WxAssert) -> Result<(), ShapeError> {
        kicad_math::shape_line_chain_source_p001::deferred_assert(c)
    }
}
fn run(v: &Value) -> R<Value> {
    keys(
        v,
        &["p0", "p1"],
        &["direction", "start_diagonal", "mode", "diagnostic_host"],
    )?;
    let p0 = point(&v["p0"])?;
    let p1 = point(&v["p1"])?;
    let direction = v.get("direction").map(integer).transpose()?.unwrap_or(-1);
    let start = boolean(v, "start_diagonal")?;
    let mode = v.get("mode").map(integer).transpose()?.unwrap_or(0);
    let diagnostic = boolean(v, "diagnostic_host")?;
    let d = Direction45::new(direction);
    if !diagnostic {
        return Ok(state(&d.build_initial_trace_raw(p0, p1, start, mode)?));
    }
    let log = RecordingLog::default();
    let mut host = DiagnosticHost { log: &log };
    let c = d.build_initial_trace_with(p0, p1, start, mode, &log, &mut host)?;
    let mut result = state(&c);
    let events:Vec<_>=log.events().into_iter().filter_map(|e|match e{LogEvent::Assert(c)=>Some(json!({"call":"wxOnAssert","line":c.line,"function":c.function,"condition":c.condition,"message":c.message})),_=>None}).collect();
    if !events.is_empty() {
        result["kimath_log"] = json!(events);
    }
    Ok(result)
}

/// One shared JSONL request yields exactly one response, with duplicate-key validation.
pub fn dispatch(line: &str) -> Value {
    let fail = |u: Value, c: Value, k: &str, m: &str| json!({"unit":u,"case":c,"error":{"kind":k,"message":m}});
    let request = match kicad_difftest::request::parse(line) {
        Ok(r) => r,
        Err(_) => {
            return fail(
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
        return fail(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return fail(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&request["input"]) {
        Ok(r) => json!({"unit":unit,"case":case,"result":r}),
        Err(Error::Invalid(m)) => fail(unit, case, "invalid_input", &m),
        Err(Error::Unported {
            upstream,
            unit: owner,
        }) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","upstream":upstream,"unit":owner}})
        }
    }
}
