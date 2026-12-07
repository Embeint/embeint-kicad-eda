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
Clean diagnostic validation and source/artifact bindings will follow. Target CI
and independent review are required; no golden or completed qualification claimed.
