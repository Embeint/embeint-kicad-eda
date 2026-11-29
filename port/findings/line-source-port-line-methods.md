# line.cpp source port: bodies attached to Line

Addendum to `port/findings/line-source-port.md` for unit
`libs.kimath.src.geometry.line.application.ui.p001` (pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`).

The header unit `libs.kimath.include.geometry.application.pure.p001` has landed (#107) with
`kicad_math::line::Line`. The four line.cpp bodies are now methods of that type, as the C++
declares them in `LINE`:

| Upstream | Rust |
| --- | --- |
| `LINE::Intersect( const SEG& )` | `Line::intersect_seg` |
| `LINE::Intersect( const LINE& )` | `Line::intersect_line` |
| `LINE::Distance( const VECTOR2I& )` | `Line::distance` |
| `LINE::NearestPoint( const VECTOR2I& )` | `Line::nearest_point` |

The overload suffixes follow the accepted `SEG` port. Each method reads `m_seg` through
`Line::get_contained_seg` (and the other line's for `Intersect( const LINE& )`); the bodies are
otherwise the merged ones, unchanged. The segment-receiver free functions are removed, as the
other source units extend their header types (`kicad_math::seg` on `Seg`,
`kicad_math::eda_angle_source` on `EdaAngle`). The Rust adapter now builds each `LINE` with
`Line::from_seg`, the `LINE( const SEG& )` constructor the oracle adapter uses; the protocol, the
cases and the controls are unchanged.

The header unit defers at none of these members: no `UNPORTED` tag on `rust` names the line.cpp
unit, so caller deferrals are 0 before and 0 after, and the header unit's 366 deferrals (all at the
three-point `SHAPE_ARC` constructor) are unchanged.

The line.cpp unit stays partial only because no golden is supplied; no deferral or method wiring
remains.
