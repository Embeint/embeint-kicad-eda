# geometry_utils.cpp source adapter

Unit `libs.kimath.src.geometry.geometry_utils.application.ui.p001` owns all twelve
definitions in the 315-line source at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. Implementation is in
`kicad_math::geometry_utils_source`. Diagnostic native/wasm validation passes; hosted reference-runtime qualification
and independent review remain pending. This partial unit has no golden.

| Owned operations | Implemented behavior | Checked observable result | Dependency boundary |
| --- | --- | --- | --- |
| GetArcToSegmentCount | Radius/error clamps, exact floating expression order, first-operand std::min NaN behavior, KiROUND, minimum two segments | Native count 70 at (1000,1,360), count 8 on the NaN-increment clamp; exact diagnostic wx events | Production wxOnAssert; explicit diagnostic returning host records genuine continuation events |
| CircleToEndSegmentDeltaRadius | Count clamp, signed radius product, abs and KiROUND | Both signed radii +/-1000 at count 8 return 82; count clamps and overflow logging agree | Same actual wx host |
| Correction scope constructor/destructor and GetCircleToPolyCorrection | Request-owned boolean, nested destruction clears it, implicit copy/assignment have no constructor/destructor effect | Nested destruction clears correction despite a live outer guard; copy/assignment preserve the exact boolean sequence | None |
| clipOutCode and ClipLine | Y-before-X bounds, short-circuit reads, int subtraction before widening, truncating division, GCC narrowing, ordered alias writes | Endpoints, all aliased slots, box origins and rejection flags agree; nine long probes retained | Exact signed overflow/division refusals; repeated full states identify nontermination separately |
| Four BoxHitTest overloads | Point/box inflation, containment/intersection, actual rectangle construction, zero/cardinal/general rotation paths, genuine simple-polygon continuation | Point/box results, zero/cardinal/general rotation and empty-outline unused-bound cases agree | Accepted box/angle/shape calls, then actual collision owner when unavailable |
| ShapeHitTest | Actual dynamic compound dispatch, all-of null handling, segment order, closed/open dispatch even for short chains | Real compounds, null short circuit, empty/short closed chains and open-circle/segment/chain collisions checked | shape_collisions.cpp, shape_rect.cpp and shape_compound.cpp are precise production deferrals |

ClipLine's four parameter identities are explicit. Each can name one of four
caller integers or a legal int reference into the origin of the non-const clip
box. Its int64 sizes cannot alias an int reference without violating C++ object
type rules. The ordinary distinct-reference API copies mutations back even when
a later checked operation fails. The crate-private `Box2::assign_alias_origin` models assignment through the origin reference without changing the initialization flag; it adds no new C++ owned body. Cycle detection uses a private frame and constant
memory; it does not impose an arbitrary iteration limit on terminating inputs.

The C++ adapter uses request isolation, preserving genuine static initialization
while resetting the correction boolean between requests. Numerical replies call
unchanged geometry_utils.cpp already compiled exactly once by kimath. The source
inline clipOutCode body is extracted verbatim into a private build namespace.
The hit-test guard retains the pinned native chain-pair traversal and instruments
its six SEG::Collide call sites; its values are never numerical replies. Audit
provenance binds both generated fragments to their pinned source bytes. All
guard-only math assertions are recorded with instrumentation paused.

Shapes are actual SHAPE_NULL, CIRCLE, RECT, SEGMENT, LINE_CHAIN, SIMPLE and COMPOUND
objects. Input line chains use member fixtures (plain-point indices, no arcs,
zero width and empty cache), including deliberately empty/short closed chains.
Fixture construction is not constructor or arc qualification. Simple constructors,
compound AddShape/flattening and the owned rotated-box temporaries call accepted
real bodies. Rust constructors retain explicit clone allocation backends.

`generate_cases.py` currently produces 8,145 public requests, 134 separate
arithmetic/liveness/protocol controls, and nine retained long-clipping diagnostics.
The generator's exploration limit classifies no reference outcome: every candidate
exceeding it is retained in the diagnostic stream. These take up to roughly 57
seconds each on the initial Windows Rust release run and include both successful
results and reached overflows. The complete C++/Rust stream agrees, including two defined long-clip results and seven refusals (one proven repeated-state cycle).
`compare_controls.py` executes every retained request and an immediate successful
continuation after each control/long diagnostic. Raw stdout/stderr, identities,
counts and dependency owners are retained. The exact Rust-native stream is replayed
through import-free wasm; C++ versus Rust comparisons remain separate from
native/wasm equivalence and distinguish deferrals from failures.

The two numeric helpers are wired into the canonical arc implementation. Ten
unchanged public caller corpora have fresh diagnostic native comparisons: 35,171
requests, 32,916 exact, 2,255 precise remaining dependency deferrals, zero failures.
All 3,430 arc requests now match. The line-chain p001 corpus gains 46 successful
continuations (3,286 exact / 407 wx-host deferrals); the basic-shape header corpus
gains two (2,001 exact / 127 remaining deferrals). All 5,835 caller controls and their immediate successful continuations pass; 41,383 caller rows replay exactly in import-free wasm. The original caller evidence is retained unchanged. All 39 corrected CTests and the 8,431-row own-unit wasm replay pass. Final-head target qualification and independent review remain pending. See [the validation record](validation/2026-12-07-84c4c15a/README.md).

Independent review exposed a native fixture construction defect: flattening a
nested compound with a null child dereferenced it before hit-test validation.
The adapter now refuses precisely that construction before genuine AddShape;
direct null children, empty nested compounds and non-null nested compounds
remain supported. Three positive cases and three refusal/followup pairs are
appended; every original request and reply remains unchanged. Fresh native
validation gives 6,638 exact public comparisons and 1,507 explicit deferrals,
with zero failures. A further 400 construction probes agree (349 results and
51 refusals). Correction recheck and exact-head hosted qualification are pending.
