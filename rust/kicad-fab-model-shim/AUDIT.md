<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Fabrication-model section sets and backdrill lookup

Unit `pcbnew.exporters.fab_model.application.pure.p001` owns six definitions at
pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`. All are implemented in
`kicad_export::fab_model`; no owned body, continuation or dependency call is
deferred. The accepted canonical `kicad_common::Lseq` and `PcbLayerId` are reused.
No open topic, public type co-port or duplicate layer model is introduced.

| Owned definition | Implementation and observable checks | Remaining qualification |
| --- | --- | --- |
| SECTION_SET default constructor | SectionSet::new, all 18 bits zero | Physical bitset word layout |
| SECTION_SET(const BASE&) | SectionSet::from_base(SectionBits), all 18 bits copied; high input bits truncated by the actual native BASE constructor; saved-copy independence | None in value contract |
| SECTION_SET(initializer_list<SECTION>) | SectionSet::from_sections calls Set(section) in source order, duplicate sections, empty lists, bounds exceptions and first-failure order | None in defined domain |
| Contains | Actual bitset::test, true/false at all positions and genuine Linux64 exception messages for negative/COUNT/large fixed-int values | Other C++ standard libraries/ABIs |
| Set, default aOn=true | Bounds check before mutation, true/false and repeated operations, returns the same object, saved state after exception | Other ABIs |
| FabBackdrillMustNotCut | First matching must-cut position; next for F_Cu, previous for B_Cu, otherwise UNDEFINED_LAYER; original order, duplicates, empty/absent/edge and arbitrary fixed-int layers preserved | None |

SECTION is a scoped fixed-int C++ enumeration. Unnamed int32 values are legal;
they reach the real checked bitset operation. Portable errors retain an explicit
reference Linux64 size_t index, including sign extension, rather than using the
wasm target's 32-bit usize. No out-of-range section is reclassified as undefined.
Exceptions are reported as genuine operation/constructor results and are followed
by successful work; successful setters expose their returned-reference identity.

The genuine initializer-list constructor is exercised directly with compile-time
index-sequence expansion for every list length 0 through 64. The adapter never
replaces that constructor with its own Set loop. Constructor exceptions stop
construction; caught operation exceptions preserve the current object for the
next operation. Programs have at most 2,048 operations and 4,096 authored layers;
these are explicit harness bounds, not claims that larger C++ inputs are undefined.
Raw numeric controls retain literal integer `-0` and distinguish floating spellings.

Native `fab_drill.cpp` compiles once in `fab-model-reference`; the real adapter
appears in both final executables. Six missing/duplicate/wrong-link mutations
guard the source/archive/adapter ownership. All eight owned raw files are exported,
plus unchanged `common/jobs/job_export_pcb_fab.h` and `job.h` needed by the genuine
section header. Those are compilation prerequisites, not a Rust JOB co-port.
No fake job/board object or replacement constructor/header is used.

The remaining headers declare out-of-line fabrication APIs. Their definitions
are owned by `pcbnew.exporters.fab_model.application.ui.p001`, including the
section-key/rule/mode functions, component/pin/layer/test-point/net-name helpers.
This unit does not claim those bodies or new Rust implementations of their
declaration-only document types. They do not execute in any of the six owned
definitions. There is no existing Rust UNPORTED caller of the newly wired symbols.

Portable code is no_std, forbids unsafe and denies panic/indexing lints. It uses
constant-sized section values and borrowed canonical layer sequences with no I/O,
global state, dependency download or new external library. Allocation of a layer
sequence remains fallible in the canonical model.

Generated public programs and exact raw/protocol controls cover all constructors,
all 18 bits, full uint64 BASE inputs, checked exceptions, saved copies, ordered
duplicate layers, randomized authored stacks and the explicit harness boundaries.
Clean diagnostic validation and source/artifact bindings follow below.

## Clean diagnostic validation

Compiled source `aa1f602ab38e7de45899ae4dd6330d695e3c3442`, tree
`31a91b1c0ba074a396feb1d96c3d66326483c989`, accepted base `81ef53d37291`.
All 42 CTests pass, including the genuine input/closure tests and six closure
mutations. All 1,643 public programs compare exactly with zero deferred, failed
or unprocessed rows. Native results include 32 genuine constructor exceptions,
775 operation exceptions with preserved state, 18,273 backdrill calls (6,439
non-sentinel results), 4,149 successful reference-returning setters and 6,727
contains calls (2,836 true / 3,891 false).

All 71 protocol/raw-integer controls and 71 immediate successful followups match.
All 1,785 C++/Windows Rust/Linux Rust/import-free wasm replies agree; Windows/Linux
Rust bytes are identical. Nine scoped canonical/helper Rust tests plus one
doctest (the compile-fail contract) in canonical LOCALE_IO pass on MSRV1.85 and Linux.
Scoped fmt, Clippy, portable wasm and corpus generator checks pass. Fifteen
planner, 19 transport, 16 trigger and 16 evidence-policy regressions, all 47
filters, two raw-export tests, actionlint, accounting and all 94 corpus runner
registrations pass. No golden is created or changed.

Raw Windows Git verifies 1,306 pinned files and 305 native overlay files. Both
final links and all source ownership checks pass (380 compilation entries).
Embedded/file provenance agrees. Actual hashes for 146 ldd-resolved runtime
dependencies are retained; this is not a complete lazy-loaded module trace.
Full binaries, logs, requests, replies, compiler/link commands and provenance
remain in `~/fab-model-p001-native-20261207/evidence-aa1f` and
`C:/Users/KarlVonRichter/AppData/Local/Temp/fab-model-next/native-artifacts-aa1f.tar.gz`
(SHA256 `43b66d5da74eea2d31c06e9415e6049ac14219c9982610948d8d6cca63d148eb`). Compact bindings are in
`validation/2026-12-07-aa1f602a/`.

The first PowerShell log wrapper marked normal Cargo stderr as NativeCommandError;
all validation outputs were present. A direct subprocess capture of the cached
Linux Rust checks confirms Bash exit 0 and retains the original wrapper log.
No C++ rebuild was repeated. Both native and Rust heavy locks were acquired and
released normally; no lock remains held.

Local GCC15.2/glibc2.43/wx3.2.9 is diagnostic. Exact final-head target runtime CI
and a separate independent review remain pending; status stays partial/no golden.
Final documentation/evidence changes preserve every compiled source, input,
workflow, corpus and native overlay byte.
