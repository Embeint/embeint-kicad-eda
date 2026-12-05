// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.preview_items.application.ui.p001` (`include/preview_items/*.h`).
//! It mirrors `port/oracle/shims/preview_items_p001.cpp` request for request, with the same
//! validation order and messages:
//!
//! - `constants`: the `GEOM_SHAPE` enumerators, `SELECTION_AREA::SelectionLayer` and the
//!   co-ported `LAYER_SELECT_OVERLAY`, `LAYER_GP_OVERLAY` and `POINT_TYPE::PT_NONE`;
//! - `geom_shape`: an `int` as [`GeomShape`], read back, and the enumerator it equals;
//! - `multistep`: a recording [`MultistepGeomManager`] fixture with scripted `acceptPoint`
//!   replies, a constant `getMaxStep` and either the header's `rejectRegresses` or a constant
//!   override, a program of the header's members, then destruction (recorded). A step that
//!   would reach `std::clamp` with a negative maximum is refused as undefined.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use std::cell::RefCell;
use std::rc::Rc;

use kicad_math::{Vector2, Vector2I};
use kicad_preview_items::assistants::GeomShape;
use kicad_preview_items::coports::{LAYER_GP_OVERLAY, LAYER_SELECT_OVERLAY, PT_NONE};
use kicad_preview_items::multistep_geom_manager::{
    MultistepGeomManager, MultistepGeomManagerExt, MultistepState,
};
use kicad_preview_items::selection_area::SELECTION_LAYER;
use kicad_preview_items::{PreviewResult, ViewError, UNIT};
use serde_json::{json, Map, Value};
mod pure;

/// Most steps (and `acceptPoint` replies) in one program, shared with the C++ adapter.
pub const LIMIT: usize = 4096;
const UNDEFINED: &str = "undefined multistep operation";

enum Error {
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
impl From<ViewError> for Error {
    fn from(e: ViewError) -> Self {
        match e {
            ViewError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            ViewError::Undefined { .. } => Self::Invalid(UNDEFINED.into()),
            other => Self::Invalid(other.to_string()),
        }
    }
}

type Obj = Map<String, Value>;

fn keys(v: &Obj, fields: &[&str]) -> Result<(), String> {
    if v.len() != fields.len() || fields.iter().any(|f| !v.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn object(v: &Value) -> Result<&Obj, String> {
    v.as_object().ok_or_else(|| "expected object".to_string())
}
fn get<'a>(v: &'a Obj, name: &str) -> Result<&'a Value, String> {
    v.get(name)
        .ok_or_else(|| "unexpected or missing field".to_string())
}
fn op(v: &Obj) -> Result<&str, String> {
    v.get("op")
        .and_then(Value::as_str)
        .ok_or_else(|| "expected op string".to_string())
}
fn int(v: &Value) -> Result<i32, String> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| "integer out of range".into())
}
fn boolean(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "expected bool".into())
}
fn array(v: &Value) -> Result<&Vec<Value>, String> {
    v.as_array().ok_or_else(|| "expected array".into())
}
fn point(p: Vector2I) -> Value {
    json!([p.x, p.y])
}

fn constants() -> Value {
    let shapes: Vec<Value> = GeomShape::ENUMERATORS
        .iter()
        .map(|(name, v)| json!([name, v.0]))
        .collect();
    json!({
        "geom_shape": shapes,
        "selection_layer": SELECTION_LAYER,
        "layer_select_overlay": LAYER_SELECT_OVERLAY,
        "layer_gp_overlay": LAYER_GP_OVERLAY,
        "pt_none": PT_NONE,
    })
}

fn run_geom_shape(input: &Obj) -> Result<Value, Error> {
    keys(input, &["op", "value"])?;
    let shape = GeomShape(int(get(input, "value")?)?);
    Ok(json!({"value": shape.0, "name": shape.name()}))
}

type Calls = Rc<RefCell<Vec<Value>>>;

/// The scripted manager (`TEST_MANAGER` / `TEST_MANAGER_REJECT` in the C++ adapter).
struct TestManager {
    state: MultistepState,
    max_step: i32,
    accept: Vec<bool>,
    next: usize,
    /// `None`: the header's `rejectRegresses`; `Some`: the constant override.
    reject: Option<bool>,
    calls: Calls,
}

impl TestManager {
    fn record(&self, call: Value) {
        self.calls.borrow_mut().push(call);
    }

    fn next_accept(&self) -> Option<bool> {
        self.accept.get(self.next).copied()
    }
}

impl MultistepGeomManager for TestManager {
    fn multistep(&self) -> &MultistepState {
        &self.state
    }

    fn multistep_mut(&mut self) -> &mut MultistepState {
        &mut self.state
    }

    fn accept_point(&mut self, pt: Vector2I) -> PreviewResult<bool> {
        // The request is validated to hold one reply per acceptPoint call.
        let reply = self.next_accept().ok_or(ViewError::ResourceLimit {
            operation: "scripted acceptPoint reply",
        })?;
        self.next += 1;
        self.record(json!([
            "acceptPoint",
            point(pt),
            self.get_step(),
            point(self.get_last_point()),
            reply
        ]));
        Ok(reply)
    }

    fn reject_regresses(&self) -> PreviewResult<bool> {
        match self.reject {
            None => Ok(true),
            Some(reject) => {
                self.record(json!(["rejectRegresses", self.get_step(), reject]));
                Ok(reject)
            }
        }
    }

    fn get_max_step(&self) -> PreviewResult<i32> {
        self.record(json!(["getMaxStep", self.get_step()]));
        Ok(self.max_step)
    }
}

impl Drop for TestManager {
    fn drop(&mut self) {
        self.record(json!(["~TEST_MANAGER"]));
    }
}

enum ProgramOp {
    AddPoint(Vector2I, bool),
    RemoveLastPoint,
    Reset,
    IsReset,
    IsComplete,
    GetLastPoint,
    HasGeometryChanged,
    ClearGeometryChanged,
    SetGeometryChanged,
    GetStep,
}

fn read_step(v: &Value) -> Result<ProgramOp, String> {
    let step = object(v)?;
    let name = op(step)?;
    if name == "add_point" {
        keys(step, &["op", "x", "y", "lock_in"])?;
        let x = int(get(step, "x")?)?;
        let y = int(get(step, "y")?)?;
        let lock_in = boolean(get(step, "lock_in")?)?;
        return Ok(ProgramOp::AddPoint(Vector2::new(x, y), lock_in));
    }
    let simple = match name {
        "remove_last_point" => ProgramOp::RemoveLastPoint,
        "reset" => ProgramOp::Reset,
        "is_reset" => ProgramOp::IsReset,
        "is_complete" => ProgramOp::IsComplete,
        "get_last_point" => ProgramOp::GetLastPoint,
        "has_geometry_changed" => ProgramOp::HasGeometryChanged,
        "clear_geometry_changed" => ProgramOp::ClearGeometryChanged,
        "set_geometry_changed" => ProgramOp::SetGeometryChanged,
        "get_step" => ProgramOp::GetStep,
        _ => return Err("unknown step".into()),
    };
    keys(step, &["op"])?;
    Ok(simple)
}

fn state(m: &TestManager) -> Value {
    json!({"step": m.get_step(), "last": point(m.get_last_point()), "changed": m.has_geometry_changed()})
}

fn run_multistep(input: &Obj) -> Result<Value, Error> {
    keys(
        input,
        &["op", "max_step", "reject_regresses", "accept", "steps"],
    )?;
    let max_step = int(get(input, "max_step")?)?;
    let reject_value = get(input, "reject_regresses")?;
    let reject = if reject_value.is_null() {
        None
    } else {
        Some(boolean(reject_value)?)
    };
    let accept_values = array(get(input, "accept")?)?;
    if accept_values.len() > LIMIT {
        return Err("too many accept replies".into());
    }
    let accept = accept_values
        .iter()
        .map(boolean)
        .collect::<Result<Vec<_>, _>>()?;
    let step_values = array(get(input, "steps")?)?;
    if step_values.len() > LIMIT {
        return Err("too many steps".into());
    }
    let steps = step_values
        .iter()
        .map(read_step)
        .collect::<Result<Vec<_>, _>>()?;
    let accept_calls = steps
        .iter()
        .filter(|s| matches!(s, ProgramOp::AddPoint(..) | ProgramOp::RemoveLastPoint))
        .count();
    if accept_calls != accept.len() {
        return Err("accept replies do not match the acceptPoint calls".into());
    }

    let calls: Calls = Rc::new(RefCell::new(Vec::new()));
    let mut mgr = Box::new(TestManager {
        state: MultistepState::new(),
        max_step,
        accept,
        next: 0,
        reject,
        calls: Rc::clone(&calls),
    });
    let initial = state(&mgr);
    let mut results = Vec::new();
    for step in &steps {
        calls.borrow_mut().clear();
        let value = match step {
            ProgramOp::AddPoint(pt, lock_in) => {
                mgr.add_point(*pt, *lock_in)?;
                Value::Null
            }
            ProgramOp::RemoveLastPoint => {
                mgr.remove_last_point()?;
                Value::Null
            }
            ProgramOp::Reset => {
                mgr.reset()?;
                Value::Null
            }
            ProgramOp::IsReset => json!(mgr.is_reset()),
            ProgramOp::IsComplete => json!(mgr.is_complete()?),
            ProgramOp::GetLastPoint => point(mgr.get_last_point()),
            ProgramOp::HasGeometryChanged => json!(mgr.has_geometry_changed()),
            ProgramOp::ClearGeometryChanged => {
                mgr.clear_geometry_changed();
                Value::Null
            }
            ProgramOp::SetGeometryChanged => {
                mgr.set_geometry_changed();
                Value::Null
            }
            ProgramOp::GetStep => json!(mgr.get_step()),
        };
        let recorded = std::mem::take(&mut *calls.borrow_mut());
        results.push(json!({"calls": recorded, "value": value, "state": state(&mgr)}));
    }
    calls.borrow_mut().clear();
    drop(mgr);
    let destroy = std::mem::take(&mut *calls.borrow_mut());
    Ok(json!({"initial": initial, "steps": results, "destroy": destroy}))
}

fn run(input: &Value) -> Result<Value, Error> {
    let input = object(input)?;
    match op(input)? {
        "constants" => {
            keys(input, &["op"])?;
            Ok(constants())
        }
        "geom_shape" => run_geom_shape(input),
        "multistep" => run_multistep(input),
        _ => Err("unknown operation".into()),
    }
}

/// One reply line for one request line.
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
    if unit != UNIT && unit != kicad_preview_items::PURE_UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    let result = if unit == kicad_preview_items::PURE_UNIT {
        pure::run(&request["input"])
    } else {
        run(&request["input"])
    };
    match result {
        Ok(result) => json!({"case":case,"result":result,"unit":unit}),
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
