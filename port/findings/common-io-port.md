<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# CSV and I/O helper port

Unit `common.io.application.ui.p001` owns seven bodies / 226 source lines in
`common/io/csv.cpp:1-105` and `common/io/io_utils.cpp:1-121` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. All bodies and continuations are
implemented in `rust/kicad-io/src/common_io.rs`. See the per-body evidence and
host/resource limits in `rust/kicad-common-io-shim/AUDIT.md`.

The genuine oracle adds one reference archive containing the two unchanged
source files and their rapidcsv header closure. Both executables append the
adapter and archive after accepted registrations, preserving weak-definition
precedence. Source/flags audit verifies single-source compilation, both actual
generated link commands, the ten forwarding host wrapper flags, adapter order
and the separate liveness executable's genuine archive binding. Main-command
provenance remains unchanged. The IEC60664 synthetic audit fixtures gain the
same source/adapter/liveness closure, links and wrapper flags; original
missing/substituted reference guards remain enforced.

1431 successful public requests and 50 controls with successful followups give
1531 exact native and import-free wasm replies with no deferrals or mismatches.
The local toolchain is GCC15.2/glibc2.43/wx3.2.9; this is diagnostic evidence.
30 CTests pass. The partial unit has no golden and no unavailable owned-body
stubs. Target-host final-head checks and independent review remain required.

Live observations corrected test-host assumptions that return-only comparison
could miss: wxOutputStream records even zero-size writes; WRITE_ERROR is 2;
directory positive seeks return their offset; a failed directory byte read can
leave wxInputStream error=0, whereas wxTextInputStream sets READ_ERROR=3; a NUL
terminates ReadLine and the next line continues after it. None required changing
the portable owned algorithms, whose host service boundaries preserve these
states. Exact source-bound event comparison now covers these distinctions.

The additive shared API is `WxString::from_utf8_range` in kicad-map-helpers,
reusing the accepted decoder without changing existing methods. Its use and
canonical type provenance are recorded in the owned unit notes. CSV header
SetDelimiter/SetEscape are minimum inline co-ports, not another unit claim.

The local directory+ignoreWhitespace stall is classified separately in
`port/upstream-issues/common-io-directory-prefix-nontermination.md`.
It is a harness nontermination limit, never C++ UB or a negative success.
The shared consumer verifies the target producer's checksum-bound CTest
liveness report. Local wx3.2.9 cannot satisfy that target guard gate.

No parent private runtime or evidence was modified. The current diagnostic
distro needed three new poppler-glib packages, with zero upgrades/removals.
The canonical build lock was released after every owned build and the heavy
slot returned to the parent. Dedicated root `~/kicad-common-io-p001` and
`C:/Users/KarlVonRichter/.t3/common-io-evidence` preserve binaries, manifests,
reports, source hashes and liveness trace; no build root has been cleaned.
