// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

#[test]
fn area_and_state_of_a_closed_square() {
    let reply = dispatch(&request(json!({
        "chains": [{"points": [[0, 0], [10, 0], [10, 10], [0, 10]], "closed": true}],
        "calls": [{"call": "area", "a": 0}, {"call": "base_point_inside", "a": 0, "point": [5, 5]}]
    })));
    assert_eq!(reply["result"]["replies"][0], json!("4059000000000000"));
    assert_eq!(reply["result"]["replies"][1], json!(true));
    assert_eq!(reply["result"]["chains"][0]["closed"], json!(true));
}

#[test]
fn deferrals_and_their_domains() {
    let reply = dispatch(&request(json!({
        "chains": [{"points": [[0, 0], [10, 0]]}],
        "calls": [{"call": "check_clearance", "a": 0, "point": [1, 1], "dist": 2}]
    })));
    assert_eq!(reply["error"]["kind"], json!("unported"));
    assert_eq!(
        reply["error"]["unit"],
        json!("libs.kimath.src.geometry.shape_line_chain.application.ui.p001")
    );
    let reply = dispatch(&request(json!({
        "chains": [{"points": [[0, 0], [10, 0]]}],
        "calls": [{"call": "check_clearance", "a": 0, "point": [2000000, 1], "dist": 2}]
    })));
    assert_eq!(reply["error"]["message"], json!(OUTSIDE));
}

#[test]
fn undefined_evaluations_are_refused() {
    let reply = dispatch(&request(json!({
        "chains": [{"points": []}],
        "calls": [{"call": "point_along", "a": 0, "length": 0}]
    })));
    assert_eq!(reply["error"]["message"], json!(UNDEFINED));
}
