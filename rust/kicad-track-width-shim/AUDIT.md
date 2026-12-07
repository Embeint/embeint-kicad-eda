<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Track width calculations and UI event declarations

Own unit `common.application.pure.p035`, pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. All three extracted definitions and
continuations are implemented. No unavailable dependency call is deferred.

| Source | Implementation and observable coverage | Remaining qualification |
| --- | --- | --- |
| coefficients | External fit ignores thickness; internal selects half/one/two/three-ounce fits using strict midpoint comparisons. Exact midpoint and immediate neighbors, both flags, negative/zero/extreme/NaN thickness are exercised through both public functions. | FP flags and non-default rounding modes |
| CurrentFromWidth | Source coefficient selection; K * pow(width,b) * pow(thickness,c), then pow(delta/denom,1/a), retaining operation order and all IEEE values. | Exact-head target runtime |
| WidthFromCurrent | K * pow(current,a) * pow(thickness,c), then pow(delta/denom,1/b); same explicit operation ordering and no positivity clamps. | Exact-head target runtime |
| ui_events.cpp | Four original wxDEFINE_EVENT declarations compiled unchanged in the genuine native archive. Portable kicad_common::ui_events requests four actual host event types in declaration order and retains each unchanged. The protocol compares symbolic names and the full equality matrix; portable tests additionally preserve arbitrary host values and exact call order/count. | Absolute global ID numbers, application initialization/lifetime and GUI delivery |

The numerical bodies live in `kicad_math::track_width` and reuse the accepted
`reference_libm::pow` (glibc2.39 SSE2); no Rust host libm or approximation is
substituted. Fixed coefficients and every multiplication/division retain source
evaluation order. Native compilation disables fast math and FP contraction.
Genuine compiled-function disassembly and mixed-NaN replay verify local operand
priority: the scaled first pow is the destination of the final multiply; delta
is the destination of division. The first multiply can have only one NaN because
K is finite. Explicit quieting/indefinite selection reproduces these sites in
wasm too. No output is normalized or exempted from comparison.
errno, floating-point exception flags and other rounding modes are host limits.

The source's physical inputs are unvalidated doubles. Negative widths/currents,
thicknesses and temperature rises are not refused. Zeros, infinities and NaNs
return the reference bits, including payloads and sign. The protocol uses exact
16-hex-digit binary64 strings; JSON numbers are not accepted in those positions.
Each request calls one public calculation or inspects the four event tags.
There are no input-driven allocations or loops in the portable calculation.

The event registration host explicitly supplies the values produced by its
wxNewEventType equivalent. The owning application retains one bundle per context;
no portable mutable globals or fabricated process-global integer IDs are used.
The request-owned protocol fixture supplies four distinct abstract host tokens
and observes only names/equality. Native observes the genuine source global tags;
it does not replace them with fixture constructors or patch the source. This is
declaration/identity coverage, not a claim of widget, queue or event delivery.
No extracted function is owned by ui_events.cpp. Header files contain declarations
only; no foreign owned inline body is co-ported. No existing Rust UNPORTED caller
of these three functions or event names was found. No open topic is imported.

Both native sources compile once in track-width-reference, and the real adapter
compiles once in a final archive linked after accepted adapters in both executable
drivers. The closure audit checks eight missing/duplicate/link mutations and
explicitly verifies source owners. Public fixed-seed cases and controls
contain no expected numeric answers; genuine C++ produces them during comparison.

## Clean checkpoint validation

Compiled head `b3a66b245a376da3e126abe113d8c14eecccdf70`, tree
`409d385b3e1dc0ecd9b21b39c37beb1f93956346`, passes the genuine audited native
build and all 42 CTests. Native Windows Git independently verifies 1,298 pinned
source blobs and 306 overlay blobs. There are 380 compilation entries. Embedded
provenance equals the sidecar and binds the clean checkpoint.

All 13,553 public programs compare exactly: 6,776 current, 6,776 width and one
four-event identity observation. Numeric outputs include 1,287 finite nonzero,
1,309 zero, 1,365 infinite and 9,591 NaN values, all exact observations. There are
zero failures, deferrals or unprocessed programs. Each of 67 refusal/protocol
probes has an immediate successful followup, giving 134 controls/followups. All
13,687 C++/Windows Rust/Linux Rust/import-free wasm replies agree; Windows/Linux
Rust bytes also match.

Current Rust and exact MSRV1.85.0 scoped suites pass: 259 tests, with six inherited
opt-in tests ignored, including final host value/order/call-count verification.
fmt, clippy with warnings denied, portable common/math wasm checks and fresh
wasm execution pass. Linux build/tests/clippy/strict comparison and controls
finish with directly captured Bash exit 0. Generator, 14 planner, 19 transport,
16 trigger, 16 policy and two export tests, all 47 filters, actionlint,
unit/source accounting and golden policy pass. All 94 corpus registrations
resolve to actual Cargo binaries. Wasm uses Node22.22.1/V8 12.4.254.21-node.35.

Compact bindings/reports are in `validation/2026-12-07-b3a66b24/`. Retained Linux
root `/home/karlvonrichter/track-width-p035-native-20261207/evidence-b3a6` keeps
both native drivers, genuine source archive/disassembly, build/link commands,
provenance, all CTest results, requests/replies/controls, Windows/Linux Rust
binaries, raw logs/exit receipt, wasm and 146 actual startup ldd dependency hashes.
This is not a complete lazy-module trace. Full archive:
`C:/Users/KarlVonRichter/AppData/Local/Temp/track-width-next/native-artifacts-b3a6.tar.gz`,
SHA256 `982c2aa6c0914de2cad4e065fe17e46a4f6772f7b2c35accb7873f1773832a46`.
ELF SHA256
`04abcf9e35a07a1bfd5b275d67c2994e8ceeda32ece4e6dfd203877672bbd5f7`.

All owned bodies are implemented. Status remains partial without a golden:
actual GCC15.2/glibc2.43/wx3.2.9 is diagnostic. Exact-head target
GCC13.3/glibc2.39/wx3.2.4 CI and separate independent review remain pending,
alongside the explicit event/FP/runtime limits above. Final evidence publication
must preserve every compiled source, adapter, build/workflow and corpus input.
