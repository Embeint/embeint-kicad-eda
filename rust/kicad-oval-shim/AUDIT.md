<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Owned-body audit and qualification

The two definitions in pinned oval.cpp:1–158 are implemented completely. Canonical
types and algorithms are reused; no new point, oval, angle, segment or shape model
is introduced. The extractor's eight hard dependencies are accepted partial units.
No existing Rust `UNPORTED` caller for either helper was found. No open topic was
imported, and no unavailable constructor or dependency result is fabricated.

| Upstream body | Implemented behavior | Successful evidence | Remaining dependency |
| --- | --- | --- | --- |
| `ConvertToChain` | Checked B−A, clockwise 90-degree GetRotated, signed width/2 Resize, first point, both genuine center/start/180-degree arcs and Append calls, second side, SetClosed continuation | 206 exact complete chain states; vertices, both shape indices, arc start/mid/end/width, closed flag, width and cached box observed | 15 larger-cap cases reach `GetArcToSegmentCount(int,int,const EDA_ANGLE&)`, owned by `libs.kimath.src.geometry.geometry_utils.application.ui.p001`; later `CircleToEndSegmentDeltaRadius` remains the same owner's unavailable call. Both downstream continuations are implemented in accepted arc/chain code. |
| `GetOvalKeyPoints` | Signed integer halves, unconditional total length and rotation, all six independent flags, exact cardinal type choice, original insertion order and duplicate retention, unconditional cap-center distance, Normalize90 radial construction, both rotations and per-point center translation | 4,792 exact public replies: all 256 low-byte masks across 11 orientations, ignored uint32 high bits, full int32 widths, singleton/odd/negative widths, coordinate limits, translations, and fixed-seed values | Production wx logging host defers at its actual owner if reached; explicit recording host supports that continuation. No unavailable owned body. |

The segment is a real borrowed input fixture. Its explicit allocator is unused by
these helpers, and the tests do not claim Clone/allocation-host qualification.
The native adapter calls genuine unchanged oval.cpp in kimath. Before each call,
checked guards refuse only reached integer undefined behavior. Rotation, arc
construction and polygonization guards reuse the accepted genuine callees, pause
assertion recording, and supply no output values. Generated chain structures
have consistent bounded indices; the two caps bound Append and SetClosed storage.

Native build, all 42 CTests (including both new input and closure tests), and exact
replays bind clean compiled head `fad6596bae7dd56f03d62e39fd4eb15d06237052`, tree
`eade3cb550774e83b1c913f8895e0c001c60ddf8`, accepted base `81ef53d37291`.
The exported 1,296 pinned files were verified against raw native Windows Git;
all 305 native overlay hashes independently match that compiled head's Git blobs.
Both executable links retain accepted direct objects and adapter ordering, with
the new archive last. The closure CTest detects seven independent graph mutations.
There are **378 compilation entries**, not a claim that every optional target
was built. Embedded and file provenance agree, and 146 runtime library hashes
are retained. Full streams/binaries/build commands are preserved in the dedicated
Linux root `~/oval-p001-native-20261207/evidence-fad6` and the private Windows
`Temp/oval182/native-artifacts-fad6.tar.gz` archive.

Canonical partial comparison: **5,013 public cases, 4,998 exact, 15 deferred,
zero failures/unprocessed**. Another 38 refusal/protocol controls each have an
immediate successful followup; all 76 replies are exact. The full **5,089 replies**
match between Windows Rust 1.99.0, Linux Rust 1.99.1 and freshly executed
import-free wasm (Node 22.22.1/V8 12.4.254.21-node.35). Native C++ agrees on every
non-deferred row. Exact MSRV 1.85 tests, portable wasm check, fmt, clippy with
warnings denied, generator, unit/source accounting, golden policy, 49 planner/
transport/trigger regressions, all 47 workflow filters and actionlint pass.

The local native runtime is diagnostic GCC 15.2/glibc 2.43/wx 3.2.9. It does not
qualify the required hosted GCC 13.3/glibc 2.39/wx 3.2.4 runtime. The shared reusable
job retains exact public comparison, controls and wasm execution. The unit is
partial, the PR stays draft, and there is no golden. Target CI and separate
independent review remain required. Final publication adds only this audit,
compact evidence, a finding and the unit's status/notes to the compiled source.

## Corrected native guard and CI continuation

The original checkpoint above is historical. Boundary probes found that its
preflight checked B−A before calling `SEG::Length`, whose genuine inline body
evaluates **A−B**. For example, A=(0,0), B=(INT_MIN,0) has representable B−A but
overflows A−B. The Rust source already refused that undefined operation.
The native guard now checks A−B before Length, then B−A before GetAngle, in
source order. It adds no coordinate bound and does not change portable code.

The reusable job now explicitly requests `compare --partial` for this partial
unit. Every public row remains present and is processed; failures still fail the
job, and the 15 dependency deferrals stay distinct from exact comparisons.
The successful comparison can therefore reach the following controls and wasm
steps. No comparison tolerance or golden policy changes.

Clean corrected native checkpoint `eace658c2250ca048af865dfb5290ca32604c4f7`, tree
`8229ea521c54afcffa501d9c46516369b63a9abe`, passes a fresh genuine build and all
42 CTests. All original public results remain unchanged: 4,998 exact plus 15
geometry-utils deferrals over 5,013 requests, with zero failures/unprocessed.
Every original request/control row is retained in order. Seven additional
arithmetic refusals and four valid neighboring cases, each with an immediate
successful followup, extend controls from 76 to **98 rows**. The full **5,111
Windows/Linux/import-free wasm replies agree**; all 5,096 non-deferred replies
match genuine native C++.

Replaying all 19,551 requests preserved by the interrupted independent review
gives 18,524 exact comparisons and 1,027 actual-owner deferrals, zero mismatches.
All **244 former native-success/Rust-refusal mismatches are resolved**. These
are parent correction checks; a new full separate review remains required
because the first review did not complete. No failed review result is treated
as approval.

The corrected source/export/ELF/runtime evidence is independently bound in
`validation/2026-12-07-eace658c/`: 1,296 pinned blobs, 305 overlay blobs, 378
compilation entries and 146 runtime library hashes. Direct ELF SHA256:
`4d40a3835f00d6234016613380e9b11e208d48b5a057c456f994a3e669d7fbe8`.
Full corrected artifacts are preserved separately in
`~/oval-p001-correction-20261207/evidence-eace` and Windows
`Temp/oval182-correction/native-artifacts-eace.tar.gz` (SHA256
`752a703460785c14fd34c22ab3c8c17fff78a59b0ffee863d7cddee4bf156c70`).
Original roots, exports, artifacts, streams and interrupted-review evidence
remain untouched. Runtime remains diagnostic; final-head target CI, independent
review and golden qualification remain pending.
