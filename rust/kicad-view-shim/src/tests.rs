// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn reply(input: Value) -> Value {
    let line = json!({"unit": UNIT, "case": "t", "input": input}).to_string();
    dispatch(&line)
}
fn result(input: Value) -> Value {
    let r = reply(input);
    assert!(r.get("error").is_none(), "{r}");
    r["result"].clone()
}
fn refusal(input: Value) -> Value {
    reply(input)["error"]["message"].clone()
}

#[test]
fn constants_are_the_header_values() {
    assert_eq!(
        result(json!({"op": "constants"})),
        json!({"update_flags": [0, 1, 2, 4, 8, 16, 32, 239], "visibility_flags": [1, 2, 4],
               "lod_hide": "7fefffffffffffff", "lod_show": "0000000000000000"})
    );
}

#[test]
fn item_defaults_and_members() {
    let steps = json!([{"op": "is_sch_item"}, {"op": "is_board_item"}, {"op": "view_priv_data"},
        {"op": "get_forced_transparency"}, {"op": "set_forced_transparency", "value": "fff4000000000001"},
        {"op": "get_forced_transparency"}, {"op": "view_get_lod", "layer": -7},
        {"op": "view_draw", "layer": 3}]);
    assert_eq!(
        result(json!({"op": "item", "args": [], "steps": steps})),
        json!({"steps": [false, false, null, "0000000000000000", null, "fff4000000000001",
                         "0000000000000000", null]})
    );
    let sch = json!([{"op": "is_sch_item"}, {"op": "is_board_item"}]);
    assert_eq!(
        result(json!({"op": "item", "args": [true], "steps": sch})),
        json!({"steps": [true, false]})
    );
    assert_eq!(
        result(json!({"op": "item", "args": [false, true], "steps": sch})),
        json!({"steps": [false, true]})
    );
}

#[test]
fn rtree_program() {
    let steps = json!([
        {"op": "is_empty"},
        {"op": "insert", "item": 1, "box": [0, 0, 10, 10]},
        {"op": "insert", "item": null, "box": [20, 20, -5, -5]},
        {"op": "query", "box": [5, 5, 0, 0], "stop": 0},
        {"op": "query", "box": "max", "stop": 0},
        {"op": "query", "box": "max", "stop": 1},
        {"op": "remove", "item": 1, "box": null},
        {"op": "query", "box": "max", "stop": 0},
        {"op": "remove", "item": null, "box": [20, 20, -5, -5]},
        {"op": "is_empty"},
        {"op": "bulk_load", "entries": [[3, [1, 1, 1, 1]], [4, "default"]]},
        {"op": "query", "box": [0, 0, 1, 1], "stop": 0},
        {"op": "remove_all"},
        {"op": "is_empty"}
    ]);
    let r = result(json!({"op": "rtree", "steps": steps}));
    let s = &r["steps"];
    assert_eq!(s[0], json!(true));
    assert_eq!(s[3], json!([1]));
    assert_eq!(s[4].as_array().map(Vec::len), Some(2));
    assert_eq!(s[5].as_array().map(Vec::len), Some(1));
    assert_eq!(s[7], json!([null]));
    assert_eq!(s[9], json!(true));
    // Packed loading orders the leaf along the curve, not by argument order.
    assert_eq!(s[11], json!([4, 3]));
    assert_eq!(s[13], json!(true));
}

#[test]
fn undefined_box_arithmetic_is_refused() {
    let right = json!([{"op": "insert", "item": 0, "box": [1, 0, i64::MAX, 0]}]);
    assert_eq!(
        refusal(json!({"op": "rtree", "steps": right})),
        json!(UNDEFINED)
    );
    // GetRight is defined, Normalize's negation of the width in operator== is not.
    let normalize = json!([{"op": "query", "box": [5, 0, i64::MIN, 0], "stop": 0}]);
    assert_eq!(
        refusal(json!({"op": "rtree", "steps": normalize})),
        json!(UNDEFINED)
    );
}

#[test]
fn malformed_requests_are_refused() {
    assert_eq!(refusal(json!({"op": "nope"})), json!("unknown operation"));
    assert_eq!(
        refusal(json!({"op": "item", "args": [1], "steps": []})),
        json!("expected bool")
    );
    assert_eq!(
        refusal(json!({"op": "rtree", "steps": [{"op": "insert", "item": 4096, "box": "max"}]})),
        json!("invalid item")
    );
}
