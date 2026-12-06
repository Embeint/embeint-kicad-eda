# Correct the unscoped CORNER_MODE conversion domain

Independent review of PR174 at 8fc12c8a740ad6c2b2367a09e32d437ca4300527
identified a P2 harness/accounting defect. The pinned `Directions : int` enum
accepts every int carrier, but `CORNER_MODE {0,1,2,3}` is unscoped without a
fixed underlying type. Converting mode -1, 4 or other out-of-range values is
undefined before the source body's shortcuts; an optimized empty chain was not
defined parity evidence. The review's raw pinned declaration and enum-sanitizer
probe corroborate the language rule.

Reject mode outside 0..3 before both native casts (adapter preflight entry and
guard entry) and at the Rust body entry, without changing any defined-mode
branch. Correct the false scoped/fixed-carrier documentation and replace the
old successful-unknown-mode test with refusals before duplicate/axis shortcuts.

Retain all 4,177 affected public request objects as separate invalid-domain
controls, byte-for-byte as requests. Preserve every valid prior public request
in order and all 42 original controls as an exact byte prefix. Add the review's
two defined arc-constructor assertion-host probes as public cases. Current
public4267=4017exact+250actual-owner deferrals (248GetArcToSegmentCount and
2wxOnAssert); controls4219+4219immediate successful followups; total12705rows.
No case is dropped or blessed. Old source/binary/reply artifacts are preserved
as historical evidence; they cannot qualify the corrected domain guard.

Focused source tests and the fresh Windows Rust replay pass all controls and
followups. Native corrected build/CTest/replay, wasm execution, independent
correction review and final-head target qualification remain required.
