# Audit: include.view.application.thin.replacement.p001

Pinned KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`: `include/view/view_item.h`,
`view_group.h`, `view_overlay.h` and `view_rtree.h`. Rust: `rust/kicad-view` (portable,
`kicad_view`); adapters: `rust/kicad-view-shim` and `port/oracle/shims/view_headers_p001.cpp`.

## Shape

- `VIEW_ITEM` is split into `view_item::ViewItemBase` (the four members and the non-virtual
  accessors) and the object-safe `view_item::ViewItem` trait (the pure virtuals `GetClass`,
  `ViewBBox`, `ViewGetLayers`, and `ViewDraw` / `ViewGetLOD` with the header defaults as
  provided methods). Subclasses embed a `ViewItemBase` and implement the trait; views and groups
  hold `&dyn ViewItem`. Every virtual returns `Result` so that subclass bodies can defer or refuse.
- A non-owning `VIEW_ITEM*` is a `ViewItemId` (host-allocated identity), null is `None`.
  Containers (`VIEW_GROUP::m_groupItems`, `VIEW_RTREE`) store identities, never borrows.
- `VIEW_ITEM_DATA` stays with the view that created it (it is owned and deleted by `VIEW` only,
  a C++ friend); the item holds a `ViewItemDataKey` (slot and generation). The key is
  provisional: it does not identify its issuing view, nothing resolves it yet, and the `VIEW` and
  destructor units must define owner-aware resolution, the detached record's lifetime
  (`unlinkItem` keeps the record) and transfer on re-registration before consuming it.
  `ViewItemBase::set_view_priv_data` is the `VIEW` port's entry point.
- `KIGFX::VIEW` was the uninhabited placeholder `View`; `include.view.application.ui.p001` gave
  it its members (`kicad_view::view::View`). This adapter still passes a null `VIEW*`; that
  unit's corpus runs the default `ViewGetLOD`/`ViewDraw` with a non-null VIEW.
- `COLOR4D`'s four members are a layout-only `view_overlay::Color4D` (no `COLOR4D` body); the
  owner `include.gal.application.ui.p001` should adopt or replace it.
- `INSPECTABLE` (unit `include.application.ui.p008`) is not modelled.

## Evidence

Local diagnostic run: GCC 13.3 oracle (extracted Ubuntu g++-13 13.3.0-6ubuntu2~24.04.1, hosted
`GLIBC_TUNABLES`, libm bound to the locked glibc 2.39; no libm call is reachable from these
bodies), 739 public cases: 635 compared exactly, 104 deferred, 0 failures; 56 controls refused
identically, plus 2 (`control-group-step-unknown`, `control-overlay-color-length`) that C++
refuses at the malformed step while Rust defers first at the group or overlay constructor,
checked explicitly against that expected deferral and kept for direct comparison once the
constructors land; every case and control replayed
exactly in import-free wasm32.

| Upstream symbol | Rust | Observable result checked | Gap |
| --- | --- | --- | --- |
| `VIEW_ITEM( bool = false, bool = false )` | `ViewItemBase::{default, new_sch, new}` | 0, 1 and 2 arguments: both flags, null private data, `0.0` transparency (`item-*`) | none |
| `IsSCH_ITEM`, `IsBOARD_ITEM` | `is_sch_item`, `is_board_item` | every argument form | none |
| `viewPrivData` | `view_priv_data` | null on every constructed item | non-null needs `VIEW::Add` (VIEW unit) |
| `SetForcedTransparency`, `GetForcedTransparency` | `set_forced_transparency`, `forced_transparency` | bit for bit: signed zeros, subnormals, infinities, quiet and signalling NaNs with payloads, random bits | none |
| `ViewGetLOD` (default) | `ViewItem::view_get_lod` | `LOD_SHOW` bits through the base, every layer class, null VIEW | non-null VIEW not constructible |
| `ViewDraw` (default) | `ViewItem::view_draw` | completes, null VIEW | non-null VIEW not constructible |
| `LOD_HIDE`, `LOD_SHOW`, `VIEW_UPDATE_FLAGS`, `VIEW_VISIBILITY_FLAGS` | constants | values (`constants-00000`) | none |
| `VIEW_RTREE::Insert` | `ViewRtree::insert` | Query hit order afterwards; normalised and negative boxes, zero sizes, sizes wrapping `int`, null and repeated items | see the R-tree domain below |
| `VIEW_RTREE::Remove` | `ViewRtree::remove` | stored box, no box (`INT_MIN`/`INT_MAX` fallback), wrong box (fallback), absent items, null | as above |
| `VIEW_RTREE::Query` | `ViewRtree::query` | full hit sequence, visitor stop after 1..13 hits, `SetMaximum()` box, a box equal to it only after `Normalize`, one unit short of it, default box | other `Visitor` types (template) |
| `VIEW_RTREE::RemoveAll`, `IsEmpty` | `remove_all`, `is_empty` | state after every mutation kind | none |
| `VIEW_RTREE::BulkLoad` | `ViewRtree::bulk_load` | empty, 1 to 4096 entries, then mutation of the packed tree | none |
| `VIEW_GROUP::SetLayer` | `ViewGroup::set_layer` | oracle runs it (observed through `ViewGetLayers`); Rust defers at the constructor (45 cases) | constructor in `common.view.application.ui.p002` |
| `VIEW_OVERLAY::GetStrokeColor`, `GetFillColor` | `get_stroke_color`, `get_fill_color` | oracle runs them (default and set colours); Rust defers at the constructor (59 cases) | constructor in `common.view.application.ui.p002` |

The replayed R-tree programs reach every mutation branch of the accepted `DYNAMIC_RTREE` port
(`tests/corpus.rs`): leaf splits 1205, internal splits 59, forced reinserts 1911, non-root
reinserts 1749, root splits 176, root condensations 15, leaf orphans 441, internal orphans 18,
empty child frees 42, fallback removals 5259.

## Typed deferrals

Every body defined in `common/view/view_item.cpp`, `view_group.cpp` and `view_overlay.cpp`
returns `ViewError::Unported { unit: "common.view.application.ui.p002" }`, tagged
`// UNPORTED(common.view.application.ui.p002)`: `~VIEW_ITEM` (`ViewItemBase::destroy`),
`VIEW_ITEM::lodScaleForThreshold`; `VIEW_GROUP`'s constructor, `GetSize`, `Add`, `Remove`,
`Clear`, `GetItem`, `FreeItems`, `updateDrawList`, `GetClass`, `ViewBBox`, `ViewDraw`,
`ViewGetLayers`; `VIEW_OVERLAY`'s constructor, `Clear`, both `Line`, `Segment`, `Circle`, `Arc`,
`Rectangle`, `Cross`, `Polygon( deque )`, `Polygon( array, count )`, `Polyline`, `BitmapText`,
`SetIsFill`, `SetIsStroke`, `SetFillColor`, `SetStrokeColor`, `SetGlyphSize`, `SetLineWidth`,
`GetClass`, `ViewBBox`, `ViewDraw`, `ViewGetLayers`. Not declared: `Polygon( const
SHAPE_POLY_SET& )` (its type belongs to `libs.kimath.include.geometry.application.ui.p005`, not
ported) and the `COMMAND` structures (only declared in the header).

No accepted Rust names this unit in a deferral (`git grep include.view.application.thin.replacement`
finds only generated extractor data), so there were no callers to wire: 0 before, 0 after.

## Domain and refusals

- Undefined and refused: `GetRight()`/`GetBottom()` where `ecoord_type( coord ) + size` leaves
  `int64_t`, and `BOX2::operator==`'s `Normalize` negating `INT64_MIN` (reached by every
  Query). Both adapters refuse at that step with `undefined view operation`; the generator's
  exact replay keeps such programs out of the public corpus (12 controls).
- Defined and compared: `KiCheckedCast<int64_t, int>` on Linux (generic, `int64_t` is `long`)
  narrows modulo 2^32, so sizes beyond `int` wrap `GetRight()`.
- Not guarded by the C++ adapter, as in the accepted `dynamic_rtree` unit: `DYNAMIC_RTREE`'s own
  `int64_t` area and overlap arithmetic. Trees that exceed one leaf keep corners within
  `+-2^27` (no such operation can overflow); single-leaf trees use the full range. The Rust port
  checks every such operation and the corpus test asserts no public case is refused.
- `BulkLoad`'s floating conversions are always defined here (every entry has `min <= max`).
- Host budgets: 65536 entries and nodes per tree; programs hold at most 4096.
- The oracle never destroys a `VIEW_ITEM`. `VIEW::OnDestroy`, `IsHiddenOnOverlay`,
  `IsShownAtScale`, `SortLayers` and `noteLodRead` failed closed in
  `port/oracle/reference/view_unreachable.cpp` until `include.view.application.ui.p001` compiled
  the pinned view.cpp into the archive; they are genuine now, and this corpus compares unchanged
  (`port/findings/view-ui-port.md`).
