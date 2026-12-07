# Geometry-utils source dependency wiring

The unit `libs.kimath.src.geometry.geometry_utils.application.ui.p001` supplies
`GetArcToSegmentCount` and `CircleToEndSegmentDeltaRadius` to the accepted canonical
`ShapeArc::convert_to_polyline` continuation. Radius conversion remains before the
helper call. The returned correction int is converted to double at the original
assignment; no approximation formula or reference result is substituted.

Diagnostic native source checkpoint: `7a22ba9cdcd71a59a3c0c5137c4fdb5a010596a5`.
The C++ adapter calls the genuine pinned helpers already in kimath. The first
8,268-request new-unit stream matched exactly or deferred to its actual owner:
6,761 exact, 1,507 deferred, zero failures. The complete 8,422-row stream adds four reached
callee-overflow controls, one unused-bound success and nine retained long
clipping diagnostics: 6,915 exact comparisons, 1,507 dependency deferrals, zero
failures. Every control and all 140 immediate success continuations match.

After wiring, ten unchanged caller public corpora produce 35,171 replies:
32,916 exact comparisons and 2,255 precise dependency deferrals, zero failures.
All original requests are retained, including source-invalid controls separately.
No accepted unit record or historical finding is rewritten, and no golden changes.

| Caller | Requests | Exact | Deferred |
| --- | ---: | ---: | ---: |
| shape_arc.cpp | 3,430 | 3,430 | 0 |
| shape_line_chain.cpp p001 | 3,693 | 3,286 | 407 |
| shape_line_chain.cpp p002 | 2,193 | 2,019 | 174 |
| shape_line_chain.h p004 | 4,259 | 4,207 | 52 |
| pure geometry headers p001 | 7,635 | 7,635 | 0 |
| shape headers p003 | 4,459 | 4,375 | 84 |
| basic shape headers p006 | 2,128 | 2,001 | 127 |
| preview pure headers | 1,003 | 995 | 8 |
| poly-set headers p005 | 4,788 | 3,571 | 1,217 |
| pure geometry headers p002 | 1,583 | 1,397 | 186 |

The line-chain p001 test's 46 former helper deferrals now reach exact native
outputs. Two basic-shape requests also reach successful continuation. Focused arc
probes verify 18 vertices/error 4,839 for a radius-one-million semicircle and
69 vertices/error 999,295 for the original near-int-limit external-radius case.
The radius beyond int range is still refused before calling the helper.

Evidence is retained externally under `geometry-utils177-callers` in the Windows
Temp directory. Raw requests, C++ and Rust replies, all mismatches (empty), per-unit
accounting and focused probe replies are preserved. These are diagnostic-runtime
observations, not final-head hosted target qualification. All 5,835 caller controls and immediate successful continuations pass. Ten import-free wasm replays agree on 41,383 rows. Final native revalidation, target qualification and separate review remain required before readiness.
