<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Convex hull diagnostic validation

Addendum to `convex-hull-source-port.md`. Tested clean source checkpoint
`4d31b49fe7f7be531504c7f36dce598a574e50b4`; the committed compact summary binds its tree,
raw sources, direct ELF and full reports in
`rust/kicad-convex-hull-shim/validation/2026-12-06-4d31b49f/summary.json`.

- Genuine GCC15.2/glibc2.43/wx3.2.9 build and all 36 CTests pass. This is diagnostic
  evidence; target GCC13.3/glibc2.39/wx3.2.4 qualification remains the hosted gate.
- 2,061 public requests: 2,053 exact, eight precise math-util wx-host deferrals,
  zero failures or unprocessed requests. Diagnostic counterparts compare real clamped
  coordinates, assertion fields, translation and subsequent points.
- 305 controls and 305 immediate successful followups pass in each real process.
  Two controls reach undefined translation only after the Rust production host defers;
  their earlier Rust deferral and native undefined-domain refusal remain separate outcomes.
  Diagnostic-host versions reach the matching refusal.
- The entire 2,671-request stream has 2,661 exact native comparisons, eight public
  deferrals and those two earlier-host control deferrals. All 2,671 Rust replies match
  Windows, Linux and import-free wasm, including errors and deferrals. Reply SHA256:
  `564f0c8900b05ced158dc78664494744802ba2d158436927c9e12579223c9196`.
- Stable tests/fmt/clippy with warnings denied, exact Rust1.85.0 all-target checks and full
  locked metadata pass. Four direct tests cover retained output, degenerate duplicates,
  reached overflow and mutation before a later deferral.
- 14 planner, 19 transport and 16 trigger tests pass; all 47 live filters, unit/source
  accounting, corpus generation, golden policy and actionlint pass. The new closure CTest
  verifies the actual unique source/adapter compilations and both links, plus seven mutations.
- Raw Git verification covers 1,295 pinned files and 294 compiled-checkpoint overlay files.
  The direct ELF SHA256 is
  `7441357215fa81ff37a8aeebf387c4962f4ca919847ab67981b431f320036b86`.

Nonfinite input angles normalize to zero in the genuine `EDA_ANGLE` dependency; they
preserve the point before translation. All-identical inputs of length at least two retain
two identical hull points. Both source behaviors are preserved rather than corrected.

Post-checkpoint edits add native copyright/normalization comments, document validation and
resolve CLI executable paths absolutely for Windows; they do not alter portable bodies,
native guard expressions, cases or controls. The published final head still requires its
own hosted source/provenance/runtime binding and target execution. No golden was added or
changed. All heavy locks were released normally; no process or build from other work was
modified. Full logs, earlier attempts, raw archives and binaries remain in the owned Linux
root `~/convex-hull173-native` and the local temporary directory
`convex-hull173-native`. Independent review remains required; keep the PR draft and partial.
