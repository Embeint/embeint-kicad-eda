# grid_geometry.cpp source port

Unit `libs.kimath.src.geometry.grid_geometry.application.ui.p001`
(`libs/kimath/src/geometry/grid_geometry.cpp`, pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`).

## Unnamed KIND values and wxOnAssert

`GRID_GEOMETRY::KIND` is an `enum class` over `int`, so any `int` is a valid value; one other
than `CARTESIAN` (0) or `POLAR` (1) takes each body's `default:` branch, `wxFAIL_MSG`. The
accepted header port's `GridKind` held only the two named values; it gains `Unnamed(i32)`
(`GridKind::from_underlying`), which only the out-of-line bodies distinguish. `wxFAIL_MSG` calls
`wxOnAssert` when a handler is installed (the oracle's default handler returns). As in the
include/font port, the production Rust host defers there (30 public cases), and a returning host
records the exact arguments (line 86/119/136, function `Snap`/`Contains`/`Area`, condition
`"Assert failure"` in quotes, the `wxT` message) and continues to the `return`; with it every
case compares, assertions included.

## Snap's undefined domain

Snap casts four doubles to `int` and clamps two of them: a NaN index (from a NaN or infinite
rotated point, a NaN pitch that passes the `<= 0.0` test, or `inf / inf`), an index whose
truncation leaves the `int` range (a tiny pitch), `-nX` for `nX == INT_MIN`, and `std::clamp`
with `hi < lo` (an extent at or below `-pitch`, so `maxRIdx`, `maxPIdx` or `nX` is negative; a
violated precondition) are undefined. An extent in `(-pitch, 0]` truncates to 0 and is defined.
An infinite pitch is defined: indices of 0 and a `0 * inf` NaN candidate.

`EDA_ANGLE::Normalize` folds a non-finite angle to 0 (`foldToTwoPeriods`), so a NaN or infinite
orientation does not rotate; the first generator draft treated it as a NaN rotation, and the Rust
port's refusal check caught the disagreement before any oracle run.

## Floating-point order

From the disassembly of the oracle's `grid_geometry.cpp.o`: `aPoint - origin` and the final
`origin + rotated` have `aPoint` and `origin` as destinations; the polar candidate is
`cos( phiQ ) * rSnapped` and `rSnapped * sin( phiQ )`, with `cos` and `sin` merged into one glibc
`sincos`. `reference_libm` gains forward-only `sincos` and `hypot` (existing glibc 2.39 backends).
`Area` multiplies left to right with the constant first.

## Evidence

Local diagnostic runs (extracted Ubuntu GCC 13.3 oracle on WSL, hosted `GLIBC_TUNABLES`, the
oracle's `hypot`, `atan2`, `sin`, `cos`, `sincos` and `fma` bound to the locked glibc 2.39 libm):
3943 cases, 3913 compared, 30 deferred at `wxOnAssert`, 0 failures; with a returning assertion
host 3943 compared; 1622 controls refused identically by both programs and both hosts. The same
comparison with the host's glibc 2.43 libm also matched. Hosted CI on the PR head is the
reference.
