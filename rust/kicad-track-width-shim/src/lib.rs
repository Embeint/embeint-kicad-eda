// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_common::ui_events::{EventHost, UiEvents, EVENTS};
use kicad_math::track_width::{current_from_width, width_from_current, UNIT};
use serde_json::{json, Value};

fn fields(input: &Value, names: &[&str]) -> Result<(), String> {
    if input
        .as_object()
        .is_none_or(|o| o.len() != names.len() || names.iter().any(|n| !o.contains_key(*n)))
    {
        Err("unexpected fields".into())
    } else {
        Ok(())
    }
}
fn double(v: &Value) -> Result<f64, String> {
    let s = v
        .as_str()
        .filter(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("expected 16 hex float bits")?;
    Ok(f64::from_bits(
        u64::from_str_radix(s, 16).map_err(|_| "expected 16 hex float bits")?,
    ))
}
// This request-owned fixture supplies unique abstract host event tokens. Absolute
// process-global wx numbering and UI delivery are not part of this protocol.
struct Host {
    next: u32,
}
impl EventHost for Host {
    type EventType = u32;
    fn new_event_type(&mut self) -> u32 {
        let value = self.next;
        self.next += 1;
        value
    }
}
fn run(input: &Value) -> Result<Value, String> {
    let op = input
        .get("op")
        .and_then(Value::as_str)
        .ok_or("expected operation")?;
    if op == "events" {
        fields(input, &["op"])?;
        let mut host = Host { next: 0 };
        let events = UiEvents::register(&mut host);
        let equality: Vec<_> = EVENTS
            .into_iter()
            .flat_map(|a| EVENTS.map(|b| events.get(a) == events.get(b)))
            .collect();
        return Ok(json!({"names":EVENTS.map(|e| e.name()),"equality":equality}));
    }
    if op != "current" && op != "width" {
        return Err("unknown operation".into());
    }
    fields(input, &["op", "x", "thickness", "delta", "internal"])?;
    let x = double(&input["x"])?;
    let thickness = double(&input["thickness"])?;
    let delta = double(&input["delta"])?;
    let internal = input["internal"].as_bool().ok_or("expected boolean")?;
    let value = if op == "current" {
        current_from_width(x, thickness, delta, internal)
    } else {
        width_from_current(x, thickness, delta, internal)
    };
    Ok(json!({"bits":format!("{:016x}",value.to_bits())}))
}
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
    if request.as_object().is_none_or(|o| o.len() != 3)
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
    match run(&request["input"]) {
        Ok(result) => json!({"unit":unit,"case":case,"result":result}),
        Err(message) => failure(unit, case, "invalid_input", &message),
    }
}
