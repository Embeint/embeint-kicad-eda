# Preserve the published track-width input bits across hosts

The combined diagnostic run reached a generator failure before the track-width
controls. The generator's 400 physical-domain samples used
`10 ** rng.uniform(-8, 8)`. A fixed RNG seed does not fix the last bit of the
host's floating-point `pow`: local Linux changed samples `physical-273`,
`physical-375` and `physical-387`, while Windows reproduced the committed bytes.

`rust/kicad-track-width-shim/physical-inputs.json` now retains the original public
raw-bit triples for those 400 samples. They were extracted verbatim from published
head `1d5d0a1e9511aff7cb2bb5ec87d6eb5ec6e1d44a`, not recomputed or corrected.
The fixture records that revision, seed and original full-corpus SHA256
`68a5b811d68e266b44343c37fe470e200c00a0a4c8dbf7b19e500bf13860cf6e`.
The generator validates the fixture shape and bit spelling, then retains the
original IDs, operations, flags and field order. All other cases and controls
are generated as before. No expected output or golden is stored in this fixture.

Windows and Linux independently reproduce all 13,553 original case lines and
all 56 control entries byte-for-byte with the correction. Fresh Linux execution
passes all 13,553 C++/Rust comparisons, 134 controls/protocol probes and immediate
successful followups, and the complete import-free wasm replay. All 47 workflow
filters still pass. No corpus, control, Rust implementation or oracle input byte
was changed. Target qualification remains required.

The combined diagnostic validation now has all 66 retained topic steps passing
after this correction, including their controls, caller replays and wasm tests.
All portable workspace crates also build for wasm. The full 109-corpus live run
processed 402,916 requests: 383,028 exact, 16,989 precise deferrals and 2,899
diagnostic-runtime differences in nine older units, with zero unprocessed cases.
Every one of those 2,899 C++ observations is byte-identical in the preserved
accepted-parent oracle and combined oracle on the diagnostic runtime. The sixteen
new units have 56,491 public requests: 54,912 exact, 1,579 deferrals and no failures.
Geometry-utils integration unblocks 248 direction cases and all 15 oval cases;
unit records retain their existing partial boundaries pending qualification.

These local observations use GCC15.2/glibc2.43/wx3.2.9. The required hosted
GCC13.3/glibc2.39/wx3.2.4 gate remains strict. Complete raw local evidence, original
failed generator run, before/after reproductions, native archive and 139 executed
Rust/wasm binary bindings are preserved under
`D:/agent-port-scratch/combined-port-20261208`.
