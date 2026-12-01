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
//! `OnDestroy` deletes it through the item. The contract the `VIEW` unit
//! (`include.view.application.ui.p001`, [`view`]) defines for the `common/view/view.cpp` units
//! that create and consume the record is recorded in `port/findings/view-ui-port.md`: the record
//! is owned by the item (only `OnDestroy`, from `~VIEW_ITEM`, deletes it; neither `~VIEW` nor
//! `unlinkItem` does), so it moves from the creating view into the item; its `m_view` is an
//! owner-aware [`view::ViewId`] compared against [`view::View::this`]; `unlinkItem` keeps the
//! record with `m_view` null; and `Add` on another view first unlinks the item from the view
//! its record names, then re-points the same record. No header body of either unit creates,
//! resolves or transfers a record, so the key type changes with the unit that ports `Add`.
//!
//! `KIGFX::VIEW` (`include/view/view.h`) is [`view::View`], with its header bodies; `const
//! VIEW*` parameters are `Option<&View>`. `KIGFX::VIEW_CONTROLS` and `VC_SETTINGS`
//! (`include/view/view_controls.h`) are in [`view_controls`].
//!
//! Bodies that live in `common/view/view_item.cpp`, `view_group.cpp` and `view_overlay.cpp`
//! (unit `common.view.application.ui.p002`) return [`ViewError::Unported`].

pub mod view;
pub mod view_controls;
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

/// The unit porting `include/view/view.h` and `include/view/view_controls.h`.
pub const VIEW_HEADER_UNIT: &str = "include.view.application.ui.p001";

/// `KIGFX::VIEW` ([`view::View`]).
pub use view::View;

/// The upstream symbol of the host assertion effect of `wxCHECK` and `wxASSERT_MSG`.
pub const WX_ON_ASSERT: &str = "wxOnAssert";

/// The arguments of one `wxOnAssert( __FILE__, __LINE__, __WXFUNCTION__, cond, msg )` call a
/// failed `wxCHECK` or `wxASSERT_MSG` in `include/view/view.h` makes. `__FILE__` is the
/// compiler's spelling of the header path and is left to the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WxAssert {
    /// `__LINE__` in the pinned header.
    pub line: u32,
    /// `__WXFUNCTION__` (GCC's `__FUNCTION__`: the unqualified member name).
    pub function: &'static str,
    /// The condition text the macro passes.
    pub condition: &'static str,
    /// The message (`wxCHECK`'s `(const char*) NULL` arrives as an empty `wxString`).
    pub message: &'static str,
}

impl WxAssert {
    /// A `wxCHECK( cond, rv )` site: `wxFAIL_COND_MSG( #cond, (const char*) NULL )`.
    pub const fn check(line: u32, function: &'static str, condition: &'static str) -> Self {
        Self {
            line,
            function,
            condition,
            message: "",
        }
    }

    /// A `wxASSERT_MSG( cond, msg )` site.
    pub const fn assert_msg(
        line: u32,
        function: &'static str,
        condition: &'static str,
        message: &'static str,
    ) -> Self {
        Self {
            line,
            function,
            condition,
            message,
        }
    }
}

/// The host's `wxOnAssert`: `Ok` when it returns (and did not request `wxTrap()`), an error to
/// stop the body there.
pub type OnAssert<'a> = dyn FnMut(&WxAssert) -> Result<(), ViewError> + 'a;

/// The production `wxOnAssert`: deferred. No unit ports the wx assertion handler; the call is
/// reached from the view header's own bodies, so the deferral names that unit.
pub fn deferred_assert(_assert: &WxAssert) -> Result<(), ViewError> {
    // UNPORTED(include.view.application.ui.p001): wxOnAssert
    Err(ViewError::Unported {
        upstream: WX_ON_ASSERT,
        unit: VIEW_HEADER_UNIT,
    })
}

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
    /// The reference's evaluation is undefined (an index outside an array, an enumeration
    /// value it cannot hold).
    Undefined {
        /// What would be evaluated.
        operation: &'static str,
    },
    /// A host resource budget (an allocation the caller sized) was exceeded; not a reference
    /// result.
    ResourceLimit {
        /// What could not be allocated.
        operation: &'static str,
    },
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

impl From<kicad_include_base::Error> for ViewError {
    /// A `BASE_SET` refusal: an access outside its storage is undefined, an allocation the
    /// host cannot make is a resource limit (and a deferral keeps its owner).
    fn from(value: kicad_include_base::Error) -> Self {
        match value {
            kicad_include_base::Error::Unported { upstream, unit } => {
                Self::Unported { upstream, unit }
            }
            kicad_include_base::Error::Undefined { .. } => Self::Undefined {
                operation: "BASE_SET::operator[] out of range",
            },
            kicad_include_base::Error::ResourceLimit { .. } => Self::ResourceLimit {
                operation: "BASE_SET( size_t size )",
            },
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
            Self::Undefined { operation } => write!(f, "undefined {operation}"),
            Self::ResourceLimit { operation } => write!(f, "resource limit: {operation}"),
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
