# Tool framework header port

Owned unit: `include.tool.application.ui.p005`, the four tool framework headers
at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7` (48 recorded USRs,
1,078 source lines). Starting accepted rust base:
`1b978f35ff2ab348a979addeb03dfd33517fb099`. The scoped draft claim is
https://github.com/Embeint/embeint-kicad-eda/pull/169, claim commit
`f9ed2e856b`, published before implementation.

The focused `kicad-tool-framework` crate implements the header bodies, with
precise host seams for source-owned calls. `kicad-tool-framework-shim/AUDIT.md`
contains the complete symbol/body/default/continuation table, raw Git hashes,
source-vs-fixture boundaries and accepted-caller search. No original C++ source
is edited. No geometry/property sibling body is modified. No golden is blessed.

Three repeated manager `enable_if` USRs differ only in whitespace; the pinned
header has one body for each pair. Its name RunAction tests conversion of
`T*`, while action RunAction/PostAction test conversion of `T`. Consequently
COMMIT* is a valid name parameter, whereas explicit reference T on name
RunAction cannot form T*. Empty PostAction(action) returns void and discards
the backend bool. Synchronous/API calls preserve commit identity and the API
flag. Genuine positive/negative compile evidence is a separate oracle CTest,
not a set of alleged runtime UB cases.

Public constructors and unavailable native calls remain exact source-owner
deferrals. C++ renamed state fixtures exercise the unchanged owned inline
bodies, with foreign GUI member interfaces explicitly labelled. Successful
recording dependency callbacks are in a separate diagnostic corpus, always
marked `diagnostic dependency seam`, and never count as native backend
qualification. Scoped pusher probes preserve whole-event copying and unwind
order; throwing noexcept cleanup is executed in a C++ child to observe actual
termination, never silently converted into success.

Initial Windows source/light validation ran as Codex gpt-6.1-sol high in the
tool-prepared checkout `t3-279e3b03-404571d1054e95ab`, with rustc
1.99.0 (`b940084d7`, x86_64-pc-windows-msvc, LLVM 23.1.1). Scoped fmt,
clippy-Dwarnings, six tests, Rust 1.85 core check, locked metadata,
deterministic generator and portable wasm compilation pass. Raw export
verified all 1,280 source blobs. Rust replies currently report 412 public
requests: 388 fixture results and 24 real source-owner deferrals; separately
186 diagnostic requests and 12 controls with successful same-process
followups. Twelve controls include three compile-time ill-formed expressions.
These counts are not C++ comparison evidence.

All 622 public/probe/control/continuation replies were genuinely replayed in import-free
wasm using official portable Windows Node v22.22.1, V8
12.4.254.21-node.35. The Node zip was verified against the published
SHASUMS256 entry
`877cb93829e14fffbbc7903e7d8037336c9a79f3ea43c5d0b8c2379b79da56de`.
Artifacts are retained in the worker's Temp evidence directory; no system
runtime or parent reference environment was modified.

At this record's first writing, actual C++ build/CTest/live difftest and
header-instantiation evidence remain pending the parent's heavy slot.
Hosted final-tree GCC13.3/glibc2.39/wx3.2.4 qualification and independent review
remain acceptance gates. The unit stays partial. New-member shared-CI planner
support is parent-owned and must be imported only through accepted origin/rust.
