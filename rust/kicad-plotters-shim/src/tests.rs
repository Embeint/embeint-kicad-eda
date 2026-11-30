// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn reply(input: Value) -> Value {
    dispatch(&json!({"unit": UNIT, "case": "t", "input": input}).to_string())
}

#[test]
fn constants_and_deferrals() {
    let r = reply(json!({"op": "constants"}));
    assert_eq!(r["result"]["dxf_color"][249], json!(["NBCOLORS", 249]));
    assert_eq!(r["result"]["extensions"]["dxf"], json!([100, 120, 102]));
    let r = reply(json!({"op": "dxf_construct"}));
    assert_eq!(r["error"]["upstream"], "PLOTTER::PLOTTER");
    let r = reply(json!({"op": "plot_params", "calls": ["get_text_mode", "get_dxf_plot_mode"]}));
    assert_eq!(r["error"]["upstream"], "wxOnAssert");
    let line = json!({"unit": UNIT, "case": "t",
                      "input": {"op": "plot_params", "calls": ["get_dxf_plot_mode"]}});
    let r = dispatch_with(
        &line.to_string(),
        Options {
            assert_host: AssertHost::Returning,
        },
    );
    assert_eq!(r["result"]["calls"][0]["value"], 1);
    assert_eq!(r["result"]["calls"][0]["assertions"][0]["line"], 111);
}

#[test]
fn malformed_and_undefined() {
    let r = reply(json!({"op": "null_plotter", "kind": "base", "call": {"call": "pen_finish"}}));
    assert_eq!(r["error"]["message"], UNDEFINED);
    let r = reply(json!({"op": "null_plotter", "kind": "dxf", "call": {"call": "pen_finish"}}));
    assert_eq!(r["error"]["message"], "call not available: pen_finish");
    let r = reply(json!({"op": "nope"}));
    assert_eq!(r["error"]["message"], "unknown operation");
}
