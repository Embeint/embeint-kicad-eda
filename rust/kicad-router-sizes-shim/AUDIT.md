<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Router sizes owned-body audit

All46 definitions of `pcbnew/router/pns_sizes_settings.{h,cpp}` at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7` are implemented in the canonical
portable `kicad_router::sizes_settings::SizesSettings`. No unavailable owned body
or continuation remains, and no existing Rust `UNPORTED` caller was found.

| Owned bodies (count) | Complete implementation | Successful observable evidence | Limits/gaps |
| --- | --- | --- | --- |
| Constructor/destructor(2) | All15 scalar initializers, empty ordered map and four empty canonical strings; owned members clean up normally | Every initial field and empty-map0/2 defaults observed; fresh request instances after refusals | Standard-library allocation/deallocation host traces are not qualified |
| Integer/enum getter-setter pairs(26) | Each exact store/read, no positivity clamps; ViaType preserves full int32; conditional DiffPairViaGap getter retains latent stored value | Every getter/setter exercised at signed limits and ordinary values; latent gap restored after mode switches | No owned gap |
| Boolean getter-setter pairs(4) | Explicit track-width flag and gap-mode flag remain independent of other setters | Both values, getters and subsequent width/gap changes checked | No owned gap |
| Wide-string getter-setter pairs(8) | Canonical fallible value copies, with RHS constructed before assignment | Four complete strings after every step; NUL, surrogates, negative/full-width wchar32 units, clear/copy and4096-unit boundary | Reference ABI is Linux wchar32; no UTF16-host claim |
| ClearLayerPairs/AddLayerPair/PairedLayer/GetLayerTop/GetLayerBottom(5) | Signed key order; bottom->top then top->bottom writes; no removal of old partners; missing lookup never inserts; first key/value returned | Self/reversed/negative/extreme/overlapping pairs, stale partner retention, missing queries and clears; every input-named key queried through genuine methods | Fallible private sorted storage models the map's value behavior, not node allocator identity |
| EffectiveDiffPairViaGap(1) | Checked source-order subtraction, signed truncating half, multiplication and clearance terms, then max including selected gap |805 explicit successful calculations: negative/odd rings, each controlling candidate, signed limits and fixed-seed inputs; six precise overflow controls | Refuses only reached undefined C++ arithmetic; never evaluated implicitly while snapshotting legal stores |

The minimum co-ports were coordinated before edits. `VIATYPE` belongs to
`pcbnew.application.pure.p001`, and lives once as
`kicad_common::pcb_track_types::ViaType` with all five named values and the full
fixed-int domain. F_Cu/B_Cu belong to `include.application.ui.p009`, and extend
the existing `kicad_common::layer_ids::PcbLayerId` with F_CU/B_CU. Those actual
owner records change **notes only**; no other body or status is taken. Existing
WxString and PcbLayerId implementations are reused; existing common functions
are unchanged. The common crate's six tests and compile-fail doctest still pass.

The native adapter constructs real SIZES_SETTINGS, invokes every owned method and
reads actual getters after each action. It tracks input-named lookup keys only;
it never calculates a partner or substitutes a map result. The genuine unchanged
`.cpp` retains real board/router includes. An include walk identifies29 additional
pinned inputs, including two real transmission-line headers; these are compilation
prerequisites, **not** board/transmission-line implementation or qualification.
No substitute board header, constructor or reference body is used.

Both executable drivers link the new source/adapter archive after accepted direct
objects and adapters. Unique compilation, source owners and final link placement
are checked with seven graph mutations. Genuine build and **42/42 CTests pass**
at clean compiled `d3a0e582bdf0d28c36e80d98f7e76786aba69533`, tree
`f7060fe6433f238f49b2cda14176c9dda793aaa6`, accepted base
`81ef53d372919879e215c2778244fc1cc9af33e7`. No open topic was imported.

**1,340 public full-state requests compare exactly**, zero deferrals, failures or
unprocessed rows. Another38 malformed/domain/protocol controls each have a genuine
immediate successful default-width construction/read: **76 exact rows**. Six
controls cover each reached signed-overflow refusal. All **1,416 C++/Windows
Rust/Linux Rust/import-free wasm replies agree**. Windows/Linux Rust streams are
byte-identical. The optimized distinct `router_sizes_parity` module runs under
Node22.22.1/V8 12.4.254.21-node.35 with zero host imports.

MSRV1.85 scoped eight tests plus one doctest, fmt, all-target Clippy with warnings
denied, portable wasm check, generator,49 planner/transport/trigger regressions,
all47 workflow filters, actionlint, unit/source accounting and golden policy pass.
Raw native Windows Git verifies **1,325 pin/305 overlay files**. Embedded/file
provenance agree; **379 compilation entries** and146 loaded runtime library hashes
are recorded. Direct genuine ELF SHA256:
`9d8617116898eb374f98ef3cc932c0b6f5d0c2ca7ffdea8ed44c5035a98ed0d3`.
Full logs, build commands, exports, streams and binaries remain separately in
`~/router-sizes-p001-native-20261207/evidence-d3a0` and private Windows
`Temp/router-sizes-next/native-artifacts-d3a0.tar.gz` (SHA256
`6184de9a32028d692e325f76bb9f8f95d54bf5b136743981aa04304686e96ad0`).

The local strict comparison reports green; the **unit remains partial** pending
qualification, without a golden. GCC15.2/glibc2.43/wx3.2.9 is diagnostic only.
Exact final-head target GCC13.3/glibc2.39/wx3.2.4 CI and separate independent review
remain required. Final publication changes only the own unit's status/notes,
audit/finding/evidence after the compiled checkpoint; all executable inputs,
public cases, workflows and native overlay bytes are preserved.
