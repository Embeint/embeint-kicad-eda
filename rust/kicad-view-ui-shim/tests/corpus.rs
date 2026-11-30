// SPDX-License-Identifier: GPL-3.0-or-later
//! The public corpus is accepted by the Rust shim: no refusal, and every deferral names one of
//! the view.cpp / view_controls.cpp callees this header calls, owned by the common/view units.
use kicad_view_ui_shim::dispatch;
use serde_json::Value;

const CASES: &str = include_str!("../../../port/cases/include.view.application.ui.p001.jsonl");

#[test]
fn every_public_case_compares_or_defers_to_a_common_view_unit() {
    let mut results = 0;
    let mut deferred = 0;
    for line in CASES.lines() {
        let reply: Value = dispatch(line);
        let case = reply["case"].as_str().unwrap_or_default().to_string();
        if reply.get("result").is_some() {
            results += 1;
            continue;
        }
        assert_eq!(reply["error"]["kind"], "unported", "{case}: {reply}");
        let upstream = reply["error"]["upstream"].as_str().unwrap_or_default();
        let unit = reply["error"]["unit"].as_str().unwrap_or_default();
        let expected = match upstream {
            "KIGFX::VIEW::MarkStaticDirty"
            | "KIGFX::VIEW::layerStateChanged"
            | "KIGFX::VIEW::noteLodRead"
            | "KIGFX::VIEW::VIEW" => "common.view.application.ui.p001",
            "KIGFX::VC_SETTINGS::Reset" => "common.view.application.ui.p002",
            other => panic!("{case}: unexpected deferral {other}"),
        };
        assert_eq!(unit, expected, "{case}");
        deferred += 1;
    }
    eprintln!("{results} results, {deferred} deferred");
    assert_eq!((results, deferred), (1121, 661));
}
