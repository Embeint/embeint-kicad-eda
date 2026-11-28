# line.cpp source port

Unit `libs.kimath.src.geometry.line.application.ui.p001` (`libs/kimath/src/geometry/line.cpp`,
pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`).

## The LINE type stays with its header owner

`LINE` (`geometry/line.h`: the `SEG m_seg` member, both constructors, `operator==`,
`GetContainedSeg`) belongs to `libs.kimath.include.geometry.application.pure.p001`, which is in
open PR #107 and not on `rust`. The four line.cpp bodies call none of those inline members; each
reads only `m_seg` (and `aOther.m_seg`). The port therefore implements the bodies on the line's
segment (`kicad_math::line_source`, receiver `line_seg: &Seg`) rather than co-porting or
duplicating the type, and the oracle adapter builds a genuine `LINE( const SEG& )` from the same
segment. When the header unit lands, each `Line` method is `body( self.get_contained_seg(), ... )`;
that wiring, not a missing body, is why the unit stays partial.

## Undefined domain

`NearestPoint` differs from `SEG::NearestPoint` in more than the clamp: its direction is
`VECTOR2L d( B.x - A.x, B.y - A.y )`, an `int` subtraction widened afterwards, and the point
offset `aPoint - A` is an `int` `VECTOR2I` difference before `Dot` widens it. Both overflow for
coordinates a full `int` range apart (for example `A = (-1, 0)`, `B = (INT_MAX, 0)`), where the
seg.cpp body, which widens first, is defined. Those requests are controls refused by both
programs. `l_squared` overflows only for `d = (INT_MIN, INT_MIN)`, and `d.Dot()` only when both
products are `2^62`.

The result of `NearestPoint` can lie outside the `int` range (a line near a corner of the
coordinate square and a point across it); the `VECTOR2<int64_t>` to `VECTOR2I` return conversion
clamps it, which is defined. 18 public cases exercise the clamp.

## Evidence

Local diagnostic run (extracted Ubuntu GCC 13.3 oracle, WSL, hosted `GLIBC_TUNABLES`): 3888 cases,
3888 compared, 0 deferred, 0 failures; 489 controls (480 undefined, 9 malformed) refused
identically by both programs. Hosted CI on the PR head is the reference.
