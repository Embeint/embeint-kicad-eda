// SPDX-License-Identifier: GPL-3.0-or-later
//! The public corpus is accepted by the Rust shim (no refusal). Only the cases reaching a member
//! defined outside the headers defer, each to the owner of that member: the COLOR4D and
//! EDA_ANGLE variant data constructors and GetAsAny (unit common.properties.application.ui.p001),
//! the STD_OPTIONAL variant data constructors (common.properties.application.ui.p002), and the
//! wx string formatting and parsing no unit ports (this unit's typed host deferrals).
use kicad_properties_p001_shim::dispatch;
use serde_json::Value;

const CASES: &str =
    include_str!("../../../port/cases/include.properties.application.ui.p001.jsonl");

const OWNERS: [&str; 3] = [
    "common.properties.application.ui.p001",
    "common.properties.application.ui.p002",
    "include.properties.application.ui.p001",
];

/// The wx library internals this unit defers as typed host calls.
const WX_INTERNALS: [&str; 5] = [
    "wxString::FromCDouble(double, int)",
    "wxString::ToLongLong(wxLongLong_t*, int)",
    "wxString::ToULongLong(wxULongLong_t*, int)",
    "wxString::ToCDouble(double*)",
    "wxAtol(const wxString&)",
];

#[test]
fn every_public_case_succeeds_or_defers_to_its_owner() {
    let mut compared = 0;
    let mut deferred = 0;
    for line in CASES.lines() {
        let reply: Value = dispatch(line);
        let case = reply["case"].as_str().unwrap_or_default().to_string();
        if let Some(error) = reply.get("error") {
            assert_eq!(error["kind"], "unported", "{case}: {reply}");
            let unit = error["unit"].as_str().unwrap_or_default();
            assert!(OWNERS.contains(&unit), "{case}: {reply}");
            if unit == "include.properties.application.ui.p001" {
                let upstream = error["upstream"].as_str().unwrap_or_default();
                assert!(WX_INTERNALS.contains(&upstream), "{case}: {reply}");
            }
            // Variant data is only constructed by these requests.
            if case.starts_with("variant-data-") {
                assert_eq!(unit, "common.properties.application.ui.p001", "{case}");
            }
            deferred += 1;
        } else {
            assert!(reply.get("result").is_some(), "{case}: {reply}");
            compared += 1;
        }
    }
    eprintln!("{compared} results, {deferred} deferrals");
    assert!(compared > deferred);
}
