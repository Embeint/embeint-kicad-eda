<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Oval native reverse-subtraction guard correction

The interrupted independent review of PR182 at `fb3892eaf49d` found a native
adapter domain error. `guardPoints` checked B−A before `SEG::Length`, but the
actual pinned inline Length body subtracts A−B. A=(0,0), B=(INT_MIN,0) reaches
undefined signed overflow before the original guard refused it. All 244 saved
native/Rust mismatches shared that exact condition. Rust already checked the
actual subtraction and needed no change.

The correction checks A−B immediately before Length, then B−A before GetAngle.
Seven precise refusal controls and four valid neighboring differences prevent
the correction from broadening the refused domain. All previous public/control
requests and their order remain; each new probe has a successful followup.
The live job also uses the supported partial comparison mode for this partial
unit, retaining every request, dependency deferral and failure check before its
control and wasm steps.

Fresh corrected native checkpoint `eace658c2250ca048af865dfb5290ca32604c4f7`
passes all 42 CTests, all 5,013 public cases (4,998 exact/15 dependency deferrals),
98 controls/followups and full 5,111 Windows/Linux/import-free wasm replies.
All 19,551 saved independent requests rerun with 18,524 exact comparisons,
1,027 actual-owner deferrals and zero mismatches; all 244 former mismatches
are fixed. Corrected validation binds the source, both executable links, direct
ELF and runtime hashes. Original evidence is retained separately.

See `rust/kicad-oval-shim/AUDIT.md` and `validation/2026-12-07-eace658c/`.
The failed review is not approval. A fresh separate review and exact final-head
hosted target qualification remain required. Status stays partial, without a golden.
