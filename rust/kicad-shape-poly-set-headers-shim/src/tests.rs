// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn request(steps: Value) -> Value {
    dispatch(&json!({"unit": UNIT, "case": "t", "input": {"steps": steps}}).to_string())
}

#[test]
fn an_outline_iterates_its_vertices() {
    let reply = request(json!([
        {"op": "add_polygon", "set": 0, "contours": [{"points": [[0, 0], [10, 0], [10, 10]]}]},
        {"op": "iter_make", "it": 0, "set": 0, "const": false, "factory": "all"},
        {"op": "iter", "it": 0, "call": "get"},
        {"op": "iter", "it": 0, "call": "advance"},
        {"op": "iter", "it": 0, "call": "get"},
        {"op": "iter", "it": 0, "call": "is_end_contour"},
        {"op": "outline_count", "set": 0}
    ]));
    assert_eq!(
        reply["result"]["replies"],
        json!([null, null, [0, 0], null, [10, 0], false, 1])
    );
}

#[test]
fn a_triangle_reports_its_area_and_asserts_outside_its_points() {
    let reply = request(json!([
        {"op": "tp_new", "tp": 0, "source": 3},
        {"op": "tp_set_vertices", "tp": 0, "vertices": [[0, 0], [4, 0], [0, 3]]},
        {"op": "tp_set_triangles", "tp": 0, "triangles": [[0, 1, 2]]},
        {"op": "tp_tri", "tp": 0, "index": 0, "call": "area"},
        {"op": "tri", "tri": [0, 1, 2], "parent": 0, "call": "get_point", "i": 5}
    ]));
    assert_eq!(
        reply["result"]["replies"][3],
        json!(format!("{:016x}", 6.0f64.to_bits()))
    );
    assert_eq!(reply["result"]["replies"][4], json!([0, 0]));
    assert_eq!(reply["result"]["assertions"][0]["line"], json!(109));
}

#[test]
fn undefined_and_unported_replies() {
    let reply = request(json!([{"op": "tri", "tri": [0, 1, 2], "parent": null, "call": "area"}]));
    assert_eq!(reply["error"]["message"], json!(UNDEFINED));
    let reply = request(json!([
        {"op": "add_polygon", "set": 0, "contours": [{"points": [[0, 0], [10, 0], [10, 10]]}]},
        {"op": "unit_set", "set": 0, "index": 0}
    ]));
    assert_eq!(reply["error"]["kind"], json!("unported"));
    assert_eq!(reply["error"]["upstream"], json!("SHAPE_POLY_SET::Subset"));
}

#[test]
fn a_destroyed_sets_iterator_answers_bool_before_its_last_polygon() {
    for is_const in [false, true] {
        let two = |tail: Value| {
            let mut steps = vec![
                json!({"op": "add_polygon", "set": 0, "contours": [{"points": [[0, 0], [4, 0], [4, 4]]}]}),
                json!({"op": "add_polygon", "set": 0, "contours": [{"points": [[9, 9], [12, 9]]}]}),
            ];
            steps.extend(tail.as_array().cloned().unwrap_or_default());
            request(Value::Array(steps))
        };
        let reply = two(json!([
            {"op": "iter_make", "it": 0, "set": 0, "const": is_const, "factory": "range", "first": 0, "last": 1},
            {"op": "set_new", "set": 0},
            {"op": "iter", "it": 0, "call": "bool"}
        ]));
        assert_eq!(reply["result"]["replies"][4], json!(true));
        // At the last polygon operator bool reads the destroyed set.
        let reply = two(json!([
            {"op": "iter_make", "it": 0, "set": 0, "const": is_const, "factory": "range", "first": 1, "last": 1},
            {"op": "set_new", "set": 0},
            {"op": "iter", "it": 0, "call": "bool"}
        ]));
        assert_eq!(reply["error"]["message"], json!(UNDEFINED));
    }
}

#[test]
fn squared_distance_defers_on_its_domain_and_refuses_outside_it() {
    let reply = request(json!([
        {"op": "add_polygon", "set": 0, "contours": [{"points": [[0, 0], [10, 0]]}]},
        {"op": "squared_distance", "set": 0, "point": [5, 3]}
    ]));
    assert_eq!(reply["error"]["kind"], json!("unported"));
    assert_eq!(
        reply["error"]["upstream"],
        json!("SHAPE_POLY_SET::SquaredDistance(const VECTOR2I&, bool, VECTOR2I*)")
    );
    let reply = request(json!([
        {"op": "add_polygon", "set": 0, "contours": [{"points": [[0, 0], [10, 0]]}]},
        {"op": "add_polygon", "set": 0, "contours": []},
        {"op": "squared_distance", "set": 0, "point": [5, 3]}
    ]));
    assert_eq!(reply["error"]["message"], json!(UNDEFINED));
    // A segmentless contour reaches Segment's defined wxCHECK fallback: the call defers.
    for (contours, query) in [
        (
            json!([{"points": [[0, 0], [10, 0]]}, {"points": [[1, 1]]}]),
            json!([5, 0]),
        ),
        (json!([{"points": [[7, 11]]}]), json!([5, 3])),
        (
            json!([{"points": [[0, 0], [1073741823, 0]]}]),
            json!([-1073741823, 3]),
        ),
    ] {
        let reply = request(json!([
            {"op": "add_polygon", "set": 0, "contours": contours},
            {"op": "squared_distance", "set": 0, "point": query}
        ]));
        assert_eq!(reply["error"]["kind"], json!("unported"));
    }
    for (contours, query) in [
        (
            json!([{"points": [[0, 0], [1073741824, 0]]}]),
            json!([5, 3]),
        ),
        (
            json!([{"points": [[0, 0], [10, 0]]}]),
            json!([5, -1073741824]),
        ),
    ] {
        let reply = request(json!([
            {"op": "add_polygon", "set": 0, "contours": contours},
            {"op": "squared_distance", "set": 0, "point": query}
        ]));
        assert_eq!(reply["error"]["message"], json!(OUTSIDE));
    }
    // Without polygons the query is never read.
    let reply = request(json!([
        {"op": "squared_distance", "set": 0, "point": [-2147483648, 2147483647]}
    ]));
    assert_eq!(reply["error"]["kind"], json!("unported"));
}

#[test]
fn cache_triangulation_defers_where_no_outline_is_triangulated() {
    let segment =
        json!({"op": "add_polygon", "set": 0, "contours": [{"points": [[0, 0], [10, 0]]}]});
    let reply = request(json!([
        segment,
        {"op": "cache_triangulation", "set": 0, "simplify": true}
    ]));
    assert_eq!(
        reply["error"]["upstream"],
        json!("SHAPE_POLY_SET::cacheTriangulation")
    );
    let reply = request(json!([
        segment,
        {"op": "cache_triangulation", "set": 0, "simplify": false}
    ]));
    assert_eq!(reply["error"]["message"], json!(OUTSIDE));
    let reply = request(json!([
        {"op": "add_polygon", "set": 0, "contours": [{"points": [[0, 0], [10, 0], [0, 10]]}]},
        {"op": "cache_triangulation", "set": 0, "simplify": true}
    ]));
    assert_eq!(reply["error"]["message"], json!(OUTSIDE));
    let reply = request(json!([
        segment,
        {"op": "add_polygon", "set": 0, "contours": []},
        {"op": "cache_triangulation", "set": 0, "simplify": true}
    ]));
    assert_eq!(reply["error"]["message"], json!(UNDEFINED));
}
