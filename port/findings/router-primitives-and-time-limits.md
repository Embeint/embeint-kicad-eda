# Router ranges and time limits

This bucket owns the 35 recorded definitions in
`pcbnew.router.application.pure.p001` and six in
`pcbnew.router.application.ui.p030` at KiCad
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. Canonical portable code lives in
`kicad-router::primitives`; no second direction or board-layer type is introduced.
Both records remain **partial**, without goldens or a green claim.

| Owned body/operations | Implementation and observable evidence | Remaining boundary |
| --- | --- | --- |
| All `PNS_LAYER_RANGE` constructors, destructor, copy/assignment, queries, comparisons, merge/intersection/All | Only the two-argument constructor sorts. Negative endpoints, inclusive layer 256, reversed intersection results, invalid-range merge contamination, copy and reference-returning assignment are preserved. Every step exposes bounds, multilayer state and boolean result. | None |
| Scalar `RANGE<T>` constructors, Defined, Grow, MinV/MaxV, Inside/Overlaps | Default bounds are indeterminate while undefined ranges admit Inside/Overlaps without reading them. Direct constructors do not sort. Growth follows ordered C++ std::min/max comparisons, including first-operand signed-zero/NaN retention. Six scalar types are checked by exact integer/float-bit results. | Scalar bound reads before definition are genuine native undefined reads and separate controls. The generic const-assignable T domain remains outside the implemented scalar model. |
| `RANGE<T>::Set` | The native method is const but writes non-mutable fields; int/double instantiations fail compilation. The compiler check also successfully compiles Grow and a native custom type supporting const assignment. | This owned generic body is deliberately not exposed as an invented mutable scalar setter. The valid custom const-assignable T domain is still missing; this is not a claim that every possible T fails. See the separate reference finding. |
| All five `RANGED_NUM<T>` bodies and defaults | Value/tolerance construction, conversion, value getter, reference-returning assignment and retained tolerances; exact && order for signed overflow. Unsigned arithmetic wraps and float arithmetic retains IEEE behavior. Six scalar types exercise defaults and boundaries. | Signed arithmetic that actually overflows is refused separately. An overflowing upper expression is not inspected if the first comparison is false. |
| `TIME_LIMIT` constructor/destructor, Expired, Restart, Set, Get | Constructor calls Restart exactly once. Supplied local-time scripts expose every clock read. Set changes only the limit; Get consumes no clock; Restart changes only the start; Expired retains signed subtraction and >= behavior, including backwards time and negative limits. | A reached int64 difference overflow is native undefined behavior and a separate control. Script exhaustion is a harness refusal. |
| Four `MOUSE_TRAIL_TRACER` header bodies | Tolerance, both complete canonical direction values, bool argument and its default true are preserved; manually-forced getter returns the source field. Native cases construct the actual class and call these methods. | Rust construction defers at actual owner `pcbnew.router.application.ui.p015`. No private-state fabrication or successful Rust setter/getter execution through that constructor is claimed. Trail algorithms are not claimed. |
| `ROUTER_TOOL::SetViaStackResumeLayer` | The header assignment uses canonical `PcbLayerId`, with a checked Rust API signature. | Rust construction defers at actual owner `pcbnew.router.application.ui.p028`. No native tool construction, successful setter execution or private-field observation is claimed. |

The oracle compiles complete unchanged `time_limit.cpp` and
`pns_mouse_trail_tracer.cpp`, with real header/template classes and ordinary
function-section linking. A native forwarding wrapper scripts only the direct
`wxGetLocalTimeMillis` call; unarmed calls forward to the real function. Shared
libraries retain their own clock calls. Scope teardown disarms the host after
success or exception. This clock state exists only in the native harness; portable
code receives a host trait and has no global or thread-local state.

The complete router source export replaces the previous four individually listed
router paths, retaining every old raw blob while avoiding overlapping export
roots. Native closure controls require both unchanged source owners, the adapter,
both final driver links and exactly one forwarding clock binding. No pinned
header/body, compile flag, existing result or comparison tolerance is changed.

Only fixed-seed public generated data enters the corpus. Undefined reads,
reached signed overflow, exhausted clock scripts, malformed JSON, numeric spellings
and narrowing errors are separate controls with successful immediate timer
followups. All six numeric encodings retain i64/u64 limits and raw IEEE bits;
integer `-0` is accepted while floating integer spellings are rejected. Counts,
input arrays and trace lengths are bounded. All source-owned construction limits
and the missing generic Set domain remain explicit.

Validation is recorded against the completed head in the PR: exact public replay,
refusal/recovery controls, source/template compilation, API tests, MSRV, lint,
complete-stream import-free wasm, caller preservation and independent review.
Local GCC15.2/glibc2.43/wx3.2.9 execution is diagnostic; exact-head hosted target
qualification remains the merge gate. The reusable workflow preserves both unit
comparisons, both raw-input control executions and complete native-stream wasm in
one combined build. No new Rust third-party dependency is introduced.

Initial complete replay: 2086 public programs plus 62 controls/followups = 2148
requests, with 2114 exact results, 33 exact refusals, one precise mouse constructor
deferral and zero failures across genuine C++, Windows/Linux Rust and import-free
wasm. All 83 native CTests pass, including 13 graph/wrapper mutations and the
scalar/custom-host template compilation controls. Seven scoped API tests and exact
MSRV 1.85 pass. These are diagnostic local results; hosted qualification remains
pending and no supported generic Set domain is inferred from them.
