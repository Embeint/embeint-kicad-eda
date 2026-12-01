# shape_line_chain.cpp p001 port: evidence and limits

Unit `libs.kimath.src.geometry.shape_line_chain.application.ui.p001` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. Every owned body and continuation in lines 1-2027 is
implemented; the operation-to-body audit is `rust/kicad-shape-line-chain-source-p001-shim/AUDIT.md`.
The original header's constants and chain type are extended, not replaced. The sibling p002 body
`Parse` remains its owner's recorded gap, outside this unit.

## Historical comparison before review corrections

These historical reported counts predate the F1 comparator/guard corrections. They are not
qualification of the corrected runtime; `intersect-189` was incorrectly counted as compared even
though the selected comparator reaches signed overflow. The unchanged request is retained as a
control after the corrected reference guard confirms that path. Current evidence is recorded in
`shape-line-chain-p001-review-corrections.md`.

At local implementation head `17a2c37ae4` (accepted `rust` `2b218dfe4101` merged), a rebuilt genuine
pinned GCC13.3 C++20 oracle compares **3233/3686 public cases exactly**, with **453 typed deferrals**,
zero failures, zero unprocessed requests and no extra replies. All **386 controls** verify against
the recorded reference error; **44** explicitly record the earlier Rust assertion-host deferral.
All 4072 original generated programs are retained, and `--check` compares raw bytes with LF
attributes on both corpus and controls. No golden is supplied for this partial unit.

Local host: Ubuntu WSL, glibc2.43, wx3.2.9, GCC13.3 extracted toolchain; the oracle wrapper uses
`GLIBC_TUNABLES=glibc.cpu.hwcaps=-AVX,-AVX2,-FMA,-FMA4,-AVX512F`, the shared glibc2.39 libm preload
and `LIBM239=~/trigo103-fix/glibc239/usr/lib/x86_64-linux-gnu/libm.so.6`.
This is diagnostic evidence, distinct from the hosted GCC13.3/glibc2.39/wx3.2.4 reference run.
The new live workflow builds that reference and retains the report, source manifest, executable
and compile/provenance evidence. The combined local oracle passed **29/29** harness tests.
The immediately preceding adapter is shape_file_io.cpp in **both** executables; shape_line_chain.cpp
is compiled once in kimath. Existing archive ordering and Pgm stand-ins are preserved.

The historical manifest compiled CRLF projections, not raw LF blobs: independent review found
1268 CRLF projections and 1 raw-equal entry among all 1269 exported files, with no other byte
changes. Keep that run's manifest/provenance unchanged: manifest SHA-256
`48b130549acbf99bbdc07a27b0bedbd0e98e175f7e3cb4b459b1315005ca4acd`, overlay revision
`6dd0ea9d38e2b891f85eb20936003f49707c3ae0`.

| Historical source | Raw Git SHA-256 | Actual compiled manifest SHA-256 |
| --- | --- | --- |
| shape_line_chain.cpp | `35e4eb44a585ddd211a59dc8fa890bd628281ea2ea3b6a07c107cf9e067db2a8` | `3dcbf0ffcc852ccc6e61a3d02ea3e00d8ed1f0a43c3c13710c552d6427075a99` |
| shape_line_chain.h | `1f4e0ebe6ba381ca02f518bef65ac7dba33a22e463d80be74d3ff88dbedd6ff5` | `c8b4b593d72f9174db3f6505e53778800bab433b43a7506e70eee9073f587a6d` |

The raw `git show <pin>:libs/kimath/src/geometry/shape_line_chain.cpp` SHA-256 is
`35e4eb44a585ddd211a59dc8fa890bd628281ea2ea3b6a07c107cf9e067db2a8` (confirmed against the inspected
source bytes). The rebuilt local oracle ELF SHA-256 is
`7658008d95fb4939394db7419cbc951fcf23823e3b87bfad38639cae8eabc4e6`.
The difftest report's oracle executable hash
`b6e7bec1f63cb6270f892b283ad9e973b816b53e10a2574431348ef925226324` identifies the shell wrapper
that sets the hosted GLIBC_TUNABLES/libm preload and executes that ELF, not the ELF itself.
GCC13 disassembly confirms Length's per-arc integer64-to-double addition and truncation back to
integer64; no reassociation across arcs is used. Sqrt uses the scalar square-root instruction;
trigonometric/libm callees use the accepted reference backend. The build audit verifies strict FP.

| Case family | Compared | Deferred |
| --- | ---: | ---: |
| `ctor-ints` | 19 | 0 |
| `ctor-points` | 26 | 4 |
| `ctor-arc` | 32 | 8 |
| `ctor-clipper` | 75 | 1 |
| `to-clipper` | 78 | 0 |
| `bookkeeping` | 149 | 0 |
| `closing` | 40 | 0 |
| `convert-arc` | 62 | 0 |
| `amend-arc` | 21 | 37 |
| `split-arc` | 148 | 0 |
| `collide` | 279 | 6 |
| `tri` | 78 | 0 |
| `squared-distance` | 76 | 0 |
| `point-inside` | 83 | 0 |
| `transform` | 231 | 0 |
| `closest` | 81 | 0 |
| `closest-static` | 54 | 0 |
| `remove` | 255 | 7 |
| `remove-shape` | 116 | 0 |
| `set-point` | 67 | 0 |
| `replace` | 64 | 73 |
| `split` | 145 | 0 |
| `find` | 117 | 0 |
| `shapes` | 174 | 36 |
| `slice` | 94 | 156 |
| `append` | 110 | 27 |
| `insert` | 69 | 62 |
| `intersect` | 221 | 0 |
| `path-length` | 73 | 0 |
| `script` | 190 | 36 |
| `arc-polygonization-max-error` | 1 | 0 |
| `edge-collide-inside` | 1 | 0 |
| `edge-collide-seg-inside` | 1 | 0 |
| `edge-insert-arc-vertex` | 1 | 0 |
| `edge-empty-everything` | 1 | 0 |
| `edge-clipper-throws` | 1 | 0 |

The 407 `wxOnAssert` deferrals belong to this unit's wx macro expansion and use its production
host. Returning-host fallback/continuation code is implemented and exercised by the Rust unit
tests. The 46 other deferrals name `GetArcToSegmentCount(int,int,const EDA_ANGLE&)` and its actual
owner `libs.kimath.src.geometry.geometry_utils.application.ui.p001`; arc polygonization retains the
post-call code. Porting that dependency and the wx host is required before this unit can be green.

## Refused inputs

Controls separate actual reached C++ undefined evaluations, malformed JSON/input shapes, and
bounded harness limits. Undefined paths include signed overflow, out-of-range floating casts,
vector access/erase/insert outside its range, odd int-vector construction, and the nonzero-vertex
arc Insert loop's traversal beyond `rend()`. `intersect-41` demonstrated a missing C++ guard for
`BOX2::Compute`'s signed int extent; the guard now follows BBox before Intersect and both programs
refuse it. It is not excluded as a reference defect.

Fourteen self-Append programs are the explicit `aliased chains` harness limit, and twelve explicit
Intersect boxes with edges outside int are the `outside the verified domain` harness limit. Those
are not called malformed or undefined C++ by this port. The 44 deferral-first controls retain the
actual program and owner, rather than pretending Rust reached the later undefined evaluation.

## Callers and portable validation

See `shape-line-chain-p001-caller-wiring-addendum.md`: the p002 source and p004/p005 header shims
reach the ported methods, their original inputs remain unchanged, and each adds a continuation
program. The base trait dispatch reaches the chain override and genuine TRI instances keep the
base body. Portable collection growth in these bodies and shared append/copy paths is fallible;
there is no unsafe code or caller-count panic placeholder.

The focused native tests, fmt, clippy with warnings denied and MSRV1.85 workspace/all-target
check pass. Locked Cargo metadata passes for both rust/ and port/glibc-libm/wasm. Unit/source
accounting, all 74 live workflow filters, golden-change policy against origin/rust, all four
verify_report validations, and actionlint pass.

The portable workspace build (`check_goldens_policy.py --wasm`) and all four import-free wasm
replays pass at `9c8525d198`, which has the same runtime implementation as `17a2c37ae4`:

| Replay | Public cases plus controls |
| --- | ---: |
| p001 source | 4072 |
| p002 source | 2724 |
| p004 header | 5809 |
| p005 header | 5679 |
| Total | 18284 |

Every reply, including typed deferrals and refusals, equals newly executed native Rust output.
The replay uses Node22.22.1 / V8 12.4.254.21-node.35, with no wasm host imports. A Bash wrapper
records exit 0; the first PowerShell redirection presented ordinary cargo stderr as a
NativeCommandError despite successful builds/replays, so that shell status was checked explicitly.
No hosted reference pass is implied by these local diagnostics. The owned WSL build tree and
Windows rust/target are removed after verification; reports, native replies, provenance and wasm
artifacts are retained in the task's temporary evidence directory.
