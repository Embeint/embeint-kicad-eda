// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CASES: usize = 705;
const CONTROLS: usize = 48;

fn request(input: Value) -> String {
    json!({"unit": HEADERS_UNIT, "case": "t", "input": input}).to_string()
}

/// Every public case succeeds: no header body on these paths defers.
#[test]
fn public_cases_all_succeed() {
    let mut count = 0;
    for line in include_str!("../../../port/cases/include.gal.application.pure.p001.jsonl").lines()
    {
        let reply = dispatch(line);
        assert!(reply.get("result").is_some(), "{reply}");
        count += 1;
    }
    assert_eq!(count, CASES);
}

#[test]
fn controls_refuse_exactly_as_recorded() -> Result<(), serde_json::Error> {
    let mut count = 0;
    for line in include_str!("../../../port/oracle/fixtures/gal-pure-controls.jsonl").lines() {
        let control: Value = serde_json::from_str(line)?;
        let reply = dispatch(&control["request"].to_string());
        assert_eq!(reply["error"], control["error"], "{reply}");
        count += 1;
    }
    assert_eq!(count, CONTROLS);
    Ok(())
}

#[test]
fn compositor_starts_empty_and_destroys_through_the_trait_object() {
    let reply = dispatch(&request(json!({"op": "compositor", "steps": [
        {"op": "create_buffer", "reply": 7}, {"op": "set_size", "width": 3, "height": 4},
        {"op": "size"}
    ]})));
    assert_eq!(
        reply["result"],
        json!({
            "initial": [0, 0],
            "steps": [7, null, [3, 4]],
            "calls": [["create_buffer"], ["~TEST_COMPOSITOR"]]
        })
    );
}

#[test]
fn print_destroys_the_wrapper_before_its_context() {
    let reply = dispatch(&request(
        json!({"op": "print", "context": true, "steps": [{"op": "get_print_ctx"}]}),
    ));
    assert_eq!(
        reply["result"]["calls"],
        json!([
            ["get_print_ctx"],
            ["~TEST_GAL_PRINT"],
            ["~TEST_PRINT_CONTEXT"]
        ])
    );
}

#[test]
fn cursor_default_is_not_hidpi() {
    let reply = dispatch(&request(json!({"op": "cursor_default", "cursor": 11})));
    assert_eq!(
        reply["result"],
        json!({"cursor": 11, "hidpi": false, "calls": 1})
    );
}

#[test]
fn malformed_requests() {
    assert_eq!(dispatch("{")["error"]["kind"], "invalid_request");
    let other = json!({"unit": "x", "case": "t", "input": {"op": "constants"}}).to_string();
    assert_eq!(dispatch(&other)["error"]["kind"], "unknown_unit");
}
