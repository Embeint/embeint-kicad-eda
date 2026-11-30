// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

//! JSONL adapter for the `libs/kinng` units. The operation schema is in README.md and mirrors
//! `port/oracle/shims/kinng_include_p001.cpp` and `kinng_src_p001.cpp` field for field,
//! including validation order and
//! refusal messages.

pub mod common;
pub mod header;
pub mod source;
pub mod sync;

use serde_json::{json, Value};

pub use kicad_kinng::{HEADER_UNIT, SOURCE_UNIT};

fn keys(value: &Value, fields: &[&str]) -> bool {
    value.as_object().is_some_and(|object| {
        object.len() == fields.len() && fields.iter().all(|f| object.contains_key(*f))
    })
}

/// Answer one protocol line.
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
    if !keys(&request, &["unit", "case", "input"])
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
    let outcome = if unit == HEADER_UNIT {
        header::run(&request["input"])
    } else if unit == SOURCE_UNIT {
        source::run(&request["input"])
    } else {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    };
    match outcome {
        Ok(result) => json!({"case":case,"result":result,"unit":unit}),
        Err(common::Refusal::Input(message)) => failure(unit, case, "invalid_input", &message),
        Err(common::Refusal::Execution(message)) => {
            failure(unit, case, "execution_error", &message)
        }
    }
}
