// SPDX-License-Identifier: GPL-3.0-or-later
//! Rust-only checks of the committed corpus and refusal controls. The exact C++
//! comparison is the live difftest; these keep the Rust side's counts explicit and
//! check each reply's calls against the request that produced it.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use kicad_kiplatform_wxgtk_shim::dispatch;
use serde_json::{json, Value};

const CASES: &str =
    include_str!("../../../port/cases/libs.kiplatform.port.wxgtk.application.pure.p001.jsonl");
const CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/kiplatform-wxgtk-p001-controls.jsonl");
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

fn get_version(proxy: &Value) -> Value {
    json!({"function": "wl_proxy_get_version", "proxy": proxy})
}

/// The calls and return value the request's wrapper must produce, from the pinned header.
fn expected(input: &Value) -> Option<Value> {
    let op = input["op"].as_str()?;
    let host = &input["host"];
    let proxy = &input["proxy"];
    let (interface, name) = [
        "zwp_pointer_constraints_v1",
        "zwp_locked_pointer_v1",
        "zwp_confined_pointer_v1",
    ]
    .iter()
    .find_map(|i| {
        op.strip_prefix(i)
            .and_then(|n| n.strip_prefix('_'))
            .map(|n| (*i, n))
    })?;
    let marshal = |opcode: u32, created: Value, flags: u32, args: Value| {
        json!({"args": args, "flags": flags, "function": "wl_proxy_marshal_flags",
               "interface": created, "opcode": opcode, "proxy": proxy, "version": host["version"]})
    };
    let reply = match name {
        "set_user_data" => json!({"calls": [{"function": "wl_proxy_set_user_data",
                                             "proxy": proxy, "user_data": input["user_data"]}]}),
        "get_user_data" => {
            json!({"calls": [{"function": "wl_proxy_get_user_data", "proxy": proxy}],
                                  "returned": host["user_data"]})
        }
        "get_version" => json!({"calls": [get_version(proxy)], "returned": host["version"]}),
        "destroy" => json!({"calls": [get_version(proxy), marshal(0, Value::Null, 1, json!([]))]}),
        "lock_pointer" | "confine_pointer" => {
            let (opcode, created) = if name == "lock_pointer" {
                (1, "zwp_locked_pointer_v1_interface")
            } else {
                (2, "zwp_confined_pointer_v1_interface")
            };
            let args = json!([
                ["new_id", null],
                ["object", input["surface"]],
                ["object", input["pointer"]],
                ["object", input["region"]],
                ["uint", input["lifetime"]]
            ]);
            json!({"calls": [get_version(proxy), marshal(opcode, created.into(), 0, args)],
                   "returned": host["returns"]})
        }
        "set_cursor_position_hint" => {
            let args = json!([["fixed", input["surface_x"]], ["fixed", input["surface_y"]]]);
            json!({"calls": [get_version(proxy), marshal(1, Value::Null, 0, args)]})
        }
        "set_region" => {
            let opcode = if interface == "zwp_locked_pointer_v1" {
                2
            } else {
                1
            };
            let args = json!([["object", input["region"]]]);
            json!({"calls": [get_version(proxy), marshal(opcode, Value::Null, 0, args)]})
        }
        "add_listener" => {
            // The listener struct's fields in declaration order, one slot per event.
            let [first, second] = if interface == "zwp_locked_pointer_v1" {
                ["locked", "unlocked"]
            } else {
                ["confined", "unconfined"]
            };
            // A null listener pointer is forwarded as a null implementation, not as null slots.
            let listener = &input["listener"];
            let slots = if listener.is_null() {
                Value::Null
            } else {
                json!([listener[first], listener[second]])
            };
            json!({"calls": [{"data": input["data"], "function": "wl_proxy_add_listener",
                              "implementation": slots, "proxy": proxy}],
                   "returned": host["listener_result"]})
        }
        _ => return None,
    };
    Some(canonical(&reply))
}

#[test]
fn every_case_makes_exactly_the_calls_of_its_wrapper() -> Result<(), serde_json::Error> {
    let counts: Value = serde_json::from_str(EXPECTED)?;
    let mut cases = 0u64;
    let mut wrappers = 0u64;
    for line in CASES.lines() {
        let request: Value = serde_json::from_str(line)?;
        let reply = dispatch(line);
        let id = &request["case"];
        assert_eq!(reply["unit"], request["unit"], "{id}");
        assert_eq!(reply["case"], *id, "{id}");
        assert!(reply.get("result").is_some(), "{id}: {reply}");
        cases += 1;
        let input = &request["input"];
        if input["op"] == "tables" || input["op"] == "constants" {
            continue;
        }
        wrappers += 1;
        assert_eq!(Some(canonical(&reply["result"])), expected(input), "{id}");
    }
    assert_eq!(Some(cases), counts["cases"].as_u64());
    assert_eq!(Some(cases), counts["compared"].as_u64());
    assert_eq!(counts["deferred"], 0);
    assert!(wrappers > 600);
    Ok(())
}

#[test]
fn tables_report_the_pinned_interfaces() -> Result<(), serde_json::Error> {
    let reply = dispatch(
        r#"{"unit":"libs.kiplatform.port.wxgtk.application.pure.p001","case":"t","input":{"op":"tables"}}"#,
    );
    let interfaces = &reply["result"]["interfaces"];
    assert_eq!(interfaces[0]["name"], "zwp_pointer_constraints_v1");
    assert_eq!(interfaces[0]["events"], Value::Null);
    assert_eq!(
        interfaces[0]["methods"][1],
        json!({"name": "lock_pointer", "signature": "noo?ou", "types_offset": 2,
               "types": ["zwp_locked_pointer_v1_interface", "wl_surface_interface",
                         "wl_pointer_interface", "wl_region_interface", null]})
    );
    assert_eq!(interfaces[1]["methods"][1]["types"], json!([null, null]));
    assert_eq!(interfaces[2]["methods"][1]["types_offset"], 13);
    assert_eq!(interfaces[2]["events"][1]["name"], "unconfined");
    Ok(())
}

#[test]
fn controls_are_refused_with_the_recorded_message() -> Result<(), serde_json::Error> {
    let counts: Value = serde_json::from_str(EXPECTED)?;
    let mut count = 0u64;
    for line in CONTROLS.lines() {
        let control: Value = serde_json::from_str(line)?;
        let reply = dispatch(&control["request"].to_string());
        assert_eq!(
            reply["error"], control["error"],
            "{}",
            control["request"]["case"]
        );
        count += 1;
    }
    assert_eq!(Some(count), counts["controls"].as_u64());
    Ok(())
}
