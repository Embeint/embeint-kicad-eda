<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Track width calculations and UI event declarations

Own unit `common.application.pure.p035`, pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. All three extracted definitions and
continuations are implemented. No unavailable dependency call is deferred.

| Source | Implementation and observable coverage | Remaining qualification |
| --- | --- | --- |
| coefficients | External fit ignores thickness; internal selects half/one/two/three-ounce fits using strict midpoint comparisons. Exact midpoint and immediate neighbors, both flags, negative/zero/extreme/NaN thickness are exercised through both public functions. | FP flags and non-default rounding modes |
| CurrentFromWidth | Source coefficient selection; K * pow(width,b) * pow(thickness,c), then pow(delta/denom,1/a), retaining operation order and all IEEE values. | Target runtime and per-site mixed-NaN priority |
| WidthFromCurrent | K * pow(current,a) * pow(thickness,c), then pow(delta/denom,1/b); same explicit operation ordering and no positivity clamps. | Target runtime and per-site mixed-NaN priority |
| ui_events.cpp | Four original wxDEFINE_EVENT declarations compiled unchanged in the genuine native archive. Portable kicad_common::ui_events requests four actual host event types in declaration order and retains each unchanged. The protocol compares symbolic names and the full equality matrix; portable tests additionally preserve arbitrary host values and exact call order/count. | Absolute global ID numbers, application initialization/lifetime and GUI delivery |

The numerical bodies live in `kicad_math::track_width` and reuse the accepted
`reference_libm::pow` (glibc2.39 SSE2); no Rust host libm or approximation is
substituted. Fixed coefficients and every multiplication/division retain source
evaluation order. Native compilation disables fast math and FP contraction.
Native two-NaN arithmetic operand priority must be verified from the genuine
compiled functions; mismatches are failures, not deferrals or normalized outputs.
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
compiles once in a final archive linked after accepted adapters in both executable drivers. The closure audit checks eight
missing/duplicate/wrong-owner/link mutations. Public fixed-seed cases and controls
contain no expected numeric answers; genuine C++ produces them during comparison.

Native validation, frozen provenance, final counts, exact-head target CI and
independent review remain pending. No golden or completed qualification is claimed.
