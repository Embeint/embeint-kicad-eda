// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_common_io_shim::dispatch;
use serde_json::json;

#[test]
fn directory_empty_header_retains_target_length_event() {
    let request = json!({
        "unit": "common.io.application.ui.p001", "case": "target-directory-empty",
        "input": {"op":"header", "mode":"directory", "bytes":"", "header":"", "offset":0}
    });
    let reply = dispatch(&request.to_string());
    assert_eq!(
        reply["result"],
        json!({
            "value":true, "asserts":["wxOnAssert"],
            "events":[{"op":"open","quiet":true}, {"op":"is_ok","value":true},
                {"op":"eof","value":false}, {"op":"length","value":i64::MAX},
                {"op":"read_all","size":0,"last":0,"value":true,"error":0,"data":""},
                {"op":"close"}]
        })
    );
}

#[test]
fn directory_offset_above_target_length_stops_before_seek() {
    let request = json!({
        "unit": "common.io.application.ui.p001", "case": "target-directory-offset",
        "input": {"op":"header", "mode":"directory", "bytes":"", "header":"", "offset":1u64<<63}
    });
    let reply = dispatch(&request.to_string());
    assert_eq!(
        reply["result"],
        json!({
            "value":false, "asserts":[],
            "events":[{"op":"open","quiet":true}, {"op":"is_ok","value":true},
                {"op":"eof","value":false}, {"op":"length","value":i64::MAX},
                {"op":"close"}]
        })
    );
}
