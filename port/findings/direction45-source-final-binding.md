# Final initial-trace source binding

The clean `185488c04b1ed4000656034a2b080656f134a7f9` checkpoint passes a fresh
genuine build, all 37 CTests, the ten closure mutation controls, the standard
8,442-case comparison, and the complete 8,526-row public/control/followup replay.
All 8,194 public successful results match exactly; the 248 deferrals identify the
actual `GetArcToSegmentCount` owner. There are zero mismatches, failures, extra
or unprocessed replies. Every undefined control is followed by a successful
request in the same process.

The exact Rust reply stream agrees on Windows, Linux and import-free wasm:
`8e985a213400c2d1b41c1cc87af935f26d4297ba4eeefbf5ff55b98f6408c100`.
The genuine direct ELF is
`7538bcc04b099396c174f0470193e3205186c6dd37c237a8bbc652ebe9370690`.
Raw Git verifies all 1,295 pin and 297 overlay files; the saved manifest and
provenance bind the clean checkpoint, and all three native executables embed
that same provenance. Actual dynamic dependencies comprise 146 hashed libraries.

Compact reproducibility evidence is under
`rust/kicad-direction45-shim/validation/2026-12-06-185488c0/`.
Initial build evidence and all earlier public/control prefixes are preserved.
No owned body or continuation is missing. A repository search finds no existing
Rust call-site stub for `BuildInitialTrace` to wire. Missing arc segmentation
continues to be a precise dependency deferral.

The shared build lock was released normally. Local runtime remains diagnostic
GCC 15.2 / glibc 2.43 / wx 3.2.9. Target CI and separate review are still required;
this partial unit has no golden or acceptance claim.
