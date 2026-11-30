// SPDX-License-Identifier: GPL-3.0-or-later
//! Replies of the adapter protocol for a few requests, with both assertion hosts.
use super::*;

fn request(case: &str, input: Value) -> String {
    json!({"unit": UNIT, "case": case, "input": input}).to_string()
}

fn returning(line: &str) -> Value {
    dispatch_with(
        line,
        Options {
            assert_host: AssertHost::Returning,
        },
    )
}

#[test]
fn replies() {
    let cases = [
        (
            json!({"op":"uni_forward","bytes":"e0a080","result":true}),
            json!({"count":3,"result":0x800,"assertions":[]}),
        ),
        (
            json!({"op":"uni_forward","bytes":"c0","result":true}),
            json!({"count":0,"result":4294967295u32,"assertions":[{"file":"utf8.cpp","line":106,
                "function":"uni_forward","condition":"\"Assert failure\"",
                "message":"uni_forward: invalid start byte"}]}),
        ),
        (
            json!({"op":"uni_forward","bytes":"c0","result":false}),
            json!({"count":0,"result":null,"assertions":[]}),
        ),
        (
            json!({"op":"is_utf8","bytes":"41c3a900ff"}),
            json!({"value":true,"assertions":[]}),
        ),
        (
            json!({"op":"from_wchar","units":[65,1114112,66]}),
            json!({"bytes":"41","assertions":[{"file":"strconv.cpp","line":1165,
                "function":"FromWChar","condition":"\"Assert failure\"",
                "message":"trying to encode undefined Unicode character"}]}),
        ),
        (
            json!({"op":"append_unicode","initial":"78","ws":[233,2147483713u32]}),
            json!({"bytes":"78c3a941","self":true,"assertions":[]}),
        ),
        (
            json!({"op":"wx_str","bytes":"41e0808042"}),
            json!({"units":[65],"assertions":[]}),
        ),
        (
            json!({"op":"stream","bytes":"610062","stream":{"state":{"bad":false,"eof":false,"fail":false},
                "exceptions":{"bad":false,"eof":false,"fail":false},"flags":["left"],"width":5,"fill":46,
                "buffer":{"capacity":null}}}),
            json!({"bytes":"6100622e2e","state":{"bad":false,"eof":false,"fail":false},"width":0,
                "outcome":"returned","setup_threw":false,"self":true,"assertions":[]}),
        ),
    ];
    for (index, (input, result)) in cases.into_iter().enumerate() {
        let case = format!("t{index}");
        let reply = returning(&request(&case, input));
        assert_eq!(reply, json!({"unit": UNIT, "case": case, "result": result}));
    }
}

#[test]
fn production_host_defers_at_the_assertion() {
    // The default is the production host.
    let reply = dispatch(&request(
        "d",
        json!({"op":"from_wxstring","units":[1114112]}),
    ));
    assert_eq!(
        reply["error"],
        json!({"kind":"unported","unit":UNIT,"upstream":"wxOnAssert"})
    );
    // Without an assertion the hosts agree.
    let line = request("e", json!({"op":"from_wxstring","units":[65,0,66]}));
    assert_eq!(returning(&line), dispatch(&line));
    assert_eq!(dispatch(&line)["result"]["bytes"], json!("41"));
}

#[test]
fn malformed_requests_are_refused_with_the_adapter_messages() {
    for (input, message) in [
        (json!({"op":"nope"}), "unknown operation"),
        (json!({"op":"is_utf8"}), "unexpected or missing field"),
        (json!({"op":"is_utf8","bytes":"4"}), "invalid hex: bytes"),
        (
            json!({"op":"uni_forward","bytes":"41","result":1}),
            "expected boolean: result",
        ),
        (
            json!({"op":"from_wchar","units":[2147483648u32]}),
            "integer out of range: units",
        ),
        (
            json!({"op":"append_unicode","initial":"","ws":[-1]}),
            "integer out of range: ws",
        ),
    ] {
        let reply = dispatch(&request("m", input));
        assert_eq!(
            reply["error"],
            json!({"kind":"invalid_input","message":message})
        );
    }
}
