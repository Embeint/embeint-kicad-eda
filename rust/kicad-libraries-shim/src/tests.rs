// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn reply(input: Value) -> Value {
    dispatch(&json!({"unit": UNIT, "case": "t", "input": input}).to_string())
}

fn invalid(message: &str) -> Value {
    json!({"kind": "invalid_input", "message": message})
}

fn row_state(nickname: Value, flags: [bool; 3], scope: i32) -> Value {
    json!({"nickname": nickname, "uri": [], "type": [], "options": [], "description": [],
           "disabled": flags[0], "hidden": flags[1], "ok": flags[2], "error_description": [],
           "scope": scope})
}

#[test]
fn errors_and_table_ok() {
    assert_eq!(
        reply(json!({"op": "error", "args": [[0x41, -1]]}))["result"],
        json!({"error": {"message": [0x41, -1], "details": []}})
    );
    assert_eq!(
        reply(json!({"op": "error", "args": [[], [0]]}))["result"],
        json!({"error": {"message": [], "details": [0]}})
    );
    assert_eq!(
        reply(json!({"op": "table_ok"}))["result"],
        json!({"error": {"message": [0x54, 0x61, 0x62, 0x6C, 0x65, 0x5F, 0x4F, 0x4B],
                         "details": []}})
    );
    assert_eq!(
        reply(json!({"op": "error", "args": []}))["error"],
        invalid("expected 1 or 2 constructor arguments")
    );
    assert_eq!(
        reply(json!({"op": "error", "args": [[0x41], [2147483648i64]]}))["error"],
        invalid("integer out of range: details")
    );
}

#[test]
fn row_script_and_defaults() {
    let out = reply(json!({"op": "row", "calls": [
        {"call": "set_nickname", "text": [0x4B]},
        {"call": "set_disabled_default"},
        {"call": "set_scope", "scope": -9},
        {"call": "copy"},
        {"call": "set_disabled", "value": false},
        {"call": "nickname"},
    ]}));
    let result = &out["result"];
    assert_eq!(result["initial"], row_state(json!([]), [false; 3], 0));
    assert_eq!(
        result["calls"][3]["value"],
        row_state(json!([0x4B]), [true, false, false], -9)
    );
    assert_eq!(
        result["calls"][4]["state"],
        row_state(json!([0x4B]), [false, false, false], -9)
    );
    assert_eq!(result["calls"][5]["value"], json!([0x4B]));
}

#[test]
fn tables_defer_after_decoding() {
    let deferred = reply(
        json!({"op": "table", "from_clipboard": true, "buffer": [0x28],
                               "scope": 1, "calls": [{"call": "rows_pop"}]}),
    );
    assert_eq!(
        deferred["error"],
        json!({"kind": "unported", "unit": "common.libraries.application.ui.p003",
               "upstream": "LIBRARY_TABLE::LIBRARY_TABLE(bool, const wxString&, LIBRARY_TABLE_SCOPE)"})
    );
    let malformed = reply(json!({"op": "table", "from_clipboard": true, "buffer": [],
                                "scope": 1, "calls": [{"call": "row", "index": 4096,
                                                       "row": {"call": "uri"}}]}));
    assert_eq!(malformed["error"], invalid("expected index"));
}

#[test]
fn malformed_requests() {
    assert_eq!(
        reply(json!({"op": 1}))["error"],
        invalid("expected string: op")
    );
    assert_eq!(
        reply(json!({"op": "row", "calls": [{"call": "set_ok"}]}))["error"],
        invalid("unexpected or missing field")
    );
    assert_eq!(
        reply(json!({"op": "row", "calls": [{"call": "get_options_map"}]}))["error"],
        invalid("unknown call")
    );
    let wrong_unit = dispatch(r#"{"unit":"x","case":"c","input":{}}"#);
    assert_eq!(wrong_unit["error"]["kind"], json!("unknown_unit"));
}
