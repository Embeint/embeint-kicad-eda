// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_tool_framework::toolbar_registry::{
    CopyFactory, Error, ToolbarContextMenuRegistry, UNIT,
};
use serde_json::{json, Value};
fn fields(v: &Value, names: &[&str]) -> Result<(), String> {
    if v.as_object()
        .is_none_or(|o| o.len() != names.len() || names.iter().any(|n| !o.contains_key(*n)))
    {
        Err("unexpected fields".into())
    } else {
        Ok(())
    }
}
fn number(v: &Value, max: u32, message: &str) -> Result<u32, String> {
    v.as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .or_else(|| v.as_i64().and_then(|n| u32::try_from(n).ok()))
        .filter(|n| *n <= max)
        .ok_or_else(|| message.into())
}
fn boolean(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "expected boolean".into())
}
fn key(v: &Value) -> Result<Vec<u8>, String> {
    let a = v
        .as_array()
        .filter(|a| a.len() <= 128)
        .ok_or("expected at most 128 key bytes")?;
    a.iter()
        .map(|n| number(n, 255, "key byte outside uint8").map(|n| n as u8))
        .collect()
}
struct Factory {
    tag: u32,
    counter: u32,
    copy_throws: bool,
    call_throws: bool,
}
impl CopyFactory for Factory {
    type Error = &'static str;
    fn try_copy(&self) -> Result<Self, Self::Error> {
        if self.copy_throws {
            Err("copy")
        } else {
            Ok(Self {
                tag: self.tag,
                counter: self.counter,
                copy_throws: self.copy_throws,
                call_throws: self.call_throws,
            })
        }
    }
}
fn factory(v: &Value) -> Result<Option<Factory>, String> {
    if v.is_null() {
        return Ok(None);
    }
    fields(v, &["tag", "counter", "copy_throws", "call_throws"])?;
    Ok(Some(Factory {
        tag: number(&v["tag"], u32::MAX, "integer outside uint32")?,
        counter: number(&v["counter"], u32::MAX, "integer outside uint32")?,
        copy_throws: boolean(&v["copy_throws"])?,
        call_throws: boolean(&v["call_throws"])?,
    }))
}
fn snapshot(f: &Option<Factory>) -> Value {
    match f {
        None => Value::Null,
        Some(f) => {
            json!({"tag":f.tag,"counter":f.counter,"copy_throws":f.copy_throws,"call_throws":f.call_throws})
        }
    }
}
fn exception(what: &str) -> Value {
    json!({"kind":"exception","what":what})
}
fn run(v: &Value) -> Result<Value, String> {
    fields(v, &["ops"])?;
    let ops = v["ops"]
        .as_array()
        .filter(|a| a.len() <= 256)
        .ok_or("expected at most 256 operations")?;
    // Validate the complete program before reaching native or portable state.
    for op in ops {
        let name = op["op"].as_str().ok_or("expected operation")?;
        match name {
            "register" => {
                fields(op, &["op", "group", "key", "factory"])?;
                boolean(&op["group"])?;
                key(&op["key"])?;
                factory(&op["factory"])?;
            }
            "get" => {
                fields(op, &["op", "group", "key", "slot"])?;
                boolean(&op["group"])?;
                key(&op["key"])?;
                number(&op["slot"], 31, "slot outside 0..31")?;
            }
            "clone" => {
                fields(op, &["op", "from", "to"])?;
                number(&op["from"], 31, "slot outside 0..31")?;
                number(&op["to"], 31, "slot outside 0..31")?;
            }
            "call" | "clear" => {
                fields(op, &["op", "slot"])?;
                number(&op["slot"], 31, "slot outside 0..31")?;
            }
            _ => return Err("unknown operation".into()),
        }
    }
    let mut registry = ToolbarContextMenuRegistry::new();
    let mut slots: [Option<Factory>; 32] = core::array::from_fn(|_| None);
    let mut results = Vec::new();
    let mut trace = Vec::new();
    for op in ops {
        match op["op"].as_str().ok_or("expected operation")? {
            "register" => {
                let name = key(&op["key"])?;
                let f = factory(&op["factory"])?;
                let result = if boolean(&op["group"])? {
                    registry.register_group_menu_factory(&name, f)
                } else {
                    registry.register_menu_factory(&name, f)
                };
                match result {
                    Ok(()) => results.push(json!({"kind":"registered"})),
                    Err(_) => return Err("std::bad_alloc".into()),
                }
            }
            "get" => {
                let name = key(&op["key"])?;
                let result = if boolean(&op["group"])? {
                    registry.get_group_menu_factory(&name)
                } else {
                    registry.get_menu_factory(&name)
                };
                match result {
                    Ok(f) => {
                        let present = f.is_some();
                        slots[number(&op["slot"], 31, "slot outside 0..31")? as usize] = f;
                        results.push(json!({"kind":"lookup","present":present}));
                    }
                    Err(Error::Copy(what)) => results.push(exception(what)),
                    Err(_) => return Err("std::bad_alloc".into()),
                }
            }
            "clone" => {
                let result = slots[number(&op["from"], 31, "slot outside 0..31")? as usize]
                    .as_ref()
                    .map(Factory::try_copy)
                    .transpose();
                match result {
                    Ok(f) => {
                        slots[number(&op["to"], 31, "slot outside 0..31")? as usize] = f;
                        results.push(json!({"kind":"copied"}));
                    }
                    Err(e) => results.push(exception(e)),
                }
            }
            "call" => {
                let f = &mut slots[number(&op["slot"], 31, "slot outside 0..31")? as usize];
                if let Some(f) = f {
                    f.counter = f.counter.wrapping_add(1);
                    trace.push(json!([f.tag, f.counter]));
                    if f.call_throws {
                        results.push(exception("call"));
                    } else {
                        results.push(
                            json!({"kind":"call","tag":f.tag,"counter":f.counter,"null_menu":true}),
                        );
                    }
                } else {
                    results.push(exception("bad_function_call"));
                }
            }
            "clear" => {
                slots[number(&op["slot"], 31, "slot outside 0..31")? as usize] = None;
                results.push(json!({"kind":"cleared"}));
            }
            _ => return Err("unknown operation".into()),
        }
    }
    Ok(
        json!({"results":results,"trace":trace,"slots":slots.iter().map(snapshot).collect::<Vec<_>>()}),
    )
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
        Err(e) => failure(
            unit,
            case,
            if e == "std::bad_alloc" {
                "execution_error"
            } else {
                "invalid_input"
            },
            &e,
        ),
    }
}
