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
const SOURCE_CASES: &str =
    include_str!("../../../port/cases/libs.kinng.src.application.ui.p001.jsonl");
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

/// The listener's opening events: the start trace, then nng_rep0_open.
fn opens(events: &[Value]) -> bool {
    events.first()
        == Some(
            &json!({"call": "wxLogTrace", "mask": "KINNG", "message": "KINNG_REQUEST_SERVER starting"}),
        )
        && events.get(1) == Some(&json!({"call": "nng_rep0_open"}))
}

#[test]
fn every_source_case_succeeds_step_for_step() -> Result<(), serde_json::Error> {
    let expected: Value = serde_json::from_str(EXPECTED)?;
    let mut cases = 0u64;
    for line in SOURCE_CASES.lines() {
        let request: Value = serde_json::from_str(line)?;
        let reply = dispatch(line);
        let id = &request["case"];
        let steps = request["input"]["steps"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let replies = reply["result"]["steps"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert_eq!(replies.len(), steps.len(), "{id}: {reply}");
        let mut running = false;
        for (step, result) in steps.iter().zip(&replies) {
            assert_eq!(result["do"], step["do"], "{id}");
            let events = result["events"].as_array().cloned().unwrap_or_default();
            match step["do"].as_str().unwrap_or_default() {
                "start" => {
                    assert_eq!(result["returned"], true, "{id}");
                    // A new listener exactly when none was joinable.
                    assert_eq!(opens(&events), !running, "{id}");
                }
                "running" => assert_eq!(result["returned"], running, "{id}"),
                "socket_path" => assert_eq!(result["socket_path"], request["input"]["url"], "{id}"),
                "stop" | "destroy" => assert_eq!(result["listener"], "none", "{id}"),
                _ => {}
            }
            // A barrier's Stop() joins the listener within its step.
            running = result["listener"] != "none";
            for event in &events {
                if event["call"] == "wxLogTrace" {
                    assert_eq!(event["mask"], "KINNG", "{id}");
                }
            }
        }
        cases += 1;
    }
    let counts = &expected["libs.kinng.src.application.ui.p001"];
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

/// Every event of `case` with call `call`, as `field` (all steps, in order).
fn calls(case: &str, call: &str, field: &str) -> Vec<Value> {
    let line = SOURCE_CASES
        .lines()
        .find(|line| line.contains(&format!("\"case\":\"{case}\"")))
        .unwrap_or_default();
    assert!(!line.is_empty(), "{case}");
    let reply = dispatch(line);
    let mut found = Vec::new();
    for step in reply["result"]["steps"]
        .as_array()
        .cloned()
        .unwrap_or_default()
    {
        for event in step["events"].as_array().cloned().unwrap_or_default() {
            if event["call"] == call {
                found.push(event[field].clone());
            }
        }
    }
    found
}

/// The send each step of `case` made, in order.
fn sends(case: &str) -> Result<Vec<Value>, serde_json::Error> {
    let line = SOURCE_CASES
        .lines()
        .find(|line| line.contains(&format!("\"case\":\"{case}\"")))
        .unwrap_or_default();
    let reply = dispatch(line);
    let mut sent = Vec::new();
    for step in reply["result"]["steps"]
        .as_array()
        .cloned()
        .unwrap_or_default()
    {
        for event in step["events"].as_array().cloned().unwrap_or_default() {
            if event["call"] == "nng_send" {
                sent.push(event["data"].clone());
            }
        }
    }
    assert!(!line.is_empty(), "{case}");
    Ok(sent)
}

#[test]
fn barrier_schedules_reach_the_shared_control_state() -> Result<(), serde_json::Error> {
    // The callback replies A; another thread replies B while it is held: B is sent.
    assert_eq!(
        sends("barrier-callback-reply-then-external-reply")?,
        [json!("42")]
    );
    // B before the callback's own reply: A is sent.
    assert_eq!(
        sends("barrier-external-reply-then-callback-reply")?,
        [json!("41")]
    );
    // A Reply blocked on m_mutex during nng_send is the next request's reply.
    assert_eq!(
        sends("barrier-reply-during-send-is-next")?,
        [json!("41"), json!("42")]
    );
    // Stop while the callback runs wins over its reply.
    assert!(sends("barrier-stop-in-callback-before-its-reply")?.is_empty());
    // Stop after the listener unlocks m_mutex: seen at the loop head, after the send.
    assert_eq!(sends("barrier-stop-after-send-unlock")?, [json!("41")]);
    // A Reply blocked during nng_send completes before one made after the unlock.
    assert_eq!(
        sends("barrier-blocked-reply-then-unlocked-reply")?,
        [json!("7231"), json!("43")]
    );
    Ok(())
}

#[test]
fn a_callback_clears_or_replaces_itself_for_the_next_request() {
    // Clear, then reply "ok": the next request runs no callback and waits for "second".
    assert_eq!(
        calls("self-set-clear-then-reply", "callback", "tag"),
        [json!(1)]
    );
    assert_eq!(
        calls("self-set-clear-then-reply", "nng_send", "data"),
        [json!("6f6b"), json!("7365636f6e64")]
    );
    // Replace with tag 2: requests two and three run it.
    assert_eq!(
        calls("self-set-replace-then-reply", "callback", "tag"),
        [json!(1), json!(2), json!(2)]
    );
    // A chain of four targets, the last clearing: the fifth request runs none.
    assert_eq!(
        calls("self-set-chain-of-four-then-clear", "callback", "tag"),
        [json!(1), json!(2), json!(3), json!(4)]
    );
    // The replacement made during ~KINNG_REQUEST_SERVER's join runs nowhere, but the target ran.
    assert_eq!(
        calls("self-set-replace-during-destroy", "callback", "tag"),
        [json!(2)]
    );
    // Across Stop and Start, the replacement stays.
    assert_eq!(
        calls(
            "self-set-replace-persists-across-restart",
            "callback",
            "tag"
        ),
        [json!(1), json!(2)]
    );
}
