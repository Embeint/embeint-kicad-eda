# shape_arc.cpp port audit

Unit `libs.kimath.src.geometry.shape_arc.application.ui.p001`: every definition of
`libs/kimath/src/geometry/shape_arc.cpp` at pin `4cf939778df0`, ported in
`rust/kicad-math/src/shape_arc_source.rs` in source order on the header unit's `ShapeArc`
(`libs.kimath.include.geometry.application.ui.p003`, `rust/kicad-math/src/shape_arc.rs`). The
header's `Shape` overrides that are out of line (`Collide`, `BBox`, `Rotate`, `Move`, and `Clone`
through the copy constructor) forward to these bodies; `ShapeArc`'s members became `pub(crate)`
for them (recorded in p003's notes).

## Bodies

| C++ | Rust | Branches and order | Remaining gap |
| --- | --- | --- | --- |
| `operator<<` | `impl StreamInsert for ShapeArc` | nine insertions through the modelled libstdc++ stream, width reset by the first | none |
| `SHAPE_ARC( center, start, angle, width )` | `from_center_start_angle` | `VECTOR2D` rotations by `-angle / 2.0` and `-angle`, `KiROUND` of mid then end, `update_values` | `KiROUND` overflow defers at `kimathLogOverflow` |
| `SHAPE_ARC( start, mid, end, width )` | `from_three_points` | members, `update_values` | none |
| `SHAPE_ARC( SEG, SEG, radius, width )` | `from_segments`, `from_segments_with` | `Intersect( b, true, true )`; the short-circuited `!p \|\| A.Length() == 0 \|\| B.Length() == 0`; the assertion path (host `wxOnAssert`, then the 90 degree mid about `A.Center()`); otherwise `pToA`/`pToB` with their zero-norm fallbacks, `alpha`, `distPC = (double) aRadius / fabs( sin( alpha / 2 ) )` (`sin` through `reference_libm`; `andpd`, then `divsd`, in shape_arc.cpp.o), the centre's x then y, both `LineProject`, the mid rotation | production `wxOnAssert` defers (host callee) |
| copy constructors | `copy_of`, `copy_with_width` | every member, the calculated ones included | none |
| `ConstructFromStartEndAngle` | `construct_from_start_end_angle` | points, `m_width = aWidth` (the implicit `double -> int`), `CalcArcCenter( start, end, angle )` converted to `VECTOR2I` (clamp; NaN undefined), the mid rotation, `update_values` | none |
| `ConstructFromStartEndCenter` | `construct_from_start_end_center` | both angles normalised, `angle.Normalize() - ANGLE_360` or `angle.Normalize()`, the mid rotation; `aWidth` is not used | none |
| `IsEffectiveLine` | `is_effective_line` | `ApproxCollinear( v2, 1 )`, then the `Dot` | none |
| `Collide( const SEG& )` | `collide_seg_impl` | the `radius >= INT_MAX / 2` segment fallback (seven nearest points and the two ends), the `> 180` degree circle branch with `SEG::Square( radius - aClearance )`, otherwise the circle intersections, three nearest points and the ends; each candidate through `Collide( VECTOR2I )` with the caller's out-parameters and its early return | none |
| `IntersectLine`, both `Intersect` | `intersect_line`, `intersect_circle`, `intersect_arc` | the early returns, `CIRCLE( center, radius )` (implicit `double -> int`), `sliceContainsPoint` filters (both arcs, short-circuited), the count | none |
| `update_values` | `update_values` | `CalcArcCenter`, the radius, the start and central angles, the swap, `ceil`/`floor` quadrants, the quadrant points below `INT_MAX / 2` (`quad_angle % 4` with the negative cases), `BOX2I::Compute` | none (`assert( false )` is unreachable and empty under `NDEBUG`) |
| `BBox` | `bbox_impl` | `KiROUND( m_width / 2.0 ) + 1`, then the clearance | none |
| `NearestPoint` | `nearest_point` | the epsilon 8 tests at start and end, the slice, the nearer end | none |
| `NearestPoints( SHAPE_CIRCLE )`, `( SEG )`, `( SHAPE_ARC )` | `nearest_points_circle`, `_seg`, `_arc` | every loop, update and early return in order, `adjustForArcWidths`, the final squared distance | none |
| `NearestPoints( SHAPE_RECT )` | `nearest_points_rect`, `nearest_points_rect_with` | `aDistSq = INT64_MAX`; `aRect.Outline()` through the `RectOutline` boundary (the copy into `lineChain` is elided); `lineChain.NearestPoints( this, aPtB, aPtA )` through the `LineChainNearestPoints` callee (outputs reversed, result discarded); `aDistSq = aPtA.SquaredDistance( aPtB )` (`int64_t` overflow refused); `true` | `SHAPE_RECT::Outline` (shape_rect p001; no Rust `SHAPE_RECT` type, `deferred_rect_outline`) and `SHAPE::NearestPoints` (shape_nearest_points.cpp:925, shape_nearest_points p001; production `deferred_line_chain_nearest_points`); the continuation runs in-crate with a supplied outline and callee, and no oracle case reaches it while both defer |
| `Collide( const VECTOR2I& )` | `collide_point_impl` | `minDist`, the box test, the large-radius segment branch (actual before location), the `CIRCLE` nearest point, `KiROUND` of the distance, the zero-distance recomputation, the angle test for open arcs (location before actual) | none |
| `GetStartAngle`, `GetEndAngle`, `GetCenter`, `GetLength`, `GetCentralAngle`, `GetRadius` | same names | `VECTOR2L` differences; the straight-arc chord; closed 360, straight 0, `IsCCW` adjustment | none |
| `ConvertToPolyline` | `convert_to_polyline` | the one-segment test (short-circuited), the `double -> int` of `external_radius` for `GetArcToSegmentCount`'s parameter (refused when undefined, before the call), `n * 2`, the odd-index loop, both ends, `KiROUND( effectiveError )` | past one segment defers at `GetArcToSegmentCount` (geometry_utils p001) once its arguments are converted; the continuation (`seg360`, the second radius conversion, `CircleToEndSegmentDeltaRadius`) is written out |
| `Move`, `Rotate`, both `Mirror`, `Reverse`, `Reversed` | `move_impl`, `rotate_impl`, `mirror`, `mirror_seg`, `reverse`, `reversed` | the C++ member order; `Reverse` does not recompute | none |
| `sliceContainsPoint` | `slice_contains_point` | the `ca >= 0` loops (each runs at most once on normalised angles) | none |
| `TransformToPolygon` | `transform_to_polygon` | the whole body is one call | defers at `TransformArcToPolygon` (convert_basic_shapes_to_polygon p001); no Rust `SHAPE_POLY_SET` yet |

`impl ArcBoundingBox for ShapeArc` implements the `BOX2I_MINMAX( const SHAPE_ARC& )` boundary the
BOX2 header port left to this unit.

## Adapter and refusals

`port/oracle/shims/kimath_src_shape_arc.cpp` drives the genuine bodies with scripts (one arc,
up to 64 calls) and returns every reply, the final state (`m_bbox` read through a member pointer,
`sliceContainsPoint` called through one) and the `wxOnAssert` calls of shape_arc.cpp
(`kimathLogOverflow`'s `wxFAIL_MSG` belongs to util.cpp and is not recorded). The guards are in
`port/oracle/shims/shape_arc_guard.h`, shared with the shape header adapter: each replays the
integer arithmetic of a body and of its seg, circle, trigo, `SHAPE_CIRCLE` and BOX2 callees in
evaluation order (from the accepted adapters' guards) and refuses exactly the undefined
evaluations: `int`/`int64_t` overflow, `std::abs` of the minimum, the negation of `INT_MIN`,
floating-to-integer conversions of a NaN or out of range (`CIRCLE`'s and `SHAPE_CIRCLE`'s
radius, `SEG::Square( radius - aClearance )`, `m_width = aWidth`, `seg360`, the `VECTOR2D ->
VECTOR2I` of a NaN centre). Control flow comes from the genuine functions, called only after
their own guards. There is no verified-domain limit: the geometry_utils.cpp callees are defined
once their `int` arguments are, and are guarded that far.

Rust refuses the same operations itself (checked arithmetic, `double_to_int`), with
`invalid_input` "undefined shape_arc operation".

## Corpus and controls

`generate_cases.py` (exact integers and fractions only; no host libm, no float arithmetic beyond
exact conversions of representable values) writes 3430 cases and 719 controls:

- small arcs (points within 2^22, centre within 2^25.5): every `int` and `int64_t` operation of
  every call with operands within 2^22 stays below 2^60 (the largest are the canonical-line
  determinants, below 2^59.6) and every `KiROUND` operand below 2^29, so the request is defined.
  The arcs are known exactly: three-point, copy and default constructors, `Move`, both mirrors,
  quarter-turn rotations, centre/angle arcs with angles that are multiples of 180 degrees or not
  finite (`EDA_ANGLE::Normalize` folds them to 0), and the assertion path of the two-segment
  constructor; each is classified by the accepted geometry pure p001 generator's exact
  three-point replay (`arc_constructor`, `center_box`), imported unchanged.
- well-conditioned arcs (pairwise at least 2^10 apart, triangle sines at least 1/16, within
  3 * 2^20): from arbitrary rotations, mirrors about a line, the centre/angle constructor (radius
  2^10 to 2^19, sweep 20 to 340 degrees), the tangent constructor (lines 11.5 to 168.5 degrees
  apart through an exact `int` intersection, radius 2^10 to 2^14) and both `ConstructFrom*`
  with the same margins. Rounding moves each point by under one unit, so the small-arc bounds
  hold.
- limit arcs (the int limits, collinear and nearly collinear arcs whose centre is clamped near
  the limits): construction, `IsEffectiveLine`, `IsCCW`, `Move`, `Mirror` and quarter rotations
  replayed exactly; calls without `int` arithmetic on the centre; `Collide` on arcs whose radius
  is surely beyond `INT_MAX / 2` (the segment fallbacks: `center - m_start`, the seven
  `NearestPoint`s, each candidate's `minDist`, box test and `SquaredDistance`); and the early
  returns of `Intersect` / `IntersectLine`.
- hand cases: every getter, closed and collinear arcs, the polyline paths, the width conversions
  (NaN, infinities, `2^31`, and the truncations to `INT_MAX` and `INT_MIN`), `ConvertToPolyline`'s
  external radius just outside `int` (a control refused before the geometry_utils call) and just
  inside it (the call is reached; deferred in Rust), limits of `Move`,
  `Mirror`, `Rotate` and `minDist`; 24 malformed inputs with the adapter's messages.

An undecidable request is dropped. The oracle refused no public case and accepted no control.

## Floating point

Three kinds of double evaluation are distinguished.

- Admitted execution (both programs reply with a result): the radius, angles and distances are
  of finite values. `EDA_ANGLE::Normalize` folds non-finite angles to 0 before any rotation, and
  `EDA_ANGLE::Sin` and `Cos` return exact constants for 0, so `CalcArcCenter( start, end, angle )`
  with a non-finite angle returns the chord midpoint.
- Computations preceding an undefined-input refusal: a tiny *finite* angle can still give a NaN
  centre. `CalcArcCenter( (0, 0), (100, 0), 1e-200 degrees )` returns x NaN and y +infinity (in
  `VECTOR2D::Resize` the enormous length squares to infinity and the zero x component times
  infinity is NaN; the source's finiteness check of `d` comes before that overflow).
  `ConstructFromStartEndAngle` then converts the centre to `VECTOR2I`, which is undefined for a
  NaN, and both programs refuse there; the review's probes at 1e-20 to 1e-300 degrees with axial,
  unequal and diagonal chords matched, including the defined axial results.
- Computations preceding a logging deferral: the two-segment constructor's `distPC` of parallel
  or collinear lines (`aRadius / 0`, or `0 / 0` for radius 0) is infinite or NaN and reaches
  `KiROUND`, whose overflow log (`kimathLogOverflow`) is the math util unit's deferral; these are
  not in the public corpus.

No admitted result depends on which of two NaN operands the compiled code keeps: the tiny-angle
centre uses a cardinal rotation and finite-plus-NaN additions before its refused conversion, and
the tangent constructor's NaNs meet a finite operand before the first rounding defers. The
operation order is still the source's, and `-ffp-contract=off` forbids contraction.
`abs( sin( ... ) )` was checked in the oracle's shape_arc.cpp.o: `sin`, `andpd` (fabs), then
`divsd` of `(double) aRadius`.

## Evidence (local, diagnostic)

Extracted Ubuntu GCC 13.3 oracle in WSL with the hosted `GLIBC_TUNABLES` and `fma` bound to the
locked glibc 2.39 libm; hosted CI is the reference.

- this unit: 3430 cases, 3328 compared, 102 deferred (all `GetArcToSegmentCount`), 0 failures; 719
  controls refused identically by both programs (including the external radius outside `int`,
  which Rust formerly deferred).
- geometry pure p001: 7635 cases, 7635 compared (366 through a three-point arc, formerly
  deferred); 1127 controls (212 formerly `rust_unported`).
- shape headers p003: 4459 cases, 4375 compared, 84 deferred (none naming this unit; formerly
  103), 488 controls; no arc control is outside a verified domain.
- BOX2 util header: 16066 cases, 14609 compared, 1457 deferred (formerly 4 at `SHAPE_ARC::BBox`).
- shape_line_chain headers p004: unchanged (its corpus reaches no arc); the arc copy and `Move`
  continuations are covered by in-crate tests.
