// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CASES: usize = 3888;
const CONTROLS: usize = 489;

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

/// Every public case succeeds: no line.cpp body or callee on these paths defers.
#[test]
fn public_cases_all_succeed() {
    let mut count = 0;
    for line in
        include_str!("../../../port/cases/libs.kimath.src.geometry.line.application.ui.p001.jsonl")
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
    for line in include_str!("../../../port/oracle/fixtures/line-source-controls.jsonl").lines() {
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
    let line = json!([[0, 0], [10, 0]]);
    let reply = dispatch(&request(
        json!({"op": "nearest_point", "line": line, "point": [25, 7]}),
    ));
    assert_eq!(reply["result"], json!({"point": [25, 0]}));
    let reply = dispatch(&request(
        json!({"op": "distance", "line": line, "point": [25, -7]}),
    ));
    assert_eq!(reply["result"], json!({"distance": 7}));
    // The vertical crossing at x = 30 lies on the segment, x = -5 does not.
    let reply = dispatch(&request(
        json!({"op": "intersect_seg", "line": line, "seg": [[30, -5], [30, 5]]}),
    ));
    assert_eq!(reply["result"], json!({"point": [30, 0]}));
    let reply = dispatch(&request(
        json!({"op": "intersect_seg", "line": line, "seg": [[-5, 5], [-5, 15]]}),
    ));
    assert_eq!(reply["result"], json!({"point": null}));
    let reply = dispatch(&request(
        json!({"op": "intersect_line", "line": line, "other": [[-5, 5], [-5, 15]]}),
    ));
    assert_eq!(reply["result"], json!({"point": [-5, 0]}));
    // Collinear lines meet at the midpoint of the two start points, KiROUND half away from zero.
    let reply = dispatch(&request(
        json!({"op": "intersect_line", "line": [[0, 0], [2, 0]], "other": [[-3, 0], [9, 0]]}),
    ));
    assert_eq!(reply["result"], json!({"point": [-2, 0]}));
}

#[test]
fn malformed_requests_are_rejected() {
    let reply = dispatch("{\"unit\":\"x\",\"case\":\"c\",\"input\":{}}");
    assert_eq!(reply["error"]["kind"], "unknown_unit");
    let reply = dispatch("{\"unit\":1}");
    assert_eq!(reply["error"]["kind"], "invalid_request");
    let reply = dispatch(&request(
        json!({"op": "distance", "line": [[0, 0]], "point": [0, 0]}),
    ));
    assert_eq!(reply["error"]["message"], "expected segment");
}
