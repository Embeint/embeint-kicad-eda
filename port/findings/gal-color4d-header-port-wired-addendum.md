# Addendum: the color4d.h out-of-line deferrals are wired

Addendum to `gal-color4d-header-port.md` (unit `include.gal.application.ui.p001`).

The 32 typed `Unported` deferrals that `kicad_gal::color4d` returned for the members declared in
`include/gal/color4d.h` and defined in `common/gal/color4d.cpp` (unit
`common.gal.application.ui.p001`) are removed. Those members are now implemented in
`kicad_gal::color4d_source`, a second `impl Color4D` block in the same crate, and compared against
the pinned C++ by that unit's corpus (`port/cases/common.gal.application.ui.p001.jsonl`); see
`common-gal-color4d-source-port.md` and `rust/kicad-gal-common-shim/AUDIT.md`. `color_refs()` now
returns the table directly and the static colours are associated constants; some signatures gained
the typed hosts the bodies need (`WxColourHost`, a `KimathLog`, an `OStream`).

`GalError` gained `Undefined`, `Limit` and `Alloc` for those bodies. The header's own bodies still
return only `Unported` (its production `wxOnAssert`); its shim maps the new variants to refusals it
never reaches.

The header unit's corpus never called the wired members, so its result is unchanged. Rerun against
the oracle that includes the new adapter (local diagnostic, extracted g++-13 13.3.0): 9944 cases,
4916 exact, 5028 deferred at its own `wxOnAssert`, 0 failures; 9944 exact with
`--assert-host=returning`; 21 controls identical on all three programs. Those 5028 deferrals name
the header unit's assertion host, not `common.gal.application.ui.p001`, so wiring this unit does
not reduce them.
