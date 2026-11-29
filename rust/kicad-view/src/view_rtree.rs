// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad include/view/view_rtree.h.
// Copyright (C) 2013 CERN
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
// @author Tomasz Wlostowski <tomasz.wlostowski@cern.ch>
//! `KIGFX::VIEW_RTREE`: a non-owning R-tree for fast spatial indexing of view items.
//!
//! Uses `DYNAMIC_RTREE` (the accepted [`kicad_rtree::DynamicRtree`]) with stored insertion
//! bounding boxes, eliminating the O(N) fallback removal that the old `RTree` required when the
//! bounding box was unavailable. The tree stores item identities ([`ViewItemId`]); a null
//! `VIEW_ITEM*` is `None` and is stored, removed and reported like any other value.
//!
//! Every member is defined in the header and ported here in its source order of evaluation.
use crate::{ViewError, ViewItemId};
use kicad_math::Box2I;
use kicad_rtree::{BulkEntry, DynamicRtree};

/// `KIRTREE::DYNAMIC_RTREE<VIEW_ITEM*, int, 2>`, the default fan-out of 16.
pub type ViewTree = DynamicRtree<ViewItemId, i32, 2, 16>;

/// `KIGFX::VIEW_RTREE`.
#[derive(Debug)]
pub struct ViewRtree {
    tree: ViewTree,
}

/// `{ std::min( b.GetX(), b.GetRight() ), std::min( b.GetY(), b.GetBottom() ) }` and the
/// matching maxima, the corner arrays every member builds from a `BOX2I`. The getters are
/// evaluated in the order the C++ initialisers name them; `GetRight`/`GetBottom` refuse
/// undefined `ecoord_type` overflow.
fn corners(b: &Box2I) -> Result<([i32; 2], [i32; 2]), ViewError> {
    let min = [b.x().min(b.right()?), b.y().min(b.bottom()?)];
    let max = [b.x().max(b.right()?), b.y().max(b.bottom()?)];
    Ok((min, max))
}

impl ViewRtree {
    /// An empty tree. The two budgets are host choices passed to
    /// [`DynamicRtree::new`] (stored items and simultaneously allocated nodes); the reference
    /// is bounded only by memory.
    pub fn new(max_entries: usize, max_nodes: usize) -> Result<Self, ViewError> {
        Ok(Self {
            tree: ViewTree::new(max_entries, max_nodes)?,
        })
    }

    /// The underlying `m_tree`, for diagnostics only.
    pub fn tree(&self) -> &ViewTree {
        &self.tree
    }

    /// `Insert( VIEW_ITEM* aItem, const BOX2I& bbox )`: insert an item into the tree.
    pub fn insert(&mut self, item: Option<ViewItemId>, bbox: &Box2I) -> Result<(), ViewError> {
        let (mmin, mmax) = corners(bbox)?;
        self.tree.insert(mmin, mmax, item)?;
        Ok(())
    }

    /// `Remove( VIEW_ITEM* aItem, const BOX2I* aBbox )`: remove an item from the tree.
    ///
    /// Removal is done by comparing identities. Without a box, `INT_MIN`/`INT_MAX` bounds make
    /// `DYNAMIC_RTREE::Remove` fall back to its full-tree search. Whether anything was removed
    /// is discarded, as in C++.
    pub fn remove(
        &mut self,
        item: Option<ViewItemId>,
        bbox: Option<&Box2I>,
    ) -> Result<(), ViewError> {
        if let Some(b) = bbox {
            let (mmin, mmax) = corners(b)?;
            self.tree.remove(mmin, mmax, item)?;
            return Ok(());
        }

        // DYNAMIC_RTREE::Remove falls back to full-tree search when the provided
        // bbox doesn't match, so passing INT_MIN/INT_MAX triggers that path.
        self.tree
            .remove([i32::MIN, i32::MIN], [i32::MAX, i32::MAX], item)?;
        Ok(())
    }

    /// `Query( const BOX2I& aBounds, Visitor& aVisitor )`: call `visitor` for each item whose
    /// bounding box intersects with `bounds`, until it returns `false`.
    pub fn query<F: FnMut(Option<ViewItemId>) -> bool>(
        &self,
        bounds: &Box2I,
        visitor: &mut F,
    ) -> Result<(), ViewError> {
        let (mut mmin, mut mmax) = corners(bounds)?;

        // We frequently use the maximum bounding box to recache all items
        // or for any item that overflows the integer width limits of BBOX2I
        // in this case, we search the full rtree whose bounds are absolute
        // coordinates rather than relative
        let mut max_box = Box2I::default();
        max_box.set_maximum();

        if bounds.equals(&max_box)? {
            mmin = [i32::MIN, i32::MIN];
            mmax = [i32::MAX, i32::MAX];
        }

        let mut visit = |data: Option<&ViewItemId>| visitor(data.copied());
        self.tree.search(mmin, mmax, &mut visit)?;
        Ok(())
    }

    /// `RemoveAll()`: remove all items from the tree.
    pub fn remove_all(&mut self) -> Result<(), ViewError> {
        self.tree.clear()?;
        Ok(())
    }

    /// `BulkLoad( std::vector<std::pair<VIEW_ITEM*, BOX2I>>& aItems )`: build the tree from a
    /// batch of items using packed bulk loading, replacing its contents.
    pub fn bulk_load(&mut self, items: &[(Option<ViewItemId>, Box2I)]) -> Result<(), ViewError> {
        let mut entries = Vec::new();
        entries
            .try_reserve(items.len())
            .map_err(|_| ViewError::Rtree(kicad_rtree::Error::ResourceLimit))?;

        for (item, bbox) in items {
            let (min, max) = corners(bbox)?;
            entries.push(BulkEntry {
                min,
                max,
                data: *item,
            });
        }

        self.tree.bulk_load(&entries)?;
        Ok(())
    }

    /// `IsEmpty()`.
    pub fn is_empty(&self) -> bool {
        self.tree.is_empty()
    }
}
