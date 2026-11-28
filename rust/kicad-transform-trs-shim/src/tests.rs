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

/// Every public case succeeds or defers at the logging KiROUND of an integer result.
#[test]
fn public_cases_succeed_or_defer_at_the_logging_kiround() -> Result<(), serde_json::Error> {
    let mut outcomes: BTreeMap<String, usize> = BTreeMap::new();
    for line in CASES.lines() {
        let case: Value = serde_json::from_str(line)?;
        let reply = dispatch(line);
        if reply.get("result").is_some() {
            *outcomes.entry("ok".into()).or_default() += 1;
            continue;
        }
        assert_eq!(
            reply["error"],
            json!({"kind": "unported", "unit": "libs.kimath.src.math.util.application.ui.p001",
                   "upstream": "kimathLogOverflow"}),
            "{reply}"
        );
        let op = case["input"]["op"].as_str().unwrap_or_default();
        assert!(
            matches!(op, "apply_i" | "inverse_apply_i" | "rescale_around"),
            "{op}"
        );
        *outcomes.entry(op.to_string()).or_default() += 1;
    }
    assert!(outcomes["ok"] > 0, "{outcomes:?}");
    Ok(())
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
