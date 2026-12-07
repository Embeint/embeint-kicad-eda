// SPDX-License-Identifier: GPL-3.0-or-later
//! Stateful source-backed Bezier construction programs; snapshots never call an unrequested getter.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::{Vector2, Vector2I};
use kicad_preview_items::bezier_geom_manager::{BezierGeomManager, BezierMembers};
use kicad_preview_items::multistep_geom_manager::{
    MultistepGeomManager, MultistepGeomManagerExt, MultistepState,
};
use kicad_preview_items::ViewError;
use serde_json::{json, Value};
pub const UNIT: &str = "common.preview_items.application.pure.p001";
const UNDEFINED: &str = "undefined bezier manager operation";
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
impl From<ViewError> for Error {
    fn from(e: ViewError) -> Self {
        match e {
            ViewError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            _ => UNDEFINED.into(),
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
fn boolean(v: &Value) -> R<bool> {
    v.as_bool().ok_or("expected bool".into())
}
fn point(v: &Value) -> R<Vector2I> {
    let a = v
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("expected point")?;
    Ok(Vector2::new(int(&a[0])?, int(&a[1])?))
}
fn p(v: Vector2I) -> Value {
    json!([v.x, v.y])
}
fn state(m: &BezierGeomManager) -> Value {
    let a = m.members();
    json!({"step":m.get_step(),"changed":m.has_geometry_changed(),"last":p(m.get_last_point()),"points":[p(a.start),p(a.control_c1),p(a.end),p(a.control_c2)],"complete":m.get_step()==BezierGeomManager::COMPLETE,"reset":m.is_reset()})
}
fn run(v: &Value) -> R<Value> {
    keys(v, &["steps"], &["initial"])?;
    let mut m = BezierGeomManager::new();
    if let Some(f) = v.get("initial") {
        keys(f, &["step", "changed", "last", "points"], &[])?;
        let step = int(&f["step"])?;
        let changed = boolean(&f["changed"])?;
        let last = point(&f["last"])?;
        let a = f["points"]
            .as_array()
            .filter(|a| a.len() == 4)
            .ok_or("expected four points")?;
        m = BezierGeomManager::from_members(BezierMembers {
            base: MultistepState::from_members(changed, last, step),
            start: point(&a[0])?,
            control_c1: point(&a[1])?,
            end: point(&a[2])?,
            control_c2: point(&a[3])?,
        });
    }
    let initial = state(&m);
    let steps = v["steps"].as_array().ok_or("expected steps")?;
    if steps.len() > 256 {
        return Err("too many steps".into());
    }
    let mut states = Vec::new();
    for s in steps {
        let op = s
            .get("op")
            .and_then(Value::as_str)
            .ok_or("expected string: op")?;
        let returned = match op {
            "add" => {
                keys(s, &["op", "point", "lock"], &[])?;
                let pt = point(&s["point"])?;
                let lock = boolean(&s["lock"])?;
                m.add_point(pt, lock)?;
                Value::Null
            }
            "accept" => {
                keys(s, &["op", "point"], &[])?;
                json!(m.accept_point(point(&s["point"])?)?)
            }
            "remove" => {
                keys(s, &["op"], &[])?;
                m.remove_last_point()?;
                Value::Null
            }
            "reset" => {
                keys(s, &["op"], &[])?;
                m.reset()?;
                Value::Null
            }
            "clear_changed" => {
                keys(s, &["op"], &[])?;
                m.clear_geometry_changed();
                Value::Null
            }
            "state" => {
                keys(s, &["op"], &[])?;
                Value::Null
            }
            "step" => {
                keys(s, &["op"], &[])?;
                json!(m.get_bezier_step()?)
            }
            "start" | "control_c1" | "end" | "control_c2" => {
                keys(s, &["op"], &[])?;
                p(match op {
                    "start" => m.get_start(),
                    "control_c1" => m.get_control_c1(),
                    "end" => m.get_end(),
                    _ => m.get_control_c2()?,
                })
            }
            _ => return Err("unknown operation".into()),
        };
        states.push(json!({"returned":returned,"state":state(&m)}));
    }
    Ok(json!({"initial":initial,"states":states}))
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
        Err(Error::Unported {
            upstream,
            unit: owner,
        }) => {
            json!({"unit":unit,"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream}})
        }
    }
}
