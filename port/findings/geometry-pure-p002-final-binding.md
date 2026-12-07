# Final geometry-header source binding

The clean compiled `c6b67da422fac753e19bec71ea3a8228f4a21db9` checkpoint passes
all 37 genuine CTests, eight source/link mutation controls, the complete public
comparison and all separate controls. There are 1,397 exact public results and
186 precise dependency deferrals across 1,583 cases; zero failures, extra or
unprocessed replies. The 14 controls and their immediate successful followups
pass, including one explicit earlier-source-deferral control. The 1,611-row
Windows/Linux/import-free-wasm Rust stream has SHA256
`40f6e6ed1f4f5452318e1fc28697265b13bec80c7b0fbb974f0232c55e156533`.

The genuine direct ELF SHA256 is
`770ad74db184329cc1ca9c77bafe4afcc77edd22e063e95b2f8273d7a1cf77da`.
Raw Windows Git verifies all 1,295 pinned source and 295 overlay files, the clean
source manifest, embedded provenance and native archive. Actual compile/link
closures and all 146 runtime libraries are preserved. Both wasm executables run
without imports and agree with newly executed native replies.

The changed PT_NONE caller is rerun: 1,003 pure cases (995 exact/eight deferred),
176 exact UI cases, 69/61 controls and 69 successful continuations agree. Its
full 1,378-row native/wasm reply hash remains
`b299bb5633e6a27b13cb37903e37da19ef4416f2500f94d40f2e2ae3b1561981`.
A Rust UNPORTED-call search finds no further caller stubs for this header unit.

All 47 owned definitions and every owned continuation are implemented. Remaining
calls name actual owners: vector distinct-NaN arithmetic (37), nondefault
ROUNDRECT construction (40) and VERTEX::updateOrder (109). No source body has
been co-ported or replaced with native success. See the body audit and compact
evidence under `rust/kicad-geometry-pure-p002-shim/validation/2026-12-06-c6b67da4/`.

The lock was released normally. GCC15.2/glibc2.43/wx3.2.9 remains diagnostic;
target qualification and separate review are pending. No golden or acceptance
is claimed. The original 1,219 cases and 11 controls remain byte-identical
prefixes; all subsequent cases and controls are retained.
