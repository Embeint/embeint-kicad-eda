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
fn rewired_calls_and_their_domains() {
    // CheckClearance reaches Segment (shape_line_chain.cpp p001, ported) inside the domain.
    let reply = dispatch(&request(json!({
        "chains": [{"points": [[0, 0], [10, 0]]}],
        "calls": [{"call": "check_clearance", "a": 0, "point": [1, 1], "dist": 2}]
    })));
    assert_eq!(reply["result"]["replies"][0], json!(true));
    let reply = dispatch(&request(json!({
        "chains": [{"points": [[0, 0], [10, 0]]}],
        "calls": [{"call": "check_clearance", "a": 0, "point": [2000000, 1], "dist": 2}]
    })));
    assert_eq!(reply["error"]["message"], json!(OUTSIDE));
    // A one-point chain's NearestPoint reaches Segment's wxCHECK: the production wxOnAssert
    // defers.
    let reply = dispatch(&request(json!({
        "chains": [{"points": [[3, 4]]}],
        "calls": [{"call": "nearest_point", "a": 0, "point": [0, 0]}]
    })));
    assert_eq!(reply["error"]["upstream"], json!("wxOnAssert"));
    assert_eq!(
        reply["error"]["unit"],
        json!("libs.kimath.src.geometry.shape_line_chain.application.ui.p001")
    );
}

#[test]
fn transform_to_polygon_goes_through_the_base_and_defers() {
    // The adapter calls TransformToPolygon through SHAPE_LINE_CHAIN_BASE; the chain's override
    // runs (not the base's empty body) and defers at AddOutline, for an empty chain too.
    for points in [json!([]), json!([[0, 0], [10, 0], [10, 10]])] {
        let reply = dispatch(&request(json!({
            "chains": [{"points": points, "closed": true}],
            "calls": [{"call": "transform_to_polygon", "a": 0, "error": 1, "error_loc": "outside"}]
        })));
        assert_eq!(reply["error"]["kind"], json!("unported"));
        assert_eq!(
            reply["error"]["upstream"],
            json!("SHAPE_POLY_SET::AddOutline")
        );
        assert_eq!(
            reply["error"]["unit"],
            json!("libs.kimath.src.geometry.shape_poly_set.application.ui.p001")
        );
    }
}

#[test]
fn undefined_evaluations_are_refused() {
    let reply = dispatch(&request(json!({
        "chains": [{"points": []}],
        "calls": [{"call": "point_along", "a": 0, "length": 0}]
    })));
    assert_eq!(reply["error"]["message"], json!(UNDEFINED));
}

const CORPUS: &str = include_str!(
    "../../../port/cases/libs.kimath.src.geometry.shape_line_chain.application.ui.p002.jsonl"
);
const CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/shape-line-chain-source-controls.jsonl");

/// Every public case either succeeds or defers to exactly these owners, these many times.
#[test]
fn public_cases_succeed_or_defer_to_their_actual_owners() {
    use std::collections::BTreeMap;
    let mut deferred: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut ok = 0;
    for line in CORPUS.lines() {
        let reply = dispatch(line);
        if reply.get("result").is_some() {
            ok += 1;
            continue;
        }
        assert_eq!(reply["error"]["kind"], "unported", "{reply}");
        let key = (
            reply["error"]["unit"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            reply["error"]["upstream"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        );
        *deferred.entry(key).or_default() += 1;
    }
    let p001 = "libs.kimath.src.geometry.shape_line_chain.application.ui.p001";
    let sps = "libs.kimath.src.geometry.shape_poly_set.application.ui.p001";
    let expected: BTreeMap<(String, String), usize> = [
        (p001, "wxOnAssert", 49),
        (sps, "SHAPE_POLY_SET::AddOutline", 116),
        (sps, "SHAPE_POLY_SET::OffsetLineChain", 9),
    ]
    .into_iter()
    .map(|(u, s, n)| ((u.to_string(), s.to_string()), n))
    .collect();
    assert_eq!(deferred, expected);
    assert_eq!(ok, 2018);
}

#[test]
fn logging_cases_continue_or_defer_with_the_selected_host() {
    assert_eq!(kimath_log::check_hosts(CORPUS, dispatch_with), 0);
}

#[test]
fn controls_refuse_exactly_as_recorded() -> core::result::Result<(), serde_json::Error> {
    let mut count = 0;
    for line in CONTROLS.lines() {
        let control: Value = serde_json::from_str(line)?;
        let reply = dispatch(&control["request"].to_string());
        assert_eq!(reply["error"], control["error"], "{line}");
        count += 1;
    }
    assert_eq!(count, 531);
    Ok(())
}
