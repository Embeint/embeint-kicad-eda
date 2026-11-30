// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CASES: usize = 2444;
const CONTROLS: usize = 82;

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

/// Every public case succeeds: no body of the unit defers.
#[test]
fn public_cases_all_succeed() {
    let mut count = 0;
    for line in include_str!("../../../port/cases/common.application.pure.p001.jsonl").lines() {
        let reply = dispatch(line);
        assert!(reply.get("result").is_some(), "{reply}");
        count += 1;
    }
    assert_eq!(count, CASES);
}

#[test]
fn controls_refuse_exactly_as_recorded() -> Result<(), String> {
    let mut count = 0;
    for line in include_str!("../../../port/oracle/fixtures/common-p001-controls.jsonl").lines() {
        // Send the request's own text, so number tokens such as 0.0 and 1e0 stay exact.
        let start = line
            .find("{\"unit\"")
            .ok_or_else(|| format!("no request in {line}"))?;
        let end = line
            .find(", \"error\": ")
            .ok_or_else(|| format!("no error in {line}"))?;
        let control: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        let reply = dispatch(line.get(start..end).ok_or("bad control line")?);
        assert_eq!(reply["error"], control["error"], "{reply}");
        count += 1;
    }
    assert_eq!(count, CONTROLS);
    Ok(())
}

#[test]
fn dpi_limits_are_bit_exact() {
    let reply = dispatch(&request(
        json!({"op": "dpi_scaling", "function": "GetMaxScaleFactor"}),
    ));
    assert_eq!(reply["result"]["value"], "4018000000000000", "{reply}");
}

#[test]
fn windows_names_end_in_exe() {
    let reply = dispatch(&request(
        json!({"op": "executable_names", "config": "windows"}),
    ));
    let units = &reply["result"]["names"][0]["units"];
    assert_eq!(
        units,
        &json!([99, 118, 112, 99, 98, 46, 101, 120, 101]),
        "{reply}"
    );
}

#[test]
fn locale_io_round_trip() {
    let reply = dispatch(&request(json!({
        "op": "locale_io", "config": "setlocale",
        "state": {"count": 0, "user_locale": ""}, "live": 0,
        "replies": ["43", "43", null],
        "steps": ["construct", "destruct"],
    })));
    assert_eq!(reply["result"]["unused_replies"], 0, "{reply}");
    assert_eq!(reply["result"]["calls"][2]["locale"], "43", "{reply}");
}

#[test]
fn wx_locale_is_created_and_deleted_once() {
    let reply = dispatch(&request(json!({
        "op": "locale_io", "config": "wxlocale",
        "state": {"count": 0, "user_locale": "", "wx_locale": false}, "live": 0,
        "replies": [],
        "steps": ["construct", "construct", "destruct", "destruct"],
    })));
    assert_eq!(
        reply["result"]["calls"],
        json!([
            {"fn": "wxLocale", "id": 1, "name": [67], "short_name": [67], "locale": [67],
             "load_default": false},
            {"fn": "~wxLocale", "id": 1},
        ]),
        "{reply}"
    );
}

#[test]
fn null_query_is_refused() {
    let reply = dispatch(&request(json!({
        "op": "locale_io", "config": "setlocale",
        "state": {"count": 0, "user_locale": ""}, "live": 0,
        "replies": [null],
        "steps": ["construct"],
    })));
    assert_eq!(reply["error"]["message"], UNDEFINED, "{reply}");
}
