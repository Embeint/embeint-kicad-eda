// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::collections::BTreeMap;

const CASES: &str = include_str!(
    "../../../port/cases/libs.kimath.src.geometry.shape_file_io.application.pure.p001.jsonl"
);
const CONTROLS: &str = include_str!("../../../port/oracle/fixtures/shape-file-io-controls.jsonl");

/// Public cases.
const CASE_COUNT: usize = 228;
/// Public cases that write an arc or circle on an open stream, by deferred body.
const DEFERRED: [(&str, usize); 2] = [("SHAPE::Format", 2), ("SHAPE_CIRCLE::Format", 1)];

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

fn text_of(hex: &Value) -> String {
    let s = hex.as_str().unwrap_or_default();
    let bytes: Vec<u8> = (0..s.len() / 2)
        .filter_map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok())
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Every public case succeeds except the writes that reach a deferred `Format`.
#[test]
fn public_cases_succeed_or_defer_at_format() -> core::result::Result<(), serde_json::Error> {
    let mut deferred: BTreeMap<String, usize> = BTreeMap::new();
    let mut count = 0;
    for line in CASES.lines() {
        count += 1;
        let reply = dispatch(line);
        if reply.get("result").is_some() {
            continue;
        }
        assert_eq!(reply["error"]["kind"], "unported", "{reply}");
        let upstream = reply["error"]["upstream"].as_str().unwrap_or_default();
        *deferred.entry(upstream.to_string()).or_default() += 1;
        let case: Value = serde_json::from_str(line)?;
        assert!(case["case"]
            .as_str()
            .is_some_and(|c| c.starts_with("deferred-")));
    }
    assert_eq!(count, CASE_COUNT);
    let expected: BTreeMap<String, usize> =
        DEFERRED.iter().map(|(u, n)| (u.to_string(), *n)).collect();
    assert_eq!(deferred, expected);
    Ok(())
}

/// Every control is refused with its recorded error.
#[test]
fn controls_are_refused() -> core::result::Result<(), serde_json::Error> {
    for line in CONTROLS.lines() {
        let control: Value = serde_json::from_str(line)?;
        let reply = dispatch(&control["request"].to_string());
        assert_eq!(reply["error"], control["error"], "{reply}");
    }
    Ok(())
}

/// Bytes reach stdout's file at the flush in `Write`; the destructor's `endgroup` stays
/// buffered until the stream is closed.
#[test]
fn observations_see_flushed_bytes_only() {
    let square = json!({"kind": "line_chain", "points": [[0, 0], [1, 2]], "closed": false});
    let reply = dispatch(&request(json!({
        "sandbox": {"dirs": [], "files": []},
        "sessions": [
            {"open": "default", "ops": [{"op": "begin_group", "name": "g"}, {"op": "observe"},
                                        {"op": "write", "shape": square}, {"op": "observe"}]},
            {"open": "default", "ops": [{"op": "observe"}]}
        ]
    })));
    let sessions = &reply["result"]["sessions"];
    assert_eq!(text_of(&sessions[0]["ops"][1]["content"]), "");
    let written =
        "group g\nshape 2 <noname> SHAPE_LINE_CHAIN( { VECTOR2I( 0, 0), VECTOR2I( 1, 2)}, false );\n";
    assert_eq!(text_of(&sessions[0]["ops"][3]["content"]), written);
    assert_eq!(text_of(&sessions[1]["ops"][0]["content"]), written);
    assert_eq!(
        text_of(&reply["result"]["stdout"]),
        format!("{written}endgroup\n")
    );
}

/// The modelled `fopen`: a directory opens for reading only, a missing parent or a file parent
/// fails, `"wb"` truncates at open and `"ab"` keeps the bytes.
#[test]
fn the_sandbox_model_follows_linux_fopen() {
    let open = |path: &str, mode: i32| {
        let reply = dispatch(&request(json!({
            "sandbox": {"dirs": ["d"], "files": [{"path": "f", "content": "6869"}]},
            "sessions": [{"open": {"path": path, "mode": mode}, "ops": [{"op": "observe"}]}]
        })));
        let session = &reply["result"]["sessions"][0];
        (
            session["state"]["file"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            text_of(&session["ops"][0]["content"]),
        )
    };
    assert_eq!(open("d", 0).0, "stream");
    assert_eq!(open("d", 1).0, "null");
    assert_eq!(open("d", 2).0, "null");
    assert_eq!(open("f/x", 2).0, "null");
    assert_eq!(open("e/x", 1).0, "null");
    assert_eq!(open("f", 2), ("stream".into(), String::new()));
    assert_eq!(open("f", 1), ("stream".into(), "hi".into()));
    assert_eq!(open("f", 0), ("stream".into(), "hi".into()));
    assert_eq!(open("\u{0}f", 0).0, "null");
    assert_eq!(open("f\u{0}x", 0).0, "stream");
}
