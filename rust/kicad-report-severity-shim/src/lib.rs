// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_io::report_severity::{format_severities, UNIT};
use kicad_io::IoError;
use serde_json::{json, Value};

pub fn dispatch(line: &str) -> Value {
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let request = match kicad_difftest::request::parse(line) {
        Ok(value) => value,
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
    let input = &request["input"];
    if input
        .as_object()
        .is_none_or(|o| o.len() != 1 || !o.contains_key("mask"))
    {
        return failure(unit, case, "invalid_input", "expected mask field");
    }
    match input
        .get("mask")
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok())
    {
        Some(mask) => match format_severities(mask) {
            Ok(text) => json!({"unit":unit,"case":case,"result":{"text":text}}),
            Err(IoError::Alloc { .. }) => failure(unit, case, "invalid_input", "allocation failed"),
            Err(IoError::Unported {
                upstream,
                unit: owner,
            }) => {
                json!({"unit":unit,"case":case,"error":{"kind":"unported","unit":owner,"upstream":upstream}})
            }
        },
        None => failure(unit, case, "invalid_input", "mask outside int32"),
    }
}
