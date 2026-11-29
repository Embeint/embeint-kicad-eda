# grid_geometry.cpp source port

Unit `libs.kimath.src.geometry.grid_geometry.application.ui.p001`
(`libs/kimath/src/geometry/grid_geometry.cpp`, pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`).

## Unnamed KIND values and wxOnAssert

`GRID_GEOMETRY::KIND` is an `enum class` over `int`, so any `int` is a valid value; one other
than `CARTESIAN` (0) or `POLAR` (1) takes each body's `default:` branch, `wxFAIL_MSG`. The
accepted header port's `GridKind` held only the two named values; it becomes a newtype over a
private underlying `int` with the constants `CARTESIAN` and `POLAR` (`GridKind::from_underlying`,
`underlying`), which only the out-of-line bodies distinguish. The private field gives each C++
value one Rust value: the first draft's public `GridKind::Unnamed(i32)` let a safe caller build
`Unnamed(0)` and `Unnamed(1)`, which reported the underlying values 0 and 1 but took the
`default:` branch (deferring at `wxOnAssert`, or returning 0 / false / the unchanged point with a
returning host) where C++ selects `CARTESIAN` and `POLAR`, and compared unequal to the named
kinds. The JSON shims always build kinds with `from_underlying`, so no corpus could reach it;
`rust/kicad-math/tests/grid_geometry_kind.rs` checks every public construction of 0 and 1. `wxFAIL_MSG` calls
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

After the `GridKind` correction and the merges of `origin/rust` `ea02fc4f1d` and `2e8c72c981`
(the same local setup, oracle `7fef45642e...`): grid 3943 cases (SHA-256 `3406519c46...`, unchanged), 3913
compared, 30 deferred at `wxOnAssert`, 0 failures; 3943 compared with the returning host; 1622
controls; geometry header unit 22499 cases, 21403 compared, 1096 deferred (`kimathLogOverflow`),
0 failures, 13 controls; import-free wasm replay of both units identical to native.
