# line.cpp source port audit

Unit `libs.kimath.src.geometry.line.application.ui.p001`: `libs/kimath/src/geometry/line.cpp` at
pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`, ported in `kicad_math::line_source`
(`rust/kicad-math/src/line_source.rs`) as methods of `kicad_math::line::Line`.

## Owned bodies

| Upstream | Rust | Branches and operations |
| --- | --- | --- |
| `LINE::Intersect( const SEG& aSeg )` | `Line::intersect_seg` | `aSeg.Intersect( m_seg, false, true )`; no intersection returns `nullopt`; an intersection is returned only when `aSeg.Contains( *intersection )` (default threshold 3), else `nullopt` |
| `LINE::Intersect( const LINE& aOther )` | `Line::intersect_line` | `aOther.m_seg.Intersect( m_seg, false, true )`, unchanged |
| `LINE::Distance( const VECTOR2I& )` | `Line::distance` | `m_seg.LineDistance( aPoint )`, `aDetermineSide` defaulted to false |
| `LINE::NearestPoint( const VECTOR2I& )` | `Line::nearest_point` | `int` differences `B - A` (x then y), `int64_t` `l_squared`, early return of `A` for a zero length, `int` difference `aPoint - A` widened to `VECTOR2L` for `Dot`, two `rescale<int64_t>`, `int64_t` sums, clamping `VECTOR2<int64_t> -> VECTOR2I` return conversion |

Every branch is constructed by the corpus: crossings on and off the segment (including the
threshold-3 boundary at squared distances 1 to 8 from a segment end), parallel non-collinear
lines, collinear lines (the midpoint of the start points, KiROUND half away from zero) and their
degenerate point starts, near-parallel lines whose crossing leaves the `int` range (`intersects`
returns false), zero-length lines in `NearestPoint` and `LineDistance`, rescale ties, and
projections clamped by the return conversion.

## Callees and ownership

- `SEG::Intersect`, `SEG::Contains`, `SEG::LineDistance`, `SEG::SquaredDistance`: accepted seg.cpp
  port (`kicad_math::seg`, `libs.kimath.src.geometry.seg.application.ui.p001`), called unchanged.
- `rescale<int64_t>`: accepted util.cpp port (`math_util::rescale_i64_int128`, the Linux
  `__int128` branch of the reference).
- `VECTOR2I`/`VECTOR2L` arithmetic: accepted vector port (`libs.kimath.include.math.application.ui.p002`).
- `LINE` type, constructors, `operator==`, `GetContainedSeg` (geometry/line.h): owned by
  `libs.kimath.include.geometry.application.pure.p001` (`kicad_math::line::Line`, #107). No owned
  body calls an inline `LINE` member; each reads only `m_seg` (and `aOther.m_seg`), through
  `Line::get_contained_seg`. The bodies are methods of that type, not a duplicate of it; both
  adapters construct a genuine `LINE( const SEG& )` (`Line::from_seg` in Rust) from the request's
  segment. The first merge (#112) took the segment as receiver because the type was not yet on
  `rust`; the follow-up attached the same bodies as methods and removed those functions.

No `UNPORTED` deferral remains in these bodies or their callees on the corpus paths.

## Input contract

The pinned evaluation is undefined only on signed overflow: the `int` differences of
`NearestPoint`, the `int64_t` products, differences and sums of `intersects`, `SquaredDistance`,
`LineDistance` and `NearestPoint`. Each is refused at the first such operation with
`SegError::Undefined` (reply `invalid_input` "undefined line operation"); the adapter's guards
refuse exactly the same requests (`port/oracle/shims/line_source_p001.cpp`, the seg adapter's
guards restricted to these paths). Defined conversions keep their values (modular `int128 ->
int64_t` in `rescale`, the clamping return of `NearestPoint`). No floating-point result is
observable: `SquaredDistance`'s double path only feeds the `Contains` comparison.

## Cases

`generate_cases.py` writes 3888 public cases and 489 controls (480 undefined evaluations, 9
malformed requests) from seed 20261129 by exact integer replay, byte-identical on every host:
hand-picked lines and points (axes, diagonals, degenerate, `INT_MIN`/`INT_MAX` corners), the
Contains threshold family, rescale ties, collinear and parallel families, near-parallel lines with
far crossings, random lines at magnitudes 100, 10^6, 2^28 and the full `int` range, and extreme
coordinates only.
