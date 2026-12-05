# p006 header body audit

The later guard-logging correction and current 2128-program evidence are in
`port/findings/shape-basic-guard-logging-correction.md`. Preflight-only evaluations
pause recording, then restore it before the actual operation. Six newly covered
defined rotations reach the precise math-util wxOnAssert host boundary; current
counts are 1999 exact and 129 deferred. No portable body or original case/control
changed. The original compiled/caller evidence below remains historical.

Unit `libs.kimath.include.geometry.application.ui.p006`, source pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`, accepted base
`1b978f35ff2ab348a979addeb03dfd33517fb099`. Scope is exactly 66 owned definitions:
shape_rect.h:1â€“254 (23), shape_segment.h:1â€“191 (22), shape_simple.h:1â€“185 (21).
No upstream source is modified. This unit remains partial, without a golden.

## Every owned body

| Owned definitions | Rust body / branch preservation | Successful observations and remaining gaps |
| --- | --- | --- |
| RECT six constructors: default, BOX2I, x/y/w/h, point/w/h, two corners, copy | `ShapeRect::{new,from_box,from_coords,with_size,by_corners,copy_of}`; zero default point/radius; signed sizes retained; corner subtraction checked before assignment; BOX2 extended size narrows with C++20 modular int conversion; copy retains radius | All six genuine C++ constructors; negative sizes, both int extrema, extended BOX2 sizes, copies/Clone |
| RECT Clone | `Shape::clone_shape`, host allocates before invoking `copy_of`; concrete type/enum preserved | Ordinary Clone and independent copy movement; allocation failure then source use |
| RECT BBox, GetInflated | exact int subtraction, `2*amount` int multiplication, width/height sums before BOX2 normalization; inflated radius assigned after constructing the result | Signed widths/heights/clearances and inflation; controls distinguish representable final sum from overflowing intermediate; radius overflow |
| RECT Diagonal, MajorDimension, MinorDimension | accepted vector EuclideanNorm (int result already rounded/capped), signed max/min | Zero, signed dimensions, int limits; no absolute-value reinterpretation |
| RECT two Collide(SHAPE*) forwarders | `collide_shape_base`, `collide_shape_mtv_base`, all arguments/options forwarded, return propagated | Genuine empty SHAPE_COMPOUND on C++ (no fake shape); Rust defers to shape_collisions.cpp. Nonempty collision behavior belongs to that owner |
| RECT GetPosition, GetSize, GetWidth, GetHeight, GetRadius, SetRadius | const reference for position; size value; exact stored scalars; no radius clamping | State after constructor, radius setter, copy, Clone, inflation and rotation; Shape virtual width queried |
| RECT Move, Rotate, IsSolid | position += vector; Rotate builds both corners before rotating either, rotates through accepted trigo.h wrapper, then sets minimum position before checked abs width/height; radius untouched; solid true | Cardinal/general/negative rotations with default or explicit center, moves and subsequent bodies; signed-overflow controls |
| SEGMENT three constructors and empty destructor | `new`, `from_points`, `from_seg`; default SEG endpoints/index, default width 0; indexed SEG copied whole; ordinary Rust ownership drops the trivially owned fields | Default and omitted/explicit width; indexed source / SetSeg / Clone; enum SH_SEGMENT=1 |
| SEGMENT Clone, BBox | clone constructs from SEG+width (index retained); BBox checks endpoint subtraction and width+1 before truncating `/2`, then clearance sum and accepted BOX2 inflation | Both endpoint directions, signed/odd widths, index, clone independence, half-width overflow |
| SEGMENT two Collide(SHAPE*) forwarders | exact qualified base calls, no virtual recursion | Both overloads exercised with/without out pointers; actual source-owner deferrals |
| SEGMENT Collide(SEG), Collide(point) | SEG degeneracy forwards to point before other work; `(width+1)/2+clearance`; accepted SEG squared distance; zero-distance OR strict `< Square(minimum)`; location written before optional Actual; sqrt/int cast and half-width subtraction checked only with Actual | Both geometric overloads and all four pointer combinations; hits/misses/zero/strict-equality boundary; negative widths/clearances; sqrt-to-int and Actual subtraction refusals have successful counterparts without Actual |
| SEGMENT SetSeg, GetSeg, GetStart, GetEnd, SetWidth, GetWidth | SEG assignment includes index; borrowed internal SEG, endpoint values, exact width | Index extremes, state after SetSeg, copied index, const reference identity and independent clone storage |
| SEGMENT GetTotalLength, GetCenter, GetAngle | accepted SEG Length + checked width; accepted SEG Center including KiROUND half-away-from-zero; EDA_ANGLE of int endpoint difference converted to double vector | Random orientations, odd centers, length overflow and endpoint difference overflow controls |
| SEGMENT IsSolid, Rotate, Move | solid true; Rotate A then B; Move A then B; accepted vector and rotation bodies; width/index unchanged | General/cardinal rotations and moves followed by state/collisions |
| SIMPLE three constructors: default, chain, copy | owns full accepted ShapeLineChain; default closes empty chain; chain constructor copies before SetClosed(true); copy does NOT reclose | Genuine default/chain/copy; closed/open input, duplicated first/last merge, member widths/cache; Clear followed by Clone demonstrates open inner chain |
| SIMPLE Clone, Clear | allocation before copy; chain vectors use accepted typed fallible copies and preserve all members; Clear clears point/shape/arc vectors and opens inner chain, retains width/cache | Clone independent point storage; copied arc storage in explicitly labeled state fixtures; Clear followed by Append/Clone; allocation refusal then source use |
| SIMPLE BBox, PointCount, CPoint, CDPoint, Vertices | forwards BBox to inner chain; int count; CPoint returns actual borrowed vector element using chain's single negative/wrap adjustment; CDPoint int-to-double exact; Vertices borrows full chain | Negative/positive wrapped indices and true undefined controls; pointer equality with Vertices.CPoint; exact double bits and internal width/cache/closure/shape-index/arc values |
| SIMPLE two Append overloads | xy constructs VECTOR2I then forwards; point uses accepted chain Append with default duplication=false | Consecutive duplicate suppression, empty reset of cache, points retained after closed/open transitions |
| SIMPLE Collide(SEG), Rotate, Move | accepted chain virtual bodies with all args, return/errors forwarded | Genuine chain collisions, mutations, out-pointer state and continuations; arc constructor qualification still defers as described below |
| SIMPLE IsSolid, GetPoint, GetSegment, GetPointCount, GetSegmentCount, IsClosed | true; CPoint value; CSegment value including index/defined wxCHECK fallback; signed count converts to size_t; IsClosed always true | Every accessor through direct and chain-base virtual interfaces; empty/singleton/negative/out-of-range segment indices; Simple IsClosed remains true while inner chain opens on Clear |

The count above is 23+22+21=66. No owned body or continuation is missing. Defaults are
applied at the shim call site: clearance/width=0, null out pointers, rotation center=(0,0),
chain Append duplication=false. Constructors require an additional nonsemantic allocation
backend because Rust's inherited Shape Clone slot has no allocator argument.

## Allocation and lifetime contract

`shape_header_alloc::ShapeAllocator<T>` is a mandatory function pointer supplied to every
new public shape constructor. There is no default/unavailable allocator or global mutable
state in the portable modules, and no portable Box::new. Copies/Clone/inflation propagate the
backend without treating its identity as C++ state. Its callback takes a deferred constructor:
the backend must allocate storage first, invoke the constructor exactly once only after
successful allocation, release the reserved storage on constructor error, and return the
concrete shape as Box<dyn Shape>. An allocation refusal returns ShapeError::Allocation without
calling the constructor. The unit never invents standard allocation-runtime ownership.

The native/wasm host shim reserves a fixed boxed slot then runs the constructor into it;
ordinary dynamic chain members use the accepted fallible vector operations. A request can
explicitly select a zero-object-allocation-budget backend. That backend has no allocation
available and returns Allocation before invoking the constructor. The C++ adapter instead
arms `_Znwm` immediately around the genuine virtual Clone, making its real object allocation
throw std::bad_alloc. FAILURE_SCOPE disarms on all exits, including every exception; unarmed
`__wrap__Znwm` forwards the unchanged size to `__real__Znwm`. Both executable link-option lists
contain `-Wl,--wrap=_Znwm`. Source state is checked after caught failure and subsequent operations;
CTest also sends ordinary successful allocation requests in the same process after each failure.

Native/wasm host Box allocation can abort on real physical OOM; physical OOM is not qualified
by these deterministic budget injections. This is an explicit host limitation, not an
unported portable body or a claim that a failed host allocation succeeded. The eight focused
tests cover callback invocation, error propagation/storage release, next successful clone,
dynamic type, internal SEG references/index, chain storage independence and the arc caller.

Rust references express C++ const-reference lifetimes: position and SEG refer to their owning
object; polygon CPoint refers to the vector element; Vertices refers to the owned chain.
GetSegment is a SEG value owning its endpoint/index values, not a reference into the polygon.
Reading an element reference after its vector was reallocated or cleared is C++ undefined and
cannot be expressed by safe Rust borrows. The portable model introduces no unsafe lifetime escape.

## Exact dependency boundaries and callers

All eight hard dependencies are accepted partial/green at the base. Their existing bodies are
called directly; readiness does not imply all of their callees exist. The two Shape* collision
overloads remain `libs.kimath.src.geometry.shape_collisions.application.ui.p001` deferrals.
Two genuine arc-chain constructor programs reach `GetArcToSegmentCount(int,int,EDA_ANGLE)` in
`libs.kimath.src.geometry.geometry_utils.application.ui.p001`; this is a precise actual-owner
deferral, not an omitted owned constructor. Additive `arc_state_fixture` programs explicitly
initialize a chain's points/shape indices/arc vector and cache to exercise successful Simple
copy/Clone/Rotate/Move/Clear on arcs. They qualify those operations on that state, not the
unavailable chain arc constructor. `arc_fixture` uses the genuine constructor and stays deferred.

The accepted SHAPE_ARC::NearestPoints(rect) body now accepts the real ShapeRect through its
RectOutline seam. Outline is NOT owned by this header: its boundary remains
`libs.kimath.src.geometry.shape_rect.application.ui.p001::SHAPE_RECT::Outline`. The additive
fixed `arc_rect_fixture` constructs real default arc and rectangle, moves/rotates the rectangle,
calls the genuine C++ caller, and has a later rectangle move/state continuation. Rust defers at
Outline. A focused test verifies the accepted caller sets distance=INT64_MAX before deferral,
leaves point outputs unchanged, and the rectangle remains usable afterward. No accepted corpus
input is replaced or removed; the unchanged six shape/arc caller corpora are rerun with the new
unarmed wrapper. No currently accepted caller names p006 as an Unported boundary.

Unowned declarations stay precise: RECT Collide(SEG)/Outline/Format are shape_rect.cpp;
SEGMENT Format is shape_segment.cpp; SIMPLE TransformToPolygon is shape.cpp (not
shape_poly_set.cpp). The inherited SIMPLE point collision uses SHAPE_LINE_CHAIN_BASE's accepted
override, not SHAPE's default point-to-SEG wrapper. Its inherited Format retains the shape.cpp
boundary. No unowned out-of-line algorithm is filled with an invented result.

## Oracle, corpus and limits

The adapter includes unchanged pinned headers and links the genuine kimath archive; it is last
in BOTH executables and registered last. No earlier source/archive/link registration order is
changed. Its exact SEG/line-chain guard walks are reused from accepted shape_arc_guard.h and
line-chain p001 adapter guards. Guard walks pause overflow logging so only real calls are
observable. They check operations as executed, not blanket coordinate domains. Signed int/int64
overflow, minimum-value abs/negation, invalid element reads and out-of-range float-to-int casts
are separate invalid-input controls with valid subsequent programs. The protocol exposes
segment/point collisions for SEGMENT/SIMPLE; RECT's unowned SEG collision has no adapter operation.
Shape* forwarding is tested using a genuine empty compound, for which the actual callee does not
inspect geometry. Nonempty collision combinations remain that dependency's qualification gap.

Harness budgets are 256 supplied points, 256 calls and nesting depth 8. Larger defined inputs
are explicitly labeled harness resource refusals, not undefined cases. CPoint and GetSegment
index guards do not exclude large or negative defined indices. Segment's wxCHECK fallback host
returns as the native wx handler does; those assertion calls themselves are not recorded in this
focused adapter (the accepted chain adapter records/qualifies its own host behavior).

The generator uses a fixed 32-bit LCG, integer point construction and literal floating input
bits. It writes 2111 public programs and 57 separate controls, each followed by a successful
constructor/inflation/diagonal/Clone program in the same process. No accepted caller case or
control bytes were changed. No golden is created or blessed.

## Executed diagnostic evidence

Clean compiled source head `113a2e1e3b8059e8555c7fcf3ebd07ab7b089c20`, tree
`8aa851f6e3a7173cbbf26f60c07183c1a801c9b8`, includes accepted infrastructure
`00d721e0b2e5feb2a8dd6133785c1906219f3d70` through a merge commit. The genuine GCC compile
found one adapter identifier lookup collision with `oracle::UNIT`; `P006_UNIT` fixes that
registration name. No Rust body, numerical backend, corpus input, refusal guard or comparison
was changed in response to the native run.

Actual WSL runtime: GCC 15.2.0, glibc 2.43, wx 3.2.9, Rust 1.99.1,
Node 22.22.1 / V8 12.4.254.21-node.35, accepted SSE2 GLIBC_TUNABLES. This is local diagnostic
evidence, not GCC 13.3/glibc 2.39/wx 3.2.4 target qualification. The ELF was invoked directly;
no launcher was used. Its SHA256 is
`a3c0e3823d2fb93a725645bf9cf3e2c1ee1627a352c75e9dd1bcfb446023fb89`.

| Corpus | Programs | Exact | Deferred | Failed | Separate controls |
| --- | ---: | ---: | ---: | ---: | ---: |
| This p006 | 2111 | 1988 | 123 | 0 | 57 + 57 successful followups |
| Accepted shape headers p003 | 4459 | 4375 | 84 | 0 | 488 |
| Accepted shape_arc.cpp | 3430 | 3328 | 102 | 0 | 719 |
| Accepted line-chain headers p004 | 4259 | 4207 | 52 | 0 | 1550 |
| Accepted poly-set headers p005 | 4788 | 3571 | 1217 | 0 | 891 |
| Accepted line-chain source p001 | 3693 | 3240 | 453 | 0 | 389 |
| Accepted line-chain source p002 | 2193 | 2019 | 174 | 0 | 531 |

Every report has zero unprocessed requests, run faults and extra replies. All controls match
as recorded, including the accepted callers' documented post-deferral/host limits. The 123 p006
deferrals are exactly 120 collision forwarders, two geometry-utils arc constructors and one
rectangle Outline caller. All three native Clone allocation-size/order/refusal probes and their
unarmed successful continuations pass; all 30 CTests pass. Disassembly confirms the unarmed
wrapper forwards to real `operator new(unsigned long)@plt`. Both executable link closures put
this adapter last and contain exactly one scalar allocation wrapper option.

All 2225 public/control/followup replies match in native Windows, native Linux and import-free
wasm; the complete native reply SHA256 on both platforms is
`50fd7e90e9edf20a6c8b5e84bcd2e1f8e2287e98406b5c3a3cda984ec6ea2a4f`.
Linux wasm SHA256 is `7834d8e726d97885e38188dc55c216852f30f2ffccb53dc8ad7e1e50c184a53e`.
Scoped native tests, fmt, clippy with warnings denied, generator --check and wasm replay pass.
Windows also checks Rust 1.85 and locked workspace metadata. The accepted infrastructure resolves
the earlier planner schema failure: 12 planner/new-member tests, 14 transport tests, 16 trigger
regressions and all 47 live workflow filters pass, as do golden policy, source accounting and
actionlint. None of these diagnostic results replaces final-head hosted checks or independent review.

Committed evidence is in `validation/2026-12-05-113a2e1e/`: runtime library byte identities,
provenance, source manifest, actual new-adapter compile/link closures, disassembly, summaries and
CTest/control/wasm reports. Native Windows Git verified all 272 compiled-overlay blobs and all
1280 pinned reference blobs against the recorded hashes. The raw reference archive SHA256 is
`5ea34be86ceb02849a6442914d37f94118b4c3ae8f0991da5a5e3a0e2925eb74`.
Full reports/logs/binaries are preserved in the dedicated Linux root and the Windows artifact
bundle named in `validation/2026-12-05-113a2e1e/evidence.json` (bundle SHA256
`9c16082c02953f4f41201f0b7858548c48ceb1e30c475433af8571fa8e7a49a2`).
The normally acquired lock was released after preservation and the parent notified immediately;
no other worker root, target, lock token or private runtime/evidence was touched.

The reusable workflow matches the accepted shared producer profile/dependencies/SSE2 tunables.
It preserves checksum, producer attempt, run/head identity, runtime verification, controls, wasm
and attempt-qualified artifact uploads. Its new-member manifest entry intentionally omits a
historical original_workflow, using the accepted infrastructure's new-member contract. Status
remains partial without a golden: precise dependency deferrals, physical-OOM host qualification,
nonempty Shape* collision qualification and final-head reference runtime/review gates remain.

## B?zier caller allocator guard

The p006 scalar-new interposition reaches the accepted B?zier target binary.
Its NaN-order analyzer now proves the unarmed wrapper path (initial false BSS
flag, zero comparison, cold branch and exact allocator tail jump) before using
the existing allocator call semantics. All four functions match the unchanged
operand-order record; eight wrapped and six original unwrapped mutation checks
pass. Source bodies, inputs and reference records are unchanged. See
port/findings/shape-basic-bezier-allocation-guard.md. Final live CI/review pending.
