<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Router size settings implementation and pending qualification

Unit `pcbnew.router.application.thin.replacement.p001` implements all46 owned
definitions in `kicad_router::sizes_settings`. Canonical strings/layer IDs are
reused; only ViaType and F_Cu/B_Cu are minimum co-ports, documented by their
actual header-owner records without taking other scope or changing their status.

Clean compiled `d3a0e582bdf0d28c36e80d98f7e76786aba69533` passes genuine unchanged
C++ build with real board/router prerequisites and all42 CTests. Every1,340 public
request is exact, zero deferred/failed/unprocessed. All76 controls/followups and
full1,416 Windows/Linux/import-free wasm replies match. Layer overwrite/orphan
semantics, empty-map defaults, all scalar/string state, gap modes, integer-limit
stores and explicit source-ordered gap arithmetic are observed. Legal stores are
never refused just because an unrequested calculation would overflow.

Source/export/ELF/runtime/link bindings, evidence table, graph mutations and limits
are in `rust/kicad-router-sizes-shim/AUDIT.md` and
`validation/2026-12-07-d3a0e582/`. Compilation of supporting headers does not port
their board or transmission-line bodies. No fake header/constructor/result is used.

Local GCC15.2/glibc2.43/wx3.2.9 is diagnostic. Final-head hosted target qualification
and independent review remain required. Status stays partial with no golden.
