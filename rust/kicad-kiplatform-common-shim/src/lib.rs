// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

//! JSONL adapter for unit `libs.kiplatform.os.common.application.ui.p001`
//! (`libs/kiplatform/os/common/io.cpp`, ported in `kicad_kiplatform_unix::common_io`). The
//! operation schema is in README.md and mirrors `port/oracle/shims/kiplatform_os_common_ui_p001.cpp`
//! field for field, including validation order and refusal messages. Each case runs through
//! `UnixPlatform`'s `IoPlatform` members over the os/unix adapter's scripted host
//! (`kicad_kiplatform_unix_shim::host::ScriptedHost`), which answers every call as the C++
//! adapter's `--wrap` fakes answer the pinned C++.

pub mod operations;

use kicad_kiplatform_unix_shim::json::Refusal;
use serde_json::{json, Value};

/// The unit this adapter answers.
pub const UNIT: &str = kicad_kiplatform_unix::common_io::UNIT;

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
    if unit != UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match operations::run(&request["input"]) {
        Ok(result) => json!({"case":case,"result":result,"unit":unit}),
        Err(refusal) => {
            if let Some((upstream, owner)) = operations::as_unported(&refusal) {
                return json!({"case":case,"error":{"kind":"unported","upstream":upstream,"unit":owner},"unit":unit});
            }
            match refusal {
                Refusal::Input(message) => failure(unit, case, "invalid_input", &message),
                Refusal::Execution(message) => failure(unit, case, "execution_error", &message),
            }
        }
    }
}
