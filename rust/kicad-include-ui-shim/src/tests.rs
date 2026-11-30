// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn reply(input: Value) -> Value {
    dispatch(&json!({"unit": UNIT, "case": "t", "input": input}).to_string())
}

fn page(width: f64, height: f64, portrait: bool) -> Value {
    json!({"type": 2, "width": bits_of(width), "height": bits_of(height), "portrait": portrait,
           "paper_id": 9, "description": [65, 51]})
}

#[test]
fn accessors() {
    let r = reply(json!({"op": "page", "page": page(16535.0, 11693.0, false),
                         "call": "is_default", "arg": null}));
    assert_eq!(r["result"]["value"], json!(true));
    let r = reply(json!({"op": "page", "page": page(16535.0, 11693.0, true),
                         "call": "get_wx_orientation", "arg": null}));
    assert_eq!(r["result"]["value"], json!(1));
    let r = reply(json!({"op": "page", "page": page(1000.0, 2000.0, true),
                         "call": "get_size_iu", "arg": bits_of(25400.0)}));
    assert_eq!(
        r["result"]["value"],
        json!([bits_of(25_400_000.0), bits_of(50_800_000.0)])
    );
}

#[test]
fn undefined_conversions_are_refused() {
    let r = reply(json!({"op": "page", "page": page(1e9, 1.0, false),
                         "call": "get_width_iu", "arg": bits_of(10.0)}));
    assert_eq!(
        r["error"]["message"],
        json!("undefined: double to int conversion out of range")
    );
    let r = reply(json!({"op": "page", "page": page(f64::NAN, 1.0, false),
                         "call": "get_height_iu", "arg": bits_of(10.0)}));
    assert_eq!(r["result"]["value"], json!(10));
}

#[test]
fn nan_millimetres_keep_payload() {
    let snan = f64::from_bits(0x7ff0_0000_0000_0001);
    let r = reply(json!({"op": "page", "page": page(snan, 1.0, false),
                         "call": "get_width_mm", "arg": null}));
    assert_eq!(r["result"]["value"], json!("7ff8000000000001"));
}

#[test]
fn deferrals_name_page_info_cpp() {
    let r = reply(json!({"op": "page", "page": page(1.0, 1.0, false),
                         "call": "set_width_mm", "arg": bits_of(10.0)}));
    assert_eq!(r["error"]["kind"], json!("unported"));
    assert_eq!(r["error"]["upstream"], json!("PAGE_INFO::SetWidthMils"));
    assert_eq!(r["error"]["unit"], json!("common.application.ui.p029"));
}

#[test]
fn printout_defaults() {
    let r = reply(
        json!({"op": "printout", "page": page(1.0, 1.0, false), "writes": {},
                         "call": "construct"}),
    );
    let s = &r["result"]["settings"];
    assert_eq!(s["scale"], json!(bits_of(1.0)));
    assert_eq!(s["black_white"], json!(true));
    assert_eq!(s["page_info_is_argument"], json!(true));
    assert_eq!(s["color_settings"], Value::Null);
}

#[test]
fn trace_only_forwards_trace_level() {
    let r = reply(json!({"op": "log_trace_only", "records": [
        {"level": 7, "msg": [104], "info": 1},
        {"level": 3, "msg": [104], "info": 1},
        {"level": u64::MAX, "msg": [], "info": 0}]}));
    let calls = r["result"]["calls"].as_array().cloned().unwrap_or_default();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[1]["level"], json!(7));
}
