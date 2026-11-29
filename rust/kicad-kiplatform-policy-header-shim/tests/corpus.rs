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

use kicad_kiplatform_policy_header_shim::dispatch;
use serde_json::{json, Value};

const CASES: &str = include_str!(
    "../../../port/cases/libs.kiplatform.include.kiplatform.application.thin.replacement.p001.jsonl"
);
const CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/kiplatform-policy-header-p001-controls.jsonl");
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

/// `static_cast<T>( std::uint32_t )`, written out independently of the port.
fn cast(type_name: &str, stored: u64) -> Value {
    let low8 = stored & 0xFF;
    let low16 = stored & 0xFFFF;
    match type_name {
        "uint32_t" | "uint64_t" | "int64_t" | "POLICY_CURL_SSL_REVOKE" => json!(stored),
        "int32_t" => json!(if stored >= 1 << 31 {
            i64::try_from(stored).unwrap_or(0) - (1i64 << 32)
        } else {
            i64::try_from(stored).unwrap_or(0)
        }),
        "uint16_t" => json!(low16),
        "int16_t" => json!(if low16 >= 1 << 15 {
            i64::try_from(low16).unwrap_or(0) - (1i64 << 16)
        } else {
            i64::try_from(low16).unwrap_or(0)
        }),
        "uint8_t" => json!(low8),
        "int8_t" | "INT8_ENUM" => json!(if low8 >= 1 << 7 {
            i64::try_from(low8).unwrap_or(0) - (1i64 << 8)
        } else {
            i64::try_from(low8).unwrap_or(0)
        }),
        "bool" => json!(stored != 0),
        other => json!(format!("unknown {other}")),
    }
}

fn check(input: &Value, result: &Value, id: &Value) {
    let input = canonical(input);
    let result = canonical(result);
    match input["op"].as_str().unwrap_or_default() {
        "constants" => assert_eq!(
            result,
            json!({"pbool": [["ENABLED", 0], ["DISABLED", 1], ["NOT_CONFIGURED", 2]]}),
            "{id}"
        ),
        "get_policy_enum" => {
            let length = input["key"].as_array().map_or(0, Vec::len);
            assert_eq!(result, json!({"key_length": length, "value": null}), "{id}");
        }
        "get_policy_enum_probe" => {
            let type_name = input["type"].as_str().unwrap_or_default();
            let value = input["stored"]
                .as_u64()
                .map_or(Value::Null, |stored| cast(type_name, stored));
            assert_eq!(
                result,
                json!({"calls": 1, "key": input["key"], "value": value}),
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
