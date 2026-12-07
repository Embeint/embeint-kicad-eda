// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_math::{Box2I, Vector2};
use kicad_view::{view_item::ViewItem, ViewError};
use kicad_zone_manager::BoardEdgesBoundingItem;

#[test]
fn polymorphic_box_is_an_independent_value() -> Result<(), ViewError> {
    let mut bbox = Box2I::default();
    bbox.set_origin(Vector2::new(i32::MIN, i32::MAX));
    bbox.set_size(Vector2::new(i64::MIN, i64::MAX));
    let mut item = BoardEdgesBoundingItem::new(bbox);
    bbox.set_origin_xy(1, 2);
    let dyn_item: &dyn ViewItem = &item;
    let mut result = dyn_item.view_bbox()?;
    assert_eq!(result.position().x, i32::MIN);
    assert_eq!(result.size().x, i64::MIN);
    result.set_origin_xy(3, 4);
    assert_eq!(dyn_item.view_bbox()?.position().x, i32::MIN);
    assert_eq!(
        dyn_item.get_class()?.units(),
        &(*b"BOARD_EDGES_BOUNDING_ITEM").map(i32::from)
    );
    assert_eq!(dyn_item.view_get_layers()?, vec![25]);
    assert!(!dyn_item.view_item().is_board_item());
    assert!(!dyn_item.view_item().is_sch_item());
    dyn_item.view_draw(i32::MIN, None)?;
    assert_eq!(dyn_item.view_get_lod(i32::MAX, None)?.to_bits(), 0);
    assert_eq!(
        item.destroy(),
        Err(ViewError::Unported {
            upstream: "KIGFX::VIEW_ITEM::~VIEW_ITEM",
            unit: "common.view.application.ui.p002"
        })
    );
    Ok(())
}
#[test]
fn uninitialized_box_remains_uninitialized() -> Result<(), ViewError> {
    let item = BoardEdgesBoundingItem::new(Box2I::default());
    assert!(!item.view_bbox()?.is_valid());
    Ok(())
}
