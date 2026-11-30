// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad include/view/view.h.
// Copyright (C) 2013-2016 CERN
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
// @author Tomasz Wlostowski <tomasz.wlostowski@cern.ch>
//! `KIGFX::VIEW`: holds a (potentially large) number of `VIEW_ITEM`s and renders them on a
//! graphics device provided by the GAL.
//!
//! VIEWs can exist in two flavors:
//! - dynamic - where items can be added, removed or changed anytime, intended for the main
//!   editing panel. Each `VIEW_ITEM` can be added to a single dynamic view.
//! - static - where items are added once at the startup and are not linked with the VIEW.
//!   Foreseen for preview windows and printing.
//!
//! Items in a view are grouped in layers (not to be confused with Kicad's PCB layers). Each
//! layer is identified by an integer number. Visibility and rendering order can be set
//! individually for each of the layers.
//!
//! # Shape
//!
//! [`View`] holds every member the header declares, in declaration order. The C++ members are
//! protected, so a subclass (`PCB_VIEW`, `SCH_VIEW`, ...) reads and writes them directly; here
//! they are public fields for the same reason. The `mutable` members are [`Cell`]s and
//! [`RefCell`]s so that the `const` members keep `&self`. Pointers the view does not own are
//! host-allocated identities: [`GalId`] (`GAL*`), [`PainterId`] (`PAINTER*`), [`ViewItemId`]
//! (`VIEW_ITEM*`); `VIEW_LAYER*` into `m_layers` is the layer's key, and `m_keptScaleUse` (a
//! pointer into `m_scaleUse`) is an index. [`View::this`] is the view's own identity (C++
//! `this`), which the out-of-line bodies compare against `VIEW_ITEM_DATA::m_view`.
//!
//! # Ported bodies
//!
//! Every body the header defines: `GetGAL`, `SetPainter`, `GetPainter`, `IsMirroredX`,
//! `IsMirroredY`, `GetScale`, both `SetBoundary`, `GetBoundary`, `SetScaleLimits`, `GetCenter`,
//! `SetLayerVisible`, `IsLayerVisible`, `IsLayerVisibleCached`, `SetLayerDiff`,
//! `SetLayerHasNegatives`, `SetLayerDisplayOnly`, `SetLayerTarget`, `IsDirty`,
//! `IsTargetDirty`, `MarkTargetDirty`, `MarkGeometryDirty`, `IsCached`, `MarkDirty`,
//! `MarkViewportDirty`, `MarkClean`, `IsCameraDirtyOnly`, `HasPendingItemUpdates`,
//! `IsUsingDrawPriority`, `UseDrawPriority`, `ReverseDrawOrder`, `markTargetClean`,
//! `compareRenderingOrder`, `VIEW_LAYER::operator<`, the `SCALE_USE` member defaults and the
//! `VIEW_MAX_LAYERS` / `TOP_LAYER_MODIFIER` constants.
//!
//! # Assertions
//!
//! `wxCHECK( cond, rv )` (wx 3.2.4, `wxDEBUG_LEVEL` 1) expands to `if( cond ) {} else {
//! wxFAIL_COND_MSG( #cond, (const char*) NULL ); return rv; }`, and `wxASSERT_MSG( cond, msg )`
//! to `if( cond ) {} else if( wxTheAssertHandler && ( wxOnAssert( ... ), wxTrapInAssert ) )
//! { ... }`. The handler is a host effect no unit ports: the `*_with` variants take it as
//! `on_assert` ([`crate::OnAssert`]), called with that `wxOnAssert` call's arguments
//! ([`crate::WxAssert`]). `Ok` continues as the reference does when the handler returns (a
//! failed `wxCHECK` then returns its value); an error stops the body there. The variants without
//! `_with` use the production callee [`crate::deferred_assert`].
//!
//! # Deferrals
//!
//! Every member declared here but defined in `common/view/view.cpp` returns
//! [`ViewError::Unported`] naming its owner, [`VIEW_SOURCE_UNIT`] or [`VIEW_SOURCE_P002_UNIT`]
//! (the split of the extractor records), including the constructor (`VIEW()`), so no view can be
//! constructed through the port yet. An inline body that calls such a member defers at that
//! call, after the statements that precede it (`SetLayerVisible` at `layerStateChanged`,
//! `MarkGeometryDirty` at `MarkStaticDirty`, `IsLayerVisible` at `noteLodRead`, ...).
use crate::view_group::ViewGroup;
use crate::view_item::ViewItem;
use crate::view_overlay::ViewOverlay;
use crate::view_rtree::ViewRtree;
use crate::{deferred_assert, OnAssert, ViewError, ViewItemId, WxAssert};
use core::cell::{Cell, RefCell};
use kicad_math::{Box2D, Box2I, Vector2D, Vector2I};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// The unit owning the first part of `common/view/view.cpp` (the constructor, `Add`, the
/// drawing and layer ordering members).
pub const VIEW_SOURCE_UNIT: &str = "common.view.application.ui.p001";
/// The unit owning the rest of `common/view/view.cpp` (item visibility and update members,
/// the preview) and `common/view/view_controls.cpp`.
pub const VIEW_SOURCE_P002_UNIT: &str = crate::VIEW_SOURCES_UNIT;

/// `MAX_LAYERS_FOR_VIEW` (`include/gal/definitions.h`).
pub const MAX_LAYERS_FOR_VIEW: i32 = 2048;

/// `VIEW::VIEW_MAX_LAYERS`: maximum number of layers that may be shown.
pub const VIEW_MAX_LAYERS: i32 = MAX_LAYERS_FOR_VIEW;

/// `VIEW::TOP_LAYER_MODIFIER`: rendering order modifier for layers that are marked as top
/// layers.
pub const TOP_LAYER_MODIFIER: i32 = -MAX_LAYERS_FOR_VIEW;

/// `TARGETS_NUMBER`: the number of available rendering targets (the extent of the per-target
/// arrays).
pub const TARGETS_NUMBER: i32 = 4;
const TARGETS: usize = 4;

/// `SetLayerVisible`'s default `aVisible`.
pub const DEFAULT_LAYER_VISIBLE: bool = true;
/// `SetLayerDiff`'s default `aDiff`.
pub const DEFAULT_LAYER_DIFF: bool = true;
/// `SetLayerHasNegatives`'s default `aNegatives`.
pub const DEFAULT_LAYER_NEGATIVES: bool = true;
/// `SetLayerDisplayOnly`'s default `aDisplayOnly`.
pub const DEFAULT_LAYER_DISPLAY_ONLY: bool = true;

/// `KIGFX::RENDER_TARGET` (`include/gal/definitions.h`, unit `include.gal.application.pure.p001`;
/// a minimum co-port of the enumeration). The unscoped enumeration has no fixed underlying type,
/// so its values are `0..=7` (the smallest bit-field holding `TARGETS_NUMBER`); a value outside
/// them cannot be formed without undefined behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderTarget(i32);

impl RenderTarget {
    /// `TARGET_CACHED`: main rendering target (cached).
    pub const CACHED: Self = Self(0);
    /// `TARGET_NONCACHED`: auxiliary rendering target (noncached).
    pub const NONCACHED: Self = Self(1);
    /// `TARGET_OVERLAY`: items that may change while the view stays the same (noncached).
    pub const OVERLAY: Self = Self(2);
    /// `TARGET_TEMP`: temporary target for drawing in separate layer.
    pub const TEMP: Self = Self(3);
    /// `TARGETS_NUMBER` as a `RENDER_TARGET` value.
    pub const TARGETS_NUMBER: Self = Self(4);

    /// The value `static_cast<RENDER_TARGET>( aValue )`, refused outside the enumeration's
    /// values.
    pub fn new(value: i32) -> Result<Self, ViewError> {
        if (0..=7).contains(&value) {
            Ok(Self(value))
        } else {
            Err(ViewError::Undefined {
                operation: "RENDER_TARGET conversion",
            })
        }
    }

    /// The integral value (the implicit conversion to `int`).
    pub fn value(self) -> i32 {
        self.0
    }
}

/// The identity of a `GAL` (the value of a non-null `GAL*`). The view never owns its GAL.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GalId(pub u64);

/// The identity of a `PAINTER` (the value of a non-null `PAINTER*`), not owned by the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PainterId(pub u64);

/// The identity of a `VIEW` (the value of a non-null `VIEW*`, C++ `this`), host-allocated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ViewId(pub u64);

/// `BASE_SET` (`include/base_set.h`, unit `include.application.pure.p001`), minimum co-port:
/// only the bit storage of the `sul::dynamic_bitset` it derives from and the `const`
/// `operator[]` this header reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BaseSet {
    bits: Vec<bool>,
}

impl BaseSet {
    /// `BASE_SET( size_t size )`: `size` cleared bits. The allocation is fallible, so a size
    /// the host cannot hold is refused instead of aborting.
    pub fn new(size: usize) -> Result<Self, ViewError> {
        let mut bits = Vec::new();
        bits.try_reserve_exact(size)
            .map_err(|_| ViewError::ResourceLimit {
                operation: "BASE_SET( size_t size )",
            })?;
        bits.resize(size, false);
        Ok(Self { bits })
    }

    /// `size()`.
    pub fn size(&self) -> usize {
        self.bits.len()
    }

    /// `operator[]( size_type pos ) const`, which is `test( pos )`. Its `assert( pos < size() )`
    /// is compiled out (`NDEBUG`), so a position outside the set reads past the block storage:
    /// undefined, refused.
    pub fn get(&self, pos: usize) -> Result<bool, ViewError> {
        self.bits.get(pos).copied().ok_or(ViewError::Undefined {
            operation: "BASE_SET::operator[] out of range",
        })
    }

    /// Assign one bit (the non-`const` `operator[]`'s reference), refused outside the set.
    pub fn set(&mut self, pos: usize, value: bool) -> Result<(), ViewError> {
        match self.bits.get_mut(pos) {
            Some(bit) => {
                *bit = value;
                Ok(())
            }
            None => Err(ViewError::Undefined {
                operation: "BASE_SET::operator[] out of range",
            }),
        }
    }
}

/// `VIEW::VIEW_LAYER`.
#[derive(Clone, Debug)]
pub struct ViewLayer {
    /// Is the layer to be rendered?
    pub visible: bool,
    /// Is the layer display only?
    pub display_only: bool,
    /// Layer should be drawn differentially over lower layers.
    pub diff_layer: bool,
    /// Layer should be drawn separately to not delete lower layers.
    pub has_negatives: bool,
    /// R-tree indexing all items on this layer (a `std::shared_ptr`, shared with the views
    /// `DataReference` makes; null until assigned).
    pub items: Option<Rc<RefCell<ViewRtree>>>,
    /// Rendering order of this layer.
    pub rendering_order: i32,
    /// Layer ID.
    pub id: i32,
    /// Where the layer should be rendered.
    pub target: RenderTarget,
    /// Layers that have to be enabled to show the layer.
    pub required_layers: BTreeSet<i32>,
}

impl ViewLayer {
    /// `operator<( const VIEW_LAYER& aOther ) const`: by id.
    pub fn lt(&self, other: &Self) -> bool {
        self.id < other.id
    }
}

/// `VIEW::SCALE_USE`: how the content of a kept target depends on the scale it was emitted at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScaleUse {
    /// Something was sized from the scale.
    pub read: bool,
    /// Nearest threshold under that scale.
    pub lod_below: f64,
    /// Nearest threshold above it.
    pub lod_above: f64,
}

impl Default for ScaleUse {
    /// The default member initialisers: `false`, `0.0`, `std::numeric_limits<double>::max()`.
    fn default() -> Self {
        Self {
            read: false,
            lod_below: 0.0,
            lod_above: f64::MAX,
        }
    }
}

/// `RETAINED_GROUP_ORDER` (declared in `include/gal/graphics_abstraction_layer.h`, unit
/// `include.gal.application.ui.p001`): only passed through `placeCachedGroup` here.
#[derive(Debug)]
pub enum RetainedGroupOrder {}

/// `KIGFX::VIEW`. See the module documentation.
#[derive(Debug)]
pub struct View {
    /// The identity of this view (C++ `this`). Not a C++ member.
    pub this: ViewId,
    /// `m_preview`.
    pub preview: Option<Box<ViewGroup>>,
    /// `m_ownedItems`.
    pub owned_items: Vec<Option<ViewItemId>>,
    /// `m_enableOrderModifier`: whether to use rendering order modifier or not.
    pub enable_order_modifier: bool,
    /// `m_layers`: the set of possible displayed layers and its properties.
    pub layers: BTreeMap<i32, ViewLayer>,
    /// `m_orderedLayers`: sorted list of members of `m_layers` (their keys).
    pub ordered_layers: Vec<i32>,
    /// `m_allItems`: flat list of all items (shared with `DataReference` views).
    pub all_items: Rc<RefCell<Vec<Option<ViewItemId>>>>,
    /// `m_topLayers`: the set of layers that are displayed on the top.
    pub top_layers: BTreeSet<u32>,
    /// `m_center`: center point of the VIEW (the point at which we are looking at).
    pub center: Vector2D,
    /// `m_scale`.
    pub scale: f64,
    /// `m_boundary`.
    pub boundary: Box2D,
    /// `m_minScale`.
    pub min_scale: f64,
    /// `m_maxScale`.
    pub max_scale: f64,
    /// `m_mirrorX`.
    pub mirror_x: bool,
    /// `m_mirrorY`.
    pub mirror_y: bool,
    /// `m_layerVisibilityCache`.
    pub layer_visibility_cache: BaseSet,
    /// `m_layerCachedFlagCache`.
    pub layer_cached_flag_cache: BaseSet,
    /// `m_layerCachesStale`: a layer's visibility or target changed since
    /// `SyncLayerVisibilityCache()` last copied them (default `true`).
    pub layer_caches_stale: bool,
    /// `m_painter`: PAINTER contains information how do draw items.
    pub painter: Option<PainterId>,
    /// `m_gal`: interface to PAINTER that is used to draw items.
    pub gal: Option<GalId>,
    /// `m_dirtyTargets`: flag to mark targets as dirty so they have to be redrawn on the next
    /// refresh event.
    pub dirty_targets: [bool; TARGETS],
    /// `m_targetEdited`: the target's content changed, not just the camera (default all
    /// `false`).
    pub target_edited: [bool; TARGETS],
    /// `m_useDrawPriority`: flag to respect draw priority when drawing items.
    pub use_draw_priority: bool,
    /// `m_nextDrawPriority`: the next sequential drawing priority.
    pub next_draw_priority: i32,
    /// `m_reverseDrawOrder`: flag to reverse the draw order when using draw priority.
    pub reverse_draw_order: bool,
    /// `m_hasPendingItemUpdates` (`mutable`).
    pub has_pending_item_updates: Cell<bool>,
    /// `m_pendingItems` (`mutable`): items flagged through `Update()` since the last
    /// `UpdateItems()`; entries of unlinked items are null.
    pub pending_items: RefCell<Vec<Option<ViewItemId>>>,
    /// `m_deferRetainedPlacement` (default `false`).
    pub defer_retained_placement: bool,
    /// `m_deferredRetainedPlacements`.
    pub deferred_retained_placements: Vec<(Option<ViewItemId>, i32)>,
    /// `m_replacedRetainedGroups`.
    pub replaced_retained_groups: BTreeMap<(Option<ViewItemId>, i32), i32>,
    /// `m_pendingListIncomplete` (`mutable`, default `false`).
    pub pending_list_incomplete: Cell<bool>,
    /// `m_sceneLayersStale` (default `true`).
    pub scene_layers_stale: bool,
    /// `m_scaleUse`.
    pub scale_use: [ScaleUse; TARGETS],
    /// `m_scaleRead` (`mutable`, default `false`): `GetScale()` was called.
    pub scale_read: Cell<bool>,
    /// `m_keptScaleUse` (default null): the index into `m_scaleUse` of the kept target being
    /// drawn.
    pub kept_scale_use: Option<usize>,
    /// `m_lodRefreshLayers`.
    pub lod_refresh_layers: Vec<i32>,
    /// `m_lodProbeLayer` (`mutable`, default `-1`).
    pub lod_probe_layer: Cell<i32>,
    /// `m_lodReads` (`mutable`; an `unordered_map`, whose order no body observes).
    pub lod_reads: RefCell<BTreeMap<i32, Vec<bool>>>,
    /// `m_cameraDirtyOnly`: the current dirty state is due only to camera changes.
    pub camera_dirty_only: bool,
}

/// The condition `wxCHECK( aTarget < TARGETS_NUMBER, ... )` passes to `wxOnAssert`:
/// `wxCHECK2_MSG` stringizes the condition into `wxFAIL_COND_MSG`, which stringizes it again, so
/// the text arrives in double quotes.
const CHECK_TARGET: &str = "\"aTarget < TARGETS_NUMBER\"";

/// `wxCHECK( aTarget < TARGETS_NUMBER, false )` in `IsTargetDirty`.
pub const ASSERT_IS_TARGET_DIRTY: WxAssert = WxAssert::check(720, "IsTargetDirty", CHECK_TARGET);
/// `wxCHECK( aTarget < TARGETS_NUMBER, /* void */ )` in `MarkTargetDirty`.
pub const ASSERT_MARK_TARGET_DIRTY: WxAssert =
    WxAssert::check(731, "MarkTargetDirty", CHECK_TARGET);
/// `wxCHECK( aTarget < TARGETS_NUMBER, /* void */ )` in `markTargetClean`.
pub const ASSERT_MARK_TARGET_CLEAN: WxAssert =
    WxAssert::check(972, "markTargetClean", CHECK_TARGET);
/// `wxASSERT_MSG( aMaximum > aMinimum, wxT( "I guess you passed parameters in wrong order" ) )`
/// in `SetScaleLimits`.
pub const ASSERT_SET_SCALE_LIMITS: WxAssert = WxAssert::assert_msg(
    349,
    "SetScaleLimits",
    "aMaximum > aMinimum",
    "I guess you passed parameters in wrong order",
);

fn p001<T>(upstream: &'static str) -> Result<T, ViewError> {
    Err(ViewError::Unported {
        upstream,
        unit: VIEW_SOURCE_UNIT,
    })
}

fn p002<T>(upstream: &'static str) -> Result<T, ViewError> {
    Err(ViewError::Unported {
        upstream,
        unit: VIEW_SOURCE_P002_UNIT,
    })
}

/// The array slot of a target index that passed `aTarget < TARGETS_NUMBER`: a negative index
/// reads or writes before the array, undefined.
fn slot(target: i32) -> Result<usize, ViewError> {
    usize::try_from(target).map_err(|_| ViewError::Undefined {
        operation: "negative render target index",
    })
}

/// `VIEW::compareRenderingOrder( VIEW_LAYER* aI, VIEW_LAYER* aJ )` (protected static):
/// determine rendering order of layers. Used in display order sorting function.
pub fn compare_rendering_order(i: &ViewLayer, j: &ViewLayer) -> bool {
    i.rendering_order > j.rendering_order
}

impl View {
    /// `VIEW()`.
    pub fn new(this: ViewId) -> Result<Self, ViewError> {
        let _ = this;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::VIEW
        p001("KIGFX::VIEW::VIEW")
    }

    /// `~VIEW()`: removes the preview group. A host destroys a view through this before
    /// dropping it.
    pub fn destroy(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::~VIEW
        p001("KIGFX::VIEW::~VIEW")
    }

    /// `OnDestroy( VIEW_ITEM* aItem )` (static): invoked by the destructor of `VIEW_ITEM` to
    /// auto-remove the item from the owning VIEW if there is any.
    pub fn on_destroy(item: &mut dyn ViewItem) -> Result<(), ViewError> {
        let _ = item;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::OnDestroy
        p001("KIGFX::VIEW::OnDestroy")
    }

    /// `Add( VIEW_ITEM* aItem, int aDrawPriority = -1 )` (virtual).
    pub fn add(&mut self, item: &mut dyn ViewItem, draw_priority: i32) -> Result<(), ViewError> {
        let _ = (item, draw_priority);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::Add
        p001("KIGFX::VIEW::Add")
    }

    /// `AddBatch( const std::vector<VIEW_ITEM*>& aItems )`.
    pub fn add_batch(&mut self, items: &mut [Option<&mut dyn ViewItem>]) -> Result<(), ViewError> {
        let _ = items;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::AddBatch
        p001("KIGFX::VIEW::AddBatch")
    }

    /// `Remove( VIEW_ITEM* aItem )` (virtual).
    pub fn remove(&mut self, item: Option<&mut dyn ViewItem>) -> Result<(), ViewError> {
        let _ = item;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::Remove
        p001("KIGFX::VIEW::Remove")
    }

    /// `Query( const BOX2I& aRect, std::vector<LAYER_ITEM_PAIR>& aResult ) const`.
    pub fn query(
        &self,
        rect: &Box2I,
        result: &mut Vec<(Option<ViewItemId>, i32)>,
    ) -> Result<i32, ViewError> {
        let _ = (rect, result);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::Query
        p001("KIGFX::VIEW::Query")
    }

    /// `Query( const BOX2I& aRect, const std::function<bool( VIEW_ITEM* )>& aFunc ) const`.
    pub fn query_with(
        &self,
        rect: &Box2I,
        func: &mut dyn FnMut(Option<ViewItemId>) -> bool,
    ) -> Result<(), ViewError> {
        let _ = (rect, func);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::Query
        p001("KIGFX::VIEW::Query")
    }

    /// `SetVisible( VIEW_ITEM* aItem, bool aIsVisible = true )`.
    pub fn set_visible(
        &mut self,
        item: Option<&mut dyn ViewItem>,
        is_visible: bool,
    ) -> Result<(), ViewError> {
        let _ = (item, is_visible);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::SetVisible
        p002("KIGFX::VIEW::SetVisible")
    }

    /// `Hide( VIEW_ITEM* aItem, bool aHide = true, bool aHideOverlay = false )`.
    pub fn hide(
        &mut self,
        item: Option<&mut dyn ViewItem>,
        hide: bool,
        hide_overlay: bool,
    ) -> Result<(), ViewError> {
        let _ = (item, hide, hide_overlay);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::Hide
        p002("KIGFX::VIEW::Hide")
    }

    /// `IsVisible( const VIEW_ITEM* aItem ) const`.
    pub fn is_visible(&self, item: &dyn ViewItem) -> Result<bool, ViewError> {
        let _ = item;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::IsVisible
        p002("KIGFX::VIEW::IsVisible")
    }

    /// `IsHiddenOnOverlay( const VIEW_ITEM* aItem ) const`.
    pub fn is_hidden_on_overlay(&self, item: &dyn ViewItem) -> Result<bool, ViewError> {
        let _ = item;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::IsHiddenOnOverlay
        p002("KIGFX::VIEW::IsHiddenOnOverlay")
    }

    /// `HasItem( const VIEW_ITEM* aItem ) const`.
    pub fn has_item(&self, item: &dyn ViewItem) -> Result<bool, ViewError> {
        let _ = item;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::HasItem
        p002("KIGFX::VIEW::HasItem")
    }

    /// `RepaintLayers( const BOX2I& aRect, aLayerFilter, aItemFilter )`.
    pub fn repaint_layers(
        &mut self,
        rect: &Box2I,
        layer_filter: &mut dyn FnMut(i32) -> bool,
        item_filter: &mut dyn FnMut(Option<ViewItemId>, i32) -> bool,
    ) -> Result<(), ViewError> {
        let _ = (rect, layer_filter, item_filter);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::RepaintLayers
        p002("KIGFX::VIEW::RepaintLayers")
    }

    /// `Update( const VIEW_ITEM* aItem, int aUpdateFlags ) const` (virtual).
    pub fn update_flags(&self, item: &dyn ViewItem, update_flags: i32) -> Result<(), ViewError> {
        let _ = (item, update_flags);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::Update
        p002("KIGFX::VIEW::Update")
    }

    /// `Update( const VIEW_ITEM* aItem ) const` (virtual).
    pub fn update(&self, item: &dyn ViewItem) -> Result<(), ViewError> {
        let _ = item;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::Update
        p002("KIGFX::VIEW::Update")
    }

    /// `SetRequired( int aLayerId, int aRequiredId, bool aRequired = true )`.
    pub fn set_required(
        &mut self,
        layer_id: i32,
        required_id: i32,
        required: bool,
    ) -> Result<(), ViewError> {
        let _ = (layer_id, required_id, required);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SetRequired
        p001("KIGFX::VIEW::SetRequired")
    }

    /// `CopySettings( const VIEW* aOtherView )`.
    pub fn copy_settings(&mut self, other_view: Option<&View>) -> Result<(), ViewError> {
        let _ = other_view;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::CopySettings
        p001("KIGFX::VIEW::CopySettings")
    }

    /// `SetGAL( GAL* aGal )`: assign a rendering device for the VIEW.
    pub fn set_gal(&mut self, gal: Option<GalId>) -> Result<(), ViewError> {
        let _ = gal;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SetGAL
        p001("KIGFX::VIEW::SetGAL")
    }

    /// `GetGAL() const`: the GAL this view is using to draw graphical primitives.
    pub fn get_gal(&self) -> Option<GalId> {
        self.gal
    }

    /// `SetPainter( PAINTER* aPainter )`: set the painter object used by the view for drawing
    /// `VIEW_ITEM` objects.
    pub fn set_painter(&mut self, painter: Option<PainterId>) {
        self.painter = painter;
    }

    /// `GetPainter() const`: the painter object used by the view for drawing `VIEW_ITEM`
    /// objects.
    pub fn get_painter(&self) -> Option<PainterId> {
        self.painter
    }

    /// `SetViewport( const BOX2D& aViewport )`.
    pub fn set_viewport(&mut self, viewport: &Box2D) -> Result<(), ViewError> {
        let _ = viewport;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SetViewport
        p001("KIGFX::VIEW::SetViewport")
    }

    /// `GetViewport() const`.
    pub fn get_viewport(&self) -> Result<Box2D, ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::GetViewport
        p001("KIGFX::VIEW::GetViewport")
    }

    /// `SetMirror( bool aMirrorX, bool aMirrorY )`.
    pub fn set_mirror(&mut self, mirror_x: bool, mirror_y: bool) -> Result<(), ViewError> {
        let _ = (mirror_x, mirror_y);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SetMirror
        p001("KIGFX::VIEW::SetMirror")
    }

    /// `IsMirroredX() const`: true if view is flipped across the X axis.
    pub fn is_mirrored_x(&self) -> bool {
        self.mirror_x
    }

    /// `IsMirroredY() const`: true if view is flipped across the Y axis.
    pub fn is_mirrored_y(&self) -> bool {
        self.mirror_y
    }

    /// `SetScale( double aScale, VECTOR2D aAnchor = { 0, 0 } )` (virtual).
    pub fn set_scale(&mut self, scale: f64, anchor: Vector2D) -> Result<(), ViewError> {
        let _ = (scale, anchor);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SetScale
        p001("KIGFX::VIEW::SetScale")
    }

    /// `GetScale() const`: the current scale factor; records the read (`m_scaleRead`).
    pub fn get_scale(&self) -> f64 {
        self.scale_read.set(true);
        self.scale
    }

    /// `IsShownAtScale( double aLod ) const`.
    pub fn is_shown_at_scale(&self, lod: f64) -> Result<bool, ViewError> {
        let _ = lod;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::IsShownAtScale
        p001("KIGFX::VIEW::IsShownAtScale")
    }

    /// `SetBoundary( const BOX2D& aBoundary )`: set limits for view area.
    pub fn set_boundary_d(&mut self, boundary: &Box2D) {
        self.boundary = *boundary;
    }

    /// `SetBoundary( const BOX2I& aBoundary )`: `m_boundary.SetOrigin( aBoundary.GetOrigin() )`
    /// then `m_boundary.SetEnd( aBoundary.GetEnd() )`, each `VECTOR2I` converted to
    /// `VECTOR2D`. `GetEnd()` refuses an `ecoord_type` sum outside `int64_t`; the origin has
    /// already been assigned then, as in C++.
    pub fn set_boundary_i(&mut self, boundary: &Box2I) -> Result<(), ViewError> {
        let origin: Vector2D = boundary.origin().try_cast::<f64>()?;
        self.boundary.set_origin(origin);
        let end: Vector2I = boundary.end()?;
        self.boundary.set_end(end.try_cast::<f64>()?)?;
        Ok(())
    }

    /// `GetBoundary() const`: the current view area boundary.
    pub fn get_boundary(&self) -> &Box2D {
        &self.boundary
    }

    /// `SetScaleLimits( double aMaximum, double aMinimum )` with the production `wxOnAssert`.
    pub fn set_scale_limits(&mut self, maximum: f64, minimum: f64) -> Result<(), ViewError> {
        self.set_scale_limits_with(maximum, minimum, &mut deferred_assert)
    }

    /// `SetScaleLimits( double aMaximum, double aMinimum )`: set minimum and maximum values for
    /// scale, after asserting `aMaximum > aMinimum` (false for a NaN).
    pub fn set_scale_limits_with(
        &mut self,
        maximum: f64,
        minimum: f64,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), ViewError> {
        let holds = maximum > minimum;
        if !holds {
            on_assert(&ASSERT_SET_SCALE_LIMITS)?;
        }
        self.min_scale = minimum;
        self.max_scale = maximum;
        Ok(())
    }

    /// `SetCenter( const VECTOR2D& aCenter )`.
    pub fn set_center(&mut self, center: Vector2D) -> Result<(), ViewError> {
        let _ = center;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SetCenter
        p001("KIGFX::VIEW::SetCenter")
    }

    /// `SetCenter( const VECTOR2D& aCenter, const std::vector<BOX2D>& obscuringScreenRects )`.
    pub fn set_center_avoiding(
        &mut self,
        center: Vector2D,
        obscuring_screen_rects: &[Box2D],
    ) -> Result<(), ViewError> {
        let _ = (center, obscuring_screen_rects);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SetCenter
        p001("KIGFX::VIEW::SetCenter")
    }

    /// `GetCenter() const`: the center point of this VIEW (in world space coordinates).
    pub fn get_center(&self) -> Vector2D {
        self.center
    }

    /// `ToWorld( const VECTOR2D& aCoord, bool aAbsolute = true ) const`.
    pub fn to_world(&self, coord: Vector2D, absolute: bool) -> Result<Vector2D, ViewError> {
        let _ = (coord, absolute);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::ToWorld
        p001("KIGFX::VIEW::ToWorld")
    }

    /// `ToWorld( double aSize ) const`.
    pub fn to_world_size(&self, size: f64) -> Result<f64, ViewError> {
        let _ = size;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::ToWorld
        p001("KIGFX::VIEW::ToWorld")
    }

    /// `ToScreen( const VECTOR2D& aCoord, bool aAbsolute = true ) const`.
    pub fn to_screen(&self, coord: Vector2D, absolute: bool) -> Result<Vector2D, ViewError> {
        let _ = (coord, absolute);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::ToScreen
        p001("KIGFX::VIEW::ToScreen")
    }

    /// `ToScreen( double aSize ) const`.
    pub fn to_screen_size(&self, size: f64) -> Result<f64, ViewError> {
        let _ = size;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::ToScreen
        p001("KIGFX::VIEW::ToScreen")
    }

    /// `GetScreenPixelSize() const`.
    pub fn get_screen_pixel_size(&self) -> Result<Vector2I, ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::GetScreenPixelSize
        p001("KIGFX::VIEW::GetScreenPixelSize")
    }

    /// `Clear()`.
    pub fn clear(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::Clear
        p001("KIGFX::VIEW::Clear")
    }

    /// `SetLayerVisible( int aLayer, bool aVisible = true )` with the production `wxOnAssert`.
    pub fn set_layer_visible(&mut self, layer: i32, visible: bool) -> Result<(), ViewError> {
        self.set_layer_visible_with(layer, visible, &mut deferred_assert)
    }

    /// `SetLayerVisible( int aLayer, bool aVisible = true )`: control the visibility of a
    /// particular layer. A layer the view does not hold is ignored.
    pub fn set_layer_visible_with(
        &mut self,
        layer: i32,
        visible: bool,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), ViewError> {
        let Some(l) = self.layers.get(&layer) else {
            return Ok(());
        };
        let (current, target) = (l.visible, l.target);
        if current != visible {
            // Target has to be redrawn after changing its visibility
            self.mark_target_dirty_with(target.value(), on_assert)?;
            self.layer_state_changed(layer)?;
            if let Some(l) = self.layers.get_mut(&layer) {
                l.visible = visible;
            }
            self.layer_caches_stale = true;
        }
        Ok(())
    }

    /// `IsLayerVisible( int aLayer ) const`: information about visibility of a particular
    /// layer; false for a layer the view does not hold. While a level of detail is probed
    /// (`m_lodProbeLayer >= 0`) the read is recorded first (`noteLodRead`).
    pub fn is_layer_visible(&self, layer: i32) -> Result<bool, ViewError> {
        if self.lod_probe_layer.get() >= 0 {
            self.note_lod_read(layer)?;
        }
        Ok(self.layers.get(&layer).is_some_and(|l| l.visible))
    }

    /// `SyncLayerVisibilityCache()`.
    pub fn sync_layer_visibility_cache(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::SyncLayerVisibilityCache
        p002("KIGFX::VIEW::SyncLayerVisibilityCache")
    }

    /// `IsLayerVisibleCached( int aLayer ) const`: `m_layerVisibilityCache[ aLayer ]`, after
    /// recording the read while a level of detail is probed. The `int` converts to the
    /// bitset's `size_type` (a negative layer becomes a huge position); a position outside the
    /// set is undefined and refused.
    pub fn is_layer_visible_cached(&self, layer: i32) -> Result<bool, ViewError> {
        if self.lod_probe_layer.get() >= 0 {
            self.note_lod_read(layer)?;
        }
        let pos = usize::try_from(layer).map_err(|_| ViewError::Undefined {
            operation: "BASE_SET::operator[] out of range",
        })?;
        self.layer_visibility_cache.get(pos)
    }

    /// `SetLayerDiff( int aLayer, bool aDiff = true )` with the production `wxOnAssert`.
    pub fn set_layer_diff(&mut self, layer: i32, diff: bool) -> Result<(), ViewError> {
        self.set_layer_diff_with(layer, diff, &mut deferred_assert)
    }

    /// `SetLayerDiff( int aLayer, bool aDiff = true )`: set the whether the layer should drawn
    /// differentially.
    pub fn set_layer_diff_with(
        &mut self,
        layer: i32,
        diff: bool,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), ViewError> {
        let Some(l) = self.layers.get(&layer) else {
            return Ok(());
        };
        let (current, target) = (l.diff_layer, l.target);
        if current != diff {
            // Target has to be redrawn after changing its layers' diff status
            self.mark_target_dirty_with(target.value(), on_assert)?;
            if self.is_cached(layer) {
                self.mark_geometry_dirty()?;
                self.mark_static_dirty()?;
            }
            if let Some(l) = self.layers.get_mut(&layer) {
                l.diff_layer = diff;
            }
        }
        Ok(())
    }

    /// `SetLayerHasNegatives( int aLayer, bool aNegatives = true )` with the production
    /// `wxOnAssert`.
    pub fn set_layer_has_negatives(
        &mut self,
        layer: i32,
        negatives: bool,
    ) -> Result<(), ViewError> {
        self.set_layer_has_negatives_with(layer, negatives, &mut deferred_assert)
    }

    /// `SetLayerHasNegatives( int aLayer, bool aNegatives = true )`: set the status of
    /// negatives presense in a particular layer.
    pub fn set_layer_has_negatives_with(
        &mut self,
        layer: i32,
        negatives: bool,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), ViewError> {
        let Some(l) = self.layers.get(&layer) else {
            return Ok(());
        };
        let (current, target) = (l.has_negatives, l.target);
        if current != negatives {
            // Target has to be redrawn after changing a layers' negatives
            self.mark_target_dirty_with(target.value(), on_assert)?;
            self.layer_state_changed(layer)?;
            if let Some(l) = self.layers.get_mut(&layer) {
                l.has_negatives = negatives;
            }
        }
        Ok(())
    }

    /// `SetLayerDisplayOnly( int aLayer, bool aDisplayOnly = true )`: set a layer display-only
    /// (ie: to be rendered but not returned by hit test queries).
    pub fn set_layer_display_only(&mut self, layer: i32, display_only: bool) {
        if let Some(l) = self.layers.get_mut(&layer) {
            l.display_only = display_only;
        }
    }

    /// `SetLayerTarget( int aLayer, RENDER_TARGET aTarget )` with the production `wxOnAssert`.
    pub fn set_layer_target(&mut self, layer: i32, target: RenderTarget) -> Result<(), ViewError> {
        self.set_layer_target_with(layer, target, &mut deferred_assert)
    }

    /// `SetLayerTarget( int aLayer, RENDER_TARGET aTarget )`: change the rendering target for a
    /// particular layer.
    pub fn set_layer_target_with(
        &mut self,
        layer: i32,
        target: RenderTarget,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), ViewError> {
        let Some(l) = self.layers.get(&layer) else {
            return Ok(());
        };
        let current = l.target;
        if current != target {
            self.mark_target_dirty_with(current.value(), on_assert)?;
            self.mark_target_dirty_with(target.value(), on_assert)?;
            self.mark_geometry_dirty()?;
            self.mark_static_dirty()?;
            if let Some(l) = self.layers.get_mut(&layer) {
                l.target = target;
            }
            self.layer_caches_stale = true;
        }
        Ok(())
    }

    /// `SetLayerOrder( int aLayer, int aRenderingOrder, bool aAutoSort = true )`.
    pub fn set_layer_order(
        &mut self,
        layer: i32,
        rendering_order: i32,
        auto_sort: bool,
    ) -> Result<(), ViewError> {
        let _ = (layer, rendering_order, auto_sort);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SetLayerOrder
        p001("KIGFX::VIEW::SetLayerOrder")
    }

    /// `GetLayerOrder( int aLayer ) const`.
    pub fn get_layer_order(&self, layer: i32) -> Result<i32, ViewError> {
        let _ = layer;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::GetLayerOrder
        p001("KIGFX::VIEW::GetLayerOrder")
    }

    /// `SortOrderedLayers()`.
    pub fn sort_ordered_layers(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SortOrderedLayers
        p001("KIGFX::VIEW::SortOrderedLayers")
    }

    /// `SortLayers( std::vector<int>& aLayers ) const`.
    pub fn sort_layers(&self, layers: &mut [i32]) -> Result<(), ViewError> {
        let _ = layers;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SortLayers
        p001("KIGFX::VIEW::SortLayers")
    }

    /// `ReorderLayerData( std::unordered_map<int, int> aReorderMap )`.
    pub fn reorder_layer_data(
        &mut self,
        reorder_map: &BTreeMap<i32, i32>,
    ) -> Result<(), ViewError> {
        let _ = reorder_map;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::ReorderLayerData
        p001("KIGFX::VIEW::ReorderLayerData")
    }

    /// `UpdateLayerColor( int aLayer )`.
    pub fn update_layer_color(&mut self, layer: i32) -> Result<(), ViewError> {
        let _ = layer;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::UpdateLayerColor
        p001("KIGFX::VIEW::UpdateLayerColor")
    }

    /// `UpdateAllLayersColor()`.
    pub fn update_all_layers_color(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::UpdateAllLayersColor
        p001("KIGFX::VIEW::UpdateAllLayersColor")
    }

    /// `UpdateAllLayersColorAndVisibility()`.
    pub fn update_all_layers_color_and_visibility(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::UpdateAllLayersColorAndVisibility
        p001("KIGFX::VIEW::UpdateAllLayersColorAndVisibility")
    }

    /// `UpdateLayersColor( bool aVisibility, const std::function<bool( int )>& aLayers )`.
    pub fn update_layers_color(
        &mut self,
        visibility: bool,
        layers: &mut dyn FnMut(i32) -> bool,
    ) -> Result<(), ViewError> {
        let _ = (visibility, layers);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::UpdateLayersColor
        p001("KIGFX::VIEW::UpdateLayersColor")
    }

    /// `SetTopLayer( int aLayer, bool aEnabled = true )` (virtual).
    pub fn set_top_layer(&mut self, layer: i32, enabled: bool) -> Result<(), ViewError> {
        let _ = (layer, enabled);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SetTopLayer
        p001("KIGFX::VIEW::SetTopLayer")
    }

    /// `EnableTopLayer( bool aEnable )` (virtual).
    pub fn enable_top_layer(&mut self, enable: bool) -> Result<(), ViewError> {
        let _ = enable;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::EnableTopLayer
        p001("KIGFX::VIEW::EnableTopLayer")
    }

    /// `GetTopLayer() const` (virtual).
    pub fn get_top_layer(&self) -> Result<i32, ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::GetTopLayer
        p001("KIGFX::VIEW::GetTopLayer")
    }

    /// `ClearTopLayers()`.
    pub fn clear_top_layers(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::ClearTopLayers
        p001("KIGFX::VIEW::ClearTopLayers")
    }

    /// `UpdateAllLayersOrder()`.
    pub fn update_all_layers_order(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::UpdateAllLayersOrder
        p001("KIGFX::VIEW::UpdateAllLayersOrder")
    }

    /// `ClearTargets()`.
    pub fn clear_targets(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::ClearTargets
        p001("KIGFX::VIEW::ClearTargets")
    }

    /// `Redraw()` (virtual).
    pub fn redraw(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::Redraw
        p001("KIGFX::VIEW::Redraw")
    }

    /// `RecacheAllItems()`.
    pub fn recache_all_items(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::RecacheAllItems
        p002("KIGFX::VIEW::RecacheAllItems")
    }

    /// `IsDirty() const`: true if any of the VIEW layers needs to be refreshened. Every
    /// `IsTargetDirty( i )` it makes has `i < TARGETS_NUMBER`, so its check always holds.
    pub fn is_dirty(&self) -> bool {
        self.dirty_targets.iter().any(|&d| d)
    }

    /// `IsTargetDirty( int aTarget ) const` with the production `wxOnAssert`.
    pub fn is_target_dirty(&self, target: i32) -> Result<bool, ViewError> {
        self.is_target_dirty_with(target, &mut deferred_assert)
    }

    /// `IsTargetDirty( int aTarget ) const`: true if any of layers belonging to the target or
    /// the target itself should be redrawn; `false` after a failed
    /// `wxCHECK( aTarget < TARGETS_NUMBER, false )`.
    pub fn is_target_dirty_with(
        &self,
        target: i32,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<bool, ViewError> {
        if target >= TARGETS_NUMBER {
            on_assert(&ASSERT_IS_TARGET_DIRTY)?;
            return Ok(false);
        }
        self.dirty_targets
            .get(slot(target)?)
            .copied()
            .ok_or(ViewError::Undefined {
                operation: "render target index",
            })
    }

    /// `MarkTargetDirty( int aTarget )` with the production `wxOnAssert`.
    pub fn mark_target_dirty(&mut self, target: i32) -> Result<(), ViewError> {
        self.mark_target_dirty_with(target, &mut deferred_assert)
    }

    /// `MarkTargetDirty( int aTarget )`: set the target's dirty and edited flags, nothing after
    /// a failed `wxCHECK( aTarget < TARGETS_NUMBER, /* void */ )`.
    pub fn mark_target_dirty_with(
        &mut self,
        target: i32,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), ViewError> {
        if target >= TARGETS_NUMBER {
            return on_assert(&ASSERT_MARK_TARGET_DIRTY);
        }
        let i = slot(target)?;
        if let (Some(dirty), Some(edited)) =
            (self.dirty_targets.get_mut(i), self.target_edited.get_mut(i))
        {
            *dirty = true;
            *edited = true;
        }
        Ok(())
    }

    /// `MarkGeometryDirty()`: signal a change to cached geometry so the next paint leaves the
    /// camera-reuse path and rebuilds the static scene.
    pub fn mark_geometry_dirty(&mut self) -> Result<(), ViewError> {
        self.camera_dirty_only = false;
        self.mark_static_dirty()
    }

    /// `markSceneEdited()`.
    pub fn mark_scene_edited(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::markSceneEdited
        p001("KIGFX::VIEW::markSceneEdited")
    }

    /// `MarkStaticDirty()`.
    pub fn mark_static_dirty(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::MarkStaticDirty
        p001("KIGFX::VIEW::MarkStaticDirty")
    }

    /// `SyncRetainedScene()`.
    pub fn sync_retained_scene(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::SyncRetainedScene
        p001("KIGFX::VIEW::SyncRetainedScene")
    }

    /// `IsCached( int aLayer ) const`: true if the layer is cached (its target is
    /// `TARGET_CACHED`); false for a layer the view does not hold.
    pub fn is_cached(&self, layer: i32) -> bool {
        self.layers
            .get(&layer)
            .is_some_and(|l| l.target == RenderTarget::CACHED)
    }

    /// `MarkDirty()`: force redraw of view on the next rendering.
    pub fn mark_dirty(&mut self) {
        // The loop sets both flags of each target in turn; nothing observes the order.
        self.dirty_targets.fill(true);
        self.target_edited.fill(true);
        self.camera_dirty_only = false;
    }

    /// `MarkViewportDirty()`: force a redraw for a camera change alone, which lets the paint
    /// reuse the cached scene. `IsDirty()` is evaluated only when `m_cameraDirtyOnly` is false.
    pub fn mark_viewport_dirty(&mut self) {
        self.camera_dirty_only = self.camera_dirty_only || !self.is_dirty();
        self.dirty_targets.fill(true);
    }

    /// `MarkClean()`.
    pub fn mark_clean(&mut self) {
        self.dirty_targets.fill(false);
        self.target_edited.fill(false);
        self.camera_dirty_only = false;
    }

    /// `IsCameraDirtyOnly() const`.
    pub fn is_camera_dirty_only(&self) -> bool {
        self.is_dirty() && self.camera_dirty_only
    }

    /// `UpdateItems()`.
    pub fn update_items(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::UpdateItems
        p002("KIGFX::VIEW::UpdateItems")
    }

    /// `HasPendingItemUpdates() const`: true when at least one item has queued update flags
    /// that still need processing.
    pub fn has_pending_item_updates(&self) -> bool {
        self.has_pending_item_updates.get()
    }

    /// `UpdateAllItems( int aUpdateFlags )`.
    pub fn update_all_items(&mut self, update_flags: i32) -> Result<(), ViewError> {
        let _ = update_flags;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::UpdateAllItems
        p002("KIGFX::VIEW::UpdateAllItems")
    }

    /// `UpdateAllItemsConditionally( int aUpdateFlags, std::function<bool( VIEW_ITEM* )> )`.
    pub fn update_all_items_conditionally(
        &mut self,
        update_flags: i32,
        condition: &mut dyn FnMut(Option<ViewItemId>) -> bool,
    ) -> Result<(), ViewError> {
        let _ = (update_flags, condition);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::UpdateAllItemsConditionally
        p002("KIGFX::VIEW::UpdateAllItemsConditionally")
    }

    /// `UpdateAllItemsConditionally( std::function<int( VIEW_ITEM* )> aItemFlagsProvider )`.
    pub fn update_all_items_with_flags(
        &mut self,
        item_flags_provider: &mut dyn FnMut(Option<ViewItemId>) -> i32,
    ) -> Result<(), ViewError> {
        let _ = item_flags_provider;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::UpdateAllItemsConditionally
        p002("KIGFX::VIEW::UpdateAllItemsConditionally")
    }

    /// `IsUsingDrawPriority() const`: true if draw priority is being respected while
    /// redrawing.
    pub fn is_using_draw_priority(&self) -> bool {
        self.use_draw_priority
    }

    /// `UseDrawPriority( bool aFlag )`.
    pub fn use_draw_priority(&mut self, flag: bool) {
        self.use_draw_priority = flag;
    }

    /// `ReverseDrawOrder( bool aFlag )`: only takes effect if `UseDrawPriority` is true.
    pub fn reverse_draw_order(&mut self, flag: bool) {
        self.reverse_draw_order = flag;
    }

    /// `MakeOverlay()`.
    pub fn make_overlay(&mut self) -> Result<Rc<RefCell<ViewOverlay>>, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::MakeOverlay
        p002("KIGFX::VIEW::MakeOverlay")
    }

    /// `InitPreview()`.
    pub fn init_preview(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::InitPreview
        p002("KIGFX::VIEW::InitPreview")
    }

    /// `ClearPreview()`.
    pub fn clear_preview(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::ClearPreview
        p002("KIGFX::VIEW::ClearPreview")
    }

    /// `AddToPreview( VIEW_ITEM* aItem, bool aTakeOwnership = true )`.
    pub fn add_to_preview(
        &mut self,
        item: Option<ViewItemId>,
        take_ownership: bool,
    ) -> Result<(), ViewError> {
        let _ = (item, take_ownership);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::AddToPreview
        p002("KIGFX::VIEW::AddToPreview")
    }

    /// `ShowPreview( bool aShow = true )`.
    pub fn show_preview(&mut self, show: bool) -> Result<(), ViewError> {
        let _ = show;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::ShowPreview
        p002("KIGFX::VIEW::ShowPreview")
    }

    /// `DataReference() const`: a new VIEW object that shares the same set of `VIEW_ITEM`s and
    /// layers.
    pub fn data_reference(&self, this: ViewId) -> Result<Box<View>, ViewError> {
        let _ = this;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::DataReference
        p002("KIGFX::VIEW::DataReference")
    }

    /// `unlinkItem( VIEW_ITEM* aItem )` (protected).
    pub fn unlink_item(&mut self, item: Option<&mut dyn ViewItem>) -> Result<(), ViewError> {
        let _ = item;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::unlinkItem
        p001("KIGFX::VIEW::unlinkItem")
    }

    /// `redrawRect( const BOX2I& aRect )` (protected).
    pub fn redraw_rect(&mut self, rect: &Box2I) -> Result<(), ViewError> {
        let _ = rect;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::redrawRect
        p001("KIGFX::VIEW::redrawRect")
    }

    /// `placeCachedGroup( VIEW_ITEM* aItem, int aLayer, const RETAINED_GROUP_ORDER* = nullptr )`
    /// (protected).
    pub fn place_cached_group(
        &mut self,
        item: &mut dyn ViewItem,
        layer: i32,
        order: Option<&RetainedGroupOrder>,
    ) -> Result<(), ViewError> {
        let _ = (item, layer, order);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::placeCachedGroup
        p001("KIGFX::VIEW::placeCachedGroup")
    }

    /// `cachedGroupLOD( VIEW_ITEM* aItem, int aLayer )` (protected).
    pub fn cached_group_lod(
        &mut self,
        item: &mut dyn ViewItem,
        layer: i32,
    ) -> Result<f64, ViewError> {
        let _ = (item, layer);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::cachedGroupLOD
        p001("KIGFX::VIEW::cachedGroupLOD")
    }

    /// `placeRetainedInOrder( const std::vector<LAYER_ITEM_PAIR>& aItems, bool aReplacing )`
    /// (protected).
    pub fn place_retained_in_order(
        &mut self,
        items: &[(Option<ViewItemId>, i32)],
        replacing: bool,
    ) -> Result<(), ViewError> {
        let _ = (items, replacing);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::placeRetainedInOrder
        p001("KIGFX::VIEW::placeRetainedInOrder")
    }

    /// `layerStateChanged( int aLayer )` (protected).
    pub fn layer_state_changed(&mut self, layer: i32) -> Result<(), ViewError> {
        let _ = layer;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::layerStateChanged
        p001("KIGFX::VIEW::layerStateChanged")
    }

    /// `noteLodRead( int aLayer ) const` (protected).
    pub fn note_lod_read(&self, layer: i32) -> Result<(), ViewError> {
        let _ = layer;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::noteLodRead
        p001("KIGFX::VIEW::noteLodRead")
    }

    /// `markTargetClean( int aTarget )` (protected) with the production `wxOnAssert`.
    pub fn mark_target_clean(&mut self, target: i32) -> Result<(), ViewError> {
        self.mark_target_clean_with(target, &mut deferred_assert)
    }

    /// `markTargetClean( int aTarget )` (protected): clear the target's dirty and edited flags,
    /// nothing after a failed `wxCHECK( aTarget < TARGETS_NUMBER, /* void */ )`.
    pub fn mark_target_clean_with(
        &mut self,
        target: i32,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), ViewError> {
        if target >= TARGETS_NUMBER {
            return on_assert(&ASSERT_MARK_TARGET_CLEAN);
        }
        let i = slot(target)?;
        if let (Some(dirty), Some(edited)) =
            (self.dirty_targets.get_mut(i), self.target_edited.get_mut(i))
        {
            *dirty = false;
            *edited = false;
        }
        Ok(())
    }

    /// `draw( VIEW_ITEM* aItem, int aLayer, bool aImmediate = false )` (protected).
    pub fn draw_layer(
        &mut self,
        item: &mut dyn ViewItem,
        layer: i32,
        immediate: bool,
    ) -> Result<(), ViewError> {
        let _ = (item, layer, immediate);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::draw
        p001("KIGFX::VIEW::draw")
    }

    /// `draw( VIEW_ITEM* aItem, bool aImmediate = false )` (protected).
    pub fn draw(&mut self, item: &mut dyn ViewItem, immediate: bool) -> Result<(), ViewError> {
        let _ = (item, immediate);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::draw
        p001("KIGFX::VIEW::draw")
    }

    /// `draw( VIEW_GROUP* aGroup, bool aImmediate = false )` (protected).
    pub fn draw_group(&mut self, group: &mut ViewGroup, immediate: bool) -> Result<(), ViewError> {
        let _ = (group, immediate);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::draw
        p001("KIGFX::VIEW::draw")
    }

    /// `clearGroupCache()` (protected).
    pub fn clear_group_cache(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::clearGroupCache
        p001("KIGFX::VIEW::clearGroupCache")
    }

    /// `invalidateItem( VIEW_ITEM* aItem, int aUpdateFlags )` (protected).
    pub fn invalidate_item(
        &mut self,
        item: &mut dyn ViewItem,
        update_flags: i32,
    ) -> Result<(), ViewError> {
        let _ = (item, update_flags);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::invalidateItem
        p001("KIGFX::VIEW::invalidateItem")
    }

    /// `recolorAllLayers( bool aReplace, const std::function<bool( int )>& aLayers = {} )`
    /// (protected); `None` is the empty function.
    pub fn recolor_all_layers(
        &mut self,
        replace: bool,
        layers: Option<&mut dyn FnMut(i32) -> bool>,
    ) -> Result<(), ViewError> {
        let _ = (replace, layers);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::recolorAllLayers
        p001("KIGFX::VIEW::recolorAllLayers")
    }

    /// `markDimExemption( const VIEW_ITEM* aItem, int aGroup )` (protected).
    pub fn mark_dim_exemption(&mut self, item: &dyn ViewItem, group: i32) -> Result<(), ViewError> {
        let _ = (item, group);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::markDimExemption
        p002("KIGFX::VIEW::markDimExemption")
    }

    /// `updateItemColor( VIEW_ITEM* aItem, int aLayer )` (protected).
    pub fn update_item_color(
        &mut self,
        item: &mut dyn ViewItem,
        layer: i32,
    ) -> Result<(), ViewError> {
        let _ = (item, layer);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::updateItemColor
        p002("KIGFX::VIEW::updateItemColor")
    }

    /// `recolorGroup( VIEW_ITEM* aItem, int aLayer, int aGroup )` (protected).
    pub fn recolor_group(
        &mut self,
        item: &mut dyn ViewItem,
        layer: i32,
        group: i32,
    ) -> Result<(), ViewError> {
        let _ = (item, layer, group);
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::recolorGroup
        p001("KIGFX::VIEW::recolorGroup")
    }

    /// `releaseReplacedGroup( VIEW_ITEM* aItem, int aLayer )` (protected).
    pub fn release_replaced_group(
        &mut self,
        item: Option<ViewItemId>,
        layer: i32,
    ) -> Result<(), ViewError> {
        let _ = (item, layer);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::releaseReplacedGroup
        p002("KIGFX::VIEW::releaseReplacedGroup")
    }

    /// `releaseReplacedGroups()` (protected).
    pub fn release_replaced_groups(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::releaseReplacedGroups
        p002("KIGFX::VIEW::releaseReplacedGroups")
    }

    /// `updateItemGeometry( VIEW_ITEM* aItem, int aLayer, bool aPlace = true )` (protected).
    pub fn update_item_geometry(
        &mut self,
        item: &mut dyn ViewItem,
        layer: i32,
        place: bool,
    ) -> Result<(), ViewError> {
        let _ = (item, layer, place);
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::updateItemGeometry
        p002("KIGFX::VIEW::updateItemGeometry")
    }

    /// `updateBbox( VIEW_ITEM* aItem )` (protected).
    pub fn update_bbox(&mut self, item: &mut dyn ViewItem) -> Result<(), ViewError> {
        let _ = item;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::updateBbox
        p002("KIGFX::VIEW::updateBbox")
    }

    /// `updateLayers( VIEW_ITEM* aItem )` (protected).
    pub fn update_layers(&mut self, item: &mut dyn ViewItem) -> Result<(), ViewError> {
        let _ = item;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::updateLayers
        p002("KIGFX::VIEW::updateLayers")
    }

    /// `areRequiredLayersEnabled( int aLayerId ) const` (protected).
    pub fn are_required_layers_enabled(&self, layer_id: i32) -> Result<bool, ViewError> {
        let _ = layer_id;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::areRequiredLayersEnabled
        p002("KIGFX::VIEW::areRequiredLayersEnabled")
    }

    /// `noteKeptLod( double aLod ) const` (protected).
    pub fn note_kept_lod(&self, lod: f64) -> Result<(), ViewError> {
        let _ = lod;
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::noteKeptLod
        p001("KIGFX::VIEW::noteKeptLod")
    }

    /// `rescaleKeptTargets()` (protected).
    pub fn rescale_kept_targets(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p001): KIGFX::VIEW::rescaleKeptTargets
        p001("KIGFX::VIEW::rescaleKeptTargets")
    }

    /// `clearPendingItems()` (protected).
    pub fn clear_pending_items(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW::clearPendingItems
        p002("KIGFX::VIEW::clearPendingItems")
    }
}
