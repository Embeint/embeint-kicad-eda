# B?zier construction manager source

Unit `common.preview_items.application.pure.p001` owns all nine definitions in
`common/preview_items/bezier_geom_manager.cpp` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. All are implemented on the accepted
canonical `kicad_preview_items::bezier_geom_manager::BezierGeomManager`; the
header-owned base lifecycle remains `MultistepGeomManager` and its extension.

| Owned operations | Body/branches | Checked observable behavior | Dependency gap |
| --- | --- | --- | --- |
| acceptPoint | All four stage dispatches, COMPLETE refusal, unmatched raw int step refusal | Direct acceptance result and geometry writes, separately from inherited AddPoint step/flag updates | None |
| GetStart / GetControlC1 / GetEnd | Return copied canonical members | Every getter result and independence from raw last point | None |
| GetControlC2 | end - (raw control C2 - end), preserving each int subtraction | Raw cursor control differs from reflected geometry; both overflow stages refused only when this getter is requested | None |
| setStart | start, end, C1, C2 writes in source order; true | Start initialization prevents uninitialized-control loops | None |
| setControlC1 | C1, end, C2 writes; true, including C1=start | All three values update while start remains | None |
| setEnd | end then C2; returns end != start after the writes | Rejected end still mutates, then locked AddPoint regresses | None |
| setControlC2 | Store raw cursor point; true, including C2=end | Raw snapshot retains the cursor, getter reflects it | None |

`steps` is a program of at most 256 commands: `add` (point and lock), `accept`
(point), `remove`, `reset`, `clear_changed`, `state`, `step`, `start`, `control_c1`,
`end`, or `control_c2`. Optional `initial` is an explicit member fixture with
step, changed, last and four raw points; absent initial uses the genuine default
constructor. Each command returns its result and a raw state snapshot, including
the inherited step, changed flag, raw last point and completion/reset status.
Snapshots do not evaluate the reflected getter or enum cast implicitly.

Source acceptance switches on the base int step, so unmatched values remain
defined refusals. The header's enum getter separately admits its true 0..7
carrier and refuses casts outside it. Locked AddPoint and RemoveLastPoint refuse
a reached decrement of INT_MIN. Reset follows the actual inherited implementation:
step and last point reset, changed becomes true, stored geometry remains.
Direct acceptPoint changes geometry but does not independently advance the base
step or mark it changed. These distinctions are observable throughout programs.

The native adapter calls genuine unchanged source/header methods on a real manager.
Private member-pointer fixtures are explicit; no source method is fabricated.
The source already compiles once in the accepted preview reference archive; a
final adapter follows the accepted closure in both executables. Reflected-point
and inherited step guards supply no successful result.

Fixed-seed generated inputs contain 1,118 public programs and 223 separate
refusal controls, each followed immediately by successful default construction:
1,564 total requests. Rust tests, fmt/clippy and exact Rust1.85 checks pass.
Fresh genuine native build and all40 CTests pass; all1,564 C++/Rust requests
and import-free wasm replies agree without deferrals or failures. The1,381-row
caller C++/Rust/wasm stream also passes, with precisely six retained source
deferrals. Raw-Git source and direct-binary provenance verify. See
[the evidence](validation/2026-12-07-86e00c70/README.md). Independent review and
exact-head hosted target qualification remain pending.

The canonical dependency now replaces the previous acceptPoint source deferral.
Both existing preview caller transitions (accept/remove) now succeed. Three
additional caller programs reach completion, rejection after mutation and removal
through real source methods. The original 1,003 public caller rows and all69
controls remain byte prefixes. Caller Rust gives 1,000 exact successful pure
programs and six retained arc/ellipse source deferrals, plus176 UI cases,
69 pure/61 UI controls and69 successful continuations: 1,381 rows. Native/wasm
caller comparison is required as part of this unit's live job.

The current topic also integrates only accepted PDF formatter rust81ef53d3.
The frozen86e00c70 evidence above precedes that integration and does not claim
a combined native build. All owned/caller inputs are preserved; the shared
closures are unions. See the accepted-PDF integration finding. Fresh combined
target qualification and full independent source/integration review are pending.
