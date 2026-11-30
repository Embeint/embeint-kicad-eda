// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(clippy::unwrap_used, clippy::panic)]

use super::dispatch;
use serde_json::{json, Value};

fn reply(input: Value) -> Value {
    dispatch(
        &json!({"unit": "include.application.pure.p001", "case": "t", "input": input}).to_string(),
    )
}

#[test]
fn base_set_program_reports_steps_and_slots() {
    let r = reply(json!({"op": "base_set", "steps": [
        {"do": "new", "slot": 0, "size": 3},
        {"do": "set", "slot": 0, "pos": 70},
        {"do": "fmt_hex", "slot": 0},
        {"do": "test", "slot": 0, "pos": 127},
    ]}));
    assert_eq!(r["result"]["results"][2], json!("40_00000000_00000000"));
    assert_eq!(r["result"]["results"][3], json!(false));
    assert_eq!(r["result"]["slots"][0]["size"], json!(71));
    assert_eq!(r["result"]["slots"][1], Value::Null);
}

#[test]
fn undefined_accesses_are_refused() {
    let r = reply(json!({"op": "base_set", "steps": [
        {"do": "new", "slot": 0, "size": 3},
        {"do": "test", "slot": 0, "pos": 64},
    ]}));
    assert_eq!(
        r["error"],
        json!({"kind": "invalid_input", "message": "undefined include operation"})
    );
    let r = reply(json!({"op": "enum", "type": "NUMBERING_TYPE", "value": 4}));
    assert_eq!(r["error"]["message"], json!("undefined include operation"));
}

#[test]
fn production_constructors_are_deferred_to_their_owners() {
    let r = reply(json!({"op": "array_grid", "mode": "production", "steps": [], "call": null}));
    assert_eq!(
        r["error"],
        json!({"kind": "unported", "unit": "common.application.thin.replacement.p001",
               "upstream": "ARRAY_AXIS::ARRAY_AXIS"})
    );
    let r = reply(
        json!({"op": "array_circular", "mode": "fixture", "steps": [],
                         "call": {"fn": "GetArraySize", "n": 0}}),
    );
    assert_eq!(r["error"]["unit"], json!("common.application.ui.p001"));
    let r = reply(json!({"op": "array_grid", "mode": "fixture", "steps": [], "call": null}));
    assert_eq!(r["result"]["state"]["stagger_rows"], json!(true));
    assert!(r["result"]["state"].get("axes").is_none());
}

#[test]
fn defaults_supply_the_header_arguments() {
    let r = reply(json!({"op": "defaults", "calls": [
        {"fn": "GetVersionInfoData", "args": ["KiCad"]},
        {"fn": "ExpandTextVars", "args": ["x", null, 7]},
        {"fn": "ResolveProjectPath", "args": ["p", 1]},
    ]}));
    assert_eq!(
        r["result"],
        json!([
            ["GetVersionInfoData", "KiCad", false, false],
            ["ExpandTextVars", "x", null, 7, 0],
            ["ResolveProjectPath", "p", 1, null]
        ])
    );
}

#[test]
fn scales_report_their_fields() {
    let r = reply(json!({"op": "iu_scale", "scale": "pcb", "fn": "mmToIU",
                         "arg": "3ff8000000000000"}));
    assert_eq!(r["result"]["value"], json!(1_500_000));
    assert_eq!(r["result"]["fields"][0], json!("412e848000000000"));
}
