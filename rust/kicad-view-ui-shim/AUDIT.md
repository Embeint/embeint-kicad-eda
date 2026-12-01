# Audit: include.view.application.ui.p001

Pinned KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`: `include/view/view.h` (1207 lines) and
`include/view/view_controls.h` (398 lines). Rust: `rust/kicad-view/src/view.rs` and
`view_controls.rs` (portable, `kicad_view`); adapters: `rust/kicad-view-ui-shim` and
`port/oracle/shims/view_p001.cpp`.

## Shape

- `VIEW` is `view::View`: every member the header declares, in declaration order, as public
  fields (they are protected in C++, written directly by subclasses such as `PCB_VIEW`). The
  `mutable` members are `Cell`/`RefCell`, so the `const` members keep `&self`. `GAL*`,
  `PAINTER*` and `VIEW_ITEM*` are host identities (`GalId`, `PainterId`, `ViewItemId`);
  `VIEW_LAYER*` into `m_layers` is the layer's key; `m_keptScaleUse` an index into
  `m_scaleUse`; `View::this` (`ViewId`) is the view's own identity, which view.cpp compares with
  `VIEW_ITEM_DATA::m_view`.
- `VIEW_LAYER` is `view::ViewLayer` (`operator<` as `lt`), `SCALE_USE` is `view::ScaleUse`
  (its member defaults as `Default`), `compareRenderingOrder` the free
  `view::compare_rendering_order`.
- `VC_SETTINGS` is `view_controls::VcSettings` (all public members). `VIEW_CONTROLS` is split
  like `VIEW_ITEM`: `ViewControlsBase` (the protected members and the non-virtual accessors that
  read them) and the object-safe `ViewControls` trait (pure virtuals required, inline virtuals
  provided); `GetCursorPosition()` (non-virtual, calls the virtual overload) and
  `ApplySettings` are on `dyn ViewControls`, so no implementation can replace them.
- Minimum co-ports, recorded for their owners: `RenderTarget` (`gal/definitions.h`, unit
  `include.gal.application.pure.p001`; values `0..=7`, the enumeration's range) and
  `MouseDragAction` (`mouse_drag_action.h`, unit `include.application.pure.p004`). `BaseSet`
  (`base_set.h`) is now the owner's port, `kicad_include_base::base_set::BaseSet` (unit
  `include.application.pure.p001`), re-exported by `kicad_view::view`.
  `RETAINED_GROUP_ORDER` is the uninhabited `RetainedGroupOrder` (only passed through a deferred
  member).
- These headers read no colour, so #126's minimal `view_overlay::Color4D` stays as it is for
  `include.gal.application.ui.p001` to replace with `kicad_gal::Color4D`.
- Default arguments of ported bodies are constants (`DEFAULT_LAYER_VISIBLE`,
  `DEFAULT_LAYER_DIFF`, `DEFAULT_LAYER_NEGATIVES`, `DEFAULT_LAYER_DISPLAY_ONLY`,
  `DEFAULT_FORCED_POSITION`); cases call the C++ overloads with the argument omitted.

## Assertions

`wxCHECK( aTarget < TARGETS_NUMBER, rv )` (view.h:720 `IsTargetDirty`, :731 `MarkTargetDirty`,
:972 `markTargetClean`) and `wxASSERT_MSG( aMaximum > aMinimum, ... )` (:349 `SetScaleLimits`)
call the host `OnAssert` with the exact `wxOnAssert` arguments; the oracle records them (file
suffix checked) and the reply lists each with its step index. The wxCHECK condition arrives
stringized twice (`"\"aTarget < TARGETS_NUMBER\""`), the wxASSERT_MSG condition once. A failed
check then returns (`false` / nothing); a failed assert continues. Production callers use
`deferred_assert` (`UNPORTED(include.view.application.ui.p001): wxOnAssert`).

## Oracle construction

The pinned `common/view/view.cpp`, `view_controls.cpp` and `common/trace_helpers.cpp` are
compiled unchanged into `view-reference` (with view_item.cpp, view_group.cpp and
view_overlay.cpp from #126). view.cpp's GAL and PAINTER calls are virtual, so the archive links
with no stub; the five fail-closed VIEW members #126 defined are genuine now. The adapter builds
a genuine `VIEW()` (a `PROBE_VIEW` subclass), applies the request's protected-member
assignments, runs the steps through the subclass (virtual members through `VIEW*`) and reports
a snapshot of every scalar member, the requested layers and the visibility cache. `VIEW()`
itself is deferred in Rust, so the Rust adapter rebuilds the header-observable part of its state
(`view_fixture`), and the snapshot of every case, including the untouched-state baseline
`view-baseline-00000`, compares that projection with the genuine view: the scalar members, the
requested layers and the visibility cache. It is not a constructor comparison and not a full
member-by-member equality: the fixture has no preview group (`preview: None`, where `VIEW()`
creates one), every layer R-tree is empty (the genuine preview layer's tree is occupied), and the
snapshot does not serialise the item and pending lists, the cached-flag cache, `scale_use`,
`kept_scale_use`, `defer_retained_placement`, `pending_list_incomplete` or the LOD-read state. No
compared inline body reads that omitted state; the out-of-line bodies that would are deferred, and
the `construct` case itself stays deferred. The cases are header-method comparisons on an
explicit fixture. The stand-in GAL/PAINTER pointers
point into a char array and are never dereferenced; `m_gal` is reset before `~VIEW` (which
reaches `markSceneEdited`). Controls run on a `VIEW_CONTROLS` subclass implementing only the
pure virtuals (`GetCursorPosition( bool )` returns `+1`/`-1` in x for the flag it receives).

## Evidence

Local diagnostic run: GCC 13.3 oracle (extracted Ubuntu g++-13 13.3.0-6ubuntu2~24.04.1, hosted
`GLIBC_TUNABLES`, libm bound to glibc 2.39; no libm call is reachable), 1782 public cases: 1121
compared exactly, 661 deferred, 0 failures; 75 controls refused identically (3 of them after the
Rust deferral that precedes the refusal, checked against that deferral); every case and control
replayed exactly in import-free wasm32; `cargo +1.85 check --workspace --all-targets` clean.

| Upstream symbol | Rust | Observable result checked | Gap |
| --- | --- | --- | --- |
| `VIEW_MAX_LAYERS`, `TOP_LAYER_MODIFIER`, `MAX_LAYERS_FOR_VIEW`, `RENDER_TARGET`, `SCALE_USE` defaults | constants, `ScaleUse::default` | values and bits (`constants-00000`) | none |
| `VIEW()` | `View::new` (deferred) | oracle snapshot recorded (`construct-00000`); fixture checked by every `view` case | constructor in p001 |
| `GetGAL`, `SetPainter`, `GetPainter` | `get_gal`, `set_painter`, `get_painter` | null and stand-in identities (`view-pointers-*`, programs) | none |
| `IsMirroredX`, `IsMirroredY`, `GetCenter`, `GetBoundary` | same names | assigned and default members, special doubles | none |
| `GetScale` | `get_scale` | value bits and `m_scaleRead` | none |
| `SetBoundary( BOX2D )`, `SetBoundary( BOX2I )` | `set_boundary_d`, `set_boundary_i` | bits after both; BOX2I sizes wrapping `GetRight()`, negative sizes, `INT_MIN`/`INT_MAX` corners | none |
| `SetScaleLimits` | `set_scale_limits_with` | both members, assertion for `<=` and NaN | none |
| `SetLayerVisible`, `SetLayerHasNegatives` | `*_with` | absent layer, unchanged value, default argument; a change marks the target (wxCHECK for targets 4..7) then defers at `layerStateChanged` | continuation in p001 |
| `SetLayerDiff` | `set_layer_diff_with` | change on non-cached layers (compares, with the wxCHECK for targets 4..7); cached change defers at `MarkStaticDirty` | continuation in p001 |
| `SetLayerDisplayOnly` | `set_layer_display_only` | every case | none |
| `SetLayerTarget` | `set_layer_target_with` | unchanged target; a change marks both targets, clears `m_cameraDirtyOnly`, then defers at `MarkStaticDirty` | continuation in p001 |
| `IsLayerVisible`, `IsLayerVisibleCached` | same names | probe `-1`/negative (compare), absent layers, cache bits; probe `>= 0` defers at `noteLodRead` | `noteLodRead` in p001 |
| `IsDirty`, `IsTargetDirty`, `MarkTargetDirty`, `markTargetClean` | same names | all 16 flag masks, targets 0..7 and beyond (wxCHECK) | none |
| `MarkDirty`, `MarkViewportDirty`, `MarkClean`, `IsCameraDirtyOnly` | same names | all masks x camera flag | none |
| `MarkGeometryDirty` | `mark_geometry_dirty` | defers at `MarkStaticDirty` after clearing `m_cameraDirtyOnly` | continuation in p001 |
| `IsCached`, `HasPendingItemUpdates`, `IsUsingDrawPriority`, `UseDrawPriority`, `ReverseDrawOrder` | same names | present/absent layers, every target, flags | none |
| `compareRenderingOrder`, `VIEW_LAYER::operator<` | `compare_rendering_order`, `ViewLayer::lt` | `INT_MIN`/`INT_MAX` orders and ids, equal layers | none |
| `VIEW_ITEM::ViewGetLOD`, `ViewDraw` defaults with a non-null VIEW | `ViewItem` provided methods | `view-item-defaults-00000`, programs | none |
| `VC_SETTINGS()` | `VcSettings::new` (deferred at `Reset`) | oracle values recorded (`vc-settings-00000`) | `Reset` in p002 |
| `VIEW_CONTROLS( VIEW* )` | `ViewControlsBase::new` (defers at `VC_SETTINGS()`), `with_settings` | `m_view`, `m_cursorWarped` and every setting after assignment (`controls-*`) | `Reset` in p002 |
| `SetGrabMouse`, `SetAutoPan`, `EnableAutoPan`, `SetAutoPanSpeed`, `SetAutoPanAcceleration`, `SetAutoPanMargin`, `CaptureCursor`, `ForceCursorPosition` (both forms), `LoadSettings` | `ViewControls` provided methods | float bits incl. NaN payloads, the default position | none |
| `GetCursorPosition()` | `dyn ViewControls::get_cursor_position` | the flag passed to the virtual overload | none |
| `EnableCursorWarping`, `IsCursorWarpingEnabled`, `GetSettings` | `ViewControlsBase` | full settings | none |
| `~VIEW_CONTROLS` | drop | `destroy` step | none (empty body) |

Deferred cases by first deferral: `MarkStaticDirty` 427, `layerStateChanged` 154,
`noteLodRead` 76, `VIEW()` 1 (all `common.view.application.ui.p001`); `VC_SETTINGS::Reset` 3
(`common.view.application.ui.p002`).

## Typed deferrals

Every member declared in view.h or view_controls.h whose body is in `common/view/view.cpp` or
`view_controls.cpp` returns `ViewError::Unported` tagged with its owner from the extractor
records. `common.view.application.ui.p001`: `VIEW()`, `~VIEW`, `OnDestroy`, `Add`, `AddBatch`,
`Remove`, both `Query`, `SetRequired`, `CopySettings`, `SetGAL`, `SetViewport`, `GetViewport`,
`SetMirror`, `SetScale`, `IsShownAtScale`, both `SetCenter`, both `ToWorld`, both `ToScreen`,
`GetScreenPixelSize`, `Clear`, `SetLayerOrder`, `GetLayerOrder`, `SortOrderedLayers`,
`SortLayers`, `ReorderLayerData`, `UpdateLayerColor`, `UpdateAllLayersColor`,
`UpdateAllLayersColorAndVisibility`, `UpdateLayersColor`, `SetTopLayer`, `EnableTopLayer`,
`GetTopLayer`, `ClearTopLayers`, `UpdateAllLayersOrder`, `ClearTargets`, `Redraw`,
`markSceneEdited`, `MarkStaticDirty`, `SyncRetainedScene`, `unlinkItem`, `redrawRect`,
`placeCachedGroup`, `cachedGroupLOD`, `placeRetainedInOrder`, `layerStateChanged`,
`noteLodRead`, the three `draw`, `clearGroupCache`, `invalidateItem`, `recolorAllLayers`,
`recolorGroup`, `noteKeptLod`, `rescaleKeptTargets`. `common.view.application.ui.p002`:
`SetVisible`, `Hide`, `IsVisible`, `IsHiddenOnOverlay`, `HasItem`, `RepaintLayers`, both
`Update`, `SyncLayerVisibilityCache`, `RecacheAllItems`, `UpdateItems`, `UpdateAllItems`, both
`UpdateAllItemsConditionally`, `MakeOverlay`, `InitPreview`, `ClearPreview`, `AddToPreview`,
`ShowPreview`, `DataReference`, `markDimExemption`, `updateItemColor`, `releaseReplacedGroup`,
`releaseReplacedGroups`, `updateItemGeometry`, `updateBbox`, `updateLayers`,
`areRequiredLayersEnabled`, `clearPendingItems`, `VC_SETTINGS::Reset` (and so `VC_SETTINGS()`),
`VIEW_CONTROLS::ShowCursor`, `IsCursorShown`, `Reset`, `ApplySettings`. The function objects
`CLEAR_LAYER_CACHE_VISITOR`, `RECACHE_ITEM_VISITOR` and `DRAW_ITEM_VISITOR` are only declared
here.

## Callers wired

Accepted Rust naming this unit: #126's placeholder `View` (`rust/kicad-view/src/lib.rs`), used
as `Option<&View>` by `ViewItem::view_draw`/`view_get_lod`, `ViewGroup::new`/`view_draw`,
`ViewOverlay::view_draw` and `lod_scale_for_threshold`. It is now `view::View`; signatures are
unchanged. Before: 739 cases, 635 compared, 104 deferred, 0 failures, 58 controls (null VIEW
only). After, on the new oracle: identical counts and replies, plus the continuation
`view-item-defaults-00000` in this corpus (the default `ViewGetLOD`/`ViewDraw` with a non-null
VIEW, 36 calls, compared). The group and overlay constructors and `lodScaleForThreshold` remain
deferred to `common.view.application.ui.p002`.

## Domain and refusals

Refused with `undefined view operation` (each reaches the undefined evaluation in C++):
`IsTargetDirty`/`MarkTargetDirty`/`markTargetClean` with a negative target (passes the check,
indexes before the array); `IsLayerVisibleCached` outside `[0, 2048)` (the `NDEBUG` bitset read
past its blocks, after `noteLodRead` returned early); a `RENDER_TARGET` outside `0..7`;
`SetBoundary( BOX2I )` whose `GetRight()`/`GetBottom()` sum leaves `int64_t`; any step that
reaches `m_gal->HasRetainedScene()` or `m_gal->MarkStaticDirty()` with the stand-in GAL set
(`layerStateChanged`, `MarkStaticDirty`); `IsLayerVisible(Cached)` of a layer in range with
`m_lodProbeLayer >= VIEW_MAX_LAYERS` (`noteLodRead` indexes past its flags). A probe beyond the
range with a layer outside it is defined (the early return) and compared up to the deferral.
