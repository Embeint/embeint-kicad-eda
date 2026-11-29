// SPDX-License-Identifier: GPL-3.0-or-later
//! Rust-only checks of the committed corpora and refusal controls. The exact C++ comparison
//! is the live difftest; these keep the Rust side's counts explicit and check each reported
//! value against the request that produced it.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

use kicad_kinng_shim::dispatch;
use serde_json::{json, Value};

const HEADER_CASES: &str =
    include_str!("../../../port/cases/libs.kinng.include.application.pure.p001.jsonl");
const CONTROLS: &str = include_str!("../../../port/oracle/fixtures/kinng-controls.jsonl");
const EXPECTED: &str = include_str!("../expected-replies.json");

fn initial_members(url: &Value, callback_set: bool) -> Value {
    json!({"joinable": false, "shutdown": false, "socket_url": url, "callback_set": callback_set,
           "shared_message": "", "pending_reply": "", "has_reply": false})
}

/// What the header steps must report: the stored target (by tag) is what an invoke reaches.
fn header_steps(steps: &[Value]) -> (Vec<Value>, bool) {
    let mut current: Option<u64> = None;
    let mut replies = Vec::new();
    for step in steps {
        if let Some(tag) = step.get("set") {
            current = tag.as_i64().map(|t| t.unsigned_abs());
            replies.push(json!({"callback_set": current.is_some()}));
        } else if let Some(message) = step.get("invoke") {
            let received: Vec<Value> = current
                .map(|tag| json!({"tag": tag, "message": message}))
                .into_iter()
                .collect();
            replies.push(json!({"called": current.is_some(), "received": received}));
        } else {
            replies.push(json!({"socket_path": "", "same_reference": true}));
        }
    }
    (replies, current.is_some())
}

#[test]
fn every_header_case_succeeds_with_the_requested_values() -> Result<(), serde_json::Error> {
    let expected: Value = serde_json::from_str(EXPECTED)?;
    let mut cases = 0u64;
    for line in HEADER_CASES.lines() {
        let request: Value = serde_json::from_str(line)?;
        let reply = dispatch(line);
        let id = &request["case"];
        let input = &request["input"];
        assert_eq!(reply["unit"], request["unit"], "{id}");
        assert_eq!(reply["case"], *id, "{id}");
        let result = &reply["result"];
        assert!(result.is_object(), "{id}: {reply}");
        let url = &input["url"];
        if input["op"] == "construct" {
            assert_eq!(result["socket_path"], *url, "{id}");
            assert_eq!(result["members"], initial_members(url, false), "{id}");
        } else {
            let steps = input["steps"].as_array().cloned().unwrap_or_default();
            let (mut replies, set) = header_steps(&steps);
            for reply in &mut replies {
                if reply.get("socket_path").is_some() {
                    reply["socket_path"] = url.clone();
                }
            }
            assert_eq!(result["steps"], json!(replies), "{id}");
            assert_eq!(result["members"], initial_members(url, set), "{id}");
        }
        cases += 1;
    }
    let counts = &expected["libs.kinng.include.application.pure.p001"];
    assert_eq!(Some(cases), counts["cases"].as_u64());
    assert_eq!(Some(cases), counts["compared"].as_u64());
    assert_eq!(counts["deferred"], 0);
    Ok(())
}

#[test]
fn controls_are_refused_with_the_recorded_message() -> Result<(), serde_json::Error> {
    let expected: Value = serde_json::from_str(EXPECTED)?;
    let mut count = 0u64;
    for line in CONTROLS.lines() {
        let control: Value = serde_json::from_str(line)?;
        let reply = dispatch(&control["request"].to_string());
        assert_eq!(
            reply["error"], control["error"],
            "{}",
            control["request"]["case"]
        );
        count += 1;
    }
    assert_eq!(Some(count), expected["controls"].as_u64());
    Ok(())
}
