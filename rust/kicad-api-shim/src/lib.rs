// SPDX-License-Identifier: GPL-3.0-or-later
//! JSONL adapter for `include.api.application.pure.p001` (the `include/api` headers). It mirrors
//! `port/oracle/shims/include_api_p001.cpp`: the same requests, validation order and messages,
//! and the same "undefined task operation" refusal for a call through an empty slot.
//!
//! Requests (`input` objects):
//!
//! - `{"op": "plugin_action_scope_enumerators"}`: every `PLUGIN_ACTION_SCOPE` enumerator's name
//!   and underlying value, in declaration order.
//! - `{"op": "plugin_action_scope", "value": INT}`: the `int` cast to the enumeration and back,
//!   and its equality with each enumerator.
//! - `{"op": "plugin_action_scope_compare", "left": INT, "right": INT}`: the two `int`s cast to
//!   the enumeration and compared with `<`, `<=`, `>`, `>=`, `==`, `!=` and `<=>`.
//! - `{"op": "plugin_action_scope_sort", "values": [INT...]}` (at most 64): the values cast to
//!   the enumeration, in `std::sort` order and in `std::set` order.
//! - `{"op": "max_finished_tasks"}`: `API_TASK_SCHEDULER::MAX_FINISHED_TASKS`.
//! - `{"op": "lifetime", "base": "API_TASK" | "SERIALIZABLE", "script": [STEP...]}`: objects of
//!   a fixture type implementing [`ApiTask`] or [`Serializable`], owned by `Rc` (C++
//!   `std::shared_ptr<BASE>`) or `Box` (a raw `BASE*` deleted through the base), with the
//!   steps `make` (tag, owner), `copy` (a shared slot), `run` (API_TASK only) and `release`; the
//!   remaining owners are released in slot order. The reply is the event log.
//!
//! The fork-only `API_OPERATION_LOG` has no request: the pinned oracle has no such class
//! (`port/findings/include-api-pure-p001-port.md`).
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::rc::Rc;

use kicad_api::api_task_scheduler::{ApiTask, MAX_FINISHED_TASKS};
use kicad_api::plugin_action_scope::PluginActionScope;
use kicad_api::serializable::Serializable;
use kicad_api::UNIT;
use serde_json::{json, Map, Value};

const UNDEFINED: &str = "undefined task operation";
const MAX_STEPS: usize = 64;
const MAX_SLOTS: usize = 64;
const MAX_TAG: i64 = 999;
const MAX_VALUES: usize = 64;

type Result<T> = core::result::Result<T, String>;

// Decoding ---------------------------------------------------------------------------------------

/// An object with exactly the given fields.
fn keys(v: &Value, fields: &[&str]) -> Result<()> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != fields.len() || fields.iter().any(|f| !o.contains_key(*f)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}

fn text<'a>(v: &'a Map<String, Value>, name: &str) -> Result<&'a str> {
    v.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("expected string: {name}"))
}

/// `oracle::Integer`: a JSON integer token within `[min, max]`.
fn integer(v: &Map<String, Value>, name: &str, min: i64, max: i64) -> Result<i64> {
    v.get(name)
        .and_then(Value::as_number)
        .and_then(serde_json::Number::as_i64)
        .filter(|n| (min..=max).contains(n))
        .ok_or_else(|| format!("integer out of range: {name}"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    MakeShared(i64),
    MakeRaw(i64),
    Copy(usize),
    Run(usize),
    Release(usize),
}

/// Decode a lifetime script; the run step exists only for `API_TASK`.
fn steps(script: &Value, can_run: bool) -> Result<Vec<Step>> {
    let items = script
        .as_array()
        .filter(|a| a.len() <= MAX_STEPS)
        .ok_or("expected script")?;
    let mut steps = Vec::new();
    let mut raw: Vec<bool> = Vec::new();
    for item in items {
        let o = item.as_object().ok_or("expected object")?;
        let step = text(o, "step")?;
        if step == "make" {
            keys(item, &["step", "tag", "owner"])?;
            let tag = integer(o, "tag", 0, MAX_TAG)?;
            let owner = text(o, "owner")?;
            if owner != "shared" && owner != "raw" {
                return Err("unknown owner".into());
            }
            if raw.len() >= MAX_SLOTS {
                return Err("too many slots".into());
            }
            raw.push(owner == "raw");
            steps.push(if owner == "raw" {
                Step::MakeRaw(tag)
            } else {
                Step::MakeShared(tag)
            });
            continue;
        }
        if step != "copy" && step != "run" && step != "release" {
            return Err("unknown step".into());
        }
        if step == "run" && !can_run {
            return Err("unknown step".into());
        }
        keys(item, &["step", "slot"])?;
        let slot = integer(o, "slot", 0, MAX_SLOTS as i64 - 1)?;
        let slot = usize::try_from(slot).map_err(|_| "integer out of range: slot")?;
        let is_raw = *raw.get(slot).ok_or("unknown slot")?;
        if step == "copy" {
            // Copying a raw owner would delete one object twice: a harness limit.
            if is_raw {
                return Err("raw slots cannot be copied".into());
            }
            if raw.len() >= MAX_SLOTS {
                return Err("too many slots".into());
            }
            raw.push(false);
            steps.push(Step::Copy(slot));
        } else if step == "run" {
            steps.push(Step::Run(slot));
        } else {
            steps.push(Step::Release(slot));
        }
    }
    Ok(steps)
}

/// Refuse a script that calls through an empty slot, as the oracle does before it constructs
/// anything.
fn check_defined(steps: &[Step]) -> Result<()> {
    let mut live: Vec<bool> = Vec::new();
    for step in steps {
        match *step {
            Step::MakeShared(_) | Step::MakeRaw(_) => live.push(true),
            Step::Copy(slot) => {
                let value = *live.get(slot).ok_or("unknown slot")?;
                live.push(value);
            }
            Step::Run(slot) => {
                if !*live.get(slot).ok_or("unknown slot")? {
                    return Err(UNDEFINED.into());
                }
            }
            Step::Release(slot) => {
                if let Some(value) = live.get_mut(slot) {
                    *value = false;
                }
            }
        }
    }
    Ok(())
}

// Fixture hierarchy ------------------------------------------------------------------------------

type Events = Rc<RefCell<Vec<String>>>;

/// Records its own destruction after the owning object's `Drop` body.
struct Member {
    events: Events,
    tag: i64,
}

impl Drop for Member {
    fn drop(&mut self) {
        self.events
            .borrow_mut()
            .push(format!("member:{}", self.tag));
    }
}

/// The fixture object: its `Drop` is the derived destructor body, then `member` drops.
struct Fixture {
    events: Events,
    tag: i64,
    member: Member,
}

impl Fixture {
    fn new(events: &Events, tag: i64) -> Self {
        Self {
            events: Rc::clone(events),
            tag,
            member: Member {
                events: Rc::clone(events),
                tag,
            },
        }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = &self.member;
        self.events
            .borrow_mut()
            .push(format!("destroy:{}", self.tag));
    }
}

impl ApiTask for Fixture {
    type Status = ();

    fn run(&mut self) {
        self.events.borrow_mut().push(format!("run:{}", self.tag));
    }

    fn fill_status(&self, _status: &mut ()) {}
}

impl Serializable for Fixture {
    type Any = ();
}

/// One owner: `Rc` for `std::shared_ptr<BASE>`, `Box` for a raw `BASE*` deleted through the base.
enum Slot<S, R> {
    Shared(Option<S>),
    Raw(Option<R>),
}

impl<S, R> Slot<S, R> {
    fn release(&mut self) {
        match self {
            Self::Shared(owner) => drop(owner.take()),
            // delete of a null pointer does nothing.
            Self::Raw(owner) => drop(owner.take()),
        }
    }
}

type TaskSlot = Slot<Rc<RefCell<dyn ApiTask<Status = ()>>>, Box<dyn ApiTask<Status = ()>>>;
type SerializableSlot = Slot<Rc<dyn Serializable<Any = ()>>, Box<dyn Serializable<Any = ()>>>;

fn task_lifetime(steps: &[Step]) -> Result<Value> {
    check_defined(steps)?;
    let events: Events = Rc::default();
    let mut slots: Vec<TaskSlot> = Vec::new();
    for step in steps {
        match *step {
            Step::MakeShared(tag) => {
                let task: Rc<RefCell<dyn ApiTask<Status = ()>>> =
                    Rc::new(RefCell::new(Fixture::new(&events, tag)));
                slots.push(Slot::Shared(Some(task)));
            }
            Step::MakeRaw(tag) => slots.push(Slot::Raw(Some(Box::new(Fixture::new(&events, tag))))),
            Step::Copy(slot) => {
                let copy = match slots.get(slot) {
                    Some(Slot::Shared(owner)) => owner.clone(),
                    _ => return Err("raw slots cannot be copied".into()),
                };
                slots.push(Slot::Shared(copy));
            }
            Step::Run(slot) => match slots.get_mut(slot) {
                Some(Slot::Shared(Some(task))) => task
                    .try_borrow_mut()
                    .map_err(|_| "task already borrowed")?
                    .run(),
                Some(Slot::Raw(Some(task))) => task.run(),
                _ => return Err(UNDEFINED.into()),
            },
            Step::Release(slot) => {
                if let Some(owner) = slots.get_mut(slot) {
                    owner.release();
                }
            }
        }
    }
    // The remaining owners are released in slot order, as the oracle releases them.
    for slot in &mut slots {
        slot.release();
    }
    let events = events.borrow().clone();
    Ok(json!({ "events": events }))
}

fn serializable_lifetime(steps: &[Step]) -> Result<Value> {
    check_defined(steps)?;
    let events: Events = Rc::default();
    let mut slots: Vec<SerializableSlot> = Vec::new();
    for step in steps {
        match *step {
            Step::MakeShared(tag) => {
                let object: Rc<dyn Serializable<Any = ()>> = Rc::new(Fixture::new(&events, tag));
                slots.push(Slot::Shared(Some(object)));
            }
            Step::MakeRaw(tag) => slots.push(Slot::Raw(Some(Box::new(Fixture::new(&events, tag))))),
            Step::Copy(slot) => {
                let copy = match slots.get(slot) {
                    Some(Slot::Shared(owner)) => owner.clone(),
                    _ => return Err("raw slots cannot be copied".into()),
                };
                slots.push(Slot::Shared(copy));
            }
            // The decoder refuses run steps for SERIALIZABLE.
            Step::Run(_) => return Err("unknown step".into()),
            Step::Release(slot) => {
                if let Some(owner) = slots.get_mut(slot) {
                    owner.release();
                }
            }
        }
    }
    for slot in &mut slots {
        slot.release();
    }
    let events = events.borrow().clone();
    Ok(json!({ "events": events }))
}

/// `static_cast<PLUGIN_ACTION_SCOPE>( oracle::Integer( v, name, INT_MIN, INT_MAX ) )`.
fn scope(v: &Map<String, Value>, name: &str) -> Result<PluginActionScope> {
    let value = integer(v, name, i64::from(i32::MIN), i64::from(i32::MAX))?;
    let value = i32::try_from(value).map_err(|_| format!("integer out of range: {name}"))?;
    Ok(PluginActionScope::from_int(value))
}

fn run(v: &Value) -> Result<Value> {
    let o = v.as_object().ok_or("expected object")?;
    match text(o, "op")? {
        "plugin_action_scope_enumerators" => {
            keys(v, &["op"])?;
            let enumerators: Vec<Value> = PluginActionScope::ENUMERATORS
                .iter()
                .map(|scope| json!([scope.name(), scope.to_int()]))
                .collect();
            Ok(json!({ "enumerators": enumerators }))
        }
        "plugin_action_scope" => {
            keys(v, &["op", "value"])?;
            let value = integer(o, "value", i64::from(i32::MIN), i64::from(i32::MAX))?;
            let value = i32::try_from(value).map_err(|_| "integer out of range: value")?;
            let scope = PluginActionScope::from_int(value);
            let equals: Vec<bool> = PluginActionScope::ENUMERATORS
                .iter()
                .map(|enumerator| scope == *enumerator)
                .collect();
            Ok(json!({ "underlying": scope.to_int(), "equals": equals }))
        }
        "plugin_action_scope_compare" => {
            keys(v, &["op", "left", "right"])?;
            let left = scope(o, "left")?;
            let right = scope(o, "right")?;
            let three_way = match left.cmp(&right) {
                Ordering::Less => -1,
                Ordering::Equal => 0,
                Ordering::Greater => 1,
            };
            Ok(json!({
                "lt": left < right,
                "le": left <= right,
                "gt": left > right,
                "ge": left >= right,
                "eq": left == right,
                "ne": left != right,
                "three_way": three_way,
            }))
        }
        "plugin_action_scope_sort" => {
            keys(v, &["op", "values"])?;
            let values = o
                .get("values")
                .and_then(Value::as_array)
                .filter(|a| a.len() <= MAX_VALUES)
                .ok_or("expected values")?;
            let mut scopes = Vec::with_capacity(values.len());
            for item in values {
                let mut element = Map::new();
                element.insert("values".into(), item.clone());
                scopes.push(scope(&element, "values")?);
            }
            let set: BTreeSet<PluginActionScope> = scopes.iter().copied().collect();
            scopes.sort();
            let sorted: Vec<i32> = scopes.into_iter().map(PluginActionScope::to_int).collect();
            let ordered: Vec<i32> = set.into_iter().map(PluginActionScope::to_int).collect();
            Ok(json!({ "sorted": sorted, "set": ordered }))
        }
        "max_finished_tasks" => {
            keys(v, &["op"])?;
            Ok(json!({ "value": MAX_FINISHED_TASKS as u64 }))
        }
        "lifetime" => {
            keys(v, &["op", "base", "script"])?;
            let script = o.get("script").ok_or("unexpected or missing field")?;
            match text(o, "base")? {
                "API_TASK" => task_lifetime(&steps(script, true)?),
                "SERIALIZABLE" => serializable_lifetime(&steps(script, false)?),
                _ => Err("unknown base".into()),
            }
        }
        _ => Err("unknown operation".into()),
    }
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
    if keys(&request, &["unit", "case", "input"]).is_err()
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !request.get("input").is_some_and(Value::is_object)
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
    match request.get("input").map(run) {
        Some(Ok(result)) => json!({"case":case,"result":result,"unit":unit}),
        Some(Err(message)) => failure(unit, case, "invalid_input", &message),
        None => failure(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        ),
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
