// SPDX-License-Identifier: GPL-3.0-or-later
//! Rust-only checks of the committed corpus and refusal controls. The exact C++ comparison is
//! the live difftest; these keep the Rust side's counts explicit, check that every corpus case
//! succeeds and every control is refused with its recorded message, and check a few replies
//! against what the pinned source must do.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use kicad_kiplatform_wxgtk_ui_shim::dispatch;
use serde_json::{json, Value};

const CASES: &str =
    include_str!("../../../port/cases/libs.kiplatform.port.wxgtk.application.ui.p001.jsonl");
const CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/kiplatform-wxgtk-ui-p001-controls.jsonl");
const EXPECTED: &str = include_str!("../expected-replies.json");
const UNIT: &str = "libs.kiplatform.port.wxgtk.application.ui.p001";

fn parse(text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}

#[test]
fn every_case_succeeds_and_the_counts_match() -> Result<(), String> {
    let expected = parse(EXPECTED)?;
    let mut cases = 0u64;
    for line in CASES.lines() {
        let reply = dispatch(line);
        let request = parse(line)?;
        if reply["case"] != request["case"]
            || reply["unit"] != UNIT
            || reply.get("result").is_none()
        {
            return Err(format!("case did not succeed: {reply}"));
        }
        // Deterministic: the same request gives the same reply.
        if dispatch(line) != reply {
            return Err(format!("nondeterministic reply: {}", request["case"]));
        }
        cases += 1;
    }
    if Some(cases) != expected["cases"].as_u64() || expected["deferred"] != 0 {
        return Err(format!("{cases} cases, expected {}", expected["cases"]));
    }
    Ok(())
}

#[test]
fn every_control_is_refused_with_its_message() -> Result<(), String> {
    let expected = parse(EXPECTED)?;
    let mut controls = 0u64;
    for line in CONTROLS.lines() {
        let control = parse(line)?;
        let request = serde_json::to_string(&control["request"]).map_err(|e| e.to_string())?;
        let reply = dispatch(&request);
        if reply["error"] != control["error"] {
            return Err(format!(
                "{}: {} != {}",
                control["request"]["case"], reply["error"], control["error"]
            ));
        }
        controls += 1;
    }
    if Some(controls) != expected["controls"].as_u64() {
        return Err(format!("{controls} controls"));
    }
    Ok(())
}

fn run(input: Value) -> Value {
    dispatch(&json!({"unit": UNIT, "case": "t", "input": input}).to_string())
}

#[test]
fn dark_theme_brightness_boundary() -> Result<(), String> {
    // (128 / 255) * 0.299 + (128 / 255) * 0.587 + (128 / 255) * 0.117 = 0.5034 is not dark;
    // 127 gives 0.4995, which is.
    for (grey, dark) in [(128, false), (127, true)] {
        let reply = run(json!({"op": "run",
            "host": {"objects": {}, "replies": {"wxSystemSettings::GetColour": [[grey, grey, grey, 255]]},
                     "trace": false},
            "steps": [{"call": "IsDarkTheme", "args": {}}]}));
        if reply["result"]["steps"][0]["returned"] != json!(dark) {
            return Err(format!("{grey}: {reply}"));
        }
    }
    Ok(())
}

#[test]
fn unobscured_size_reads_the_height_first() -> Result<(), String> {
    let reply = run(json!({"op": "run",
        "host": {"objects": {"100001": {"widget": 5, "parent": null, "children": [],
                                        "top_level": true, "im_context": null}},
                 "replies": {"wxWindow::GetSize": [[100, 50], [101, 51]],
                             "wxSystemSettings::GetMetric": [10, 20]},
                 "trace": false},
        "steps": [{"call": "GetUnobscuredSize", "args": {"window": 100001}}]}));
    // The first GetSize() and metric (wxSYS_HSCROLL_Y) make the height: 50 - 10.
    if reply["result"]["steps"][0]["returned"] != json!([81, 40]) {
        return Err(reply.to_string());
    }
    Ok(())
}
