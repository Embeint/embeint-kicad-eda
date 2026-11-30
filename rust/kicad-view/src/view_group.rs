// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad include/view/view_group.h.
// Copyright (C) 2013 CERN
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
// @author Maciej Suminski <maciej.suminski@cern.ch>
//! `KIGFX::VIEW_GROUP`: extend `VIEW_ITEM` by possibility of grouping items into a single
//! object.
//!
//! `VIEW_GROUP` does not take over ownership of the held items. The main purpose of this class
//! is to group items and draw them on a single layer (in particular the overlay). The held
//! items are therefore identities ([`ViewItemId`]), resolved by their owner.
//!
//! Only `SetLayer` is defined in the header. The constructor and every other member are
//! defined in `common/view/view_group.cpp` (unit `common.view.application.ui.p002`) and
//! return [`ViewError::Unported`]; until that unit lands no group can be constructed.
use crate::view_item::{ViewItem, ViewItemBase};
use crate::{unported, View, ViewError, ViewItemId};
use kicad_map_helpers::WxString;
use kicad_math::Box2I;

/// `KIGFX::VIEW_GROUP`. Copying is deleted in C++, so it is neither `Clone` nor `Copy`.
#[derive(Debug)]
pub struct ViewGroup {
    base: ViewItemBase,
    /// `m_layer`: the layer used to draw the group.
    pub(crate) layer: i32,
    /// `m_groupItems`: no ownership. `Add` skips null items, so every entry is an item.
    pub(crate) group_items: Vec<ViewItemId>,
}

impl ViewGroup {
    /// `VIEW_GROUP( VIEW* aView = nullptr )`.
    pub fn new(view: Option<&View>) -> Result<Self, ViewError> {
        let _ = view;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::VIEW_GROUP
        unported("KIGFX::VIEW_GROUP::VIEW_GROUP")
    }

    /// `GetSize()`: the number of stored items.
    pub fn get_size(&self) -> Result<u32, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::GetSize
        unported("KIGFX::VIEW_GROUP::GetSize")
    }

    /// `Add( VIEW_ITEM* aItem )`: add an item to the group.
    pub fn add(&mut self, item: Option<ViewItemId>) -> Result<(), ViewError> {
        let _ = item;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::Add
        unported("KIGFX::VIEW_GROUP::Add")
    }

    /// `Remove( VIEW_ITEM* aItem )`: remove an item from the group.
    pub fn remove(&mut self, item: Option<ViewItemId>) -> Result<(), ViewError> {
        let _ = item;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::Remove
        unported("KIGFX::VIEW_GROUP::Remove")
    }

    /// `Clear()`: remove all the stored items from the group.
    pub fn clear(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::Clear
        unported("KIGFX::VIEW_GROUP::Clear")
    }

    /// `GetItem( unsigned int aIdx )`.
    pub fn get_item(&self, idx: u32) -> Result<Option<ViewItemId>, ViewError> {
        let _ = idx;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::GetItem
        unported("KIGFX::VIEW_GROUP::GetItem")
    }

    /// `SetLayer( int aLayer )` (inline virtual): set the layer used to draw the group.
    pub fn set_layer(&mut self, layer: i32) {
        self.layer = layer;
    }

    /// The protected `m_layer`, as a subclass reads it.
    pub fn layer(&self) -> i32 {
        self.layer
    }

    /// The protected `m_groupItems`, as a subclass reads it.
    pub fn group_items(&self) -> &[ViewItemId] {
        &self.group_items
    }

    /// `FreeItems()`: free all the items that were added to the group. The items belong to
    /// their host, so the port can only report this through the host once it is ported.
    pub fn free_items(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::FreeItems
        unported("KIGFX::VIEW_GROUP::FreeItems")
    }

    /// `updateDrawList()` (protected virtual).
    pub fn update_draw_list(&self) -> Result<Vec<ViewItemId>, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::updateDrawList
        unported("KIGFX::VIEW_GROUP::updateDrawList")
    }
}

impl ViewItem for ViewGroup {
    fn view_item(&self) -> &ViewItemBase {
        &self.base
    }

    fn view_item_mut(&mut self) -> &mut ViewItemBase {
        &mut self.base
    }

    fn get_class(&self) -> Result<WxString, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::GetClass
        unported("KIGFX::VIEW_GROUP::GetClass")
    }

    fn view_bbox(&self) -> Result<Box2I, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::ViewBBox
        unported("KIGFX::VIEW_GROUP::ViewBBox")
    }

    fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
        let _ = (layer, view);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::ViewDraw
        unported("KIGFX::VIEW_GROUP::ViewDraw")
    }

    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_GROUP::ViewGetLayers
        unported("KIGFX::VIEW_GROUP::ViewGetLayers")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The group the constructor would build, for the inline body alone (the constructor is
    /// deferred, so this stands for any constructed group's state).
    fn group(layer: i32) -> ViewGroup {
        ViewGroup {
            base: ViewItemBase::default(),
            layer,
            group_items: Vec::new(),
        }
    }

    #[test]
    fn set_layer_assigns_the_draw_layer() {
        let mut g = group(7);
        for layer in [i32::MIN, -1, 0, 1, 7, i32::MAX] {
            g.set_layer(layer);
            assert_eq!(g.layer, layer);
        }
        assert!(g.group_items.is_empty());
    }

    #[test]
    fn deferred_members_name_their_owner() {
        let deferred = ViewError::Unported {
            upstream: "KIGFX::VIEW_GROUP::VIEW_GROUP",
            unit: crate::VIEW_SOURCES_UNIT,
        };
        assert_eq!(ViewGroup::new(None).err(), Some(deferred));
        let g = group(0);
        assert!(matches!(
            g.view_get_layers(),
            Err(ViewError::Unported {
                upstream: "KIGFX::VIEW_GROUP::ViewGetLayers",
                ..
            })
        ));
    }
}
