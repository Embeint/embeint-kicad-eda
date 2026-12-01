// SPDX-License-Identifier: GPL-3.0-or-later
// Test assertions index the reply values; a missing key fails the assertion.
#![allow(clippy::indexing_slicing)]
use super::*;

fn reply(input: Value) -> Value {
    dispatch(&json!({"unit": UNIT, "case": "t", "input": input}).to_string())
}

fn refusal(input: Value) -> Value {
    reply(input)["error"]["message"].clone()
}

#[test]
fn enumerators_and_casts() {
    let all = reply(json!({"op": "plugin_action_scope_enumerators"}));
    assert_eq!(
        all["result"]["enumerators"],
        json!([
            ["INVALID", 0],
            ["PCB", 1],
            ["SCHEMATIC", 2],
            ["FOOTPRINT", 3],
            ["SYMBOL", 4],
            ["PROJECT_MANAGER", 5],
            ["FOOTPRINT_WIZARD", 6]
        ])
    );
    let symbol = reply(json!({"op": "plugin_action_scope", "value": 4}));
    assert_eq!(
        symbol["result"],
        json!({"underlying": 4, "equals": [false, false, false, false, true, false, false]})
    );
    let other = reply(json!({"op": "plugin_action_scope", "value": i32::MIN}));
    assert_eq!(
        other["result"],
        json!({"underlying": i32::MIN, "equals": [false, false, false, false, false, false, false]})
    );
    assert_eq!(
        refusal(json!({"op": "plugin_action_scope", "value": 2_147_483_648_i64})),
        json!("integer out of range: value")
    );
    assert_eq!(
        reply(json!({"op": "max_finished_tasks"}))["result"],
        json!({"value": 32})
    );
}

#[test]
fn lifetimes_record_the_derived_destructor_then_its_member() {
    let script = json!([
        {"step": "make", "tag": 1, "owner": "shared"},
        {"step": "copy", "slot": 0},
        {"step": "make", "tag": 2, "owner": "raw"},
        {"step": "run", "slot": 1},
        {"step": "release", "slot": 0},
        {"step": "run", "slot": 2},
        {"step": "release", "slot": 2},
        {"step": "release", "slot": 2}
    ]);
    let task = reply(json!({"op": "lifetime", "base": "API_TASK", "script": script}));
    assert_eq!(
        task["result"]["events"],
        json!([
            "run:1",
            "run:2",
            "destroy:2",
            "member:2",
            "destroy:1",
            "member:1"
        ])
    );
    let script = json!([
        {"step": "make", "tag": 7, "owner": "raw"},
        {"step": "make", "tag": 8, "owner": "shared"}
    ]);
    let object = reply(json!({"op": "lifetime", "base": "SERIALIZABLE", "script": script}));
    assert_eq!(
        object["result"]["events"],
        json!(["destroy:7", "member:7", "destroy:8", "member:8"])
    );
}

#[test]
fn undefined_calls_and_malformed_scripts_are_refused() {
    let released = json!([
        {"step": "make", "tag": 1, "owner": "shared"},
        {"step": "release", "slot": 0},
        {"step": "run", "slot": 0}
    ]);
    assert_eq!(
        refusal(json!({"op": "lifetime", "base": "API_TASK", "script": released})),
        json!(UNDEFINED)
    );
    let run = json!([{"step": "make", "tag": 1, "owner": "raw"}, {"step": "run", "slot": 0}]);
    assert_eq!(
        refusal(json!({"op": "lifetime", "base": "SERIALIZABLE", "script": run})),
        json!("unknown step")
    );
    let copy = json!([{"step": "make", "tag": 1, "owner": "raw"}, {"step": "copy", "slot": 0}]);
    assert_eq!(
        refusal(json!({"op": "lifetime", "base": "API_TASK", "script": copy})),
        json!("raw slots cannot be copied")
    );
    assert_eq!(
        refusal(json!({"op": "lifetime", "base": "API_TASK",
                       "script": [{"step": "release", "slot": 0}]})),
        json!("unknown slot")
    );
    assert_eq!(
        refusal(json!({"op": "lifetime", "base": "X", "script": 1})),
        json!("unknown base")
    );
    let many: Vec<Value> = (0..65)
        .map(|_| json!({"step": "make", "tag": 0, "owner": "raw"}))
        .collect();
    assert_eq!(
        refusal(json!({"op": "lifetime", "base": "API_TASK", "script": many})),
        json!("expected script")
    );
}

#[test]
fn scope_comparisons_follow_the_underlying_int() {
    let compare = reply(json!({"op": "plugin_action_scope_compare", "left": -1, "right": 0}));
    assert_eq!(
        compare["result"],
        json!({"lt": true, "le": true, "gt": false, "ge": false, "eq": false, "ne": true,
               "three_way": -1})
    );
    let compare = reply(json!({"op": "plugin_action_scope_compare", "left": 7, "right": 7}));
    assert_eq!(compare["result"]["three_way"], json!(0));
    assert_eq!(compare["result"]["eq"], json!(true));
    let sort = reply(json!({"op": "plugin_action_scope_sort",
                            "values": [7, 0, -1, 6, i32::MIN, 0, i32::MAX]}));
    assert_eq!(
        sort["result"],
        json!({"sorted": [i32::MIN, -1, 0, 0, 6, 7, i32::MAX],
               "set": [i32::MIN, -1, 0, 6, 7, i32::MAX]})
    );
    assert_eq!(
        refusal(json!({"op": "plugin_action_scope_sort", "values": vec![0; 65]})),
        json!("expected values")
    );
    assert_eq!(
        refusal(json!({"op": "plugin_action_scope_sort", "values": [0, 1.5]})),
        json!("integer out of range: values")
    );
    assert_eq!(
        refusal(json!({"op": "plugin_action_scope_compare", "left": 0, "right": "1"})),
        json!("integer out of range: right")
    );
}
