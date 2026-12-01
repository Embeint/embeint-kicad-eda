// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CASES: usize = 176;
const CONTROLS: usize = 61;

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

/// Every public case succeeds: no header body on these paths defers.
#[test]
fn public_cases_all_succeed() {
    let mut count = 0;
    for line in
        include_str!("../../../port/cases/include.preview_items.application.ui.p001.jsonl").lines()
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
    for line in include_str!("../../../port/oracle/fixtures/preview-items-controls.jsonl").lines() {
        let control: Value = serde_json::from_str(line)?;
        let reply = dispatch(&control["request"].to_string());
        assert_eq!(reply["error"], control["error"], "{reply}");
        count += 1;
    }
    assert_eq!(count, CONTROLS);
    Ok(())
}

#[test]
fn locked_in_point_steps_after_writing_the_last_point() {
    let reply = dispatch(&request(json!({"op": "multistep", "max_step": 1,
        "reject_regresses": null, "accept": [true],
        "steps": [{"op": "add_point", "x": 3, "y": -4, "lock_in": true}]})));
    assert_eq!(
        reply["result"],
        json!({
            "initial": {"step": 0, "last": [0, 0], "changed": false},
            "steps": [{
                "calls": [["acceptPoint", [3, -4], 0, [3, -4], true], ["getMaxStep", 1]],
                "value": null,
                "state": {"step": 1, "last": [3, -4], "changed": true}
            }],
            "destroy": [["~TEST_MANAGER"]]
        })
    );
}

#[test]
fn accepted_points_skip_reject_regresses() {
    let reply = dispatch(&request(json!({"op": "multistep", "max_step": 2,
        "reject_regresses": false, "accept": [true, false],
        "steps": [{"op": "add_point", "x": 0, "y": 0, "lock_in": true},
                  {"op": "add_point", "x": 1, "y": 1, "lock_in": true}]})));
    let steps = &reply["result"]["steps"];
    assert_eq!(steps[0]["calls"].as_array().map(Vec::len), Some(2));
    assert_eq!(steps[1]["calls"][1], json!(["rejectRegresses", 1, false]));
    assert_eq!(steps[1]["state"]["step"], json!(1));
}
