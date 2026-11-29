// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad include/view/view_item.h.
// Copyright (C) 2013-2016 CERN
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
// @author Tomasz Wlostowski <tomasz.wlostowski@cern.ch>
//! `KIGFX::VIEW_ITEM`: an abstract base class for deriving all objects that can be added to a
//! `VIEW`.
//!
//! Its role is to communicate geometry, appearance and visibility updates to the associated
//! dynamic `VIEW`, provide a bounding box for redraw area calculation and (optionally) draw the
//! object using the GAL API functions for `PAINTER`-less implementations.
//!
//! `VIEW_ITEM` objects are never owned by a `VIEW`. A single item can belong to any number of
//! static views, but only one dynamic view due to storage of only one view reference.
//!
//! The C++ class is split in two: [`ViewItemBase`] holds the members (and the non-virtual
//! accessors), and the object-safe [`ViewItem`] trait holds the virtual functions, with the
//! header's default bodies as provided methods. A subclass embeds a `ViewItemBase` and
//! implements the trait; code that held a `VIEW_ITEM*` holds a `&dyn ViewItem` (or the item's
//! [`ViewItemId`](crate::ViewItemId) when it does not own or borrow it).
//!
//! The `INSPECTABLE` base (`include/inspectable.h`, unit `include.application.ui.p008`) is not
//! modelled here; its property machinery belongs to that unit.
use crate::{unported, View, ViewError, ViewItemDataKey};
use kicad_map_helpers::WxString;
use kicad_math::Box2I;

/// `VIEW_UPDATE_FLAGS`: how severely the appearance of the item has been changed. The C++
/// enumeration is unscoped and used as an `int` bit mask, so the values are `i32` constants.
pub mod view_update_flags {
    /// No updates are required.
    pub const NONE: i32 = 0x00;
    /// Visibility flag has changed.
    pub const APPEARANCE: i32 = 0x01;
    /// Color has changed.
    pub const COLOR: i32 = 0x02;
    /// Position or shape has changed.
    pub const GEOMETRY: i32 = 0x04;
    /// Layers have changed.
    pub const LAYERS: i32 = 0x08;
    /// Item is being added to the view.
    pub const INITIAL_ADD: i32 = 0x10;
    /// Item needs to be redrawn.
    pub const REPAINT: i32 = 0x20;
    /// All except INITIAL_ADD.
    pub const ALL: i32 = 0xef;
}

/// `VIEW_VISIBILITY_FLAGS`: the visibility of the item (temporarily hidden, invisible, etc).
pub mod view_visibility_flags {
    /// Item is visible (in general).
    pub const VISIBLE: i32 = 0x01;
    /// Item is temporarily hidden (usually in favor of a being drawn from an overlay, such as
    /// a `SELECTION`). Overrides `VISIBLE` flag.
    pub const HIDDEN: i32 = 0x02;
    /// Item is temporarily hidden from being drawn on an overlay.
    pub const OVERLAY_HIDDEN: i32 = 0x04;
}

/// `VIEW_ITEM::LOD_HIDE`: return this constant from `ViewGetLOD()` to hide the item
/// unconditionally (`std::numeric_limits<double>::max()`).
pub const LOD_HIDE: f64 = f64::MAX;

/// `VIEW_ITEM::LOD_SHOW`: return this constant from `ViewGetLOD()` to show the item
/// unconditionally.
pub const LOD_SHOW: f64 = 0.0;

/// The members of `VIEW_ITEM` and its non-virtual accessors. Like the C++ class (whose copy
/// constructor and assignment are deleted) it is neither `Clone` nor `Copy`.
#[derive(Debug)]
pub struct ViewItemBase {
    is_sch_item: bool,
    is_board_item: bool,
    view_priv_data: Option<ViewItemDataKey>,
    /// Additional transparency for diff'ing items.
    forced_transparency: f64,
}

impl Default for ViewItemBase {
    /// `VIEW_ITEM()`: both default arguments are `false`.
    fn default() -> Self {
        Self::new(false, false)
    }
}

impl ViewItemBase {
    /// `VIEW_ITEM( bool isSCH_ITEM = false, bool isBOARD_ITEM = false )`. The private data
    /// starts null and the forced transparency at `0.0`.
    pub fn new(is_sch_item: bool, is_board_item: bool) -> Self {
        Self {
            is_sch_item,
            is_board_item,
            view_priv_data: None,
            forced_transparency: 0.0,
        }
    }

    /// `VIEW_ITEM( bool isSCH_ITEM )`, the second argument defaulted to `false`.
    pub fn new_sch(is_sch_item: bool) -> Self {
        Self::new(is_sch_item, false)
    }

    /// `IsSCH_ITEM()`.
    pub fn is_sch_item(&self) -> bool {
        self.is_sch_item
    }

    /// `IsBOARD_ITEM()`.
    pub fn is_board_item(&self) -> bool {
        self.is_board_item
    }

    /// `viewPrivData()`: the view's record for this item, `None` while no view holds it.
    pub fn view_priv_data(&self) -> Option<ViewItemDataKey> {
        self.view_priv_data
    }

    /// Assign `m_viewPrivData`. In C++ only `VIEW` (a friend) writes it; this is the entry
    /// point for the `VIEW` port and nothing else.
    #[doc(hidden)]
    pub fn set_view_priv_data(&mut self, key: Option<ViewItemDataKey>) {
        self.view_priv_data = key;
    }

    /// `SetForcedTransparency( double )`: stored bit for bit.
    pub fn set_forced_transparency(&mut self, forced_transparency: f64) {
        self.forced_transparency = forced_transparency;
    }

    /// `GetForcedTransparency()`.
    pub fn forced_transparency(&self) -> f64 {
        self.forced_transparency
    }

    /// `~VIEW_ITEM()` (`common/view/view_item.cpp`), which calls `VIEW::OnDestroy( this )` and
    /// nulls the private data. A host destroys an item through this before dropping it.
    pub fn destroy(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_ITEM::~VIEW_ITEM
        unported("KIGFX::VIEW_ITEM::~VIEW_ITEM")
    }
}

/// `VIEW_ITEM::lodScaleForThreshold( const VIEW*, int aWhatIu, int aThresholdIu )`
/// (`common/view/view_item.cpp`, protected static): the scale at which `aWhatIu` would be
/// drawn at the same size as `aThresholdIu` on screen.
pub fn lod_scale_for_threshold(
    view: &View,
    what_iu: i32,
    threshold_iu: i32,
) -> Result<f64, ViewError> {
    let _ = (view, what_iu, threshold_iu);
    // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_ITEM::lodScaleForThreshold
    unported("KIGFX::VIEW_ITEM::lodScaleForThreshold")
}

/// The virtual functions of `VIEW_ITEM`. Object safe: views and groups hold `&dyn ViewItem`.
///
/// Every function returns `Result` because a subclass body may reach an unported callee or
/// undefined arithmetic; the header defaults themselves always succeed.
pub trait ViewItem {
    /// The embedded `VIEW_ITEM` members.
    fn view_item(&self) -> &ViewItemBase;

    /// The embedded `VIEW_ITEM` members, mutably.
    fn view_item_mut(&mut self) -> &mut ViewItemBase;

    /// `GetClass()` (pure virtual): the class name.
    fn get_class(&self) -> Result<WxString, ViewError>;

    /// `ViewBBox()` (pure virtual): the bounding box of the item covering all its layers.
    fn view_bbox(&self) -> Result<Box2I, ViewError>;

    /// `ViewDraw( int aLayer, VIEW* aView )`: draw the parts of the object belonging to layer
    /// `aLayer`. An alternative way for drawing objects if there is no `PAINTER` assigned for
    /// the view or if the painter doesn't know how to paint this particular implementation.
    /// The default body does nothing.
    fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
        let _ = (layer, view);
        Ok(())
    }

    /// `ViewGetLayers()` (pure virtual): all the layers within the view the object is painted
    /// on. `ViewDraw()` or `PAINTER::Draw()` is called for each of them in rendering order.
    fn view_get_layers(&self) -> Result<Vec<i32>, ViewError>;

    /// `ViewGetLOD( int aLayer, const VIEW* aView )`: the level of detail, the minimal view
    /// scale that is sufficient for the item to be shown on a given layer. By default always
    /// show the item.
    fn view_get_lod(&self, layer: i32, view: Option<&View>) -> Result<f64, ViewError> {
        let _ = (layer, view);
        Ok(LOD_SHOW)
    }
}
