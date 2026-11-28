<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# util.cpp logging: what its callers' recorded calls exposed

Unit: `libs.kimath.src.math.util.application.ui.p001` (`libs/kimath/src/math/util.cpp` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`), and the callers wired to its logging host in the
same change. Not a reference defect.

## Context

`kimathLogOverflow` used to be a typed deferral, so every case reaching a non-quiet `KiROUND`
overflow (2,854 public cases in seven units) compared nothing. Once the oracle reports the
`wxOnAssert` calls util.cpp makes (`port/oracle/kimath_log.h`) and the Rust shims record theirs,
each such reply carries the formatted messages in call order. Three things that were invisible
in the results became observable.

## 1. Guards that evaluate pinned bodies log too

Several adapters decide whether a request is defined by walking the pinned evaluation first:
trigo.cpp and trigo.h `guardRotateAbout` call `RotatePoint`, CIRCLE's guards call `Resize`,
`RotatePoint` and `KiROUND`, ELLIPSE's `point` guard calls `GetPointAtAngle` on a copy centred on
the origin, and util/BOX2's `BY_CENTER` guard evaluates `aSize / 2`. Each logged the same
overflow before the real call, so the first comparison showed every call twice on the oracle
side. Guards now run under `kimath_log::PAUSE`; the wrapped handler is still called, so the
process behaves as before, and only the real evaluation is reported.

## 2. Two-argument `KiROUND` sites are evaluated last to first

C++ leaves the order of a call's argument evaluations unspecified. With both arguments logging,
the oracle reported the later argument's call first. Observed in `round_box-0`
(`BOX2I( KiROUND( aBoxD.GetOrigin() ), KiROUND( aBoxD.GetSize() ) )` with
`VECTOR2I( KiROUND( vec.x ), KiROUND( vec.y ) )` inside): the oracle logged size.y, origin.y,
origin.x (size.x did not overflow); the port, evaluating in source order, logged the reverse.
GCC 13.3 on x86-64 evaluates call arguments right to left, so the port now evaluates the
second argument first at every such site: VECTOR2 `KiROUND( const VECTOR2D& )`,
`KiROUND( double, double )`, `operator/( double )` and the floating `operator+`/`operator-` for
integral vectors, integral `Resize` (rounding and negation of y, then x), BOX2 `KiROUND`, and the
clamped `CalcArcCenter( VECTOR2I, VECTOR2I, VECTOR2I )`. ELLIPSE<int>'s
`VECTOR2I( KiROUND( rx ), KiROUND( ry ) )` follows the same order, confirmed in its disassembly
below. The 30 log-order continuation cases (22 VECTOR2, 8 util/BOX2) log distinct values or NaN
signs from both components and compare exactly.

## 3. ELLIPSE<int> is compiled differently from ELLIPSE<double>

`port/findings/ellipse-target-ry-operand-order.md` fixed the operand order of `ry` from the
`ELLIPSE<double>` instantiation (packed `mulpd`/`subpd`/`addpd`). Its NaN selection was not
visible for `ELLIPSE<int>`, whose NaN offsets only reached `KiROUND` (returning 0 for either
sign). The overflow message prints `%f` of the value, so `nan` and `-nan` now differ.
`objdump -d` of `ELLIPSE<int>::GetPointAtAngle(EDA_ANGLE) const` in the GCC 13.3 oracle built
locally (the hosted compiler, `13.3.0-6ubuntu2~24.04.1`, with the oracle's flags) shows scalar
code:

```
mulsd  %xmm2,%xmm0      # ey * sinR   (xmm0 = ey, xmm2 = sinR)
mulsd  %xmm4,%xmm2      # sinR * ex   (sinR first)
mulsd  %xmm5,%xmm4      # ex * cosR
mulsd  %xmm5,%xmm6      # ey * cosR
movapd %xmm4,%xmm1
subsd  %xmm0,%xmm1      # rx = ( ex * cosR ) - ( ey * sinR )
movapd %xmm6,%xmm0
addsd  %xmm2,%xmm0      # ry = ( ey * cosR ) + ( sinR * ex )
ucomisd %xmm0,%xmm0     # KiROUND( ry ) first, then KiROUND( rx )
```

The 1.0 branch copies `ex` and `ey`, the -1.0 branch negates them with `xorpd`, as in the
`double` instantiation. SSE2 keeps the first source operand's NaN, so for a 270 degree rotation
of an infinite angle `ry` is `-nan` where the `double` order gives `nan`. The port now selects
the scalar order for `ELLIPSE<int>` (`EllipseCoord::SCALAR_ROTATION`) and rounds `ry` before
`rx`; the 28 ELLIPSE cases that differed only in a logged NaN sign compare exactly.

## Evidence and qualification

Local diagnostic run (WSL, extracted Ubuntu GCC 13.3, wx 3.2.9 and glibc 2.43 host libraries,
hosted `GLIBC_TUNABLES`, `fma` bound to the locked glibc 2.39 libm): every caller corpus and
control set agrees with zero failures; see the PR and the unit's VALIDATION.md for counts.
The reference is the hosted CI oracle (GCC 13.3, glibc 2.39, wx 3.2.4).
