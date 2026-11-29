// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CASES: usize = 7635;
const CONTROLS: usize = 1127;
/// Public cases whose DIRECTION_45 is built from a three-point SHAPE_ARC (no longer deferred:
/// shape_arc.cpp is ported).
const THROUGH_ARC: usize = 366;

fn cases() -> impl Iterator<Item = &'static str> {
    include_str!("../../../port/cases/libs.kimath.include.geometry.application.pure.p001.jsonl")
        .lines()
}

fn controls() -> Vec<Value> {
    include_str!("../../../port/oracle/fixtures/geometry-pure-p001-controls.jsonl")
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// Every public case succeeds, the ones through a three-point SHAPE_ARC included.
#[test]
fn public_cases_all_succeed() {
    let mut ok = 0;
    let mut through_arc = 0;
    for line in cases() {
        let reply = dispatch(line);
        assert!(reply.get("result").is_some(), "{reply}");
        ok += 1;
        through_arc += usize::from(line.contains("\"three_point\""));
    }
    assert_eq!(ok, CASES);
    assert_eq!(through_arc, THROUGH_ARC);
}

/// Every control gives its recorded refusal, or the recorded deferral first.
#[test]
fn controls_refuse_or_defer_as_recorded() {
    let controls = controls();
    assert_eq!(controls.len(), CONTROLS);
    for control in controls {
        let reply = dispatch(&control["request"].to_string());
        let expected = match control.get("rust_unported") {
            Some(owner) => {
                json!({"kind": "unported", "unit": owner["unit"], "upstream": owner["upstream"]})
            }
            None => control["error"].clone(),
        };
        assert_eq!(reply["error"], expected, "{}", control["request"]);
    }
}

fn request(input: Value) -> Value {
    dispatch(&json!({"unit": UNIT, "case": "t", "input": input}).to_string())
}

/// The default arguments: omitting `only45`, `a90` and `aPadding` equals passing their defaults.
#[test]
fn default_arguments_equal_their_values() {
    for vec in [[10, 3], [3, 10], [10, 6], [-6, 10]] {
        let omitted = request(json!({"op": "snapped45", "type": "int", "vec": vec}));
        let given = request(json!({"op": "snapped45", "type": "int", "vec": vec, "only45": false}));
        assert_eq!(omitted["result"], given["result"]);
    }
    for vec in [[10, -3], [0, 0], [-7, 7]] {
        for member in ["state", "right", "left"] {
            let omitted = request(json!({"op": "direction45", "member": member,
                                         "dir": {"ctor": "vector", "vec": vec}}));
            let given = request(json!({"op": "direction45", "member": member,
                                       "dir": {"ctor": "vector", "vec": vec, "a90": false}}));
            assert_eq!(omitted["result"], given["result"]);
        }
    }
    let omitted = request(
        json!({"op": "clamped_coords", "in": "int", "ret": "int", "coords": [i32::MIN, i32::MAX]}),
    );
    let given = request(json!({"op": "clamped_coords", "in": "int", "ret": "int",
                               "coords": [i32::MIN, i32::MAX], "padding": 1}));
    assert_eq!(omitted["result"], given["result"]);
    assert_eq!(
        omitted["result"]["coords"],
        json!([-(i32::MAX - 1), i32::MAX - 1])
    );
}

/// DIRECTION_45 on the eight compass vectors in screen coordinates (y down).
#[test]
fn compass_directions() {
    let names = [
        "north",
        "north-east",
        "east",
        "south-east",
        "south",
        "south-west",
        "west",
        "north-west",
    ];
    let vectors = [
        [0, -1],
        [1, -1],
        [1, 0],
        [1, 1],
        [0, 1],
        [-1, 1],
        [-1, 0],
        [-1, -1],
    ];
    for (k, vec) in vectors.iter().enumerate() {
        let reply = request(json!({"op": "direction45", "member": "format",
                                   "dir": {"ctor": "vector", "vec": vec}}));
        assert_eq!(reply["result"]["value"], names[k]);
        let back = request(json!({"op": "direction45", "member": "to_vector",
                                  "dir": {"ctor": "directions", "value": k}}));
        assert_eq!(back["result"]["value"], json!(vec));
    }
}

/// Three-point arcs construct through the ported shape_arc.cpp constructor, with no harness
/// bound: collinear, closed, repeated and beyond-2^20 arcs and any width (the review's
/// reproducers); an undefined construction is refused.
#[test]
fn three_point_arcs_construct_without_a_domain() {
    let arcs = [
        ([0, 0], [1, 0], [2, 0], 0, json!(2)),
        ([0, 0], [5, 5], [0, 0], 0, json!(-1)),
        ([1048577, 0], [0, 1048576], [-1048576, 0], 0, json!(6)),
        ([0, 0], [5, 5], [10, 0], 1048577, json!(2)),
        ([0, 0], [0, 0], [10, 0], 0, json!(2)),
    ];
    for (start, mid, end, width, dir) in arcs {
        let reply = request(json!({"op": "direction45", "member": "state",
            "dir": {"ctor": "arc", "arc": {"ctor": "three_point", "start": start, "mid": mid,
                                           "end": end, "width": width}}}));
        assert_eq!(reply["result"]["state"]["dir"], dir, "{reply}");
    }
    let reply = request(json!({"op": "direction45", "member": "state",
        "dir": {"ctor": "arc", "arc": {"ctor": "three_point", "start": [i32::MIN, 0],
                                       "mid": [i32::MAX, 1], "end": [0, 5], "width": i32::MIN}}}));
    assert_eq!(reply["error"]["message"], UNDEFINED, "{reply}");
}

/// A NaN coordinate is refused for every padding below INT_MAX and compared at INT_MAX.
#[test]
fn nan_clamps_follow_the_ordering_precondition() {
    for (ret, padding) in [("double", 1u64), ("int", 0), ("double", 2147483646)] {
        let reply = request(json!({"op": "clamped_coords", "in": "double", "ret": ret,
            "coords": ["7ff80000000000aa", "0000000000000000"], "padding": padding}));
        assert_eq!(reply["error"]["message"], UNDEFINED, "{reply}");
    }
    let reply = request(
        json!({"op": "clamped_coords", "in": "double", "ret": "double",
        "coords": ["0000000000000000", "fff40000000000ee"]}),
    );
    assert_eq!(reply["error"]["message"], UNDEFINED, "{reply}");
    let reply = request(
        json!({"op": "clamped_coords", "in": "double", "ret": "double",
        "coords": ["7ff80000000000aa", "bff0000000000000"], "padding": 2147483647u64}),
    );
    assert_eq!(
        reply["result"]["coords"],
        json!(["7ff80000000000aa", "8000000000000000"])
    );
}
