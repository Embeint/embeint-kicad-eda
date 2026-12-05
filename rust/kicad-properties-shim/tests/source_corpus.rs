// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_properties_shim::dispatch;
use serde_json::Value;
const CASES: &str = include_str!("../../../port/cases/common.properties.application.ui.p002.jsonl");
const CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/properties-source-p002-controls.jsonl");
#[test]
fn all_source_cases_have_defined_results_or_precise_host_deferrals() {
    let mut passed = 0;
    let mut deferred = 0;
    for line in CASES.lines() {
        let out = dispatch(line);
        if let Some(error) = out.get("error") {
            assert_eq!(error["kind"], "unported", "{out}");
            assert_eq!(
                error["unit"], "include.properties.application.ui.p001",
                "{out}"
            );
            assert!(
                [
                    "wxString::CmpNoCase(const wxString&) const",
                    "wxString::FromCDouble(double, int)",
                    "wxString::ToLongLong(wxLongLong_t*, int)",
                    "wxString::ToULongLong(wxULongLong_t*, int)",
                    "wxString::ToCDouble(double*)"
                ]
                .contains(&error["upstream"].as_str().unwrap_or_default()),
                "{out}"
            );
            deferred += 1;
        } else {
            assert!(out.get("result").is_some(), "{out}");
            passed += 1;
        }
    }
    assert!(passed > 9000);
    assert!(deferred > 0);
}
#[test]
fn source_controls_are_refusals() {
    let baseline_request: Value = serde_json::from_str(CASES.lines().next().unwrap()).unwrap();
    let baseline = dispatch(&baseline_request.to_string());
    assert!(baseline.get("result").is_some(), "{baseline}");
    for line in CONTROLS.lines() {
        let c: Value = serde_json::from_str(line).unwrap_or_default();
        let out = dispatch(&c["request"].to_string());
        assert_eq!(out["error"], c["error"], "{out}");
        assert_eq!(dispatch(&baseline_request.to_string()), baseline);
    }
}
