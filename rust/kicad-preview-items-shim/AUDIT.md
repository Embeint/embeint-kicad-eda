# Audit: include.preview_items.application.ui.p001

Pinned KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`. Rust: `rust/kicad-preview-items`.
Oracle adapter: `port/oracle/shims/preview_items_p001.cpp` (every header included unchanged, so
every inline body compiles against the pinned tree; no reference source or archive of its own).
Background and the oracle block: `port/findings/preview-items-header-port.md`.

Status: **partial**, no golden. The corpus has no deferred case; the unit is partial because the
`EDA_ITEM`-derived inline bodies cannot be compared (no `EDA_ITEM` can be constructed in the
shared oracle).

## Evidence table

| Upstream symbol | Implemented | Checked against the oracle | Remaining gap |
| --- | --- | --- | --- |
| `MULTISTEP_GEOM_MANAGER::AddPoint` | `m_lastPoint` write, `acceptPoint`, the `aLockIn && ( accepted \|\| rejectRegresses() )` short circuit, `performStep`, `setGeometryChanged` | yes: call order and observed state per step, locked/unlocked, accepted/rejected, default and overridden `rejectRegresses` | none |
| `MULTISTEP_GEOM_MANAGER::RemoveLastPoint` | `performStep( false )`, `acceptPoint( GetLastPoint() )` with its reply ignored, `setGeometryChanged` | yes (at step 0, at the maximum, repeated) | none |
| `IsReset`, `IsComplete`, `GetLastPoint`, `HasGeometryChanged`, `ClearGeometryChanged`, `setGeometryChanged`, `getStep` | every body | yes, as program steps and after every step | none |
| `MULTISTEP_GEOM_MANAGER::Reset` (virtual) | header body, called through the trait (base pointer in C++) | yes | none |
| `rejectRegresses` (virtual, default `true`) | trait default | yes (`reject_regresses: null` runs the header body) | none |
| `performStep` | `m_step` written before `getMaxStep()`, `std::clamp` | yes; a negative maximum reached is a control | `INT_MAX` overflow unreachable within the step limit, refused in Rust |
| in-class initialisers, virtual destructor | `MultistepState::new`, trait object drop | yes (`initial`, `destroy`) | none |
| `GEOM_SHAPE` | `GeomShape` (every `int`) | yes (every enumerator, neighbours, limits, random) | none |
| `SELECTION_AREA::SelectionLayer` | `SELECTION_LAYER` | yes (constants) | none |
| co-ported `LAYER_SELECT_OVERLAY`, `LAYER_GP_OVERLAY`, `PT_NONE` | `coports` | yes (constants) | owners port them |
| `GetClass` of the eleven item classes | `class_name` literals | **no** (oracle block) | compare when an `EDA_ITEM` can be built |
| `ARC/BEZIER/ELLIPSE/TWO_POINT_ASSISTANT::ViewGetLayers`, `SetUnits` | `assistant_layers`, setters | **no** (oracle block); layer values compared | as above |
| `RULER_ITEM::SetColor`, `SetShowTicks`, `SetShowEndArrowHead`, `SwitchUnits`, `UpdateDir`, member initialisers | setters, `from_members` | **no** (oracle block) | as above |
| `SELECTION_AREA` setters, getters, `SetPoly`/`GetPoly` | every body (`SetPoly` via the accepted `SHAPE_LINE_CHAIN` copy assignment) | **no** (oracle block) | `SetPoly( GetPoly() )` aliasing is a harness limit |
| `SIMPLE_OVERLAY_ITEM` setters, default `drawPreviewShape` | every body | **no** (oracle block) | as above |
| `CONSTRUCTION_GEOM::SetColor`, `SetPersistentColor`, `DimensionBrackets`, `HasDimensionBrackets`, `SetSnapLine`, `ClearSnapLine` | every body | **no** (oracle block) | as above |
| `SNAP_INDICATOR::SetSnapTypes`, `GetSnapTypes`, `m_snapTypes` initialiser | every body | **no** (oracle block); `PT_NONE` compared | as above |
| `ANGLE_ITEM::SetEditPoints` | `Weak` assignment | **no** (oracle block) | as above |
| `MIRROR_AXIS_ITEM` constructor, `ViewBBox`, `drawPreviewShape` | constructor defers at `SIMPLE_OVERLAY_ITEM()`; `ViewBBox` with `int` subtraction and both normalisations; draw checks the null `VIEW*`/`GAL*`, then `VIEW::ToWorld` (deferred), `SetLineWidth`, `DrawLine` | **no** (oracle block) | draw continues when `common.view.application.ui.p001` ports `ToWorld` |

## Deferrals (`Unported`)

- `common.preview_items.application.ui.p001`: `ANCHOR_DEBUG` (constructor, `Clone`,
  `ViewGetLayers`, `ViewBBox`, `ViewDraw`, `ClearAnchors`, `AddAnchor`, `SetNearest`), `ANGLE_ITEM`
  (constructor, `ViewBBox`, `drawPreviewShape`), `ARC_ASSISTANT`, `BEZIER_ASSISTANT`,
  `ELLIPSE_ASSISTANT` (constructors, `ViewBBox`, `ViewDraw`), `CONSTRUCTION_GEOM` (constructor,
  `DimensionBracketSegments`, `ViewBBox`, `ViewDraw`, `ViewGetLayers`, `AddDrawable`,
  `SetSnapGuides`, `SetDimensionBrackets`, `ClearDrawables`).
- `common.preview_items.application.ui.p002`: `SIMPLE_OVERLAY_ITEM` (constructor,
  `ViewGetLayers`, `ViewDraw`), `SELECTION_AREA` (constructor, `ViewBBox`, `ViewDraw`), `RULER_ITEM`
  (constructor, `ViewBBox`, `ViewGetLayers`, `ViewDraw`, `GetDimensionStrings`), `SNAP_INDICATOR`
  (both constructors, `Clone`, `ViewBBox`, `ViewDraw`), `TWO_POINT_ASSISTANT` (constructor,
  `ViewBBox`, `ViewDraw`).
- `common.application.ui.p013`: `EDA_ITEM::ViewBBox` (inherited by `SIMPLE_OVERLAY_ITEM`).
- `include.application.ui.p010`: `ORIGIN_VIEWITEM::ViewGetLayers` (inherited by `SNAP_INDICATOR`).
- `common.view.application.ui.p001` (through `kicad-view`): `VIEW::ToWorld` on `MIRROR_AXIS_ITEM`'s
  draw path.

No accepted deferral or co-port named this unit before this change (`git grep` found only
extractor evidence), so no caller needed rerunning.

## Controls

61 controls (`port/oracle/fixtures/preview-items-controls.jsonl`), each refused identically by
both programs: 31 programs whose step reaches `std::clamp` with a negative `getMaxStep()`
(classified by `generate_cases.py` from the request alone), 30 malformed requests (field types and
ranges, unknown operations and steps, step and reply limits, reply count mismatches, a malformed
step after an undefined one).

## Harness limits

- `SELECTION_AREA::SetPoly( GetPoly() )` cannot be written in Rust (borrow rules).
- The items keep borrowed references to their manager and scale (`&'a M`, `&'a S`) where C++ keeps
  `const&` members.
