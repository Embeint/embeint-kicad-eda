# Rendering value vector-add operand correction

Independent source review of `1393d0740f5c8ee98f47ac1adfe8535ac34cbe46` found
one P2: the actual production adapter's inlined vadd uses its second input as
the X addition destination, while Y/Z retain their first input. The Rust arena
used the first input for all three components. This changed a successful result
when both X inputs contained distinct NaN payloads.

A reduced non-overlap program initializes memory with
`[fff8123456789abc]*3 + [7ff123456789abcd]*3 + [fff8123456789abc]*4`
and calls `add(a=0,b=3,d=6)`. Genuine native output at indices 6..8 is
`[7ff923456789abcd, fff8123456789abc, fff8123456789abc]`.
The previous Rust output selected the first payload for X as well.
The standalone vadd symbol and the adapter's inlined call have different
register allocations; the correction follows the actual called instructions.

`Memory::binary` now preserves that X destination and retains the original Y/Z
selection and sequential overlapping-pointer reads. No C++ source, native adapter,
guard, protocol or comparison rule changes. A semantic API regression checks the
three independent output words. Twenty-four public programs append both operand
orders, signalling/quiet payloads, both signs and six alias arrangements.
All 2,224 original input identities, order and bytes and all original golden reply
bytes remain unchanged, as does the original initial evidence artifact.

The corrected release matches every one of the independent review's 5,405 programs
and 343 reduced offset-grid programs. The old implementation differed in 74 and
217 programs respectively; every first divergent operation was vadd. There was no
additional source or integration finding. Both original reports and their executable
copies, inputs, replies and production assembly remain immutable in external review
roots. The correction also retains the initial 10,000-probe boundary comparison.

The final corpus contains 2,248 public successes, 13 source-undefined controls
and 166 raw controls/followups: 2,427 requests, 2,332 exact results, 95 exact
refusals, zero mismatches and zero deferrals. Fresh genuine production-object C++,
Windows/Linux Rust and import-free wasm replay the complete stream. Nine semantic
API tests pass on current Rust and MSRV 1.85; formatting and Clippy pass.

A new live propose/bless/strict-check addendum records only the 24 additions.
A separate fresh disposable-root comparison records the direct absent-golden to
2,248-success delta from accepted `rust` base
`9f6df16018ad4ed93360aa4ffdf28d6238028944`. The produced golden must match the final
golden byte-for-byte. Neither artifact blesses a mismatch. Existing 105 native
CTest results, source/closure/runtime bindings, blocked UI ownership, all prior
corpora and comparison policy remain intact. Final correction review and exact
published-head GCC13.3/glibc2.39/wx3.2.4 qualification remain merge gates.
