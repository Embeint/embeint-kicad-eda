# grid_geometry.cpp source port audit

Unit `libs.kimath.src.geometry.grid_geometry.application.ui.p001`:
`libs/kimath/src/geometry/grid_geometry.cpp` at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`,
ported in `kicad_math::grid_geometry` (`rust/kicad-math/src/grid_geometry.rs`) as methods of the
header-owned `GridGeometry`.

## Owned bodies

| Upstream | Rust | Branches and operations |
| --- | --- | --- |
| `GRID_GEOMETRY::Snap` | `snap`, `snap_with` | `local = GetRotated( aPoint - origin, EDA_ANGLE( -orientation, RADIANS_T ) )`; POLAR: non-positive pitch returns `aPoint`, `hypot`, `maxRIdx`, clamped radius index, `atan2` shifted by `2 * M_PI` when negative, `maxPIdx`, clamped spoke index, `rIdx * dr`, `pIdx * dPhi`, `cos`/`sin` (one `sincos`); CARTESIAN: non-positive pitch returns `aPoint`, `nX`, `nY`, indices clamped to `-n..n`; `default:` `wxFAIL_MSG` then `return aPoint`; rotate back and add `origin` |
| `GRID_GEOMETRY::Contains` | `contains`, `contains_with` | POLAR: `r > extent.x + aTolerance` rejects, the `while( phi < 0 )` shift, `phi <= std::abs( phiMax )`; CARTESIAN: the four tolerance comparisons; `default:` `wxFAIL_MSG` then `return false`; the default `aTolerance = 0.0` (`contains_default` requests) |
| `GRID_GEOMETRY::Area` | `area`, `area_with` | POLAR `0.5 * x * x * std::abs( y )`; CARTESIAN `std::abs( 4.0 * x * y )`; `default:` `wxFAIL_MSG` then `return 0.0` |

Every branch is constructed: both named kinds and six unnamed `KIND` values (`2`, `3`, `-1`, `7`,
`INT_MAX`, `INT_MIN`, which the `int`-based `enum class` holds) on all three bodies; zero, negative,
`-0.0`, NaN and infinite pitches; extents in `(-1, 0]` (truncated to 0, defined) and below; the
spoke clamp; signed-zero axes in `atan2`; rounding ties; exact (0, 90, 180, 270 degree and
non-finite) and general orientations.

## Floating point

Disassembled from the oracle's `grid_geometry.cpp.o` (GCC 13.3, `-O3 -ffp-contract=off`):
`aPoint - origin` is `subpd` with `aPoint` as destination; `EDA_ANGLE( v, RADIANS_T )` is
`v / DEGREES_TO_RADIANS`; `-orientation` is `xorpd`; the polar candidate is
`cos( phiQ ) * rSnapped` (cos the destination) and `rSnapped * sin( phiQ )`, after one call of
glibc `sincos`; `rIdx * dr` and `pIdx * dPhi` have the converted index as destination; the
cartesian candidate is `mulpd` with the indices as destination; the final `+ origin` is `addpd`
with `origin` as destination; `Area` multiplies left to right with the constant first and
`std::abs` is `andpd`. The Rust port evaluates each in that order through `fp` (the NaN rules of
x86-64 SSE2). `std::hypot`, `std::atan2` and `sincos` are the glibc 2.39 backends through
`reference_libm` (`hypot` and `sincos` forwarders added; no new backend). `std::round` is exact
and only feeds an `int` cast, so `f64::round` (half away from zero) is equivalent.

## Callees and ownership

- `GridGeometry`, `GridKind`, `TakesPrecedenceOver`: `libs.kimath.include.geometry.application.ui.p001`
  (accepted). `GridKind` becomes a newtype over a private underlying `int` (`CARTESIAN`, `POLAR`,
  `from_underlying`, `underlying`), so it holds every value of the C++ `KIND` with exactly one
  representation: every public construction of 0 and 1 (the constants, `from_underlying`, also
  in a `const`, `Default`, the default `GridGeometry`) is the named kind, compares and hashes
  equal, and takes the named branches; only other values reach `default:`
  (`rust/kicad-math/tests/grid_geometry_kind.rs`; `compile_fail` examples show the constructor
  and field are private). Review of e313f986f4 found the earlier public `GridKind::Unnamed(i32)`
  allowed `Unnamed(0)`/`Unnamed(1)`, which deferred at `wxOnAssert` where C++ is defined.
- `GetRotated( const VECTOR2D&, const EDA_ANGLE& )`: trigo.h port; `RotatePoint( double*, double*,
  const EDA_ANGLE& )`: trigo.cpp port (accepted).
- `EDA_ANGLE` construction and `Normalize` (a non-finite angle folds to 0): geometry header port.
- `wxOnAssert`: a host effect. The production host defers (`unported`, upstream `wxOnAssert`, this
  unit); `--assert-host=returning` records the exact `wxOnAssert` arguments and returns, as wx's
  default handler does in the reference process.

## Input contract

`Snap` is undefined for a `static_cast<int>` of a NaN or a value whose truncation leaves the `int`
range, `-INT_MIN`, and a `std::clamp` with `hi < lo`; it is refused there with
`GridError::Undefined` (reply `invalid_input` "undefined grid operation"). The oracle guard
evaluates the same expressions with the genuine callees before calling `Snap`. `Contains` and
`Area` are defined for every input.

## Callers

`geometry_headers::GridGeometry::takes_precedence_over` deferred at `GRID_GEOMETRY::Area`
(`UNPORTED(libs.kimath.src.geometry.grid_geometry.application.ui.p001)`), the only accepted
deferral naming this unit: 48 geometry header cases before, 0 after. 300 `grid-area-*`
continuation cases (equal priorities, both kinds, ties, signed, infinite and NaN extents) were added
to that unit's generator; its other cases are unchanged.

## Cases

`generate_cases.py` writes 3943 public cases and 1622 controls (1610 undefined `Snap`
evaluations, 12 malformed requests) from seed 20261129, byte-identical on every host; 67 random
requests the libm-free bounds cannot classify are dropped. 30 public cases (the unnamed kinds)
defer at the production `wxOnAssert`.
