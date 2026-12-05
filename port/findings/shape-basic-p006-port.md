# Rectangle, segment and simple-polygon header port

Claim: https://github.com/Embeint/embeint-kicad-eda/pull/168. Source pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`; accepted starting base
`1b978f35ff2ab348a979addeb03dfd33517fb099`. This owns all 66 bodies in
`libs.kimath.include.geometry.application.ui.p006`, without out-of-line source co-ports.

The complete symbol/branch, allocator, lifetime, callee and harness audit is
[`rust/kicad-shape-basic-shim/AUDIT.md`](../../rust/kicad-shape-basic-shim/AUDIT.md).
The portable modules reuse the accepted Shape, SEG, ShapeLineChain, vector, BOX2,
EDA_ANGLE and rotation bodies. Public constructors require an explicit allocation
backend; no shared Shape signature changes or portable Box::new are introduced.

All 66 owned bodies and their continuations are implemented. Clean source checkpoint
`113a2e1e3b8059e8555c7fcf3ebd07ab7b089c20` / tree
`8aa851f6e3a7173cbbf26f60c07183c1a801c9b8` passes genuine pinned native comparison:
2111 programs, 1988 exact, 123 precise dependency deferrals, zero failed/unprocessed.
All 57 separate refusal controls and 57 successful followups match, 30/30 CTests pass,
and all six unchanged accepted shape/arc caller corpora and controls pass. Native
Windows/Linux and import-free wasm agree on all 2225 replies. The native compiler found
and verified the fix for one adapter registration name collision with oracle::UNIT;
no runtime bodies, corpus inputs or comparison rules changed.

The executed runtime is diagnostic GCC 15.2/glibc 2.43/wx 3.2.9 with SSE2 tunables,
Rust 1.99.1 and Node 22.22.1. It does not qualify the hosted reference runtime. Full
body/allocator/lifetime audit and per-caller counts are in AUDIT.md; committed provenance,
raw source/overlay binding checks, runtime identities, compile/link closures, disassembly
and reports are in its validation/2026-12-05-113a2e1e directory. Full logs and executable
artifacts are retained at the paths and checksum in evidence.json. The build lock was
normally released and the parent notified before docs/light checks/publication.

Windows and Linux scoped checks pass; accepted infrastructure is merged, with the new
member planner, transport and trigger tests passing. Source accounting, golden policy
and actionlint pass. The 123 remaining deferrals are 120 shape_collisions forwarders,
two geometry_utils GetArcToSegmentCount calls and one actual-owner shape_rect Outline
caller. All owned algorithm continuations remain present. Status stays partial without
a golden; final-head hosted reference-runtime checks and independent review remain.
