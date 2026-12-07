<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# PADS helper port validation

All 25 definitions and continuations of `common.io.pads.application.pure.p001`
are implemented in `rust/kicad-io/src/pads.rs`. The complete operation/evidence
table and precise domain/qualification limits are in
`rust/kicad-pads-shim/AUDIT.md`.

Clean compiled checkpoint `2cc7a34d6eddbd88401f05181f04ce459883f991` passes
42 CTests, all 1,202 public comparisons, 74 refusal/followup rows and all
1,276 native/wasm replies. There are zero corpus deferrals or failures, no
unavailable body or continuation and no existing deferred Rust caller. Raw pin,
overlay, embedded provenance and dynamic-library bindings verify.

The native reference includes and compiles both unchanged real sources; a
private-scale mirror is used only to refuse undefined float-to-int64 conversions
before the genuine conversion. Unknown int32 enum stores are defined and remain
allowed. All raw byte strings and latent nonfinite scale stores remain observable.

Status remains partial/no golden pending target-runtime CI and independent
review. Diagnostic runtime, alternative locales/ABIs and allocator traces are
qualified separately; none is relabelled as target evidence.
