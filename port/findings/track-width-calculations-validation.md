<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Track width calculations and event declarations

All three definitions and continuations in common.application.pure.p035 are
implemented with the accepted exact pow backend. Coefficient selection preserves
strict midpoint comparisons and NaN's final internal branch; both public helpers
retain operation order without physical-domain clamps. The four genuine event
declarations remain in the native archive; the portable host registers and owns
their values in source order. Absolute global IDs and UI delivery remain host
qualification, separate from names/equality and arbitrary-value retention.

Clean compiled checkpoint `b3a66b245a376da3e126abe113d8c14eecccdf70`, tree
`409d385b3e1dc0ecd9b21b39c37beb1f93956346`, passes 42 CTests, 13,553 public exact
programs and 134 controls/followups. All 13,687 C++/Windows/Linux/import-free wasm
replies agree, with zero failures or deferrals. This includes all mixed NaN
payload placements; genuine disassembly confirms the arithmetic operand priority.
No numeric output is normalized, substituted or excluded. Native source and
overlay blobs independently match raw Git. Existing adapter ordering is preserved.

See rust/kicad-track-width-shim/AUDIT.md and its compact validation bindings for
operation coverage, source/artifact identities, commands/counts and limitations.
No existing Rust UNPORTED caller names these functions or event declarations.
Status remains partial without a golden. Local GCC15.2/glibc2.43/wx3.2.9 is
diagnostic; exact-head target CI and independent review remain pending. Event
lifetime/delivery, errno, FP flags/other rounding modes, other runtime/FP
environments and complete lazy-module tracing are unqualified.
