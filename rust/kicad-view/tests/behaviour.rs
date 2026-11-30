// SPDX-License-Identifier: GPL-3.0-or-later
//! Header behaviour of the view types, independent of the oracle corpus.
use kicad_math::{Box2I, Vector2};
use kicad_view::view_item::{self, ViewItem, ViewItemBase, LOD_HIDE, LOD_SHOW};
use kicad_view::view_rtree::ViewRtree;
use kicad_view::{ViewError, ViewItemDataKey, ViewItemId, WxString, VIEW_SOURCES_UNIT};

struct Item {
    base: ViewItemBase,
}
impl ViewItem for Item {
    fn view_item(&self) -> &ViewItemBase {
        &self.base
    }
    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        &mut self.base
    }
    fn get_class(&self) -> Result<WxString, ViewError> {
        Ok(WxString::default())
    }
    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        Ok(Box2I::default())
    }
    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        Ok(vec![1, 2])
    }
}

#[test]
fn constructor_defaults_and_accessors() {
    let base = ViewItemBase::default();
    assert!(!base.is_sch_item() && !base.is_board_item());
    assert_eq!(base.view_priv_data(), None);
    assert_eq!(base.forced_transparency().to_bits(), 0);
    let sch = ViewItemBase::new_sch(true);
    assert!(sch.is_sch_item() && !sch.is_board_item());
    let board = ViewItemBase::new(false, true);
    assert!(!board.is_sch_item() && board.is_board_item());

    let mut item = Item { base };
    let snan = f64::from_bits(0x7ff0_0000_0000_0001);
    item.view_item_mut().set_forced_transparency(snan);
    assert_eq!(
        item.view_item().forced_transparency().to_bits(),
        snan.to_bits()
    );
    let key = ViewItemDataKey {
        index: 3,
        generation: 1,
    };
    item.view_item_mut().set_view_priv_data(Some(key));
    assert_eq!(item.view_item().view_priv_data(), Some(key));
}

#[test]
fn virtual_defaults_through_the_trait_object() {
    let item = Item {
        base: ViewItemBase::default(),
    };
    let dynamic: &dyn ViewItem = &item;
    assert_eq!(dynamic.view_get_lod(i32::MIN, None), Ok(LOD_SHOW));
    assert_eq!(dynamic.view_draw(7, None), Ok(()));
    assert_eq!(dynamic.view_get_layers(), Ok(vec![1, 2]));
    assert_eq!(LOD_HIDE, f64::MAX);
    assert_eq!(LOD_SHOW.to_bits(), 0);
}

#[test]
fn out_of_line_bodies_defer_to_their_owner() {
    let mut base = ViewItemBase::default();
    assert_eq!(
        base.destroy(),
        Err(ViewError::Unported {
            upstream: "KIGFX::VIEW_ITEM::~VIEW_ITEM",
            unit: VIEW_SOURCES_UNIT
        })
    );
    // lod_scale_for_threshold takes a VIEW, which cannot exist until VIEW is ported.
    let _: fn(&kicad_view::View, i32, i32) -> Result<f64, ViewError> =
        view_item::lod_scale_for_threshold;
}

fn b(x: i32, y: i32, w: i64, h: i64) -> Box2I {
    let mut r = Box2I::default();
    r.set_origin(Vector2::new(x, y));
    r.set_size_xy(w, h);
    r
}

#[test]
fn rtree_stores_identities_and_null() -> Result<(), ViewError> {
    let mut tree = ViewRtree::new(64, 64)?;
    assert!(tree.is_empty());
    tree.insert(Some(ViewItemId(1)), &b(0, 0, 10, 10))?;
    tree.insert(None, &b(10, 10, -10, -10))?;
    let mut hits = Vec::new();
    tree.query(&b(5, 5, 0, 0), &mut |i| {
        hits.push(i);
        true
    })?;
    hits.sort();
    assert_eq!(hits, vec![None, Some(ViewItemId(1))]);
    tree.remove(Some(ViewItemId(1)), None)?;
    tree.remove(None, Some(&b(10, 10, -10, -10)))?;
    assert!(tree.is_empty());
    assert!(matches!(
        tree.insert(Some(ViewItemId(2)), &b(1, 0, i64::MAX, 0)),
        Err(ViewError::Box(_))
    ));
    Ok(())
}
