# Audit: include.preview_items.application.pure.p001

Pinned KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`. All ten raw Git
headers and all 40 recorded USRs were read. Portable implementation:
`rust/kicad-preview-items/src/{arc,bezier,ellipse,polygon,two_point}_geom_manager.rs`.
Native adapter: `port/oracle/shims/preview_items_pure_p001.cpp`.

Status is partial. Genuine local C++ comparisons, native Rust and import-free
wasm replay pass. Eight actual source-owner transitions still defer; hosted
target-runtime qualification and independent review remain pending. No golden
or target qualification is claimed.

## All owned bodies

The counts in the first column total 40. Each listed name is a distinct recorded
body, rather than an out-of-line declaration in the same source range.

| Count / owner | Exact bodies | Implemented semantics and observations | Gap |
| --- | --- | --- | --- |
| 1 ARC | `ARC_GEOM_MANAGER()` | Empty body, genuine base and all member initialization; vectors/array zero, angles zero, clockwise true, radius zero, mode center, flags false, accepted `ArcSolution` defaults. Constructor requests are separate from state fixtures. | Exact local native comparison; target gate pending |
| 1 ARC | `getMaxStep` | Seeded tangent returns SECOND_POINT (1), all other states COMPLETE (3). | Exact local native comparison; target gate pending |
| 1 ARC | `GetStep` | `IsComplete` shortcut returns COMPLETE before the unscoped enum cast. Otherwise preserve representable enum values 0..3; refuse only undefined casts. | Exact local native comparison; target gate pending |
| 1 ARC | `GetMode` | Preserve every scoped `ARC_DRAW_MODE` i32, including unnamed/extreme values. | Exact local native comparison; target gate pending |
| 1 ARC | `HasTangentSeed` | Exact mode==TANGENT and seed conjunction; seed in another mode has no effect. | Exact local native comparison; target gate pending |
| 1 ARC | `HasPreview` | `!IsReset() || HasTangentSeed()`; seed can give preview at step zero. | Exact local native comparison; target gate pending |
| 1 ARC | `SetAngleSnap` | Boolean assignment only, no step/geometry-changed mutation. | Exact local native comparison; target gate pending |
| 1 ARC | `UsesExactEndpoints` | Every mode except center, including unnamed values. | Exact local native comparison; target gate pending |
| 1 ARC | `GetSolution` | Borrow the actual accepted ArcSolution member; observe valid flag, all integer points and exact IEEE center/radius bits, including non-finites. No construction helper substitution. | Exact local native comparison; target gate pending |
| 1 ARC | `GetPointIndex` | Raw step + 1 only for seeded tangent, checked signed arithmetic. | Exact local native comparison; target gate pending |
| 1 ARC | `GetPoint` | Borrow actual array element 0..2. Negative/oversized indices are UB controls. | Exact local native comparison; target gate pending |
| 1 ARC | `GetTangentDirection` | Borrow actual VECTOR2D member; exact bits retained. | Exact local native comparison; target gate pending |
| 1 ARC | `UsesDirectionClick` | START_DIR_END or unseeded TANGENT, in source short-circuit order. | Exact local native comparison; target gate pending |
| 1 ARC | `rejectRegresses` | True only for center mode. Native calls the actual private virtual through explicit member-pointer access. | Exact local native comparison; target gate pending |
| 1 BEZIER | `BEZIER_GEOM_MANAGER()` | Empty body plus genuine base/vector default constructors. | Exact local native comparison; target gate pending |
| 1 BEZIER | `getMaxStep` | COMPLETE=4. | Exact local native comparison; target gate pending |
| 1 BEZIER | `GetStep` | Raw step cast to unscoped BEZIER_STEPS; representable 0..7 remain defined, including unnamed 5..7. | Exact local native comparison; target gate pending |
| 1 ELLIPSE | `ELLIPSE_GEOM_MANAGER()` | Empty body, base/vector defaults, radii 1, rotation/start zero and end 360 degrees. | Exact local native comparison; target gate pending |
| 1 ELLIPSE | `getMaxStep` | COMPLETE=4. | Exact local native comparison; target gate pending |
| 1 ELLIPSE | `GetStep` | Raw step cast, preserving unscoped representable 0..7; no complete shortcut. | Exact local native comparison; target gate pending |
| 4 ELLIPSE | `GetStartAngle`, `GetEndAngle`, `GetBboxCorner1`, `GetBboxCorner2` | Return copied actual members, unchanged exact double bits and full integer coordinates. Fixture end need not exceed start: header does not clamp. | Exact local native comparison; target gate pending |
| 2 TWO_POINT | `SetOrigin`, `GetOrigin` | Assignment then originSet=true; getter copies point. Setting a new origin keeps old end. | Exact local native comparison; target gate pending |
| 2 TWO_POINT | `SetEnd`, `GetEnd` | DEG45/DEG90 subtract origin, call unchanged accepted snap helper (`only45=false` default), add origin, then commit endpoint. Other i32 modes directly assign. Full int domain; checked subtraction/abs/add only on reached branch. No partial commit on arithmetic refusal. | Exact local native comparison; target gate pending |
| 2 TWO_POINT | `SetAngleSnap`, `GetAngleSnap` | Preserve every underlying i32, never normalize unknown modes. | Exact local native comparison; target gate pending |
| 3 TWO_POINT | `IsReset`, `Reset`, `IsEmpty` | Reset clears only originSet, retains both points and snap; empty short-circuits when unset, otherwise compares both coordinates. End-before-origin and reset/reuse sequences included. | Exact local native comparison; target gate pending |
| 2 POLYGON | `AllowIntersections`, `IntersectionsAllowed` | Pinned setter ignores aEnabled and always writes true, including false input; getter reads actual flag. Preserve the reference behavior. | Exact local native comparison; target gate pending |
| 1 POLYGON | `GetLeaderMode` | Return full scoped LEADER_MODE i32 without normalization. | Exact local native comparison; target gate pending |
| 3 POLYGON | `GetLockedInPoints`, `GetLeaderLinePoints`, `GetLoopLinePoints` | Borrow the three actual accepted ShapeLineChain objects; no copy, allocation, recomputation or changed point ordering. Distinct, duplicate, extreme and empty points included. | Exact local native comparison; target gate pending |
| 1 POLYGON CLIENT | `~CLIENT` | Empty virtual base destructor: Rust trait object destruction runs the implementing object's destructor, without introducing an allocator. Listener is borrowed for the manager lifetime. | Concrete listener destruction count observed after manager/client scopes; source callback operations are not header-owned |

## Declarations, source ownership and continuations

`centreline_rect_item.h`, `draw_context.h`, `item_drawing_utils.h`,
`polygon_item.h` and `preview_utils.h` contain **no owned function bodies**.
DRAW_CONTEXT drawing/attribute-state behavior is in `draw_context.cpp` and
drawing utilities in `item_drawing_utils.cpp` (`common.preview_items.application.ui.p001`).
Preview text/formatting/default arguments are in `preview_utils.cpp`, and polygon
validation, point editing, callback and leader mutation order are in
`polygon_geom_manager.cpp` (`common.preview_items.application.ui.p002`).
No fake drawing context, default GAL, byte output or missing owned-body stub is
introduced for those declarations. CENTRELINE_RECT_ITEM source is ui.p001;
POLYGON_ITEM source is ui.p002.

Arc acceptPoint/Reset/SetMode/SetTangentSeed/ToggleClockwise and geometry queries
are ui.p001 source declarations. Bezier acceptPoint and its geometry setters and
getters belong to `common.preview_items.application.pure.p001`. Ellipse
acceptPoint/Reset/GetEllipse belong to ui.p001. Source bodies are not co-ported.
The Rust virtual acceptPoint and overriding Reset seams defer to their exact
source owners. Inherited MULTISTEP_GEOM_MANAGER continuations remain the accepted
real implementation: AddPoint writes lastPoint before calling acceptPoint and
only then advances/clamps/marks changed; RemoveLastPoint moves/clamps before
acceptPoint; a failed callee does not run the later continuation. A focused test
observes the lastPoint write after a source deferral. Bezier's inherited Reset
really succeeds and leaves its geometry vectors unchanged.

Native oracle closure compiles unchanged pinned arc/bezier/ellipse/polygon manager
and SIMPLE_OVERLAY_ITEM source plus the genuine common/kiid.cpp prerequisite
once, in `preview-items-pure-reference`, after accepted archives. No source replacement or fake constructor/vtable is used.
Both executables append this adapter last, retaining earlier adapter/archive
order. `oracle-preview-items-pure-source-audit` checks raw source bytes, unique
source compilation, numerical flags, final adapter and new archive ordering.
All requests run in genuine oracle isolation; no process singleton is cleared.

## Fixtures, casts, lifetimes and allocation

Arc/Bezier/Ellipse constructor requests have `fixture:null`. Non-null fixtures
write explicit genuine native private members through standard explicit
member-pointer instantiation. Rust `from_members`/`MultistepState::from_members`
correspond exactly and do not qualify an unavailable source constructor/setter.
Source transitions on arbitrary fixture states are a separate explicit harness
refusal, with a genuine constructor-state successful continuation.

Polygon constructor is source-owned and Rust returns its precise deferral.
Polygon getter cases use explicit Rust member fixtures and real native
constructor followed by the same member writes. This qualifies only the owned
accessors/setter. The client reference and chain references borrow actual values;
the portable implementation has no owned Box, callback heap/default allocator,
native I/O, GUI, unsafe code, global mutable state or panic.

ARC_DRAW_MODE carrier is an approved minimal co-port, noted in tool ui.p001.
LEADER_MODE carrier preserves all underlying int values the accepted closed Rust
enum cannot represent, is losslessly constructible from that enum and has no
reverse normalization. It is noted in geometry pure p001 for canonical adoption.
Snapping uses accepted vector, geometry_utils and checked arithmetic unchanged.

MIRROR_AXIS_ITEM uses the real TwoPointGeometryManager through the accepted
TwoPointGeometry trait. Native caller cases use its real constructor; Rust uses
the existing explicit overlay fixture. ViewBBox/manager continuation evidence
does not qualify the deferred SIMPLE_OVERLAY_ITEM/EDA_ITEM constructors or draw
path. Their existing source-owner deferrals remain. The old accepted UI finding
about EDA_ITEM availability is historical; this change neither edits nor
misrepresents that finding.

## Inputs and current evidence

Fixed-seed generator uses integer RNG and explicit IEEE hex bits, never host libm.
1,003 public requests: current Windows Rust yields 995 successful operations and
8 precise source-owner deferrals (arc/ellipse accept/remove/reset and bezier
accept/remove). All 176 unchanged accepted UI cases rerun successfully. Separate
69 pure controls and 61 accepted UI controls pass, and 69 linked continuations
succeed. The 1,378-row newly executed Windows reply stream has SHA256
`b299bb5633e6a27b13cb37903e37da19ef4416f2500f94d40f2e2ae3b1561981`.
Import-free wasm (Node 22.22.1, V8 12.4.254.21-node.35) replays every row exactly.

Scoped fmt/clippy `-D warnings`/15 tests and locked Rust 1.85 check/metadata pass.
The final native prerequisite export verifies all 1,286 raw pinned files.

Clean compiled source `1591164fc3da6aedf192f5d3c4d2002e5d6d88ac`, tree
`1cca19604ef06425bed663784b98080fbca2445b`, passes genuine C++ build and all
30 CTests, including the six-source unique compilation/final-adapter audit.
The 1,003 pure cases give 995 exact comparisons, eight precise source deferrals,
zero failures/unprocessed/faults. All 176 unchanged accepted UI cases compare.
Both control sets (69 pure, 61 UI) and all 69 successful continuations agree.
Linux native Rust and import-free wasm replay all 1,378 rows exactly, with the
same reply-stream SHA256 as Windows above. The named canonical LeaderMode
conversions and all five ArcDrawMode constants have explicit Rust checks; the
ordinary native corpus covers named, unnamed, negative and extreme i32 values.

The directly executed oracle ELF (no launcher) is
`948be57d172a3431348a5cc9cd818ac453d61c5fe18285bc9831775333ff84a3`.
Its embedded provenance equals the disk report and binds the clean compiled
head, all 1,286 raw source hashes and 271 overlay blobs. Native Windows Git
independently verifies those raw source and overlay blobs. All 146 loaded
runtime-library hashes, compile/link closure, reports, native/wasm binaries and
failed attempts are preserved; compact records are in
`validation/2026-12-05-1591164f/`. The full retained evidence archive SHA256 is
`74518b3515b64c74e39bc84f258bfa77face467a5063b0e0cc241ecd50c26d6e`.

Actual runtime: GCC 15.2.0, glibc 2.43, wxWidgets 3.2.9, Rust 1.99.1,
Node 22.22.1/V8 12.4.254.21-node.35, accepted SSE2 dispatch tunables and empty
LD_LIBRARY_PATH/LD_PRELOAD. This is diagnostic distro evidence. Hosted
GCC13.3/glibc2.39/wx3.2.4 qualification remains required. No tolerance, result
fabrication, golden blessing, broad verified-domain exclusion or missing owned
body is used.

## Native constructor prerequisite and integration

Real MIRROR_AXIS_ITEM construction reaches SIMPLE_OVERLAY_ITEM, EDA_ITEM and
KIID(). The unchanged pinned `common/kiid.cpp` (actual owner
common.application.ui.p024) is the approved sixth source in the final preview
reference archive. Static niluuid/NilUuid and thread-local Boost RNG behavior
remain genuine; no CreateNilUuids call, seeding, constructor replacement or
UUID normalization was added. UUID values never appear in the owned ViewBBox
observations, so those cases make no UUID-identity or Rust constructor claim.

A separate open property stream also needs this native source. The topics are
not imported into each other. Parent integration must keep a single genuine
KIID compilation/archive owner and rerun combined link/CTest/callers; this
unit's focused audit rejects duplicate source compilation. All original inputs
are unchanged. Native build corrections were limited to the new archive's
missing dynamic_bitset include, actual VECTOR2 x/y access, adapter unit-name
collision and the genuine KIID link prerequisite. Failed logs are retained.
