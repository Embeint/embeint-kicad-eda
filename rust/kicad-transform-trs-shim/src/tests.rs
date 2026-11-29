// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::collections::BTreeMap;

const CASES: &str = include_str!(
    "../../../port/cases/libs.kimath.src.geometry.transform_trs.application.ui.p001.jsonl"
);
const CONTROLS: &str = include_str!("../../../port/oracle/fixtures/transform-trs-controls.jsonl");

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

/// Public cases.
const CASE_COUNT: usize = 8332;
/// Public cases whose integer result reaches a logging KiROUND, per operation: with the
/// recording host they continue with the saturated value, with the production host they defer.
const LOGGED: [(&str, usize); 3] = [
    ("apply_i", 759),
    ("inverse_apply_i", 694),
    ("rescale_around", 156),
];

/// With the recording host every public case succeeds; with the production host exactly the
/// cases that log an overflow defer, at util.cpp's wxOnAssert.
#[test]
fn public_cases_succeed_or_defer_at_the_logging_kiround() -> Result<(), serde_json::Error> {
    let mut logged: BTreeMap<String, usize> = BTreeMap::new();
    let mut deferred: BTreeMap<String, usize> = BTreeMap::new();
    let mut count = 0;
    for line in CASES.lines() {
        let case: Value = serde_json::from_str(line)?;
        let op = case["input"]["op"].as_str().unwrap_or_default().to_string();
        count += 1;
        let reply = dispatch(line);
        let result = reply.get("result");
        assert!(result.is_some(), "{reply}");
        if result.is_some_and(|r| r.get("kimath_log").is_some()) {
            *logged.entry(op.clone()).or_default() += 1;
        }
        let reply = dispatch_with(line, LogHost::Deferred);
        if reply.get("result").is_some() {
            continue;
        }
        assert_eq!(
            reply["error"],
            json!({"kind": "unported", "unit": "libs.kimath.src.math.util.application.ui.p001",
                   "upstream": "wxOnAssert"}),
            "{reply}"
        );
        *deferred.entry(op).or_default() += 1;
    }
    let expected: BTreeMap<String, usize> =
        LOGGED.iter().map(|(op, n)| (op.to_string(), *n)).collect();
    assert_eq!(count, CASE_COUNT);
    assert_eq!(logged, expected);
    assert_eq!(deferred, expected);
    Ok(())
}

/// The 1,609 cases whose KiROUND logs an overflow, replayed with both hosts.
#[test]
fn logging_cases_continue_or_defer_with_the_selected_host() {
    let logged = kimath_log::check_hosts(CASES, dispatch_with);
    assert_eq!(logged, LOGGED.iter().map(|(_, n)| n).sum::<usize>());
}

/// The overflow logs of an integer result are reported y first, then x, with the saturated
/// coordinates.
#[test]
fn logged_calls_are_reported_y_before_x() {
    let t = json!({"translate": [0, 0], "rotate": bits(0.0), "scale": [bits(1e10), bits(-1e10)]});
    let reply = dispatch(&request(
        json!({"op": "apply_i", "trs": t, "point": [1, 1]}),
    ));
    let call = |text: &str| {
        json!({"call": "wxOnAssert", "condition": "\"Assert failure\"",
               "function": "kimathLogOverflow", "line": 58,
               "message": format!("

Overflow converting value {text} to i.")})
    };
    assert_eq!(
        reply["result"],
        json!({"point": [i32::MAX, i32::MIN], "kimath_log": [
            call("-10000000000.000000"), call("10000000000.000000")]})
    );
}

#[test]
fn controls_refuse_exactly_as_recorded() -> Result<(), serde_json::Error> {
    let mut count = 0;
    for line in CONTROLS.lines() {
        let control: Value = serde_json::from_str(line)?;
        let reply = dispatch(&control["request"].to_string());
        assert_eq!(reply["error"], control["error"], "{reply}");
        count += 1;
    }
    assert!(count > 0);
    Ok(())
}

#[test]
fn replies_carry_each_result() {
    let t = json!({"translate": [10, 20], "rotate": bits(90.0), "scale": [bits(2.0), bits(3.0)]});
    let reply = dispatch(&request(
        json!({"op": "apply_i", "trs": t, "point": [1, 1]}),
    ));
    assert_eq!(reply["result"], json!({"point": [13, 18]}));
    let reply = dispatch(&request(json!({"op": "default"})));
    assert_eq!(
        reply["result"],
        json!({"trs": {"translate": [0, 0], "rotate": bits(0.0), "scale": [bits(1.0), bits(1.0)]}})
    );
    let reply = dispatch(&request(
        json!({"op": "rescale_around", "trs": "default", "fixed": [2, 0], "sx": bits(3.0), "sy": bits(1.0)}),
    ));
    assert_eq!(
        reply["result"],
        json!({"trs": {"translate": [-4, 0], "rotate": bits(0.0), "scale": [bits(3.0), bits(1.0)]}})
    );
}
