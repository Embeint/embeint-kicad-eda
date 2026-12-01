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

/// The `Get<int>` continuation narrows the stored unsigned value directly (modular, as C++20's
/// static_cast does), and wrong-type conversions throw the library's full type_error text.
#[test]
fn json_get_narrows_unsigned_and_reports_the_source_type() {
    use crate::json::Json;
    use kicad_include_settings::json_settings_internals::JsonGet;
    let get = |j: &Json| -> std::result::Result<i32, String> {
        JsonGet::<i32>::json_get(j).map_err(|e| format!("{e:?}"))
    };
    assert_eq!(get(&Json::UInt(9_223_372_036_854_775_808)), Ok(0));
    assert_eq!(get(&Json::UInt(9_223_372_036_854_775_809)), Ok(1));
    assert_eq!(get(&Json::UInt(18_446_744_073_709_551_614)), Ok(-2));
    assert_eq!(get(&Json::Int(-4_294_967_297)), Ok(-1));
    assert_eq!(get(&Json::Bool(true)), Ok(1));
    for (json, name) in [
        (Json::Null, "null"),
        (Json::Str("x".into()), "string"),
        (Json::Array(Vec::new()), "array"),
        (Json::Object(Default::default()), "object"),
    ] {
        let message = format!("[json.exception.type_error.302] type must be number, but is {name}");
        assert!(
            get(&json).err().is_some_and(|e| e.contains(&message)),
            "{name}"
        );
    }
    let as_bool: std::result::Result<bool, String> =
        JsonGet::<bool>::json_get(&Json::Null).map_err(|e| format!("{e:?}"));
    assert!(as_bool
        .err()
        .is_some_and(|e| e.contains("type must be boolean, but is null")));
    let as_string: std::result::Result<String, String> =
        JsonGet::<String>::json_get(&Json::UInt(1)).map_err(|e| format!("{e:?}"));
    assert!(as_string
        .err()
        .is_some_and(|e| e.contains("type must be string, but is number")));
}
