<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Camera source and target binary32 arithmetic

Unit `common.gal.3d.application.ui.p001` owns all 41 recorded definitions in
`common/gal/3d/camera.cpp` at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. `kicad-camera` implements every body
and continuation. It shares the canonical `Vector3<f32>` and implements only the
minimum camera/frustum/header state required here. No renderer, concrete
trackball, drag/pan operation or unrelated GUI definition changes ownership.
There is no unavailable owned call or `UNPORTED` continuation in this unit.

| Definitions | Preserved behavior and observations | Remaining boundary |
|---|---|---|
| Both constructors, Reset, Reset_T1, normalise2PI | Base construction dispatch, initialized frustum, retained focal/caches, repeated binary32 subtraction/addition and double-pi comparisons | Explicit finite harness budgets; nonprogress returns a limit error |
| ViewCommand_T1; SetT0_and_T1_current_T; Interpolate; RotateX/Y/Z_T1 | All fixed/default enum branches, RIGHT's unique capture-before-reset, host virtual callbacks, 179.999-degree rotations, unclamped base interpolation ignoring mode | Concrete derived drag/pan/trackball bodies retain their original owners |
| updateViewMatrix; updateRotationMatrix; Get/SetRotationMatrix; Get/SetViewMatrix; GetViewMatrix_Inv | Exact GLM association, SSE2 NaN destination choices, 12-float rotation copy, zoom clamp and intentionally stale derived matrices | The recorded GCC13.3/GLM0.9.9.8/SSE2 value profile |
| rebuildProjection; updateFrustum; GetProjectionMatrix/Inv; GetCameraMinDimension | Both projections, arbitrary fixed-underlying enum defaults, zero/negative windows, all corners/basis/focal/screen and ray caches | No rendering/UI acceptance is claimed |
| ZoomReset, Zoom, Zoom_T1, zoomChanged; ResetXYpos/_T1; SetBoardLookAtPos; SetCurWindowSize; SetCurMousePosition; ToggleProjection; ParametersChanged | Exact factor limits/no-ops, setters' original change-flag behavior, conditional look-at assignment, target/current state and resets | Out-of-range indices, signed overflow and original assertion preconditions are explicit controls |
| Both MakeRay overloads and MakeRayAtCurrentMousePosition | Distinct association, signed floating floors, strict interior mouse predicate, untouched outputs on mouse no-op, all legal external/member/sample output aliases | No fabricated result for uninitialized/out-of-bounds samples |

The adapter includes the complete unchanged camera TU exactly once. Its concrete
derived fixture accesses real protected state and overrides real virtual calls;
it never changes access modifiers, replaces the class or substitutes calculations.
Optional `seed` operations perform legitimate derived-host vector assignments,
including a signed-zero cache regression. The focal-definedness observer avoids
reading the genuinely uninitialized original member before a perspective rebuild.
`camera_profile.json` binds pinned sources and the authoritative noble GLM package;
the closure test verifies each included GLM header, one native owner, strict flags,
both final drivers and negative mutations. The source build statically requires
GLM 0.9.9.8.

All scalar float inputs/results use raw eight-character lowercase binary32 words.
Snapshots after construction and every operation include seven matrices, all 25
vectors, nine frustum scalars, zoom/target/limit state, window/mouse/projection/mode,
focal-or-null, change flags, all pixel caches, external outputs and virtual events.
No tolerance, NaN canonicalization or state suppression is used. The strict
protocol rejects unknown/missing fields, malformed scalars and invalid handles.
Literal JSON integer `-0` is accepted as external slot zero; float `0.0` remains
outside the integer-handle contract.

The generator retains 3,831 public success programs and five separate original
interpolation-assertion controls. Raw malformed/boundary requests and genuine
followups add 176 rows. Fresh replay through the genuine native target-libm probe
and Linux Rust agrees on all 4,012 requests: 3,920 successful results, 92 exact
refusals, zero mismatches and zero deferrals. The narrow probe uses actual extracted
glibc/libm 2.39 with diagnostic wx 3.2.9 headers/runtime; it is not a full target
qualification claim. The full shared diagnostic oracle uses local glibc 2.43 and
wx 3.2.9. Complete published-head hosted GCC13.3/glibc2.39/wx3.2.4 qualification
remains the merge gate.

Independent advisory arithmetic review compared 1,013,390 raw inputs (6,080,340
native values per Rust profile), including 40,130 import-free wasm cases.
Independent matrix review reconstructed exact native operand choices and checked
591,360 matrix/inverse outputs. Nine semantic API tests pass on current Rust and exact MSRV 1.85. Fresh
Windows/Linux/native and import-free wasm replay all 4,012 requests exactly.
Initial goldens/evidence were produced through live propose/bless/strict check
from an absent old baseline. No existing result was changed or blessed.

Full source review covered all bodies and added
3,394 independent programs. It identified two corrected P2s: signed JSON output
handle zero and early loss of the floating floor's zero sign. Both have retained
controls; final correction/baseline review and hosted qualification are still
required before marking the draft ready.


The final correction review also exposed the packed X/Y addition destination in
floating-ray interpolation: GCC adds `up1 * dy` to `up0 * (1-dy)` with the next-up
product as the NaN destination, while the separately evaluated Z sum keeps the
first-up product. Eight appended cache-state regressions retain both signs and
quiet/signalling payloads alongside real indefinite. All 3,823 original input
identities, order and golden reply bytes and the initial evidence remain
unchanged. A new live propose/bless/strict-check addendum records only those
eight additions, with no changed old result. The complete current C++/Windows/
Linux/wasm stream has 4,012 rows: 3,920 exact results and 92 exact refusals.

All 103 shared native diagnostic CTests pass, including 18 camera closure
mutations and 269 bound GLM headers. An initial inherited header-probe timeout
cleared after placing the same GLM package bytes in the Linux build tree instead
of a Windows-mounted directory; no code, comparison or test limit was relaxed.
These diagnostic builds do not replace the required final-head hosted run.

The PR-wide golden policy compares the accepted `rust` base directly to the final
golden. A separate accepted-base initial artifact therefore records all 3,831
additions from the genuinely absent camera golden on accepted base
`70283b387975ba58ffe933c1e1c039026ab01ca9`. It is generated by fresh live
propose/bless/strict check in a disposable root containing the exact committed
cases and the base's absent golden. Its produced golden must equal the existing
final golden byte for byte. The two incremental artifacts remain immutable;
their intermediate hashes alone do not authorize the complete PR diff.
