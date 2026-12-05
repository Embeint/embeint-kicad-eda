// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn request(shape: Value, calls: Value) -> Value {
    dispatch(&json!({"unit":UNIT,"case":"test","input":{"shape":shape,"calls":calls}}).to_string())
}

#[test]
fn corpus_has_only_results_or_actual_dependency_deferrals() {
    let mut compared = 0;
    let mut deferred = 0;
    for line in
        include_str!("../../../port/cases/libs.kimath.include.geometry.application.ui.p006.jsonl")
            .lines()
    {
        let reply = dispatch(line);
        if reply.get("result").is_some() {
            compared += 1;
        } else {
            assert_eq!(reply["error"]["kind"], "unported", "{reply}");
            assert!(
                reply["error"]["unit"] == kicad_math::shape::SHAPE_COLLISIONS_UNIT
                    || reply["error"]["unit"] == kicad_math::shape_rect::SOURCE_UNIT
                    || reply["error"]["upstream"]
                        == "GetArcToSegmentCount(int, int, const EDA_ANGLE&)"
                    || (reply["error"]["unit"]
                        == "libs.kimath.src.math.util.application.ui.p001"
                        && reply["error"]["upstream"] == "wxOnAssert")
            );
            deferred += 1;
        }
    }
    assert_eq!((compared, deferred), (1999, 129));
}

#[test]
fn allocator_failure_does_not_invoke_constructor() -> Result<(), String> {
    let mut calls = 0;
    let result = no_allocation(&mut || {
        calls += 1;
        Ok(ShapeRect::new(rect_alloc))
    });
    assert!(matches!(result, Err(ShapeError::Allocation)));
    assert_eq!(calls, 0);
    let result = rect_alloc(&mut || {
        calls += 1;
        Ok(ShapeRect::with_size(Vector2I::new(2, 3), 4, 5, rect_alloc))
    });
    assert_eq!(calls, 1);
    let Ok(result) = result else {
        return Err("allocation failed".into());
    };
    assert!(result.as_any().downcast_ref::<ShapeRect>().is_some());
    Ok(())
}

#[test]
fn allocator_construct_error_releases_slot_and_next_clone_succeeds() {
    let result = rect_alloc(&mut || Err(ShapeError::Undefined));
    assert!(matches!(result, Err(ShapeError::Undefined)));
    let original = ShapeRect::new(rect_alloc);
    let copy = original.clone_shape();
    assert!(matches!(copy, Ok(Some(_))));
}

#[test]
fn simple_clear_retains_width_and_cache_but_opens_inner_chain() {
    let reply = request(
        json!({"kind":"simple","ctor":"chain","chain":{"points":[[1,2],[10,20]],"width":9}}),
        json!([{"call":"clear"},{"call":"clone"},{"call":"append","point":[5,6]}]),
    );
    assert!(reply.get("result").is_some(), "{reply}");
    let cleared = &reply["result"]["replies"][1]["copy"]["data"];
    assert_eq!(cleared["closed"], true);
    assert_eq!(cleared["inner_closed"], false);
    assert_eq!(cleared["inner_width"], 9);
    assert_eq!(cleared["cache"]["pos"], json!([1, 2]));
    assert_eq!(reply["result"]["state"]["data"]["points"], json!([[5, 6]]));
}

#[test]
fn segment_copy_preserves_internal_index_and_const_reference() -> Result<(), String> {
    let s = Seg::with_index(Vector2I::new(1, 2), Vector2I::new(3, 4), 97);
    let original = ShapeSegment::from_seg(&s, 5, segment_alloc);
    assert!(core::ptr::eq(original.get_seg(), original.get_seg()));
    let Ok(Some(copy)) = original.clone_shape() else {
        return Err("clone failed".into());
    };
    let Some(copy) = copy.as_any().downcast_ref::<ShapeSegment>() else {
        return Err("wrong type".into());
    };
    assert_eq!(copy.get_seg().index(), 97);
    assert!(!core::ptr::eq(original.get_seg(), copy.get_seg()));
    Ok(())
}

#[test]
fn simple_clone_owns_independent_chain_storage() -> Result<(), String> {
    let Ok(mut original) = ShapeSimple::new(simple_alloc) else {
        return Err("constructor failed".into());
    };
    assert!(original.append(Vector2I::new(1, 2)).is_ok());
    let Ok(Some(copy)) = original.clone_shape() else {
        return Err("clone failed".into());
    };
    let Some(copy) = copy.as_any().downcast_ref::<ShapeSimple>() else {
        return Err("wrong type".into());
    };
    assert_ne!(
        original.vertices().cpoints().as_ptr(),
        copy.vertices().cpoints().as_ptr()
    );
    original.clear();
    assert_eq!(copy.point_count(), 1);
    assert_eq!(copy.cpoint(-1), Ok(&Vector2I::new(1, 2)));
    Ok(())
}

#[test]
fn signed_intermediates_are_checked_before_wider_box_construction() {
    // The final width -2 + 2*2^30 is representable, but the int multiplication is not.
    let r = ShapeRect::with_size(Vector2I::new(0, 0), -2, -2, rect_alloc);
    assert!(matches!(r.bbox(1 << 30), Err(ShapeError::Undefined)));
    assert!(matches!(
        r.get_inflated(1 << 30),
        Err(ShapeError::Undefined)
    ));
}

#[test]
fn accepted_arc_caller_preserves_predeferral_write_then_shape_continues() {
    let mut rect = ShapeRect::with_size(Vector2I::new(10, 20), 30, 40, rect_alloc);
    assert!(rect.move_by(Vector2I::new(3, -7)).is_ok());
    assert!(rect
        .rotate(EdaAngle::degrees(90.0), Vector2I::new(5, 2))
        .is_ok());
    let arc = kicad_math::shape_arc::ShapeArc::new();
    let mut a = Vector2I::new(11, 12);
    let mut b = Vector2I::new(13, 14);
    let mut distance = 99;
    assert!(matches!(
        arc.nearest_points_rect(&rect, &mut a, &mut b, &mut distance),
        Err(ShapeError::Unported {
            upstream: "SHAPE_RECT::Outline",
            unit: kicad_math::shape_rect::SOURCE_UNIT
        })
    ));
    assert_eq!(distance, i64::MAX);
    assert_eq!((a, b), (Vector2I::new(11, 12), Vector2I::new(13, 14)));
    assert!(rect.move_by(Vector2I::new(1, 2)).is_ok());
    assert!(rect.clone_shape().is_ok());
}
