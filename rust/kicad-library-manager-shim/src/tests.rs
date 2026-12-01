// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn reply(input: Value) -> Value {
    dispatch(&json!({"unit": LIBRARY_MANAGER_UNIT, "case": "t", "input": input}).to_string())
}

fn invalid(message: &str) -> Value {
    json!({"kind": "invalid_input", "message": message})
}

#[test]
fn load_status_values() {
    assert_eq!(
        reply(json!({"op": "load_status"}))["result"],
        json!({"values": [0, 1, 2, 3]})
    );
}

#[test]
fn status_move_keeps_engaged_error() {
    let out = reply(json!({"op": "lib_status", "calls": [
        {"call": "set_load_status", "value": 3},
        {"call": "set_error", "args": [[0x61], [0x62]]},
        {"call": "move"},
    ]}));
    let last = &out["result"]["calls"][2];
    assert_eq!(
        last["value"]["error"],
        json!({"message": [0x61], "details": [0x62]})
    );
    assert_eq!(
        last["state"],
        json!({"load_status": 3, "error": {"message": [], "details": []}})
    );
}

#[test]
fn source_equality() {
    let a = json!({"uri": [0x61], "type": [], "options": [], "disabled": false});
    let b = json!({"uri": [0x61], "type": [], "options": [], "disabled": true});
    let out = reply(json!({"op": "lib_source", "a": a, "b": b}))["result"].clone();
    assert_eq!(out["eq"], json!(false));
    assert_eq!(out["ne"], json!(true));
    assert_eq!(out["copy_eq"], json!(true));
    assert_eq!(out["moved_from"]["uri"], json!([]));
}

#[test]
fn data_moves_and_destroys_plugins() {
    let out = reply(json!({"op": "lib_data", "calls": [
        {"call": "set_plugin", "slot": 0, "name": [0x41]},
        {"call": "move_construct", "slot": 0},
        {"call": "set_plugin", "slot": 0, "name": [0x42]},
        {"call": "move_assign", "target": 1, "source": 0},
        {"call": "reset", "slot": 1},
        {"call": "move_assign", "target": 0, "source": 0},
    ]}));
    assert_eq!(
        out["error"],
        invalid("self move assignment is outside the request language")
    );
    let out = reply(json!({"op": "lib_data", "calls": [
        {"call": "set_plugin", "slot": 0, "name": [0x41]},
        {"call": "move_construct", "slot": 0},
        {"call": "set_plugin", "slot": 0, "name": [0x42]},
        {"call": "move_assign", "target": 1, "source": 0},
        {"call": "reset", "slot": 1},
        {"call": "set_plugin", "slot": 0, "name": [0x43]},
    ]}))["result"]
        .clone();
    assert_eq!(out["calls"][3]["destroyed"], json!([[0x41]]));
    assert_eq!(out["calls"][4]["destroyed"], json!([[0x42]]));
    assert_eq!(out["destroyed_at_end"], json!([[0x43]]));
}

#[test]
fn manager_production_defers_fixture_compares() {
    let calls = json!([{"call": "lock"}, {"call": "lock"}, {"call": "unlock"},
                       {"call": "is_project_scoped"}]);
    let out = reply(json!({"op": "manager", "project": true, "calls": calls}));
    assert_eq!(out["error"]["kind"], json!("unported"));
    assert_eq!(
        out["error"]["unit"],
        json!("common.libraries.application.ui.p002")
    );
    let out = reply(json!({"op": "manager_fixture", "project": true, "calls": calls}));
    assert_eq!(out["result"]["calls"][1]["value"], json!(true));
    assert_eq!(out["result"]["calls"][3]["value"], json!(true));
    let out = reply(json!({"op": "manager_fixture", "project": false,
                           "calls": [{"call": "unlock"}]}));
    assert_eq!(out["error"], invalid("no lock is held"));
}

#[test]
fn adapter_inline_bodies() {
    let row = json!({"nickname": [], "uri": [], "type": [], "options": [], "scope": 7});
    let out = reply(json!({"op": "adapter_fixture", "calls": [
        {"call": "supports_configuration_dialog", "row": row},
        {"call": "show_configuration_dialog", "row": row, "scope": -1},
        {"call": "check_library", "lib": {"modify_hash": 5},
         "reply": {"load_status": 2, "error": null}},
        {"call": "check_library", "lib": null, "reply": null},
    ]}))["result"]
        .clone();
    assert_eq!(out["calls"][0]["value"], json!(false));
    assert_eq!(out["calls"][1]["value"], json!(5101));
    assert_eq!(
        out["calls"][2]["value"],
        json!({"result": {"load_status": 2, "error": null}, "load_one": [5]})
    );
    assert_eq!(
        out["calls"][3]["value"],
        json!({"result": null, "load_one": [null]})
    );
}

#[test]
fn malformed_requests() {
    assert_eq!(
        reply(json!({"op": "lib_data", "calls": [{"call": "x"}, 1]}))["error"],
        invalid("expected object")
    );
    assert_eq!(
        reply(json!({"op": "lib_data", "calls": [{"call": "reset", "slot": 1}]}))["error"],
        invalid("invalid slot")
    );
    assert_eq!(
        reply(
            json!({"op": "lib_data", "calls": [{"call": "set_file_stamp", "slot": 0,
                                                  "value": -1}]})
        )["error"],
        invalid("expected uint64: value")
    );
}
