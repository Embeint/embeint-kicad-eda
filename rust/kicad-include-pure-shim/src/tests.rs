// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CASES: usize = 792;
const DEFERRED: usize = 13;
const CONTROLS: usize = 96;

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

/// Every public case succeeds except the JSON_SCHEMA_VALIDATOR cases, whose constructor is
/// deferred to common.application.ui.p024.
#[test]
fn public_cases_succeed_or_defer_to_the_owner() {
    let mut count = 0;
    let mut deferred = 0;
    for line in include_str!("../../../port/cases/include.application.pure.p003.jsonl").lines() {
        let reply = dispatch(line);
        if reply.get("result").is_none() {
            assert_eq!(reply["error"]["kind"], "unported", "{reply}");
            assert_eq!(
                reply["error"]["unit"], "common.application.ui.p024",
                "{reply}"
            );
            deferred += 1;
        }
        count += 1;
    }
    assert_eq!(count, CASES);
    assert_eq!(deferred, DEFERRED);
}

#[test]
fn controls_refuse_exactly_as_recorded() -> Result<(), serde_json::Error> {
    let mut count = 0;
    for line in
        include_str!("../../../port/oracle/fixtures/include-pure-p003-controls.jsonl").lines()
    {
        let control: Value = serde_json::from_str(line)?;
        let reply = dispatch(&control["request"].to_string());
        assert_eq!(reply["error"], control["error"], "{reply}");
        count += 1;
    }
    assert_eq!(count, CONTROLS);
    Ok(())
}

#[test]
fn internal_transfer_moves_and_destroys_external_hands_over() {
    let reply = dispatch(&request(json!({"op": "any", "slots": 2, "steps": [
        {"op": "in_place", "slot": 0, "type": "SMALL", "args": {"value": 3, "poison": false}},
        {"op": "move_construct", "slot": 1, "from": 0},
        {"op": "in_place", "slot": 0, "type": "BIG", "args": {"value": 4, "poison": false}},
        {"op": "move_assign", "a": 1, "b": 0}
    ]})));
    let steps = &reply["result"]["steps"];
    assert_eq!(
        steps[1]["e"],
        json!([
            ["SMALL", "move", [3, 0, 1, 0]],
            ["SMALL", "destroy", [3, 0, 0, 1]]
        ])
    );
    // Move-assigning the external BIG destroys the target's SMALL and moves no BIG.
    assert_eq!(steps[3]["e"], json!([["SMALL", "destroy", [3, 0, 1, 0]]]));
    assert_eq!(
        reply["result"]["final"],
        json!([["BIG", "destroy", [4, 0, 0, 0, 0, 0]]])
    );
}

#[test]
fn emplace_resets_before_a_throwing_construction() {
    let reply = dispatch(&request(json!({"op": "any", "slots": 2, "steps": [
        {"op": "in_place", "slot": 0, "type": "SMALL", "args": {"value": 1, "poison": true}},
        {"op": "in_place", "slot": 1, "type": "int", "args": {"value": 2}},
        {"op": "copy_assign", "a": 1, "b": 0},
        {"op": "has_value", "slot": 1},
        {"op": "type", "slot": 1}
    ]})));
    let steps = &reply["result"]["steps"];
    assert_eq!(steps[2]["r"]["thrown"], "poisoned");
    // The failed copy assignment left the int in place.
    assert_eq!(steps[4]["r"]["name"], "i");
}

#[test]
fn schema_validator_defers_its_constructor() {
    let reply = dispatch(&request(json!({
        "op": "schema_validator", "schema": {"type": "object"}, "instance": {}
    })));
    assert_eq!(
        reply["error"],
        json!({
            "kind": "unported",
            "unit": "common.application.ui.p024",
            "upstream": "JSON_SCHEMA_VALIDATOR::JSON_SCHEMA_VALIDATOR(const nlohmann::json&)"
        })
    );
}

#[test]
fn default_arguments_reach_the_recording_hosts() {
    let reply = dispatch(&request(json!({"op": "defaults", "calls": [
        {"fn": "GRSetBrush", "dc": null, "color": ["0000000000000000", "0000000000000000", "0000000000000000", "0000000000000000"], "args": []},
        {"fn": "AddHotkeyName", "text": [65], "hotkey": 7, "args": [], "reply": [66]}
    ]})));
    assert_eq!(
        reply["result"]["calls"],
        json!([
            [
                "GRSetBrush",
                null,
                [
                    "0000000000000000",
                    "0000000000000000",
                    "0000000000000000",
                    "0000000000000000"
                ],
                false
            ],
            ["AddHotkeyName", [65], 7, 0]
        ])
    );
}
