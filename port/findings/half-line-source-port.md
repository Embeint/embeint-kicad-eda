# half_line.cpp source port

Unit `libs.kimath.src.geometry.half_line.application.ui.p001` (`libs/kimath/src/geometry/half_line.cpp`,
pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`).

## Bodies on the header unit's type

`HALF_LINE` (`geometry/half_line.h`) belongs to `libs.kimath.include.geometry.application.pure.p001`,
which has landed (#107) as `kicad_math::half_line::HalfLine`. The four out-of-line members are
methods of that type in `kicad_math::half_line_source`, as the line.cpp bodies are methods of
`Line` (#116): `HalfLine::contains`, `intersect_seg`, `intersect_half_line` and `nearest_point`.
`VectorsInSameQuadrant` is a free function there. Both adapters build each ray with the genuine
`HALF_LINE( const SEG& )` constructor.

## The quadrant test at the start and on the axes

`VectorsInSameQuadrant` treats zero as non-negative. A ray whose direction has a negative
component therefore does not contain its own start point (`aPoint - A` is `(0, 0)`), and a ray
along an axis (a zero component) does not contain points one unit off its line on the negative
side, though their line distance is within the limit of 1. Both `Intersect` overloads reject
crossings at the start of such rays in the same way. These are pinned behaviours, exercised by the
corpus and reproduced exactly; they are not recorded as reference defects.

## Undefined domain

Besides the `NearestPoint` differences it shares with `LINE::NearestPoint` (`int` `B - A` and
`aPoint - A` before widening), every body passes `int` `VECTOR2I` differences to
`VectorsInSameQuadrant`. `SEG::Intersect` returns crossings in the `int` range, but the offset
of a far crossing from the ray's start can overflow `int`: near-parallel rays at the full
coordinate range are controls refused by both programs. In `Intersect( const HALF_LINE& )` the
other ray's differences are evaluated only when the first test passes (`||`), and both the guard
and the port follow that order.

## Header declaration without a definition

`half_line.h:91` declares a global `std::optional<SEG> ClipHalfLineToBox( const HALF_LINE&, const
BOX2I& )`. Nothing in the pinned tree defines it; the defined function is
`KIGEOM::ClipHalfLineToBox` (`shape_utils.h:107`, `shape_utils.cpp:161`), owned by
`libs.kimath.src.geometry.shape_utils.application.ui.p001`, and the pinned callers
(`construction_geom.cpp`, `graphic_extend.cpp`) call that one. The unused declaration has no
behaviour to port. The header module's documentation, which attributed the function to
half_line.cpp, now points to shape_utils.

## Callers

No accepted unit defers to this unit: `git grep "libs.kimath.src.geometry.half_line"` finds no
`UNPORTED` tag or `Unported` error on `rust`. The units that call these bodies
(`corner_operations`, `intersection`, `shape_utils`) are still `todo`. Caller deferrals naming
this unit are 0 before and 0 after.

## Evidence

Local diagnostic run (extracted Ubuntu GCC 13.3.0-6ubuntu2~24.04.1 oracle built from `prepare.py`
at the head, WSL glibc 2.43 host with the hosted `GLIBC_TUNABLES`, all 25 libm imports of the
oracle bound by an `LD_PRELOAD` forwarder to the locked glibc 2.39 libm, sha256 `5dcc4d25...994a`,
checked with `LD_DEBUG=bindings`): 8596 cases, 8596 compared, 0 deferred, 0 failures, oracle and
Rust output both sha256 `59a079ed...128d`; 1253 controls (1241 undefined, 12 malformed) refused
identically by both programs; every case and control identical in import-free wasm. Hosted CI on
the PR head is the reference.
