# transform_trs.cpp source port

Unit `libs.kimath.src.geometry.transform_trs.application.ui.p001`
(`libs/kimath/src/geometry/transform_trs.cpp`, pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`).

## Type co-port

The `TRANSFORM_TRS` members, both constructors and the four getters are inline in
`geometry/transform_trs.h`, owned by `libs.kimath.include.geometry.application.pure.p002`, which is
todo and unclaimed (no open PR). They are the minimum needed to construct the receiver and read
`RescaleAround`'s result, are co-ported in `kicad_math::transform_trs::TransformTrs` and are
recorded in that unit's notes; the setters stay with it.

## Compiled operand order

Two products put the right-hand C++ operand in the destination register, so its NaN survives
over the left one's: `offset.x *= aSx` in `RescaleAround` (GCC multiplies the `( aSx, aSy )` pair
by the offset) and `aLength * scale` in `ApplyLinearScale`. The others keep the left operand:
`aPoint * m_scale`, `m_scale * aS`, the subtraction and division of `InverseApply`, and the
additions of the translation or fixed point (always finite). Each `VECTOR2I( KiROUND( r.x ),
KiROUND( r.y ) )` evaluates the `y` component first; that order is observable only through the
`kimathLogOverflow` calls once logging is ported (PR #111), and is kept.

`( m_scaleX + m_scaleY ) / 2` is compiled as a multiplication by 0.5, which is exact and gives the
same bits as the division for every operand.

## Deferrals

A `KiROUND` that saturates (a NaN, or a value beyond the `int` range: huge scales, `INT_MAX`
translations, infinities) logs through `kimathLogOverflow`, which the Rust port defers to the math
util unit: 759 `apply_i`, 694 `inverse_apply_i` and 156 `rescale_around` cases (1609 of 8332).
Each of those operations also has hundreds of successful cases (903, 968 and 274).

## Evidence

Local diagnostic run (extracted Ubuntu GCC 13.3 oracle on WSL, hosted `GLIBC_TUNABLES`, libm
bound to glibc 2.39): 8332 cases, 6723 compared, 1609 deferred (`kimathLogOverflow`), 0 failures;
142 controls (130 overflowing `RescaleAround` differences, 12 malformed) refused identically.
Hosted CI on the PR head is the reference.
