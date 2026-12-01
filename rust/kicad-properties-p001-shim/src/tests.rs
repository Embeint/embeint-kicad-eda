// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn reply(input: Value) -> Value {
    let line = json!({"unit": P001_UNIT, "case": "t", "input": input}).to_string();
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
fn chars(s: &str) -> Value {
    json!(s.chars().map(|c| c as i32).collect::<Vec<_>>())
}
fn property(field: &str, kind: &str, steps: Value) -> Value {
    json!({"op": "property", "kind": kind, "field": field, "setter": true, "getter": true,
           "display": 0, "coord": 0, "name": chars("P"), "object": {}, "enums": {},
           "steps": steps})
}

#[test]
fn type_names_hash_like_the_reference() {
    let r = result(json!({"op": "type_name", "type": "PROPS_P001_ITEM"}));
    assert_eq!(r["name"], "15PROPS_P001_ITEM");
    assert_eq!(r["hash"], hex16(item_hash()));
}

#[test]
fn choices_program() {
    let r = result(json!({"op": "choices", "steps": [
        {"do": "add_default", "label": chars("a")}, {"do": "add", "label": chars("b"), "value": 9},
        {"do": "value", "index": 0}, {"do": "index", "value": 9}, {"do": "count"}]}));
    assert_eq!(r["results"], json!([null, null, 0, 1, 2]));
    assert_eq!(
        error(json!({"op": "choices", "steps": [{"do": "label", "index": 0}]}))["message"],
        UNDEFINED
    );
}

#[test]
fn property_set_get_and_assertions() {
    let r = result(property(
        "uint",
        "property",
        json!([{"do": "set", "value": {"type": "variant", "variant": {"type": "long", "value": -1}}},
               {"do": "get", "type": "unsigned"}, {"do": "get", "type": "int"},
               {"do": "set", "value": {"type": "variant", "variant": {"type": "null"}}}]),
    ));
    assert_eq!(r["results"][1]["result"]["ok"]["value"], json!(u32::MAX));
    assert_eq!(r["results"][2]["result"]["throw"], "invalid_argument");
    assert_eq!(r["results"][3]["assertions"][0]["function"], "GetLong");
}

#[test]
fn undefined_requests_are_refused_before_deferrals() {
    // A double below -1 converted for an int setter.
    let e = error(property(
        "int",
        "property",
        json!([{"do": "set", "value": {"type": "variant", "variant": {"type": "optional_int", "value": 1}}},
               {"do": "set", "value": {"type": "double", "bits": hex16((-2.0f64).to_bits())}}]),
    ));
    assert_eq!(e["message"], UNDEFINED);
    // A get<enum> of an int value.
    let e = error(property(
        "bool",
        "property",
        json!([{"do": "get", "type": "enum_a"}]),
    ));
    assert_eq!(e["message"], UNDEFINED);
}

#[test]
fn variant_data_defers_unless_fixture() {
    let ctor = json!({"kind": "angle", "bits": hex16(90.0f64.to_bits())});
    let e = error(
        json!({"op": "variant_data", "class": "eda_angle", "ctor": ctor,
                         "fixture": false, "steps": []}),
    );
    assert_eq!(e["kind"], "unported");
    assert_eq!(e["unit"], "common.properties.application.ui.p001");
    let r = result(
        json!({"op": "variant_data", "class": "eda_angle", "ctor": ctor,
                          "fixture": true, "steps": [{"do": "get_type"}]}),
    );
    assert_eq!(r["results"][0], chars("EDA_ANGLE"));
}

#[test]
fn type_cast_moves_by_the_base_offset() {
    let r = result(json!({"op": "type_cast", "base": "base_b", "const": false, "null": false}));
    assert_eq!(r["delta"], json!(-16));
    let r = result(json!({"op": "type_cast", "base": "base_b", "const": true, "null": true}));
    assert_eq!(r["null"], json!(true));
}
