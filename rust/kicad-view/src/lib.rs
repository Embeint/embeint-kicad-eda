// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2013-2016 CERN
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]

//! Portable port of KiCad's view layer at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! It starts with unit `include.view.application.thin.replacement.p001`, the bodies of
//! `include/view/view_item.h`, `view_group.h`, `view_overlay.h` and `view_rtree.h`:
//!
//! - [`view_item`]: `KIGFX::VIEW_ITEM` as the object-safe [`view_item::ViewItem`] trait (the
//!   pure virtuals plus the `ViewDraw` and `ViewGetLOD` defaults) over
//!   [`view_item::ViewItemBase`], the members every item carries, with the update and
//!   visibility flag enumerations and the `LOD_HIDE` / `LOD_SHOW` constants;
//! - [`view_group`]: `KIGFX::VIEW_GROUP` with its inline `SetLayer`;
//! - [`view_overlay`]: `KIGFX::VIEW_OVERLAY` with its inline colour getters;
//! - [`view_rtree`]: `KIGFX::VIEW_RTREE`, every member inline, over the accepted
//!   `DYNAMIC_RTREE` port in `kicad-rtree` and the accepted `BOX2I` in `kicad-math`.
//!
//! # Shape of the view items
//!
//! A C++ `VIEW_ITEM*` is a non-owning, possibly null pointer that `VIEW`, `VIEW_GROUP` and
//! `VIEW_RTREE` hold without owning the item. Here an item's identity is a [`ViewItemId`], a
//! host-allocated handle the owner of the items (a document, a tool) resolves to the item; a
//! null pointer is `None`. Containers store identities, never borrows, so nothing in this crate
//! creates the reference cycles or lifetimes a pointer graph would need.
//!
//! `VIEW_ITEM_DATA` (defined in `common/view/view.cpp`) is created, owned through the item and
//! deleted by `VIEW` only (`friend class VIEW`). The port keeps that record in the view that
//! created it and gives the item a [`ViewItemDataKey`] naming it.
//!
//! This key is provisional. It does not yet identify its issuing view (two views can issue the
//! same pair), nothing resolves or checks it, and the public setter does not enforce C++'s
//! friend-only writer. The pinned `VIEW` separates record identity, record lifetime and current
//! view membership: `VIEW::Add` reuses an existing record, `unlinkItem` clears its `m_view` but
//! keeps `m_viewPrivData`, re-registration changes the back-pointer and keeps the record, and
//! `OnDestroy` deletes it through the item. The `VIEW` and destructor units must define an
//! owner-aware resolution, the detached record's lifetime and transfer between views before
//! consuming it; no compared body depends on it today (every case has null private data).
//!
//! `KIGFX::VIEW` itself (`include/view/view.h`, unit `include.view.application.ui.p001`) is not
//! yet ported: [`View`] is an uninhabited placeholder, so `const VIEW*` parameters are
//! `Option<&View>` and can only be null until that unit gives `View` its fields.
//!
//! Bodies that live in `common/view/view_item.cpp`, `view_group.cpp` and `view_overlay.cpp`
//! (unit `common.view.application.ui.p002`) return [`ViewError::Unported`].

pub mod view_group;
pub mod view_item;
pub mod view_overlay;
pub mod view_rtree;

use core::fmt;
/// The `wxString` model `GetClass` returns (the accepted wchar_t-build co-port).
pub use kicad_map_helpers::WxString;
use kicad_math::VectorDomainError;

/// This unit's identifier in the port records.
pub const UNIT: &str = "include.view.application.thin.replacement.p001";
/// `common/view/view.cpp`, `view_group.cpp`, `view_item.cpp` and `view_overlay.cpp`.
pub const VIEW_SOURCES_UNIT: &str = "common.view.application.ui.p002";

/// `KIGFX::VIEW`, awaiting unit `include.view.application.ui.p001`. Uninhabited: no view can
/// exist yet, so every `VIEW*` argument the port accepts is `None`.
#[derive(Debug)]
pub enum View {}

/// The identity of a `VIEW_ITEM` (the value of a non-null `VIEW_ITEM*`), allocated by the
/// host that owns the item. Two equal identities denote the same item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ViewItemId(pub u64);

/// Stored in [`view_rtree::ViewRtree`] as the R-tree's `DATATYPE` (`VIEW_ITEM*`).
impl kicad_rtree::NodeData for ViewItemId {}

/// Names the `VIEW_ITEM_DATA` record a view keeps for an item (`VIEW_ITEM::m_viewPrivData`).
/// Provisional: see the crate documentation for the resolution and lifetime rules still to be
/// defined by the `VIEW` unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ViewItemDataKey {
    /// Slot in the issuing view's record storage.
    pub index: u32,
    /// Reuse count of that slot, so a stale key never resolves to a later item's record.
    pub generation: u32,
}

/// A view-layer operation that cannot complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewError {
    /// `BOX2I` arithmetic the reference evaluates is outside the C++ defined domain.
    Box(VectorDomainError),
    /// The R-tree refused the operation (undefined arithmetic or a host budget).
    Rtree(kicad_rtree::Error),
    /// The body lives in a unit that is not ported yet.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

impl From<VectorDomainError> for ViewError {
    fn from(value: VectorDomainError) -> Self {
        match value {
            VectorDomainError::Unported { upstream, unit } => Self::Unported { upstream, unit },
            other => Self::Box(other),
        }
    }
}

impl From<kicad_rtree::Error> for ViewError {
    fn from(value: kicad_rtree::Error) -> Self {
        match value {
            kicad_rtree::Error::Unported { upstream, unit } => Self::Unported { upstream, unit },
            other => Self::Rtree(other),
        }
    }
}

impl fmt::Display for ViewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Box(e) => write!(f, "box arithmetic: {e}"),
            Self::Rtree(e) => write!(f, "view R-tree: {e}"),
            Self::Unported { upstream, unit } => write!(f, "unported {upstream} ({unit})"),
        }
    }
}

impl std::error::Error for ViewError {}

/// The deferral for a body in `common/view/*.cpp`.
pub(crate) fn unported<T>(upstream: &'static str) -> Result<T, ViewError> {
    Err(ViewError::Unported {
        upstream,
        unit: VIEW_SOURCES_UNIT,
    })
}
