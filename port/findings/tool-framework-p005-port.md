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
COMMIT* is a valid name parameter, whereas explicit reference T removes the named RunAction candidate because it cannot form T*. Genuine compilation proved that the full call can still select RunAction(action,T) through implicit string-to-TOOL_ACTION conversion. The portable overload dispatch now retains that p007 constructor deferral and diagnostic ctor/dispatch/destructor continuations. Exact member-pointer selection separately proves the named candidate is absent; a reference COMMIT* type rejects the full overload set. Empty PostAction(action) returns void and discards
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
clippy-Dwarnings, seven tests, Rust 1.85 core check, locked metadata,
deterministic generator and portable wasm compilation pass. Raw export
verified all 1,280 source blobs. Rust replies currently report 413 public
requests: 388 fixture results and 25 real source-owner deferrals; separately
194 diagnostic requests and 12 controls with successful same-process
followups. Twelve controls include three compile-time ill-formed expressions.
These counts are not C++ comparison evidence.

The source-expanded corpus contains 631 public/probe/control/continuation requests. Earlier 622 replies were genuinely replayed in import-free
wasm using official portable Windows Node v22.22.1, V8
12.4.254.21-node.35. The Node zip was verified against the published
SHASUMS256 entry
`877cb93829e14fffbbc7903e7d8037336c9a79f3ea43c5d0b8c2379b79da56de`.
Artifacts are retained in the worker's Temp evidence directory; no system
runtime or parent reference environment was modified.

The parent granted the heavy slot. Actual native compilation exposed fixture member-pointer/wxWindow issues, fixed at d89165ca6a, followed by the newly corrected overload-set finding. The original 412 public/186 diagnostic programs remain exact unchanged prefixes; the former false expression-refusal request is retained unchanged as an ordinary diagnostic case, with new fallback and failure cases appended. Final C++/CTest/live difftest and header-instantiation evidence is in progress. Native unavailable-call observations use only the narrow accepted settings-style header-prefix pattern: explicit REFERENCE_BOUNDARY with owner, symbol, actual arguments/events, and instrumented unwind clearly separated from normal returning behavior. Rust still defers all25, and these observations do not join the388 compared fixtures. No shared gate or generic native-error wrapper is changed.
Hosted final-tree GCC13.3/glibc2.39/wx3.2.4 qualification and independent review
remain acceptance gates. The unit stays partial. New-member shared-CI planner
support is parent-owned and must be imported only through accepted origin/rust.
