<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Teardrop parameter implementation and pending qualification

Unit `pcbnew.teardrop.application.pure.p001` implements all ten definitions and
the enums/types of the pinned parameter files. Canonical model:
`kicad_pcb::teardrop`, reusing the accepted PCB internal-unit scale. No unavailable
owned body/continuation or existing caller stub remains.

Clean compiled `fd2d60b56640c03274ad9007a306dcda5bfb7ffd` passes genuine native
build and all42 CTests. All2,627 public requests compare exactly (zero deferrals,
failures or unprocessed rows), including635 genuine vector::at exceptions. All92
malformed/control/followup rows and full2,719 Windows/Linux/import-free wasm
replies match. Every observable parameter/list field, typed enum, setter default,
equality outcome, live mutation and exact standard exception diagnostic is checked.

See `rust/kicad-teardrop-shim/AUDIT.md` and `validation/2026-12-07-fd2d60b5/`
for source/ELF/runtime/link bindings, evidence table, hashes and limits. The
reference ABI is Linux x86-64. Fixed-size portable list storage does not qualify
the standard-library allocation-failure host, and no alternative ABI is claimed.

Runtime GCC15.2/glibc2.43/wx3.2.9 is diagnostic. Exact final-head target CI and
independent review remain required; the unit stays partial without a golden.
