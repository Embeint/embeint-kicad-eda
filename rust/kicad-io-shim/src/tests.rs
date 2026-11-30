// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn reply(input: Value) -> Value {
    dispatch(&json!({"unit": UNIT, "case": "t", "input": input}).to_string())
}

fn desc(description: Value, exts: Value, dir: Value, flags: [bool; 3], valid: bool) -> Value {
    json!({"description": description, "file_extensions": exts, "extensions_in_dir": dir,
           "is_file": flags[0], "can_read": flags[1], "can_write": flags[2], "bool": valid})
}

#[test]
fn omitted_arguments_take_the_header_defaults() {
    let two = reply(json!({"op": "file_desc", "args": [[0x41], ["6b696361645f73796d"]]}));
    assert_eq!(
        two["result"]["desc"],
        desc(
            json!([0x41]),
            json!(["6b696361645f73796d"]),
            json!([]),
            [true; 3],
            true
        )
    );
    let six = reply(json!({"op": "file_desc",
                           "args": [[], [], ["00ff"], false, true, false]}));
    assert_eq!(
        six["result"]["desc"],
        desc(
            json!([]),
            json!([]),
            json!(["00ff"]),
            [false, true, false],
            false
        )
    );
    let four = reply(json!({"op": "file_desc", "args": [[0], [""], [], false]}));
    assert_eq!(
        four["result"]["desc"],
        desc(
            json!([0]),
            json!([""]),
            json!([]),
            [false, true, true],
            true
        )
    );
    assert_eq!(
        reply(json!({"op": "file_desc_default"}))["result"]["desc"],
        desc(json!([]), json!([]), json!([]), [true; 3], false)
    );
}

#[test]
fn plugin_defaults_and_state() {
    let out = reply(json!({"op": "plugin", "name": [0x4B, -5],
    "library_desc": [[0x41], ["6131"], ["62"], false],
    "calls": [
        {"call": "set_reporter", "reporter": 2},
        {"call": "set_progress_reporter", "reporter": 0},
        {"call": "get_library_file_desc"},
        {"call": "set_reporter", "reporter": null},
        {"call": "create_configuration_dialog", "parent": 3, "library_path": [0x2F]},
        {"call": "is_pcb_io"},
    ]}));
    let result = &out["result"];
    let name = json!([0x4B, -5]);
    assert_eq!(
        result["initial"],
        json!({"name": name, "reporter": null, "progress_reporter": null})
    );
    assert_eq!(result["calls"][0]["state"]["reporter"], json!(2));
    assert_eq!(result["calls"][1]["state"]["progress_reporter"], json!(0));
    assert_eq!(
        result["calls"][2]["value"],
        desc(
            json!([0x41]),
            json!(["6131"]),
            json!(["62"]),
            [false, true, true],
            true
        )
    );
    assert_eq!(
        result["calls"][3]["state"],
        json!({"name": name, "reporter": null, "progress_reporter": 0})
    );
    assert_eq!(result["calls"][4]["value"], json!({"dialog": null}));
    assert_eq!(result["calls"][5]["value"], json!(false));
}

#[test]
fn refusals() {
    let message = |input: Value| reply(input)["error"]["message"].clone();
    assert_eq!(
        message(json!({"op": "null_plugin", "call": {"call": "get_name"}})),
        json!(UNDEFINED)
    );
    assert_eq!(
        message(json!({"op": "null_plugin", "call": {"call": "nope"}})),
        json!("unknown call")
    );
    assert_eq!(
        message(json!({"op": "file_desc", "args": [[]]})),
        json!("expected 2 to 6 constructor arguments")
    );
    assert_eq!(
        message(json!({"op": "file_desc", "args": [[2147483648_i64], []]})),
        json!("integer out of range: description")
    );
    assert_eq!(
        message(json!({"op": "file_desc", "args": [[], ["0A"]]})),
        json!("invalid hex: file_extensions")
    );
    assert_eq!(
        message(json!({"op": "file_desc", "args": [[], [], [], 1]})),
        json!("expected bool: is_file")
    );
    assert_eq!(
        message(json!({"op": "plugin", "name": [], "library_desc": [[], []],
                       "calls": [{"call": "set_reporter", "reporter": 4}]})),
        json!("expected handle: reporter")
    );
}
