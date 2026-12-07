<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Teardrop owned-body audit

All ten definitions and enum/type declarations of unit
`pcbnew.teardrop.application.pure.p001` are implemented at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. The portable canonical model is
`kicad_pcb::teardrop`. It reuses `kicad_math::base_units::PCB_IU_SCALE`, owned by
the accepted hard dependency `include.application.pure.p001`; no scale/type is
copied into a competing model. No existing Rust caller stub was found to wire.

| Owned definitions/declarations | Complete implementation | Successful/defined observations | Remaining gap |
| --- | --- | --- | --- |
| TEARDROP_PARAMETERS constructor | Both canonical mmToIU calls and all nine field initializers | Defaults (1,000,000/2,000,000 IU;0.5/1.0/0.9;false/false/true/false), plus every field after fixtures and actions | No owned gap |
| SetTeardropMaxSize | Both signed int assignments in order; <=0 values remain unchanged | Full int32 boundary pairs and later reads through list references | No owned gap |
| SetTeardropSizeRatio | Both double assignments and all three call-site arities (0,1,2 arguments), retaining default 0.5/1.0 | Prior nondefault state overwritten; negative zero, infinities, subnormals, signaling/quiet NaN payloads retained as bits | No owned gap |
| operator== and operator!= | Exact source short-circuit field order; inequality is negation | All fields/booleans, equal copies, differences, signed-zero equality and NaN self-inequality | No owned gap |
| TEARDROP_PARAMETERS_LIST constructor | Three distinct owned parameter defaults and all five public list flags | All three complete states and every flag combination | Standard-library allocation-failure host effects are not qualified; bounded inline storage models the private three-element vector |
| GetParameters and GetParametersCount | Actual live borrowed references, mutation through them, size3; explicit reference-ABI signed-enum to64-bit size_t conversion | Same-entry and distinct-entry pointer identity, repeated mutations of all three entries,635 genuine std::out_of_range exceptions with exact what strings and later successful requests | Reference ABI is Linux x86-64; no claim for a different C++ size_t/error-text ABI |
| Both target canonical-name conversions | All switch/if/default branches; byte-string equality, owned fallible result string |8 defined unscoped enum values and827 arbitrary-byte/name cases; three known names succeed, unknowns return empty name/TARGET_UNKNOWN | No owned gap |
| TARGET_TD and TEARDROP_TYPE | Complete declarations; unfixed signed three-bit -4..3 range vs fixed-int full int32 range | Every defined TARGET_TD value, rejected out-of-domain casts, all four scoped constants and14 full-width/unknown values | No owned gap |

The native fixture constructs genuine pinned objects and calls the unchanged
source/header bodies. It does not replace constructors or compute source replies.
The three new pinned teardrop files are in the raw Git export. Both executable
drivers link the new adapter/source archive after all accepted adapters, preserving
their weak-template selection. The new closure test checks unique compilation,
owners and final links, and detects seven independent graph mutations.

Clean compiled head `fd2d60b56640c03274ad9007a306dcda5bfb7ffd`, tree
`feaec50014db915ed082264ab82804ad72d08014`, starts from accepted `rust`
`81ef53d372919879e215c2778244fc1cc9af33e7`, importing no open topic. Genuine native
build and **42/42 CTests** pass, including real malformed-input controls, source/link
closure and all accepted harness tests. Direct ELF SHA256:
`0cf6a5efd57b4c66394a05dbd73f05eecb8823d8f7f896cc8f8a642e8513570d`.

Canonical strict comparison processes **2,627 public requests:2,627 exact,zero
deferrals/failures/unprocessed**. This includes8 target-name,14 scoped-type,827
byte-name,1,642 parameter and136 list requests. Empty names, unknown-name values,
no-op gets and legitimate vector::at exceptions are observed reference outcomes,
not dependency deferrals or harness successes substituted for failed work.
Another46 malformed/protocol/domain controls each have an immediate successful
canonical-name followup: **92 exact rows**. All **2,719 replies** match genuine
native C++ and freshly executed Windows Rust, Linux Rust and import-free wasm.
Windows/Linux Rust streams are byte-identical. Node22.22.1/V8 12.4.254.21-node.35
executes the distinct `teardrop_parity` module without imports.

Exact Rust1.85 tests, fmt, clippy with warnings denied, portable wasm check,
generator,49 planner/transport/trigger regressions, all47 workflow filters,
actionlint, unit/source accounting and golden policy pass. Raw native Windows
Git verifies **1,299 pin files and305 overlay files**. Embedded/file provenance
agree; there are **379 compilation entries** and146 runtime library hashes.
The complete logs, build commands, sources, streams and binaries remain in
`~/teardrop-p001-native-20261207/evidence-fd2d` and private Windows
`Temp/teardrop-next/native-artifacts-fd2d.tar.gz` (SHA256
`950d1194f38c28cc0112607d4646fb3f542ec960ee8a43adac9c77232c367e71`).
The canonical comparison reports a local green comparison; the **unit record
stays partial** pending qualification. It has no unavailable owned body or
continuation, and there is no golden.

Local GCC15.2/glibc2.43/wx3.2.9 is diagnostic only. Exact final-head target
GCC13.3/glibc2.39/wx3.2.4 CI and a separate independent review are still required.
The live job uses strict comparison (no expected deferrals), then controls and
fresh import-free wasm execution. Final publication changes only audit/evidence,
a finding and the unit status/notes after the compiled checkpoint; all executable
inputs, cases, workflows and native overlay bytes are preserved.
