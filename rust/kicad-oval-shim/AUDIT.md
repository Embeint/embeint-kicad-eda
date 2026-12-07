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
