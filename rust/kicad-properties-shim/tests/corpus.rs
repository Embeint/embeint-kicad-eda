// SPDX-License-Identifier: GPL-3.0-or-later
//! The public corpus is accepted by the Rust shim (no refusal). Only the cases that reach a
//! member defined outside the headers defer, each to the owner of that member: the
//! subscription's move assignment and `reset`, `TypeCast`, the variant data constructors (unit
//! common.properties.application.ui.p002) and `UNITS_PROVIDER`'s constructor
//! (include.application.ui.p013).
use kicad_properties_shim::dispatch;
use serde_json::Value;

const CASES: &str =
    include_str!("../../../port/cases/include.properties.application.ui.p002.jsonl");

fn deferral(case: &str) -> Option<&'static str> {
    let cpp = "common.properties.application.ui.p002";
    if case.starts_with("subscription-deferred-")
        || case.starts_with("type-cast-")
        || case.starts_with("optional-variant-")
        || case.starts_with("variant-factory-")
    {
        Some(cpp)
    } else if case.starts_with("error-format-") {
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
