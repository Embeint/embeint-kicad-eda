// SPDX-License-Identifier: GPL-3.0-or-later
use super::dispatch;
use serde_json::{json, Value};

fn request(input: Value) -> Value {
    let line = json!({"unit": "include.view.application.ui.p001", "case": "t", "input": input});
    dispatch(&line.to_string())
}

#[test]
fn constructors_defer_to_their_sources() {
    let r = request(json!({"op": "construct", "report": []}));
    assert_eq!(r["error"]["kind"], "unported");
    assert_eq!(r["error"]["upstream"], "KIGFX::VIEW::VIEW");
    assert_eq!(r["error"]["unit"], "common.view.application.ui.p001");
    let r = request(json!({"op": "vc_settings"}));
    assert_eq!(r["error"]["upstream"], "KIGFX::VC_SETTINGS::Reset");
    assert_eq!(r["error"]["unit"], "common.view.application.ui.p002");
    let r = request(json!({"op": "controls", "view": false, "settings": null, "steps": []}));
    assert_eq!(r["error"]["upstream"], "KIGFX::VC_SETTINGS::Reset");
}

#[test]
fn checks_record_the_assertion_and_return() {
    let r = request(
        json!({"op": "view", "state": {"dirty_targets": [false, false, false, false]},
        "report": [], "steps": [
            {"op": "is_target_dirty", "target": 4},
            {"op": "mark_target_dirty", "target": 7},
            {"op": "is_dirty"},
            {"op": "set_scale_limits", "maximum": "7ff8000000000000", "minimum": "0000000000000000"}
        ]}),
    );
    let result = &r["result"];
    assert_eq!(result["steps"], json!([false, null, false, null]));
    let calls = result["assertions"].as_array().map_or(0, Vec::len);
    assert_eq!(calls, 3);
    assert_eq!(result["assertions"][2]["line"], 349);
    assert_eq!(result["view"]["max_scale"], "7ff8000000000000");
}

#[test]
fn undefined_reads_are_refused() {
    for steps in [
        json!([{"op": "is_target_dirty", "target": -1}]),
        json!([{"op": "is_layer_visible_cached", "layer": 2048}]),
        json!([{"op": "set_layer_target", "layer": 1, "target": 8}]),
        json!([{"op": "set_boundary_i", "box": [1, 0, i64::MAX, 0]}]),
    ] {
        let r = request(json!({"op": "view", "state": {}, "report": [], "steps": steps}));
        assert_eq!(r["error"]["message"], "undefined view operation", "{steps}");
    }
    let r = request(json!({"op": "view", "state": {"gal": 3}, "report": [],
        "steps": [{"op": "mark_geometry_dirty"}]}));
    assert_eq!(r["error"]["message"], "undefined view operation");
}

#[test]
fn layer_state_changes_defer_after_marking_the_target() {
    let r = request(json!({"op": "view", "state": {}, "report": [],
        "steps": [{"op": "set_layer_visible", "layer": 3, "value": false}]}));
    assert_eq!(r["error"]["upstream"], "KIGFX::VIEW::layerStateChanged");
    let r = request(
        json!({"op": "view", "state": {"layers": [{"key": 3, "target": 1}]},
        "report": [3], "steps": [{"op": "set_layer_diff", "layer": 3}]}),
    );
    assert_eq!(r["result"]["view"]["layers"][0]["diff_layer"], true);
}
