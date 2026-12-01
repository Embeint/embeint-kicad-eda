// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn reply(input: Value) -> Value {
    dispatch(&json!({"unit": UNIT, "case": "t", "input": input}).to_string())
}

#[test]
fn env_var_item_calls() {
    let r = reply(
        json!({"op": "env_var_item", "ctor": {"kind": "key", "args": [[75], [118], [118]]},
                         "calls": [{"call": "is_default", "args": []},
                                   {"call": "set_value", "args": [[119]]},
                                   {"call": "is_default", "args": []}]}),
    );
    assert_eq!(r["result"]["calls"][0]["value"], json!(true));
    assert_eq!(r["result"]["calls"][2]["value"], json!(false));
}

#[test]
fn pointer_subscript_creates_and_throws() {
    let r = reply(
        json!({"op": "internals", "call": "index_pointer", "json": null,
                         "original": null, "pointer": "/a/1", "assign": {"value": 5}}),
    );
    assert_eq!(r["result"]["json"], json!({"a": [null, 5]}));
    let r = reply(
        json!({"op": "internals", "call": "index_pointer", "json": null,
                         "original": null, "pointer": "/a/01", "assign": null}),
    );
    assert_eq!(r["result"]["exception"]["id"], json!(106));
    assert_eq!(r["result"]["json"], json!({"a": []}));
    let r = reply(
        json!({"op": "internals", "call": "index_pointer", "json": null,
                         "original": null, "pointer": "/123", "assign": null}),
    );
    assert_eq!(r["error"]["message"], json!("limit: array index token"));
}

#[test]
fn deferrals_and_refusals() {
    let r = reply(
        json!({"op": "internals", "call": "at", "json": {}, "original": null,
                         "path": "a.b"}),
    );
    assert_eq!(r["error"]["kind"], json!("unported"));
    let r = reply(
        json!({"op": "common_settings", "enabled": true, "format": 0,
                         "cs_internals": false,
                         "calls": [{"call": "cs_internals", "args": []}]}),
    );
    assert_eq!(
        r["error"]["message"],
        json!("undefined: dereference of a null m_csInternals")
    );
}
