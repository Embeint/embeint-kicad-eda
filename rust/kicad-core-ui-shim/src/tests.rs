// SPDX-License-Identifier: GPL-3.0-or-later
//! Replies the pinned C++ oracle produced for a few requests (GCC 13.3 build, recording
//! assertion handler), and the corpus's accounting: every public case is a result or a deferral.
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
fn oracle_smoke_replies() {
    let cases = [
        (
            json!({"op":"within_wrapped_range","kind":"int","val":370,"min":350,"max":10,"wrap":0}),
            json!({"assertions":[["assert","kicad_algo.h",127,"within_wrapped_range","\"__wrap > 0\"","Wrap must be positive!"]],"result":false}),
        ),
        (
            json!({"op":"lexicographical_compare_three_way","kind":"double_double","a":["7ff8000000000000"],"b":["0000000000000000"]}),
            json!({"assertions":[],"result":1}),
        ),
        (
            json!({"op":"multivector","steps":[{"call":"new","c":1,"inst":"A"},{"call":"push_back","c":1,"item":[1,3,5]},{"call":"push_back","c":1,"item":[2,9,4]},{"call":"push_back","c":1,"item":[3,3,1]},{"call":"sort","c":1},{"call":"begin","c":1,"type":0,"const":false,"i":1},{"call":"deref","i":1},{"call":"size","c":1,"type":7}]}),
            json!({"assertions":[],"events":[["type",1],["type",2],["assert","multivector.h",266,"operator[]","\"Assert failure\"","Attempted access to type not within MULTIVECTOR"],["type",3],["less",3,1],["iter",1,1,1,false,0],["item",2,9,4],["assert","multivector.h",279,"operator[]","\"Assert failure\"","Attempted access to type not within MULTIVECTOR"],["size",1],["delete",3],["delete",1],["delete",2]]}),
        ),
        (
            json!({"op":"wxstring_to_json","units":[65,233,0,66,1114112],"initial":["integer",3]}),
            json!({"assertions":[["assert","strconv.cpp",1165,"FromWChar","\"Assert failure\"","trying to encode undefined Unicode character"]],"json":["string",""]}),
        ),
        (
            json!({"op":"optional_from_json","t":"bool","json":["unsigned",3],"initial":true}),
            json!({"assertions":[],"exception":{"id":302,"what":"[json.exception.type_error.302] type must be boolean, but is number"},"value":true}),
        ),
        (
            json!({"op":"window_thawer","window":{"frozen":[true,true,false]}}),
            json!({"assertions":[],"calls":["IsFrozen","Thaw","IsFrozen","Thaw","IsFrozen","Freeze","Freeze"],"freeze_count":2}),
        ),
    ];
    for (input, expected) in cases {
        let reply = returning(&request("smoke", input.clone()));
        assert_eq!(reply["result"], expected, "{input}");
    }
}

#[test]
fn production_assertion_host_defers() {
    let reply = dispatch(&request(
        "defer",
        json!({"op":"within_wrapped_range","kind":"double","val":"0000000000000000","min":"0000000000000000","max":"0000000000000000","wrap":"8000000000000000"}),
    ));
    assert_eq!(
        reply["error"],
        json!({"kind": "unported", "unit": UNIT, "upstream": "wxOnAssert"})
    );
}

#[test]
fn utf8_members_defer_to_the_source_unit() {
    let reply = dispatch(&request(
        "uni",
        json!({"op":"utf8","steps":[{"call":"new","s":1,"from":"string","bytes":"616263"},{"call":"compare","s":1,"bytes":"80"},{"call":"ubegin","s":1,"u":1},{"call":"uinc","u":1}]}),
    ));
    assert_eq!(
        reply["error"],
        json!({"kind": "unported", "unit": "libs.core.application.ui.p001", "upstream": "UTF8::uni_forward"})
    );
}

#[test]
fn every_public_case_compares_or_defers() {
    let cases =
        include_str!("../../../port/cases/libs.core.include.core.application.ui.p001.jsonl");
    let mut count = 0;
    for line in cases.lines() {
        for reply in [dispatch(line), returning(line)] {
            let error = &reply["error"];
            assert!(
                error.is_null() || error["kind"] == "unported",
                "{line}: {reply}"
            );
        }
        count += 1;
    }
    assert!(count > 0);
}
