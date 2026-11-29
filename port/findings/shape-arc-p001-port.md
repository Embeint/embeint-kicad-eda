# shape_arc.cpp port (libs.kimath.src.geometry.shape_arc.application.ui.p001)

Location: `libs/kimath/src/geometry/shape_arc.cpp` at `4cf939778df0`; Rust
`rust/kicad-math/src/shape_arc_source.rs`; adapter `port/oracle/shims/kimath_src_shape_arc.cpp`
with the shared guards `port/oracle/shims/shape_arc_guard.h`; details in
`rust/kicad-shape-arc-shim/AUDIT.md`.

Findings:

1. Every out-of-line `SHAPE_ARC` body is exactly guardable without a verified domain. The
   geometry_utils.cpp callees of `ConvertToPolyline` are defined once the implicit `double -> int`
   conversions of `external_radius` and `seg360` are, and `GetArcToSegmentCount`'s count stays
   near 10^5, so `n * 2` and the loop index cannot overflow. The conversion of `external_radius`
   is part of this unit's body and is evaluated before the call, so an external radius outside
   `int` is refused there by both programs, not deferred to geometry_utils (control
   `control-hand-polyline-radius-outside-int`; `hand-polyline-radius-inside-int` reaches the
   call).
2. `abs( sin( alpha.AsRadians() / 2 ) )` in the two-segment constructor resolves to the `double`
   overload: shape_arc.cpp.o of the oracle build calls `sin`, masks the sign with `andpd`, then
   divides `(double) aRadius` by it (`divsd`). An `int abs` would have truncated the sine.
3. No admitted double result is a NaN for integer and angle inputs: `EDA_ANGLE::Normalize`
   folds non-finite angles to 0 before any rotation, and `EDA_ANGLE::Sin` of 0 is exactly 0, so
   `CalcArcCenter( start, end, NaN )` returns the chord midpoint. NaNs do arise before a refusal
   or a deferral: a tiny finite angle (`CalcArcCenter( (0, 0), (100, 0), 1e-200 degrees )` gives
   x NaN, y +infinity through `VECTOR2D::Resize`) reaches the undefined `VECTOR2I` conversion of
   the centre in `ConstructFromStartEndAngle`, refused by both programs; and the two-segment
   constructor's `distPC` for parallel or collinear lines is infinite or NaN and first reaches
   `KiROUND`'s overflow log (`kimathLogOverflow`, the math util unit's deferral). No admitted
   result depends on which of two NaN operands is kept.
4. `ConstructFromStartEndCenter` ignores its `aWidth` argument (the width is kept), unlike
   `ConstructFromStartEndAngle`, which assigns it through an implicit conversion that is undefined
   for a NaN or a value outside `int`. Both are ported as written; not a reference defect claim.
5. `NearestPoints( const SHAPE_RECT& )` uses only `aRect.Outline()` of the rectangle, whose
   result initialises `lineChain` without a copy (C++17 elision of a prvalue of the same class),
   and calls the inherited `SHAPE::NearestPoints` (shape_nearest_points.cpp:925, not
   shape_line_chain.cpp) with the out-parameters reversed and its result discarded. Both callees
   are boundaries (`RectOutline`, `LineChainNearestPoints`) that defer in production; the
   continuation after them is ported and tested in-crate.
6. The geometry pure p001 generator's three-point replay (`arc_constructor`, `center_box`)
   classifies every limit arc this unit needed; the shape_arc.cpp generator imports it unchanged,
   and the shape header generator imports the shape_arc.cpp generator in turn.

Confirmation: local diagnostic oracle (GCC 13.3, glibc 2.39 libm): 3430 cases, 3328 compared,
102 deferred, 0 failures; 719 controls identical on both programs. Hosted CI is the reference.
