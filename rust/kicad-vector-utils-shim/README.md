# vector_utils.cpp source utilities

Unit `libs.kimath.src.geometry.vector_utils.application.pure.p001` owns all eleven
source definitions at KiCad pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`.
Implementation is `kicad_math::vector_utils_source` on accepted `Seg`/`Vector2I`.
No source-body dependency is replaced with a stub or fixture.

| Operation / source | Implemented branches | Observable checks | Remaining gap |
| --- | --- | --- | --- |
| SegIsInDirection | Canonical strict PointIsInDirection, checked int difference and int64 dot sum | Positive, perpendicular, reverse and zero vectors | None |
| PointProjectsOntoSegment | Genuine nearest-point dependency; excludes either endpoint after integer projection | Interior, rounded-to-endpoint, exterior, reversed and zero-length segments | None |
| GetLengthRatioFromStart | Rounded/clamped integer segment norm first, rounded integer displacement norm second, double division | Ratios use integer lengths rather than real hypotenuses; zero denominator retains infinity or SSE2 negative indefinite NaN bits | None |
| GetProjectedPointLengthRatio | NearestPoint, A-before-B endpoint returns, otherwise full length-ratio continuation | Zero-length returns positive zero; endpoint short circuits avoid later undefined int subtraction | None |
| GetNearestEndpoint | Widened Distance calls in source order; <= ties return actual A reference | Wide full-int coordinate differences, ties, coincident endpoints and reference identity | None |
| RoundGrid / RoundNW / RoundSE and three private templates | Int instantiations retain each add/subtract/negate/divide/product and truncation order | Positive and negative grids, zero grid refusals, signed extrema, half-grid ties and overflow at intermediate steps | No additional template instantiations claimed |

Input protocol operations are `direction`, `projects`, `length_ratio`,
`projected_ratio`, `nearest_endpoint`, `round_grid`, `round_nw`, `round_se`.
Segment operations take `segment: [[ax,ay],[bx,by]]` and `point: [x,y]` (the
latter is a direction for `direction`). Rounding takes `point` and integer `grid`.
Ratios travel as sixteen lowercase IEEE-754 hex digits; endpoint replies include
`endpoint: "a"|"b"` as well as coordinates, preserving reference identity.

Grid size is not restricted to positive values: every source-defined negative
grid operation is retained. Integral UB is refused only at a reached expression;
the positive-endpoint projected-ratio branch bypasses unused length arithmetic.
The private rounding templates are instantiated only for int by this source.
The zero/zero ratio uses the pinned SSE2 indefinite NaN bits explicitly so wasm
retains the native observable representation; this does not change any finite
result or classify a defined ratio as an error.

The native adapter decodes actual canonical SEG objects and calls unchanged
vector_utils.cpp from the genuine kimath archive, compiled exactly once. Checked
preflight supplies no reply. It checks reached source arithmetic, including the
accepted NearestPoint wide intermediates; all final results and endpoint
identities come from the genuine calls. Its final static archive follows the
accepted adapter closure in both executables. A dedicated graph check tests
missing/duplicate native or adapter compilation and missing final-link inputs.

The fixed-seed generator emits 6,914 public requests and 222 separate refusal
controls. Each control is immediately followed by a genuine successful rounding
request, giving 7,358 total rows. Fresh Windows Rust and import-free wasm agree
on all rows. Source/MSRV/fmt/clippy/tests and CI selection checks pass. Fresh genuine native
validation passes all 40 CTests and all 7,358 exact C++/Rust replies, with zero
deferrals or failures. Another 8,000 full-int probes agree (5,502 results and
2,498 precise refusals). Accepted segment/header corpora preserve 11,086 rows
(10,900 exact and 186 existing dependency deferrals). No earlier input is changed.
See [the bound validation record](validation/2026-12-07-8a5c8a1b/README.md).
Separate review and final-head target-runtime qualification remain pending.

There are no existing Rust UNPORTED call sites naming these eight source APIs.
No existing caller implementation or input is changed. Only accepted origin/rust
is imported; other open topics remain independent. No golden or green status is
claimed before the native, review and target gates pass.
