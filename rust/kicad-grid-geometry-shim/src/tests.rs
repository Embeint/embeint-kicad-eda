// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::collections::BTreeMap;

const CASES: &str = include_str!(
    "../../../port/cases/libs.kimath.src.geometry.grid_geometry.application.ui.p001.jsonl"
);
const CONTROLS: &str = include_str!("../../../port/oracle/fixtures/grid-geometry-controls.jsonl");

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

fn returning() -> Options {
    Options {
        assert_host: AssertHost::Returning,
    }
}

/// Every public case succeeds, or defers at the production wxOnAssert exactly when its grid has
/// an unnamed KIND; with a returning host every case succeeds.
#[test]
fn public_cases_succeed_or_defer_at_the_assertion_host() -> Result<(), serde_json::Error> {
    let mut outcomes: BTreeMap<&str, usize> = BTreeMap::new();
    for line in CASES.lines() {
        let case: Value = serde_json::from_str(line)?;
        let kind = case["input"]["grid"]["kind"].as_i64().unwrap_or(-1);
        let reply = dispatch(line);
        if kind == 0 || kind == 1 {
            assert!(reply.get("result").is_some(), "{reply}");
            assert_eq!(reply["result"]["assertions"], json!([]));
            *outcomes.entry("ok").or_default() += 1;
        } else {
            assert_eq!(
                reply["error"],
                json!({"kind": "unported", "unit": UNIT, "upstream": "wxOnAssert"}),
                "{reply}"
            );
            let continued = dispatch_with(line, returning());
            assert_eq!(
                continued["result"]["assertions"].as_array().map(Vec::len),
                Some(1)
            );
            *outcomes.entry("asserted").or_default() += 1;
        }
    }
    assert!(
        outcomes["ok"] > 0 && outcomes["asserted"] > 0,
        "{outcomes:?}"
    );
    Ok(())
}

#[test]
fn controls_refuse_exactly_as_recorded() -> Result<(), serde_json::Error> {
    let mut count = 0;
    for line in CONTROLS.lines() {
        let control: Value = serde_json::from_str(line)?;
        for options in [Options::default(), returning()] {
            let reply = dispatch_with(&control["request"].to_string(), options);
            assert_eq!(reply["error"], control["error"], "{reply}");
        }
        count += 1;
    }
    assert!(count > 0);
    Ok(())
}

#[test]
fn replies_carry_each_result_and_the_assertions() {
    let grid = |kind: i64| {
        json!({"kind": kind, "origin": [bits(1.0), bits(2.0)], "pitch": [bits(1.0), bits(1.0)],
               "orientation": bits(0.0), "extent": [bits(3.0), bits(3.0)]})
    };
    let snap = json!({"op": "snap", "grid": grid(0), "point": [bits(2.4), bits(3.6)]});
    assert_eq!(
        dispatch(&request(snap))["result"],
        json!({"point": [bits(2.0), bits(4.0)], "assertions": []})
    );
    let area = json!({"op": "area", "grid": grid(0)});
    assert_eq!(
        dispatch(&request(area))["result"],
        json!({"area": bits(36.0), "assertions": []})
    );
    let contains =
        json!({"op": "contains_default", "grid": grid(1), "point": [bits(1.0), bits(4.0)]});
    assert_eq!(
        dispatch(&request(contains))["result"],
        json!({"value": true, "assertions": []})
    );
    let unnamed = json!({"op": "area", "grid": grid(-3)});
    assert_eq!(
        dispatch_with(&request(unnamed), returning())["result"],
        json!({"area": bits(0.0), "assertions": [{"line": 136, "function": "Area",
               "condition": "\"Assert failure\"", "message": "GRID_GEOMETRY::Area: unhandled KIND"}]})
    );
}
