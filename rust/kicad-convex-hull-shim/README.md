<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Convex hull source adapter

Unit `libs.kimath.src.geometry.convex_hull.application.ui.p001` owns all five definitions
in the pinned 159-line `convex_hull.cpp`. The portable implementation lives in
`kicad_math::convex_hull`, on the canonical vectors, polygon sets, line chains and rotation.

Each JSONL request uses the shared `{unit,case,input}` envelope. Input operations:

| op | Required fields | Optional fields |
| --- | --- | --- |
| `points` | `points` (array of `[x,y]`) | `initial` output points |
| `in_place` | `initial` (aliased input/output vector) | none |
| `polygons` | `polygons` | `initial` |
| `transformed` | `polygons`, `position` (`[x,y]`), `angle` (16 lower-case IEEE double hex digits in degrees) | `initial`, `diagnostic_host` (default false) |

`polygons` is an array of polygons, each an array of contours, each an array of points.
Only the first contour (outline) is read. Missing contours are undefined; an empty outline is
valid. Points and initial output together are limited to 4,096; polygons and contours each
to 64. These are request resource limits, not bounds on the portable algorithm's domain.

The native adapter constructs genuine objects and installs contour point member fixtures;
the Rust fixture uses accepted `ShapePolySet` and `ShapeLineChain::from_members` accessors.
This qualifies the convex hull's use of real object types and point access, not polygon
construction, `Append`, cached boxes, arcs, triangulation or unrelated virtual methods.
Hole points are intentionally unread, including full-range values.

The result is `{points:[...]}` in exact reference order. Empty and singleton inputs leave
old output unchanged. Polygon overloads then rotate that output and add position, even if
no outline point was collected. A run of identical points preserves two identical points
(the algorithm removes only its final closing point); no deduplication fix is applied.

The production rotation host defers at an unported wx assertion effect when rounding logs
an overflow, with the actual math-util owner. `diagnostic_host:true` explicitly records and
returns at this boundary to compare the genuine clamped result, later translation and later
points. These diagnostic observations do not qualify the production wx host. The native
adapter's existing `kimath_log` scope records real events; guard evaluations pause recording.

The C++ guard checks only reached signed arithmetic. KiROUND handles NaN by logging and
returning zero, so nonfinite rotations with nonempty output are defined host-boundary cases. Integer
coordinate subtraction happens *before* the widening casts. A two-point full-range input
is defined, while a third point can reach an overflowing subtraction. Every defined reply
comes from unchanged `BuildConvexHull` in `libkimath.a`, never the guard replay.

The new adapter is compiled once as a final static archive shared by both oracle executables.
All accepted direct-object orders and archive ordering are preserved. CTest checks the
genuine source/adapter ownership, both actual links and seven graph mutations.

Generate/check cases with `generate_cases.py [--check]`. The corpus contains only fixed-seed
public geometry. `compare_controls.py` checks every separate refusal followed immediately
by a successful request in the same process. With `--replay-dir`, it also saves the complete
ordered native stream and comparison report. The import-free wasm example replays exactly
that stream. No golden is proposed. Qualified hosted runtime and independent review remain
required before readiness.

Two separate controls reach undefined translation only after a production host deferral.
Their native undefined-domain refusal and Rust's earlier precise deferral are recorded
separately; diagnostic-host versions reach the matching refusal. They never count as
successful comparisons or as public source deferrals.
