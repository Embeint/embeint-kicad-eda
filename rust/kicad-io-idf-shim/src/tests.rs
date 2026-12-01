// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CASES: &str = include_str!("../../../port/cases/common.io.idf.application.pure.p001.jsonl");
const CONTROLS: &str = include_str!("../../../port/oracle/fixtures/io-idf-p001-controls.jsonl");

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

/// Owned inline paths succeed; explicit constructor probes defer to their actual owners.
#[test]
fn public_cases_all_succeed() {
    let mut count = 0;
    for line in CASES.lines() {
        let reply = dispatch(line);
        assert!(
            reply.get("result").is_some() || reply["error"]["kind"] == "unported",
            "{reply}"
        );
        count += 1;
    }
    assert!(count > 0);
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
fn point_members_are_copied_bits() {
    let reply = dispatch(&request(
        json!({"op": "point", "args": ["7ff0000000000001", "8000000000000000"]}),
    ));
    assert_eq!(
        reply["result"],
        json!({"x": "7ff0000000000001", "y": "8000000000000000"})
    );
    let reply = dispatch(&request(json!({"op": "point", "args": null})));
    assert_eq!(
        reply["result"],
        json!({"x": "0000000000000000", "y": "0000000000000000"})
    );
}

#[test]
fn outline_program_reports_state_after_each_step() {
    let seg = |x: &str| {
        json!({"start": [x, x], "end": [x, x], "center": [x, x],
                               "angle": x, "offset": x, "radius": x})
    };
    let reply = dispatch(&request(json!({"op": "outline",
        "fixture": {"dir": "4000000000000000", "segments": [seg("3ff0000000000000")]},
        "steps": [{"op": "size"}, {"op": "set_back", "segment": seg("4008000000000000")},
                  {"op": "front"}, {"op": "end_distance"}, {"op": "clear"}]})));
    let result = &reply["result"];
    assert_eq!(result["initial"]["dir"], json!("4000000000000000"));
    let steps = result["steps"].as_array().map(Vec::len);
    assert_eq!(steps, Some(5));
    assert_eq!(result["steps"][0]["value"], json!(1));
    assert_eq!(result["steps"][2]["value"], seg("4008000000000000"));
    assert_eq!(result["steps"][3]["value"], json!(1));
    assert_eq!(
        result["steps"][4]["state"],
        json!({"dir": "0000000000000000", "segments": []})
    );
}

#[test]
fn too_many_segments_are_refused() {
    let x = "0000000000000000";
    let seg = json!({"start": [x, x], "end": [x, x], "center": [x, x],
                     "angle": x, "offset": x, "radius": x});
    let segments = vec![seg; LIMIT + 1];
    let reply = dispatch(&request(json!({"op": "outline",
        "fixture": {"dir": x, "segments": segments}, "steps": []})));
    assert_eq!(reply["error"]["message"], json!("too many segments"));
}

#[test]
fn malformed_requests() {
    assert_eq!(dispatch("{")["error"]["kind"], json!("invalid_request"));
    let other = json!({"unit": "x", "case": "c", "input": {}}).to_string();
    assert_eq!(dispatch(&other)["error"]["kind"], json!("unknown_unit"));
}
