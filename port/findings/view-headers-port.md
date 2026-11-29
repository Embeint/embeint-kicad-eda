# View header port (include.view.application.thin.replacement.p001)

Location: `include/view/view_item.h`, `view_group.h`, `view_overlay.h`, `view_rtree.h` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`; Rust `rust/kicad-view`, adapters
`rust/kicad-view-shim` and `port/oracle/shims/view_headers_p001.cpp`.

## Oracle construction

`VIEW_ITEM`'s key function is its out-of-line destructor, so its vtable is emitted by
`common/view/view_item.cpp`; `VIEW_GROUP` and `VIEW_OVERLAY` construct only through
`view_group.cpp` and `view_overlay.cpp`. The oracle now compiles those three pinned sources
unmodified (`view-reference` archive). They refer to five `VIEW` members that live in
`common/view/view.cpp` with the whole view: `OnDestroy` (from `~VIEW_ITEM`) and
`IsHiddenOnOverlay`, `IsShownAtScale`, `SortLayers`, `noteLodRead` (from
`VIEW_GROUP::ViewDraw`). Following `geometry_unreachable_config.cpp`, they are defined to fail
closed (`port/oracle/reference/view_unreachable.cpp`); the adapter never destroys an item, group
or overlay and never draws, so none is reached. Evidence: every one of the 739 cases and 58
controls completes on the oracle; an abort would be a harness failure.

## Results

Local diagnostic comparison (GCC 13.3, hosted `GLIBC_TUNABLES`, libm bound to the locked glibc
2.39): 739 public cases, 635 compared exactly, 104 deferred (every `group` and `overlay` case, at
the constructors owned by `common.view.application.ui.p002`), 0 failures; 56 controls refused
identically, plus 2 (`control-group-step-unknown`, `control-overlay-color-length`) that C++
refuses at the malformed step while Rust defers first at the constructor, checked explicitly
against that expected deferral; import-free wasm32 replay exact.

The genuine oracle values the deferred cases already record: `VIEW_GROUP( nullptr )` draws on
layer 287 (`LAYER_SELECT_OVERLAY`), `VIEW_OVERLAY()` starts with stroke and fill `COLOR4D()`
(0, 0, 0, 1). When `common.view.application.ui.p002` ports the constructors these cases compare
with no change to the corpus.

## Status

Partial, no golden: `SetLayer`, `GetStrokeColor` and `GetFillColor` are ported but compared only
up to the Rust constructor deferral. See `rust/kicad-view-shim/AUDIT.md` for the evidence table,
every deferral and the R-tree domain.
