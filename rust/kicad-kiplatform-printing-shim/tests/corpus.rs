// SPDX-License-Identifier: GPL-3.0-or-later
//! Rust-only checks of the committed corpus and refusal controls. The exact C++
//! comparison is the live difftest; these keep the Rust side's counts explicit and check
//! each reported value against the request that produced it.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use kicad_kiplatform_printing_shim::dispatch;
use serde_json::{json, Value};

const CASES: &str =
    include_str!("../../../port/cases/libs.kiplatform.include.application.ui.p001.jsonl");
const CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/kiplatform-printing-p001-controls.jsonl");
const EXPECTED: &str = include_str!("../expected-replies.json");

/// Integers in their canonical spelling, so a request's `-0` equals a reported 0.
fn canonical(value: &Value) -> Value {
    match value {
        Value::Number(n) => n
            .as_i64()
            .map(Value::from)
            .or_else(|| n.as_u64().map(Value::from))
            .unwrap_or_else(|| value.clone()),
        Value::Array(items) => items.iter().map(canonical).collect(),
        Value::Object(map) => map.iter().map(|(k, v)| (k.clone(), canonical(v))).collect(),
        _ => value.clone(),
    }
}

/// The message id the pinned switch selects for `result`.
fn msgid(result: i64) -> &'static str {
    match result {
        0 => "Success",
        1 => "Cancelled",
        2 => "File not found",
        3 => "Failed to load PDF",
        4 => "Failed to print",
        5 => "Unsupported",
        _ => "Unknown error",
    }
}

fn ascii_units(text: &str) -> Value {
    text.bytes().map(i64::from).collect()
}

fn check(input: &Value, result: &Value, id: &Value) {
    let input = canonical(input);
    let result = canonical(result);
    match input["op"].as_str().unwrap_or_default() {
        "constants" => assert_eq!(
            result,
            json!({"print_result": [["OK", 0], ["CANCELLED", 1], ["FILE_NOT_FOUND", 2],
                ["FAILED_TO_LOAD", 3], ["FAILED_TO_PRINT", 4], ["UNSUPPORTED", 5],
                ["UNKNOWN_ERROR", 6]], "printing_trace": "KICAD_PRINT"}),
            "{id}"
        ),
        "to_string" => {
            let text = msgid(input["result"].as_i64().unwrap_or(-1));
            assert_eq!(result, json!({"value": ascii_units(text)}), "{id}");
        }
        "to_string_translated" => {
            let text = msgid(input["result"].as_i64().unwrap_or(-1));
            assert_eq!(
                result,
                json!({"msgids": [text], "value": input["translation"]}),
                "{id}"
            );
        }
        "print_pdf" => {
            let page = input.get("current_page").cloned().unwrap_or(json!(0));
            assert_eq!(
                result,
                json!({"calls": 1, "current_page": page, "file": input["file"],
                    "returned": input["returned"]}),
                "{id}"
            );
        }
        other => assert_eq!(other, "a known operation", "{id}"),
    }
}

#[test]
fn every_case_succeeds_with_the_value_its_request_implies() -> Result<(), serde_json::Error> {
    let expected: Value = serde_json::from_str(EXPECTED)?;
    let mut count = 0u64;
    for line in CASES.lines() {
        let request: Value = serde_json::from_str(line)?;
        let reply = dispatch(line);
        assert_eq!(reply["case"], request["case"]);
        assert_eq!(reply["unit"], request["unit"]);
        let result = reply.get("result").cloned().unwrap_or(Value::Null);
        assert!(!result.is_null(), "{reply}");
        check(&request["input"], &result, &request["case"]);
        count += 1;
    }
    assert_eq!(Some(count), expected["cases"].as_u64());
    assert_eq!(Some(count), expected["compared"].as_u64());
    assert_eq!(expected["deferred"], 0);
    Ok(())
}

#[test]
fn every_control_is_refused_with_its_message() -> Result<(), serde_json::Error> {
    let expected: Value = serde_json::from_str(EXPECTED)?;
    let mut count = 0u64;
    for line in CONTROLS.lines() {
        let control: Value = serde_json::from_str(line)?;
        // The request's own bytes, which keep number spellings such as 1e3 and -0.0.
        let start = line.find(':').map_or(0, |i| i + 1);
        let end = line.rfind(",\"error\":").unwrap_or(line.len());
        let reply = dispatch(&line[start..end]);
        assert_eq!(
            reply,
            json!({"case": control["request"]["case"], "error": control["error"],
                "unit": control["request"]["unit"]}),
            "{line}"
        );
        count += 1;
    }
    assert_eq!(Some(count), expected["controls"].as_u64());
    Ok(())
}
