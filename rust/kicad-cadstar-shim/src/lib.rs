// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_cadstar::{self as c, model::*};
use serde_json::{json, Value};
#[rustfmt::skip]
mod codec;
use codec::Encode;
fn keys(v: &Value, wanted: &[&str]) -> Result<(), String> {
    let v = v.as_object().ok_or("expected object")?;
    if v.len() != wanted.len() || wanted.iter().any(|k| !v.contains_key(*k)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn integer(v: &Value, min: i64, max: i64) -> Result<i64, String> {
    if let Some(n) = v.as_i64() {
        if n >= min && n <= max {
            return Ok(n);
        }
    }
    Err("integer out of range".into())
}
fn i32value(v: &Value) -> Result<i32, String> {
    integer(v, i64::from(i32::MIN), i64::from(i32::MAX)).map(|n| n as i32)
}
fn text(v: &Value) -> Result<&str, String> {
    v.as_str().ok_or_else(|| "expected string".into())
}
fn boolean(v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| "expected boolean".into())
}
fn bytes(v: &Value) -> Result<Vec<u8>, String> {
    let s = v.as_str().ok_or("expected bytes")?;
    if s.len() > 2 * c::MAX_BYTES {
        return Err("too many bytes".into());
    }
    if s.len() % 2 != 0 || !s.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f')) {
        return Err("invalid bytes".into());
    }
    s.as_bytes()
        .chunks(2)
        .map(|p| {
            core::str::from_utf8(p)
                .ok()
                .and_then(|s| u8::from_str_radix(s, 16).ok())
                .ok_or_else(|| "invalid bytes".into())
        })
        .collect()
}
fn optional_bytes(v: &Value) -> Result<Option<Vec<u8>>, String> {
    if v.is_null() {
        Ok(None)
    } else {
        bytes(v).map(Some)
    }
}
fn optional_long(v: &Value) -> Result<Option<i64>, String> {
    if v.is_null() {
        Ok(None)
    } else {
        integer(v, i64::MIN, i64::MAX).map(Some)
    }
}
fn pin(v: &Value) -> Result<Pin, String> {
    keys(v, &["id", "position", "kind", "loading"])?;
    Ok(Pin::with_values(
        integer(&v["id"], i64::MIN, i64::MAX)?,
        PinPosition(i32value(&v["position"])?),
        PinType(i32value(&v["kind"])?),
        optional_long(&v["loading"])?,
    ))
}
fn mapped(e: c::Error) -> String {
    match e {
        c::Error::Undefined(_) => "undefined CADSTAR operation".into(),
        c::Error::InvalidRule => "unknown rule".into(),
        other => other.to_string(),
    }
}
struct MemoryFile {
    bytes: Vec<u8>,
    missing: bool,
}
impl c::Files for MemoryFile {
    fn read(&mut self, _path: &[u8]) -> Result<Vec<u8>, c::Error> {
        if self.missing {
            Err(c::Error::Host {
                code: 2,
                category: b"system".to_vec(),
                message: b"filesystem error: open() failed: No such file or directory []".to_vec(),
            })
        } else {
            Ok(self.bytes.clone())
        }
    }
}
fn read_result(v: c::ReadResult) -> Value {
    json!({"model":v.model.encode(),"stdout":v.stdout.encode(),"stderr":v.stderr.encode()})
}
fn run(input: &Value) -> Result<Value, String> {
    keys(input, &["ops"])?;
    let ops = input["ops"].as_array().ok_or("expected array")?;
    if ops.len() > 128 {
        return Err("too many operations".into());
    }
    let mut state = State::default();
    let parser = c::Parser::new();
    let mut out = Vec::new();
    for op in ops {
        if !op.is_object() {
            return Err("expected object".into());
        }
        let kind = op
            .get("op")
            .and_then(Value::as_str)
            .ok_or("expected op string")?;
        let value = match kind {
            "reset" => {
                keys(op, &["op"])?;
                state = State::default();
                Value::Null
            }
            "rules" => {
                keys(op, &["op"])?;
                json!(c::grammar::RULES
                    .iter()
                    .map(|(name, _)| *name)
                    .collect::<Vec<_>>())
            }
            "parse" => {
                keys(op, &["op", "bytes"])?;
                read_result(parser.read_content(&bytes(&op["bytes"])?).map_err(mapped)?)
            }
            "header" => {
                keys(op, &["op", "bytes"])?;
                json!(parser
                    .check_content_header(&bytes(&op["bytes"])?)
                    .map_err(mapped)?)
            }
            "rule" => {
                keys(op, &["op", "name", "bytes", "actions"])?;
                let result = c::observe_rule(
                    text(&op["name"])?,
                    &bytes(&op["bytes"])?,
                    &mut state,
                    boolean(&op["actions"])?,
                )
                .map_err(mapped)?;
                let error = match result.exception {
                    Some(c::Error::Parse { position, message }) => {
                        json!({"position":position,"message":message.encode()})
                    }
                    Some(e) => return Err(mapped(e)),
                    None => Value::Null,
                };
                json!({"matched":result.matched,"position":result.position,"exception":error})
            }
            "long" => {
                keys(op, &["op", "bytes"])?;
                json!(c::string_to_long(&bytes(&op["bytes"])?).map_err(mapped)?)
            }
            "pin" => {
                keys(op, &["op", "value"])?;
                pin(&op["value"])?.encode()
            }
            "symbol" => {
                keys(op, &["op", "name", "alternate", "pins"])?;
                let list = op["pins"].as_array().ok_or("expected array")?;
                if list.len() > 1024 {
                    return Err("too many pins".into());
                }
                Symbol::with_values(
                    bytes(&op["name"])?,
                    optional_bytes(&op["alternate"])?,
                    list.iter().map(pin).collect::<Result<_, _>>()?,
                )
                .encode()
            }
            "file" => {
                keys(op, &["op", "bytes", "mode", "method"])?;
                let method = text(&op["method"])?;
                let missing = match text(&op["mode"])? {
                    "data" => false,
                    "missing" => true,
                    _ => return Err("unknown file mode".into()),
                };
                let mut file = MemoryFile {
                    bytes: bytes(&op["bytes"])?,
                    missing,
                };
                let result = match method {
                    "read_path" | "read_string" => parser
                        .read_file(if missing { b"" } else { b"fixture" }, &mut file)
                        .map(read_result),
                    "header_path" | "header_string" => parser
                        .check_file_header(if missing { b"" } else { b"fixture" }, &mut file)
                        .map(|v| json!(v)),
                    _ => return Err("unknown file method".into()),
                };
                match result {
                    Ok(v) => v,
                    Err(c::Error::Host {
                        code,
                        category,
                        message,
                    }) => {
                        json!({"exception":{"code":code,"category":category.encode(),"message":message.encode()}})
                    }
                    Err(e) => return Err(mapped(e)),
                }
            }
            _ => return Err("unknown operation".into()),
        };
        out.push(json!({"value":value,"state":state.encode()}));
    }
    Ok(json!({"steps":out}))
}
pub fn dispatch(line: &str) -> Value {
    let mut unit = Value::Null;
    let mut case = Value::Null;
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let v = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return failure(
                unit,
                case,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    if v["unit"].is_string() {
        unit = v["unit"].clone();
    }
    if v["case"].is_string() {
        case = v["case"].clone();
    }
    if keys(&v, &["unit", "case", "input"]).is_err()
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !v["input"].is_object()
    {
        return failure(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != c::UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&v["input"]) {
        Ok(result) => json!({"unit":unit,"case":case,"result":result}),
        Err(message) => failure(unit, case, "invalid_input", &message),
    }
}
