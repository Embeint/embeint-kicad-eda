// SPDX-License-Identifier: GPL-3.0-or-later
//! Rust-only checks of the committed corpus and refusal controls. The exact C++ comparison is
//! the live difftest; these keep the Rust side's counts explicit, check that every control is
//! refused with its recorded message, and check decoded values of a few cases against what
//! the pinned C++ computes by hand.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use kicad_kiplatform_common_shim::dispatch;
use serde_json::{json, Value};

const CASES: &str =
    include_str!("../../../port/cases/libs.kiplatform.os.common.application.ui.p001.jsonl");
const CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/kiplatform-os-common-ui-p001-controls.jsonl");
const EXPECTED: &str = include_str!("../expected-replies.json");

fn replies() -> Vec<(Value, Value)> {
    CASES
        .lines()
        .map(|line| {
            let request: Value = serde_json::from_str(line).unwrap_or(Value::Null);
            (request, dispatch(line))
        })
        .collect()
}

fn units(text: &str) -> Value {
    Value::from(text.chars().map(|c| c as i32).collect::<Vec<_>>())
}

#[test]
fn every_case_succeeds() {
    let expected: Value = serde_json::from_str(EXPECTED).unwrap_or(Value::Null);
    let mut cases = 0u64;
    for (request, reply) in replies() {
        cases += 1;
        assert_eq!(reply["case"], request["case"]);
        assert!(reply.get("result").is_some(), "{reply}");
    }
    assert_eq!(Some(cases), expected["cases"].as_u64());
    assert_eq!(Some(cases), expected["compared"].as_u64());
    assert_eq!(Some(0), expected["deferred"].as_u64());
}

#[test]
fn every_control_is_refused_with_its_message() {
    let expected: Value = serde_json::from_str(EXPECTED).unwrap_or(Value::Null);
    let mut count = 0u64;
    for line in CONTROLS.lines() {
        let control: Value = serde_json::from_str(line).unwrap_or(Value::Null);
        let request = control["request"].to_string();
        let reply = dispatch(&request);
        assert_eq!(reply["error"], control["error"], "{request}");
        count += 1;
    }
    assert_eq!(Some(count), expected["controls"].as_u64());
}

fn case<'a>(all: &'a [(Value, Value)], id: &str) -> &'a Value {
    all.iter()
        .find(|(request, _)| request["case"] == id)
        .map_or(&Value::Null, |(_, reply)| &reply["result"])
}

#[test]
fn decoded_values_follow_the_pinned_bodies() {
    let all = replies();
    // MakeSiblingTempPath: the target, the pid as unsigned and the counter from zero.
    let first = case(&all, "sibling-0000");
    assert_eq!(
        first["returned"],
        json!([units("/tmp/a.kicad_pcb.kicad-save-1234-0")])
    );
    let three = case(&all, "sibling-0001");
    assert_eq!(
        three["returned"],
        json!([
            units("/a.kicad-save-7-0"),
            units("/a.kicad-save-7-1"),
            units("/b.kicad-save-8-2")
        ])
    );
    let negative = case(&all, "sibling-0005");
    assert_eq!(
        negative["returned"],
        json!([units("x.kicad-save-4294967295-0")])
    );
    // OpenUniqueSiblingTempFile: 0666 for a new target, 0600 for an existing one.
    let modes: Vec<Value> = ["temp-0011", "temp-0012"]
        .iter()
        .map(|id| case(&all, id)["calls"][2]["mode"].clone())
        .collect();
    assert_eq!(modes, vec![json!(0o666), json!(0o600)]);
    // CommitTempFile: a bare target flushes "." (2E), the root "/" (2F).
    let bare = all
        .iter()
        .find(|(request, _)| {
            request["input"]["op"] == "commit_temp_file"
                && request["input"]["args"]["target"] == units("p.kicad_pcb")
        })
        .map(|(_, reply)| &reply["result"]);
    let dir_open = bare.and_then(|r| {
        r["calls"]
            .as_array()
            .and_then(|calls| calls.iter().find(|c| c["fn"] == "open"))
    });
    assert_eq!(dir_open.map(|c| &c["path"]), Some(&json!("2e")));
}
