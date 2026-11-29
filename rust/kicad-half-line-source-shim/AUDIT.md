# half_line.cpp source port audit

Unit `libs.kimath.src.geometry.half_line.application.ui.p001`:
`libs/kimath/src/geometry/half_line.cpp` at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`, ported
in `kicad_math::half_line_source` (`rust/kicad-math/src/half_line_source.rs`) as a free function
and methods of the header unit's `kicad_math::half_line::HalfLine`.

## Owned bodies

| Upstream | Rust | Branches and operations |
| --- | --- | --- |
| `VectorsInSameQuadrant( const VECTOR2I&, const VECTOR2I& )` | `vectors_in_same_quadrant` | `( ( aA.x >= 0 ) == ( aB.x >= 0 ) ) && ( ( aA.y >= 0 ) == ( aB.y >= 0 ) )`; zero counts as non-negative |
| `HALF_LINE::Contains( const VECTOR2I& )` | `HalfLine::contains` | `VectorsInSameQuadrant( m_seg.B - m_seg.A, aPoint - m_seg.A )` (two `int` `VECTOR2I` differences, both evaluated before the call), false when it fails; else `m_seg.LineDistance( aPoint ) <= 1` (`aDetermineSide` false) |
| `HALF_LINE::Intersect( const SEG& )` | `HalfLine::intersect_seg` | `aSeg.Intersect( GetContainedSeg(), false, true )`; `nullopt` for no intersection; `nullopt` when the crossing is not in the ray's quadrant (`int` differences `B - A`, `*intersection - A`); `nullopt` when `!aSeg.Contains( *intersection )` (threshold 3); else the crossing |
| `HALF_LINE::Intersect( const HALF_LINE& )` | `HalfLine::intersect_half_line` | `m_seg.Intersect( aOther.GetContainedSeg(), false, true )`; `nullopt` for no intersection; `nullopt` when the crossing fails this ray's quadrant test or, evaluated only after that passes (`||`), the other ray's |
| `HALF_LINE::NearestPoint( const VECTOR2I& )` | `HalfLine::nearest_point` | `int` differences `B - A` widened to `VECTOR2L`, `int64_t` `l_squared`, `A` for a zero length, `int` difference `aPoint - A` widened for `Dot`, `A` when `t < 0`, two `rescale<int64_t>`, `int64_t` sums, clamping `VECTOR2<int64_t> -> VECTOR2I` return |

The overload suffixes follow the accepted `SEG` and `LINE` ports. Each method reads `m_seg`
through `HalfLine::get_contained_seg` (and the other ray's for `Intersect( const HALF_LINE& )`).

Every branch is constructed by the corpus: every sign class of both `VectorsInSameQuadrant`
vectors (625 combinations of `INT_MIN`, -1, 0, 1, `INT_MAX` per component); points 0 to 3 units
off the line before, at and after the start for 16 directions (axes and diagonals included), so
`Contains` is decided by the quadrant test, by the distance limit 1 on either side and at the
start of rays with negative components; crossings exactly at and one unit next to the ray's start
for both `Intersect` overloads, with the other ray in both orientations and the roles swapped;
crossings behind the start, on the segment, and 1 or 2 units past a segment end (the `Contains`
threshold 3, squared distances 1 to 8); parallel, collinear and degenerate (point) rays and
segments, including the collinear midpoint of `SEG::Intersect`; near-parallel lines whose
crossing leaves the `int` range (`intersects` returns false); `NearestPoint` with `t < 0`,
`t == 0`, `t > 0`, rescale ties and a zero-length ray; and the clamping return.

## Callees and ownership

- `SEG::Intersect`, `SEG::Contains`, `SEG::LineDistance`, `SEG::SquaredDistance`: accepted seg.cpp
  port (`kicad_math::seg`, `libs.kimath.src.geometry.seg.application.ui.p001`), called unchanged.
- `rescale<int64_t>`: accepted util.cpp port (`math_util::rescale_i64_int128`, the Linux
  `__int128` branch of the reference).
- `VECTOR2I`/`VECTOR2L` arithmetic: accepted vector port (`libs.kimath.include.math.application.ui.p002`).
- `HALF_LINE` type, constructors, `GetStart`, `GetContainedPoint`, `operator==`, `GetContainedSeg`
  (geometry/half_line.h): owned by `libs.kimath.include.geometry.application.pure.p001`
  (`kicad_math::half_line::HalfLine`, #107). The bodies are methods of that type, not a duplicate;
  both adapters construct a genuine `HALF_LINE( const SEG& )` (`HalfLine::from_seg` in Rust) from
  the request's segment.
- `ClipHalfLineToBox` is not part of this unit. half_line.h:91 declares a global
  `ClipHalfLineToBox` that nothing in the pinned tree defines; the defined function is
  `KIGEOM::ClipHalfLineToBox` (shape_utils.h:107, shape_utils.cpp:161), owned by
  `libs.kimath.src.geometry.shape_utils.application.ui.p001`.

No `UNPORTED` deferral is reached by these bodies or their callees on the corpus paths. The one
deferral the callees can reach, the accepted `KiROUND` overflow log (`kimathLogOverflow`) of
`SEG::SquaredDistance`, needs a squared distance of exactly `2^63` as a double after the
`g > INT64_MAX` guard, which no case reaches.

## Input contract

The pinned evaluation is undefined only on signed overflow: the `int` differences passed to
`VectorsInSameQuadrant` and those of `NearestPoint`, and the `int64_t` products, differences and
sums of `intersects`, `SquaredDistance`, `LineDistance` and `NearestPoint`. Each is refused at the
first such operation with `SegError::Undefined` (reply `invalid_input` "undefined half_line
operation"); the adapter's guards refuse exactly the same requests
(`port/oracle/shims/half_line_source_p001.cpp`, the line.cpp adapter's SEG guards plus the
quadrant differences, in the body's order, the `||` short circuit included). A crossing
returned by `SEG::Intersect` is always in the `int` range, but its offset from the ray's start
need not be, so far crossings of near-parallel rays are controls. Defined conversions keep their
values (modular `int128 -> int64_t` in `rescale`, the clamping return of `NearestPoint`).

No floating-point value is observable: the owned bodies are integer only. In the disassembled
reference `half_line.cpp.o` (GCC 13.3, `-O3 -ffp-contract=off`) the only SSE instructions are
`movdqu`, `movaps`, `movq`, `movd` and `pshufd`, which copy `SEG` and `VECTOR2I` values; there is
no floating-point arithmetic or conversion. `SquaredDistance`'s double path, inside the accepted
seg port, only feeds the `Contains` comparison.

## Cases

`generate_cases.py` writes 8596 public cases and 1253 controls (1241 undefined evaluations, 12
malformed requests) from seed 2026112907 by exact integer replay, byte-identical on every host:
the families above, random rays at magnitudes 100, 10^6, 2^28 and the full `int` range, points
near random rays, and extreme coordinates only. Its SEG replay is copied from the line.cpp
generator so this unit's bytes do not depend on another unit's tool.
