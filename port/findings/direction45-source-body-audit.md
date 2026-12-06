# Initial trace body and reference boundary

Owner: `libs.kimath.src.geometry.direction_45.application.ui.p001`.
Pin: `4cf939778df04d2b747bb2c4714fc5014a7565c7`.

The owned `DIRECTION_45::BuildInitialTrace` definition is implemented in
`rust/kicad-math/src/direction45_source.rs`, using the accepted canonical types.

| Source operation | Implemented behavior | Evidence / remaining gate |
| --- | --- | --- |
| Defaults and initial direction | Undefined direction uses the requested start; defined direction overrides it, including nonstandard integer values | Focused tests and direction/mode matrix; genuine comparison pending |
| Extents and shortcuts | Subtract and absolute value before shortcuts; duplicate endpoints suppressed; diagonal shortcut excludes 90-degree modes | Degenerate, signed-range cases and overflow controls |
| Mitered 45/90 | Preserve intermediate point selection and append order | All quadrants and tangent signs |
| Rounded 45 | Both tangent signs and both starts; source expression order, mixed double/integer center conversion and y-before-x endpoint snapping | Small fillets and fixed-seed random cases; native bit comparison pending |
| Rounded 90 | Square arc returns before Simplify; all four nonsquare branches retain real arc and append calls | Square and asymmetric cases; extreme square classification pending |
| Unknown corner mode | Shortcuts still run; otherwise empty chain proceeds to Simplify | Full signed integer carrier cases |
| Final Simplify | Real accepted dependency, no replacement success | Every reached continuation implemented |

The actual missing dependency remains
`GetArcToSegmentCount(int, int, const EDA_ANGLE&)`, owned by
`libs.kimath.src.geometry.geometry_utils.application.ui.p001`, when accepted arc
polyline conversion reaches it. No missing owned body is hidden behind this
deferral. Production dependency hosts retain their existing effect boundaries.

The native numerical adapter invokes the genuine unchanged definition compiled
once in `kimath`. A separate guard-only inclusion redirects class names to
private wrappers and enables trapping undefined-arithmetic instrumentation.
Dependent arc and Simplify arithmetic use accepted guard rules. The preflight
runs in a child, returns no numerical state and cannot resume the shared stdin
loop. Unexpected exits/signals remain harness failures. Both actual executable
links and compilation ownership have focused audit/mutation checks.

This initial source audit is not native or target qualification. Current unit
status remains claimed until genuine comparisons, artifacts and counts are
recorded. No golden or acceptance is asserted.
