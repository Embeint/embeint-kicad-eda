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
The final diagnostic native comparisons and their limits are recorded below.

The source-expanded corpus contains 631 public/probe/control/continuation requests.
All 631 now execute in import-free wasm against newly executed native Rust
replies, using WSL Node v22.22.1, V8 12.4.254.21-node.35. Earlier 622 replies
were replayed using official portable Windows Node v22.22.1, V8
12.4.254.21-node.35. The Node zip was verified against the published
SHASUMS256 entry
`877cb93829e14fffbbc7903e7d8037336c9a79f3ea43c5d0b8c2379b79da56de`.
Artifacts are retained in the worker's Temp evidence directory; no system
runtime or parent reference environment was modified.

The final native checkpoint is `9528632abfefe32a33053100b4ddc6ba51987a56`,
tree `bcb5248dc27fbf14c725db60a7ffc9cfbf46b734`, after merging only
accepted origin/rust `00d721e0b2e5feb2a8dd6133785c1906219f3d70`. That
planner/docs merge changes no compiled C++ inputs. Clean raw export verifies
1,280 blobs, the audit verifies 354 compilations, and all 31 CTests pass.
Genuine unrenamed header compilation covers 26 positive and nine ill-formed
instantiations, plus assembly proving the implicit constructor/action fallback.
The live public corpus has 388 exact fixture comparisons and 25 deferred
requests, zero failures; 194 separate diagnostic programs and 12 controls with
12 immediate successful continuations also compare exactly. Original 412
public/186 diagnostic programs remain exact unchanged prefixes. No input is
dropped, and the former false expression refusal is retained unchanged as an
ordinary diagnostic case.

Native unavailable-call observations use only the approved settings-style
header-prefix pattern: explicit adapter-local REFERENCE_BOUNDARY with exact
owner, symbol, actual arguments/events and separately labelled instrumentation
unwind. Rust still defers all 25 observations; they never join the 388 compared
fixtures. Constructor-only observations claim no constructor qualification.
Generic oracle errors, unexpected boundaries and genuine failures still fail.

The failed 694-line diagnostic stream is preserved and hashed. An unexpected
child exception could resume inherited stdin dispatch; local containment now
exits that child with a failure status and the parent reports a genuine native
failure. The actual-process regression requires one injected failure and then
two clean successes, one reply per request. Shared isolation code is unchanged.
A separate adapter-local renamed PushTool/PopTool callback TU preserves the
out-of-line, non-LTO noexcept call boundary without changing header bodies.
Measured pop failures terminate before event destruction, including nested and
body-unwind cases; the portable typed termination path keeps this order.
Returning recording backends remain diagnostic only.

Accepted KiAny rerun: 817 cases, 804 compared/13 deferred; vector: 12,230 cases,
11,799 compared/431 deferred, zero failures for both. KiAny 108 controls and
vector 30 UB controls/30 continuations/12 malformed controls pass on both sides.
Scoped Rust checks, seven tests, MSRV 1.85, generator/metadata, shared planner
12 tests, transport 14 tests, trigger 16 tests, all 47 filters, actionlint,
unit accounting and golden policy pass. Evidence is published under
`rust/kicad-tool-framework-shim/validation/2026-12-05-native-9528632a/`.
Subsequent evidence/docs and derived-filter changes alter no compiled bodies.

The actual native runtime is diagnostic GCC 15.2/glibc 2.43/wx 3.2.9, Rust
1.99.1. Hosted final-tree GCC 13.3/glibc 2.39/wx 3.2.4 qualification and
independent review remain acceptance gates. The unit stays partial; no golden
is blessed. The owned heavy lock was released normally and artifacts retained.
