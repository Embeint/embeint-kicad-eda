<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Fabrication-model foundation validation

All six definitions in pcbnew.exporters.fab_model.application.pure.p001 are
implemented with accepted canonical layer types. The three SECTION_SET
constructors, Contains, Set/default true argument and FabBackdrillMustNotCut
retain every defined branch, mutation, exception and continuation.

Clean compiled checkpoint `aa1f602ab38e7de45899ae4dd6330d695e3c3442` passes
42 CTests, all 1,643 public exact comparisons and 142 controls/followups.
All 1,785 C++/Windows/Linux/import-free wasm replies agree. Genuine constructor
and operation exceptions are separate observed results, not deferrals.
No unavailable owned body or existing Rust caller remains. See the full
operation/evidence table in `rust/kicad-fab-model-shim/AUDIT.md` and its bindings.

The real initializer-list constructor is called directly for all supported list
lengths, without an adapter Set loop replacing it. Two genuine job headers are
compilation prerequisites only; no job object, fake header or constructor is
substituted. No open topic is imported. The out-of-line declarations and document
types of the other owned headers remain with their actual source owner; this
unit does not claim those bodies as implemented.

Status remains partial with no golden: local GCC15.2/glibc2.43/wx3.2.9 evidence
is diagnostic, and exact-head target CI plus independent review are pending.
