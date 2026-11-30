# VIEW header port (include.view.application.ui.p001)

Location: `include/view/view.h`, `include/view/view_controls.h` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`; Rust `rust/kicad-view/src/view.rs`,
`view_controls.rs`; adapters `rust/kicad-view-ui-shim` and `port/oracle/shims/view_p001.cpp`.

## Oracle construction

Every header body runs on a `VIEW`, whose constructor is in `common/view/view.cpp`. The oracle now
compiles the pinned view.cpp, view_controls.cpp and common/trace_helpers.cpp unchanged into the
`view-reference` archive. That replaces the five fail-closed `VIEW` members
`port/oracle/reference/view_unreachable.cpp` defined for #126 (see
`port/findings/view-headers-port.md`) with the genuine ones; the file now defines nothing. view.cpp
links without any stub: its GAL and PAINTER calls are virtual, and its two wxLogTrace masks
(`traceGalGroups`, `traceRhi`) are the trace_helpers.cpp definitions. No ADVANCED_CFG read is in
view.cpp, view_controls.cpp or the header bodies.

The adapter subclasses `VIEW` to assign protected members (as `PCB_VIEW` and the other editor
views do), so each case states the members it depends on. The genuine `VIEW()` state is: 2048
layers, ids and rendering orders `0..2047`, visible, cached; `m_orderedLayers` 2047 down to 0;
`m_boundary` origin `(-1073741824, -1073741824)` size `(2147483647, 2147483647)`; scale 4, limits
0.2 and 50000; every target dirty and edited; `m_nextDrawPriority` 1 and one pending update (the
preview group added on layer 287). The Rust adapter rebuilds the part of it the header bodies read, because `VIEW()` is
deferred, and each reply's snapshot compares that projection (scalar members, requested layers,
visibility cache); the preview group, layer R-tree contents, item/pending lists, cached-flag
cache and LOD-read state are not rebuilt or compared, and no compared inline body reads them.
These are header-method comparisons on an explicit fixture, not a constructor comparison.

## ViewItemDataKey contract

#126 left `ViewItemDataKey` provisional and asked this unit to define its resolution, the
detached record's lifetime and the transfer between views. In the pinned view.cpp:

- `VIEW::Add` and `AddBatch` allocate a `VIEW_ITEM_DATA` only when the item has none, unlink the
  item from the view its record names (`previous->unlinkItem`), then re-point `m_view` at `this`.
- `unlinkItem` ignores an item whose record names another view, clears the record's
  `m_view`, its groups, pending index and update flags, and keeps the record.
- Only `VIEW::OnDestroy` (from `~VIEW_ITEM`) deletes the record. `~VIEW` removes only its
  preview group; a view's destruction never frees its items' records.

So the record is owned by the item, not by the view that created it: a record can outlive that
view, and one record moves between views. The contract for the units that port these bodies
(`common.view.application.ui.p001` and `p002`):

1. Ownership: the record moves into the item (`ViewItemBase` holds the record itself, the port of
   `VIEW_ITEM_DATA` defined with view.cpp), replacing the slot-and-generation key. No view storage
   holds it, so no stale key can exist.
2. Owner-aware resolution: the record's `m_view` is an `Option<ViewId>`; a view decides
   membership by comparing it with `View::this` (`HasItem`, `unlinkItem`'s guard, `Update`'s
   listing). The host resolves a `ViewId` to its view when `Add` must unlink from a previous one.
3. Detached lifetime: `unlinkItem` sets `m_view` to `None` and clears the groups, pending index
   and update flags; flags, draw priority, layers, bounding box and cached index stay.
4. Transfer: `Add` on view B of an item whose record names view A first runs A's `unlinkItem`
   for it, then sets `m_view` to B, the pending index to -1 and the new draw priority, reusing
   the record.
5. Destruction: `ViewItemBase::destroy` (`~VIEW_ITEM` -> `OnDestroy`) unlinks from the named view
   and drops the record.

Why the type does not change in this unit: no header body creates, resolves or transfers a
record (all of the above is in view.cpp), and changing `ViewItemBase`'s field now could not be
exercised by any compared body. `View::this` and `ViewId` are in place for the change.

## Results

Local diagnostic comparison (GCC 13.3, hosted `GLIBC_TUNABLES`, libm bound to glibc 2.39): 1782
public cases, 1121 compared exactly, 661 deferred, 0 failures; 75 controls refused identically;
import-free wasm32 replay exact. Deferred at the first view.cpp callee an inline body reaches:
`MarkStaticDirty` 427, `layerStateChanged` 154, `noteLodRead` 76, `VIEW()` 1
(`common.view.application.ui.p001`), `VC_SETTINGS::Reset` 3 (`common.view.application.ui.p002`).
#126's corpus is unchanged on the new oracle: 635 compared, 104 deferred, 0 failures; 58 controls.

## Status

Partial, no golden: `SetLayerVisible`, `SetLayerHasNegatives`, `SetLayerTarget`,
`MarkGeometryDirty`, the cached branch of `SetLayerDiff` and the probing branch of the two
visibility reads compare only up to their view.cpp callee; `VC_SETTINGS()` and the default
`VIEW_CONTROLS` constructor defer at `Reset`. When `common.view.application.ui.p001` ports
`MarkStaticDirty`, `layerStateChanged` and `noteLodRead` (and p002 `Reset`), these cases continue
with no change to the corpus. See `rust/kicad-view-ui-shim/AUDIT.md`.
