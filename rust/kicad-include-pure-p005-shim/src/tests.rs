// SPDX-License-Identifier: GPL-3.0-or-later
use super::dispatch;
use serde_json::{json, Value};

fn run(input: Value) -> Value {
    let line = json!({"unit": "include.application.pure.p005", "case": "t", "input": input});
    dispatch(&line.to_string())
}

#[test]
fn every_corpus_case_and_control_gets_one_reply() {
    let cases = include_str!("../../../port/cases/include.application.pure.p005.jsonl");
    let controls = include_str!("../../../port/oracle/fixtures/include-pure-p005-controls.jsonl");
    for line in cases.lines() {
        let reply = dispatch(line);
        let error = reply.get("error");
        // A public case either succeeds or is deferred (the base ORIGIN_TRANSFORMS).
        assert!(
            error.is_none() || error.and_then(|e| e.get("kind")) == Some(&json!("unported")),
            "{reply}"
        );
    }
    for line in controls.lines() {
        let control: Value = serde_json::from_str(line).unwrap_or(Value::Null);
        let reply = dispatch(&control["request"].to_string());
        assert_eq!(
            reply["error"], control["error"],
            "{}",
            control["request"]["case"]
        );
    }
}

#[test]
fn base_origin_transforms_defer_to_their_owner() {
    let reply = run(json!({"op": "origin", "host": "base", "fn": "ToDisplayAbs",
                           "type": "int", "x": 1, "y": 2}));
    assert_eq!(reply["error"]["kind"], "unported");
    assert_eq!(reply["error"]["unit"], "common.application.ui.p029");
}

#[test]
fn property_holder_lists_keys_in_libstdcxx_order() {
    let reply = run(json!({"op": "property", "steps": [
        {"do": "new", "kind": "holder"},
        {"do": "set", "slot": 0, "key": "61", "value": {"type": "int", "v": 1}},
        {"do": "set", "slot": 0, "key": "62", "value": {"type": "int", "v": 2}},
        {"do": "state", "slot": 0},
    ]}));
    let state = &reply["result"]["results"][3];
    assert_eq!(state["bucket_count"], 13);
    assert_eq!(state["size"], 2);
}

#[test]
fn malformed_requests_are_refused() {
    let reply = dispatch("{");
    assert_eq!(reply["error"]["kind"], "invalid_request");
    let reply = run(json!({"op": "nothing"}));
    assert_eq!(reply["error"]["message"], "unknown op");
}
