// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

#[test]
fn a_three_point_arc_reports_its_state_and_replies() {
    let reply = dispatch(&request(json!({
        "arc": {"ctor": "three_point", "start": [10, 0], "mid": [0, 10], "end": [-10, 0], "width": 0},
        "calls": [{"call": "central_angle"}, {"call": "center"}]
    })));
    assert_eq!(reply["result"]["replies"][1], json!([0, 0]));
    assert_eq!(
        reply["result"]["state"]["bbox"],
        json!({"pos": [-10, 0], "size": [20, 10]})
    );
}

#[test]
fn the_degenerate_segment_constructor_records_its_assertion() {
    let reply = dispatch(&request(json!({
        "arc": {"ctor": "segments", "seg_a": [[0, 0], [10, 0]], "seg_b": [[0, 5], [10, 5]],
                "radius": 5, "width": 0},
        "calls": []
    })));
    assert_eq!(reply["result"]["assertions"][0]["line"], json!(124));
}

#[test]
fn undefined_and_wired_polyline_replies() {
    let reply = dispatch(&request(json!({
        "arc": {"ctor": "three_point", "start": [0, 0], "mid": [5, 5], "end": [10, 0], "width": 0},
        "calls": [{"call": "move", "vector": [2147483647, 0]}]
    })));
    assert_eq!(reply["error"]["message"], json!(UNDEFINED));
    let reply = dispatch(&request(json!({
        "arc": {"ctor": "three_point", "start": [1000000, 0], "mid": [0, 1000000],
                "end": [-1000000, 0], "width": 0},
        "calls": [{"call": "convert_to_polyline"}]
    })));
    let points = reply["result"]["replies"][0]["points"].as_array();
    assert!(points.is_some_and(|p| p.len() > 2));
    assert_eq!(points.and_then(|p| p.first()), Some(&json!([1000000, 0])));
    assert_eq!(points.and_then(|p| p.last()), Some(&json!([-1000000, 0])));
    assert_eq!(reply["result"]["replies"][0]["closed"], json!(false));
}
