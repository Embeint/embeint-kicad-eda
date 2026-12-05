// SPDX-License-Identifier: GPL-3.0-or-later
//! Original header corpus, including all continuations exposed by the source port.
//! Only the actual UNITS_PROVIDER owner remains deferred.
use kicad_properties_shim::dispatch;
use serde_json::Value;

const CASES: &str =
    include_str!("../../../port/cases/include.properties.application.ui.p002.jsonl");

fn deferral(case: &str) -> Option<&'static str> {
    if case.starts_with("error-format-") {
        Some("include.application.ui.p013")
    } else {
        None
    }
}

#[test]
fn every_public_case_succeeds_or_defers_to_its_owner() {
    let mut compared = 0;
    let mut deferred = 0;
    for line in CASES.lines() {
        let reply: Value = dispatch(line);
        let case = reply["case"].as_str().unwrap_or_default().to_string();
        let request: Value = serde_json::from_str(line).unwrap_or_default();
        // A message error formatted through a provider defers at the provider's constructor.
        let msg_provider =
            case.starts_with("error-msg-") && request["input"]["format"]["units"].is_object();
        let owner = if msg_provider {
            Some("include.application.ui.p013")
        } else {
            deferral(&case)
        };
        match owner {
            Some(unit) => {
                assert_eq!(reply["error"]["kind"], "unported", "{case}");
                assert_eq!(reply["error"]["unit"], unit, "{case}");
                deferred += 1;
            }
            None => {
                assert!(reply.get("result").is_some(), "{case}: {reply}");
                compared += 1;
            }
        }
    }
    eprintln!("{compared} results, {deferred} deferrals");
    assert!(compared > deferred);
}
