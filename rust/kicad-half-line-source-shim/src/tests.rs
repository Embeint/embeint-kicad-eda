// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CASES: usize = 8596;
const CONTROLS: usize = 1253;

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

/// Every public case succeeds: no half_line.cpp body or callee on these paths defers.
#[test]
fn public_cases_all_succeed() {
    let mut count = 0;
    for line in include_str!(
        "../../../port/cases/libs.kimath.src.geometry.half_line.application.ui.p001.jsonl"
    )
    .lines()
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
    for line in
        include_str!("../../../port/oracle/fixtures/half-line-source-controls.jsonl").lines()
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
fn replies_carry_each_operation_result() {
    let ray = json!([[0, 0], [10, 0]]);
    let reply = dispatch(&request(
        json!({"op": "nearest_point", "ray": ray, "point": [25, 7]}),
    ));
    assert_eq!(reply["result"], json!({"point": [25, 0]}));
    // Behind the start: the start itself.
    let reply = dispatch(&request(
        json!({"op": "nearest_point", "ray": ray, "point": [-25, 7]}),
    ));
    assert_eq!(reply["result"], json!({"point": [0, 0]}));
    let reply = dispatch(&request(
        json!({"op": "contains", "ray": ray, "point": [25, 1]}),
    ));
    assert_eq!(reply["result"], json!({"contains": true}));
    // One unit off the line on the other side: the offset's negative y puts it in another
    // quadrant than the direction's zero y.
    let reply = dispatch(&request(
        json!({"op": "contains", "ray": ray, "point": [25, -1]}),
    ));
    assert_eq!(reply["result"], json!({"contains": false}));
    let reply = dispatch(&request(
        json!({"op": "contains", "ray": ray, "point": [-25, 0]}),
    ));
    assert_eq!(reply["result"], json!({"contains": false}));
    // The vertical crossing at x = 30 lies on the segment, x = -5 is behind the start.
    let reply = dispatch(&request(
        json!({"op": "intersect_seg", "ray": ray, "seg": [[30, -5], [30, 5]]}),
    ));
    assert_eq!(reply["result"], json!({"point": [30, 0]}));
    let reply = dispatch(&request(
        json!({"op": "intersect_seg", "ray": ray, "seg": [[-5, -5], [-5, 15]]}),
    ));
    assert_eq!(reply["result"], json!({"point": null}));
    let reply = dispatch(&request(
        json!({"op": "intersect_half_line", "ray": ray, "other": [[5, 5], [5, 15]]}),
    ));
    assert_eq!(reply["result"], json!({"point": null}));
    let reply = dispatch(&request(
        json!({"op": "intersect_half_line", "ray": ray, "other": [[5, 5], [5, -15]]}),
    ));
    assert_eq!(reply["result"], json!({"point": [5, 0]}));
    let reply = dispatch(&request(
        json!({"op": "same_quadrant", "a": [0, -1], "b": [5, -7]}),
    ));
    assert_eq!(reply["result"], json!({"same": true}));
}

#[test]
fn malformed_requests_are_rejected() {
    let reply = dispatch("{\"unit\":\"x\",\"case\":\"c\",\"input\":{}}");
    assert_eq!(reply["error"]["kind"], "unknown_unit");
    let reply = dispatch("{\"unit\":1}");
    assert_eq!(reply["error"]["kind"], "invalid_request");
    let reply = dispatch(&request(
        json!({"op": "contains", "ray": [[0, 0]], "point": [0, 0]}),
    ));
    assert_eq!(reply["error"]["message"], "expected segment");
    let reply = dispatch(&request(
        json!({"op": "contains", "ray": [[0, 0], [i64::from(i32::MAX) + 1, 0]], "point": [0, 0]}),
    ));
    assert_eq!(reply["error"]["message"], "integer out of range");
}
