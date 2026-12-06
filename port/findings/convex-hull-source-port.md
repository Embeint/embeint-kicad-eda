<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Convex hull source port

Unit: `libs.kimath.src.geometry.convex_hull.application.ui.p001`.
Reference: KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`,
`libs/kimath/src/geometry/convex_hull.cpp:1:159`.

| Owned definition | Implementation and successful observation | Remaining boundary |
| --- | --- | --- |
| `compare_point` | Lexicographic x/y sort; all orderings of a four-point grid multiset | No missing body |
| `cross_product` | int subtraction before widening; checked i64 determinant; lower and upper turn branches | Undefined signed arithmetic is refused |
| vector `BuildConvexHull` | Input copy before output changes, aliased input, early return, both chains, final closing-point removal | Host allocation failures are typed errors |
| polygon `BuildConvexHull` | Forwards zero position and angle through canonical overload | Member fixture does not qualify polygon constructors |
| transformed `BuildConvexHull` | Collect every outline point, ignore holes, call hull, rotate then translate each output point; retained output and non-cardinal rotations | Production wx assertions defer to the accepted math-util owner; explicit diagnostic host compares the continuation |

All owned bodies and continuations are implemented. No unavailable owned body is replaced
with a default success. The dependency graph's three hard dependencies are already accepted
partial units. No type co-port or owning-unit metadata edits are needed. Search of existing
Rust sources found no `UNPORTED` convex-hull callers to wire; declaration-only convex-hull
header ownership remains unchanged.

The native closure adds only the new adapter: the genuine convex_hull.cpp is already a
unique source in the upstream kimath archive. A final adapter archive avoids changing
accepted direct-object suffixes or earlier weak template selection. An actual-graph audit
checks both links, one kimath source compilation, one adapter compilation and seven
missing/duplicate/wrong-archive link mutations. Source, compiler flags, runtime and library
transport requirements are retained.

The fixed-seed corpus covers empty/singleton/identical/collinear, grid permutations,
unsorted/random/large, full int limits, aliased vectors, multiple outlines/holes, default and
explicit transforms, unused nonfinite angles, diagnostic logging and production deferral.
Undefined/malformed inputs are separate controls, each with an immediate successful followup.
Exact native/wasm comparison and qualified target evidence are required; no golden is added.

Initial scoped Rust tests, fmt and clippy with warnings denied pass. Native compilation,
all CTests and replay, exact MSRV/wasm checks, current-head target CI and separate review
are pending at this checkpoint. Local GCC15/glibc2.43/wx3.2.9 is diagnostic, not target
qualification. Later evidence will be recorded in a new addendum rather than editing an
accepted finding.
