# transform_trs.cpp source port audit

Unit `libs.kimath.src.geometry.transform_trs.application.ui.p001`:
`libs/kimath/src/geometry/transform_trs.cpp` at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`,
ported in `kicad_math::transform_trs` (`rust/kicad-math/src/transform_trs.rs`).

## Owned bodies

| Upstream | Rust | Operations |
| --- | --- | --- |
| `sameScale` (file-local) | `same_scale` | `std::abs( a - b ) <= 1e-9 * std::max( std::abs( a ), std::abs( b ) )` |
| `Apply( const VECTOR2D& )` | `apply_d` | `aPoint * scale` per axis, `RotatePoint( scaled, m_rotate )`, `+ VECTOR2D( m_translate )` |
| `Apply( const VECTOR2I& )` | `apply_i` | the `double` overload on `VECTOR2D( aPoint )`, `KiROUND` per component |
| `InverseApply( const VECTOR2D& )` | `inverse_apply_d` | `- VECTOR2D( m_translate )`, `RotatePoint( shifted, -m_rotate )`, `/ scale` per axis |
| `InverseApply( const VECTOR2I& )` | `inverse_apply_i` | the `double` overload, `KiROUND` per component |
| `RescaleAround` | `rescale_around` | copies `*this`, scales `m_scale * aS`, `int` offset `m_translate - aFixedPoint`, rotate by `-m_rotate`, `offset *= aS`, rotate back, `KiROUND( aFixedPoint + offset )` |
| `IsIdentity` | `is_identity` | zero translation, `m_rotate.IsZero()`, `HasUnitScale()`, short-circuit order |
| `IsUniformScale`, `HasUnitScale` | `is_uniform_scale`, `has_unit_scale` | `sameScale` of the scales, and of each with 1 |
| `ApplyLinearScale`, `InverseApplyLinearScale` | `apply_linear_scale`, `inverse_apply_linear_scale` | `m_scaleX` when uniform, else `( m_scaleX + m_scaleY ) / 2`; `aLength * scale`, `aLength / scale` |
| `operator==` | `PartialEq::eq` | every member with `==` |

## Minimum type co-port

`TRANSFORM_TRS`'s members, both constructors (`TRANSFORM_TRS()`, `TRANSFORM_TRS( aTranslate,
aRotate, aScaleX, aScaleY )`) and its four getters come from `geometry/transform_trs.h`, owned by
`libs.kimath.include.geometry.application.pure.p002` (todo, unclaimed), and are recorded in that
unit's notes. Its setters stay with it; Rust's `!=` is the negation of the ported `operator==`,
which is exactly the header's inline `operator!=`. The `default` and `eq-default*` cases check the
co-ported default constructor against the oracle.

## Floating point

Disassembled from the oracle's `transform_trs.cpp.o` (GCC 13.3, `-O3 -ffp-contract=off`):
`Apply` is `mulpd` with `aPoint` as destination and `addpd` with the converted translation as
destination; `InverseApply` is `subpd` and `divpd` with the point as destination and `xorpd` for
`-m_rotate`; `RescaleAround` computes `m_scale * aS` with `m_scale` as destination but
`offset *= aS` with `aS` as destination (`mulpd` of the `aS` pair by the offset), and adds the
offset to the converted fixed point; `ApplyLinearScale` computes `( m_scaleX + m_scaleY )` then
multiplies by 0.5 (`/ 2`, identical for every operand) and multiplies `scale * aLength` with
`scale` as destination; `InverseApplyLinearScale` divides `aLength / scale`. Every integer result
evaluates `KiROUND( r.y )` before `KiROUND( r.x )`. The Rust port evaluates each in that order
through `fp`; `RotatePoint( double*, double*, ... )` is the accepted trigo.cpp port.

## Callees and ownership

- `RotatePoint( VECTOR2D&, const EDA_ANGLE& )`: trigo.h port over trigo.cpp (accepted).
- `EDA_ANGLE` construction, `IsZero`, `operator-`, `operator==`: geometry header port (accepted).
- `KiROUND`: util.h port. A saturating `KiROUND` (a NaN, or a value beyond the `int` range) logs
  through `kimathLogOverflow`, which defers to `libs.kimath.src.math.util.application.ui.p001`
  (in review as PR #111); the oracle returns the saturated value.

## Input contract

The only undefined operation is the `int` difference `m_translate - aFixedPoint` of
`RescaleAround`, refused with `TrsError::Undefined` (reply `invalid_input` "undefined transform
operation") by both programs. Everything else is defined for every input.

## Callers

`git grep` on accepted `rust` (`a8c7c72535`) finds no `UNPORTED` tag or `Unported` error naming
this unit: 0 deferrals before, 0 after.

## Math util logging wiring

`apply_i_with`, `inverse_apply_i_with` and `rescale_around_with` take the util.cpp logging host
(`KimathLog`); `round_xy` rounds and logs `y` before `x`. The shim runs with the recording host by
default (`src/kimath_log.rs` of `kicad-math-util-shim`, `--kimath-log=deferred` for the production
host), as the oracle adapter, registered through `kimath_log::Logged`, reports the `wxOnAssert`
calls its requests make. The 1,609 former `kimathLogOverflow` deferrals (759 `apply_i`, 694
`inverse_apply_i`, 156 `rescale_around`) now compare with their saturated coordinates and logged
calls: 8,332 of 8,332 cases. With the production host exactly those 1,609 defer at util.cpp's
`wxOnAssert`; `logging_cases_continue_or_defer_with_the_selected_host` replays the corpus with
both hosts. The controls are unchanged (their undefined `int` difference precedes any rounding).
Earlier counts in this file are historical. Local GCC 13.3 diagnostic run; hosted CI is the
reference. See `port/findings/transform-trs-logging-wiring-addendum.md`.
