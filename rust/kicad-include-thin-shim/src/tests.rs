// SPDX-License-Identifier: GPL-3.0-or-later
//! Protocol checks of the adapter itself; the corpus comparison is the live difftest.

use serde_json::{json, Value};

use crate::dispatch;

fn reply(input: Value) -> Value {
    dispatch(&json!({"unit": crate::UNIT, "case": "t", "input": input}).to_string())
}

#[test]
fn malformed_requests_fail_closed() {
    assert_eq!(
        dispatch("not json")["error"]["kind"],
        json!("invalid_request")
    );
    assert_eq!(
        reply(json!({"op": "nope"}))["error"]["message"],
        json!("unknown operation")
    );
    assert_eq!(
        reply(json!({"op": "constants", "x": 1}))["error"]["message"],
        json!("unexpected or missing field")
    );
}

#[test]
fn fixture_rewind_and_null_rewind() {
    let fixture = json!({"kind": "file", "length": 0, "line_num": 9, "line": "6100",
                         "capacity": 0, "max_line_length": 4, "source": [115],
                         "own": false, "file": {"content": "616263", "position": 3, "eof": true}});
    let out = reply(json!({"op": "line_reader", "fixture": fixture, "calls": ["rewind", "line"]}));
    assert_eq!(out["result"]["state"]["line_num"], json!(0));
    assert_eq!(
        out["result"]["state"]["file"],
        json!({"position": 0, "eof": false, "error": false})
    );
    assert_eq!(
        out["result"]["calls"][1],
        json!({"offset": 0, "c_string": "61"})
    );
    let mut closed = fixture.clone();
    closed["file"] = Value::Null;
    let out = reply(json!({"op": "line_reader", "fixture": closed, "calls": ["rewind"]}));
    assert_eq!(
        out["error"]["message"],
        json!("undefined: rewind( nullptr ) in FILE_LINE_READER::Rewind")
    );
}

#[test]
fn formatter_constructor_and_deferral() {
    let out = reply(json!({"op": "string_formatter", "args": [-1], "calls": []}));
    assert_eq!(
        out["result"],
        json!({"threw": {"type": "std::length_error",
                          "what": "cannot create std::vector larger than max_size()"}})
    );
    let out = reply(json!({"op": "string_formatter", "args": [],
                           "calls": [{"call": "indent", "nest": 1}]}));
    assert_eq!(out["error"]["kind"], json!("unported"));
    let out = reply(json!({"op": "string_formatter", "args": [0],
                           "calls": [{"call": "print", "nest": null, "text": "61"}]}));
    assert_eq!(
        out["error"]["message"],
        json!("undefined: &m_buffer[0] of an empty OUTPUTFORMATTER buffer")
    );
}

#[test]
fn parser_defers_at_the_generated_lexer_or_reader() {
    let out = reply(json!({"op": "parser", "reader": null, "iu_per_mm": 1}));
    assert_eq!(
        out["error"]["unit"],
        json!("build.common.generated.ui.p001")
    );
    let out = reply(json!({"op": "parser", "reader": {"text": "", "source": []}, "iu_per_mm": 1}));
    assert_eq!(out["error"]["unit"], json!("common.application.ui.p033"));
}
