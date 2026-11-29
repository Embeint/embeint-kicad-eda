// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::collections::BTreeMap;

const CASES: &str = include_str!("../../../port/cases/include.gal.application.ui.p001.jsonl");
const CONTROLS: &str = include_str!("../../../port/oracle/fixtures/color4d-controls.jsonl");

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

fn returning() -> Options {
    Options {
        assert_host: AssertHost::Returning,
    }
}

/// Every public case succeeds without an assertion, or defers at the production wxOnAssert; with
/// a returning host every case succeeds, and it records an assertion exactly when the production
/// host deferred.
#[test]
fn public_cases_succeed_or_defer_at_the_assertion_host() -> Result<(), serde_json::Error> {
    let mut outcomes: BTreeMap<&str, usize> = BTreeMap::new();
    for line in CASES.lines() {
        let reply = dispatch(line);
        let continued = dispatch_with(line, returning());
        let recorded = continued["result"]["assertions"].as_array().map(Vec::len);
        if reply.get("result").is_some() {
            assert_eq!(reply["result"]["assertions"], json!([]), "{reply}");
            assert_eq!(reply, continued);
            *outcomes.entry("ok").or_default() += 1;
        } else {
            assert_eq!(
                reply["error"],
                json!({"kind": "unported", "unit": UNIT, "upstream": "wxOnAssert"}),
                "{reply}"
            );
            assert!(recorded.is_some_and(|n| n > 0), "{continued}");
            *outcomes.entry("asserted").or_default() += 1;
        }
    }
    assert!(
        outcomes.get("ok").is_some_and(|n| *n > 0)
            && outcomes.get("asserted").is_some_and(|n| *n > 0),
        "{outcomes:?}"
    );
    Ok(())
}

#[test]
fn controls_refuse_exactly_as_recorded() -> Result<(), serde_json::Error> {
    let mut count = 0;
    for line in CONTROLS.lines() {
        let control: Value = serde_json::from_str(line)?;
        for options in [Options::default(), returning()] {
            let reply = dispatch_with(&control["request"].to_string(), options);
            assert_eq!(reply["error"], control["error"], "{reply}");
            assert_eq!(reply["case"], control["request"]["case"]);
        }
        count += 1;
    }
    assert_eq!(count, 21);
    Ok(())
}

#[test]
fn assertion_arguments_and_continuation() {
    let reply = dispatch_with(
        &request(json!({"op": "brightened", "factor": "4000000000000000",
                        "color": {"r": "3fe0000000000000", "g": "0000000000000000",
                                  "b": "0000000000000000", "a": "3ff0000000000000",
                                  "text": true}})),
        returning(),
    );
    // 2.0: r = 0.5 * -1.0 + 2.0 = 1.5, g = b = 2.0; m_text is not copied.
    assert_eq!(
        reply["result"],
        json!({"color": {"r": "3ff8000000000000", "g": "4000000000000000",
                         "b": "4000000000000000", "a": "3ff0000000000000", "text": false},
               "assertions": [
                   {"line": 267, "function": "Brightened",
                    "condition": "aFactor >= 0.0 && aFactor <= 1.0", "message": ""},
                   {"line": 124, "function": "COLOR4D", "condition": "r >= 0.0 && r <= 1.0",
                    "message": ""},
                   {"line": 125, "function": "COLOR4D", "condition": "g >= 0.0 && g <= 1.0",
                    "message": ""},
                   {"line": 126, "function": "COLOR4D", "condition": "b >= 0.0 && b <= 1.0",
                    "message": ""}]})
    );
}

#[test]
fn in_place_bodies_return_their_operand_and_keep_the_text() {
    for op in ["brighten", "darken"] {
        let reply = dispatch(&request(json!({"op": op, "factor": "3fe0000000000000",
            "color": {"r": "3ff0000000000000", "g": "0000000000000000",
                      "b": "3fe0000000000000", "a": "0000000000000000", "text": true}})));
        assert_eq!(reply["result"]["self"], json!(true));
        assert_eq!(reply["result"]["color"]["text"], json!(true));
    }
    let reply = dispatch(&request(json!({"op": "invert",
        "color": {"r": "3ff0000000000000", "g": "0000000000000000",
                  "b": "3fe0000000000000", "a": "7ff8000000000001", "text": false}})));
    assert_eq!(
        reply["result"],
        json!({"color": {"r": "0000000000000000", "g": "3ff0000000000000",
                         "b": "3fe0000000000000", "a": "7ff8000000000001", "text": false},
               "self": true, "assertions": []})
    );
}

#[test]
fn malformed_envelopes() {
    let reply = dispatch("{\"unit\":\"x\",\"case\":\"c\",\"input\":{}}");
    assert_eq!(reply["error"]["kind"], json!("unknown_unit"));
    let reply = dispatch("not json");
    assert_eq!(reply["error"]["kind"], json!("invalid_request"));
    let reply = dispatch(&json!({"unit": UNIT, "case": "c", "input": 1}).to_string());
    assert_eq!(reply["error"]["kind"], json!("invalid_request"));
}
