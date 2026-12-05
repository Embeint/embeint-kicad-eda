// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn reply(input: Value) -> Value {
    let line = json!({"unit": UNIT, "case": "t", "input": input}).to_string();
    dispatch(&line)
}
fn result(input: Value) -> Value {
    let r = reply(input);
    assert!(r.get("error").is_none(), "{r}");
    r["result"].clone()
}
fn error(input: Value) -> Value {
    reply(input)["error"].clone()
}

#[test]
fn instance_state() {
    // Relative to the request's baseline: Instance() changes nothing.
    assert_eq!(
        result(json!({"op": "instance", "calls": 3})),
        json!({"same": true, "delta": {"class_names": 0, "classes": 0, "listeners": 0,
               "next_listener_handle": "0000000000000000", "dirty_changed": false,
               "managed_commit_changed": false}})
    );
    // Absolute, for the bootstrap executable: the private constructor's state.
    assert_eq!(
        result(json!({"op": "bootstrap_instance", "calls": 3})),
        json!({"same": true, "dirty": false, "managed_commit_null": true,
               "next_listener_handle": "0000000000000000", "class_names": 0, "classes": 0,
               "listeners": 0})
    );
    assert_eq!(
        error(json!({"op": "bootstrap_instance", "calls": 9}))["message"],
        "integer out of range"
    );
}

#[test]
fn type_cast_preserves_unregistered_source_after_its_named_lookup() {
    let cast = result(json!({"op": "type_cast", "const": true, "source": 1,
                                "base": "0000000000000005", "target": "0000000000000006"}));
    assert_eq!(cast, json!({"base_registered":false,"result":1}));
    let mut slot = kicad_properties::property_mgr::PropertyManagerSlot::new();
    assert!(!slot.instance().has_class(5));
}

#[test]
fn subscription_moves_and_resets() {
    let steps = json!([{"make": "default"}, {"make": "value", "type": "0000000000000007",
        "handle": "0000000000000009"}, {"make": "move", "from": 1}]);
    assert_eq!(
        result(json!({"op": "subscription", "steps": steps})),
        json!({"subscriptions": [
            {"type": "0000000000000000", "handle": "0000000000000000"},
            {"type": "0000000000000007", "handle": "0000000000000000"},
            {"type": "0000000000000007", "handle": "0000000000000009"}]})
    );
    let reset = result(json!({"op": "subscription", "steps": [{"make": "default"}, {"reset": 0}]}));
    assert_eq!(
        reset,
        json!({"subscriptions":[{"type":"0000000000000000","handle":"0000000000000000"}]})
    );
    let refused = error(json!({"op": "subscription", "steps": [{"reset": 0}]}));
    assert_eq!(refused["message"], "index out of range");
}

#[test]
fn validators() {
    let int = |v: i64| json!({"type": "int", "value": v});
    assert_eq!(
        result(
            json!({"op": "validator", "validator": "range_int", "range": [0, 100000000],
                      "value": int(100000001), "item": null})
        ),
        json!({"assertions": [], "result": {"kind": "too_large", "type": "int",
               "actual": 100000001, "limit": 100000000, "data_type": "DISTANCE"}})
    );
    let r = result(json!({"op": "validator", "validator": "positive_int",
                          "value": {"type": "bool", "value": true}, "item": 2}));
    assert_eq!(r["assertions"][0]["function"], "PositiveIntValidator");
    assert_eq!(r["result"], Value::Null);
    let refused = error(json!({"op": "validator", "validator": "positive_ratio",
                               "value": int(1), "item": null}));
    assert_eq!(refused["message"], UNDEFINED);
    let missing = error(
        json!({"op": "validator", "validator": "range_int", "range": [3, 4],
                               "value": int(1), "item": null}),
    );
    assert_eq!(missing["message"], "range not instantiated");
}

#[test]
fn errors_and_variants_defer_where_the_reference_calls_out_of_line_code() {
    let msg = result(
        json!({"op": "error", "kind": "msg", "message": [104, 0, 105],
                            "format": {"units": null}}),
    );
    assert_eq!(msg["formatted"], json!([104, 0, 105]));
    let provider = error(
        json!({"op": "error", "kind": "too_small", "type": "int", "actual": 1,
        "limit": 2, "format": {"units": {"scale": "pcb", "user_units": "MM"}}}),
    );
    assert_eq!(provider["unit"], "include.application.ui.p013");
    let null = error(
        json!({"op": "error", "kind": "too_small", "type": "int", "actual": 1,
        "limit": 2, "format": {"units": null}}),
    );
    assert_eq!(null["message"], UNDEFINED);
    let variant = result(
        json!({"op": "optional_variant", "type": "int", "construct": "default",
                               "steps": ["get_type"]}),
    );
    assert_eq!(
        variant["steps"][0]["type"],
        json!([
            115, 116, 100, 58, 58, 111, 112, 116, 105, 111, 110, 97, 108, 60, 105, 110, 116, 62
        ])
    );
    let factory = error(json!({"op": "variant_factory", "type": "double",
                               "any": {"type": "optional_int", "value": 1}}));
    assert_eq!(factory["message"], UNDEFINED);
}

#[test]
fn type_names_hash_their_stripped_name() {
    let r = result(json!({"op": "type_name", "type": "anonymous"}));
    assert_eq!(r["name"], "N12_GLOBAL__N_110LOCAL_TYPEE");
}
