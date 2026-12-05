<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Compiled CSV/I/O validation after liveness corrections

The complete implementation was rebuilt and validated from clean source head
`7920067339a44e16f4763a5f72590b1b0724f285`, tree
`0ad7945925f26411adf6d14b7468e261a26b77f9`. This closes the earlier pending
local compilation/replay of the four ordinary-file liveness refusals. It does
not grant target qualification or replace a fresh independent review of the
published head. Unit `common.io.application.ui.p001` stays partial without a
golden. All seven production bodies and the incremental text host are unchanged.

## Exact local results

| Check | Result |
| --- | --- |
| Native source/flags/link audit | Pass, 355 compile-database entries; genuine unchanged pin, unique reference archive and both adapter bindings retained |
| Current full CTest | 30/30 pass, including all three genuine bounded liveness probes |
| Public cases | 12290 successful exact C++/Rust comparisons |
| Controls | 54 exact refusals, each immediately followed by a successful request |
| Complete native stream | 12398 exact replies, zero mismatches and zero deferrals |
| Import-free wasm | All 12398 fresh compiled C++ replies agree, zero WebAssembly imports |
| Scoped Linux Rust tests | 4 host-state, 11 IO and 8 map-helper tests pass |
| fmt, clippy with warnings denied, portable wasm check, generator | Pass; generator reproduces 12290 cases / 54 controls |
| Exact Rust1.85.0 all-target check | Pass on Windows |

Canonical complete C++ reply SHA256:
`7a08d796650f43bee461038f6fe86b9c3cd61a0499a0ef3e7035153081eca468`.
The same hash was previously observed for Rust; it is now observed from the
newly compiled genuine C++ adapter, including its four new refusals.

The original 12280 public cases and 50 control records remain byte-identical
prefixes, including their continuations. The earlier 1431-case prefix, original
failed streams, review repros and 203645 terminating independent comparisons
remain preserved. None was removed, reclassified as successful, or replaced by
a golden. The harness guard remains exactly mode=file, ignore=true and initial
bytes `EF BB BF FF FF FF FF FF FF FF`, plus the separate directory guard;
neighbouring finite cases remain public.

## Genuine liveness observations and target gate

The current CTest driver executed the unchanged standalone genuine helper for
a directory, the ten-byte malformed BOM file, and that file with readable
suffix `61 0A`. Each trace records three empty ReadLine results with
READ_ERROR=3 and EOF=false. Separate owned looping children were killed and
reaped after 0.25s: PIDs 120246, 120248 and 120250, all returncode -9, with empty
stdout/stderr. These are harness nontermination observations, not UB, false
results or deferrals.

All three identities and traces were checked independently before executing
the strict target verifier. The actual diagnostic report fails the verifier
with exit 1 at its wx/glibc identity assertion, as required. The gate still
requires all three records on wx3.2.4/glibc2.39; the current run uses wx3.2.9
and glibc2.43 and cannot satisfy it. No report fields were changed to fabricate
a target pass. Source-bound diagnostic validation and target qualification
remain separate.

## Source, runtime and launcher binding

Native Windows Git exported 1288 raw pinned files with both EOL settings fixed,
and verified each archive member against its genuine blob at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. The manifest identifies the clean
compiled head above. All 273 current overlay files were checked against raw
Git bytes before launch, and the compiled embedded provenance was checked
against those hashes and the sidecar after the build. The actual launcher
invoked the binary in the dedicated own root; the preserved after-build copy
has the identical checksum.

Stage manifest SHA256:
`68932ecfb3680427d8fd5438256d3e1e8696d2796d6f8f26bc12c0419d61a098`.
New genuine oracle ELF SHA256:
`23338e98d2f6b298a11a376987a0b5c5accda2f72a7a25e8abe604cef78bd490`.
Standalone genuine probe SHA256 (unchanged):
`d625cf71aa8fcfed4c9b122fe8bb72a4907eb37b5159cf6d053d1694cb8a532d`.
Fresh Linux Rust shim SHA256:
`9c238d2d2816daa0a4b36571ba53186f30afbd79e71fbf3c038557c2a4eefe1c`.
Fresh wasm SHA256:
`62ed4606bf387fb4e43049769ceccabb6906cfb34f3066808236d7ef5bda7b83`.

Actual local reference provenance is GCC15.2.0 / glibc2.43 / wx3.2.9 with
`-fno-fast-math -ffp-contract=off` and the accepted SSE2 tunables. No custom
loader or preload was used. Fresh Linux Rust is rustc1.99.1 / LLVM23.1.1;
wasm runs on Node22.22.1 / V8 12.4.254.21-node.35. The evidence includes all
146 actual dynamic-library path/hash bindings. This is diagnostic evidence,
not GCC13.3/glibc2.39/wx3.2.4 qualification.

Prior own binaries, metadata and overlay were copied before the incremental
update; the historical ELF `67444cf735d7c58e884ad34e878a93a93a57e59058b69b46903d839fbb1c6da9`
remains preserved. Canonical build.sh owned and released its C++ lock. The later
Rust lock used a verified worker marker and was released normally. The parent
was notified immediately when no heavy work remained; documentation and light
checks retained no lock. No other worker root, parent private runtime or prior
review evidence was changed or cleaned.

Evidence and before/after binaries are retained at
`C:/Users/KarlVonRichter/.t3/common-io-prep-7920067339/validation-output`;
its summary, full CTest/build logs, native replies, empty mismatch list,
three-probe report, target rejection and source/runtime bindings distinguish
the current compiled result from the earlier saved-ELF evidence. Subsequent
publication documentation changes do not change any compiled source or input;
the PR records both the compiled and published head/tree explicitly. Hosted
target checks and a new independent recheck remain required.
