# color4d.h header port

Unit `include.gal.application.ui.p001` (`include/gal/color4d.h`, pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`), ported in the new portable crate `kicad-gal`
(`kicad_gal::color4d`).

## wxASSERT in every value body

The four-component constructor asserts each component is in `[0.0, 1.0]`, and `Brighten`, `Darken`,
`Brightened`, `Darkened`, `Mix` and `WithAlpha` assert their factor or alpha. `Brightened`,
`Darkened`, `Mix`, `WithAlpha` and `Inverted` return through that constructor, so a result component
outside the range (for example `Inverted()` of a colour with `r = 2.0`) asserts too, after the
arithmetic. In the reference process wx 3.2's default handler is installed and returns, so the
bodies continue. The production Rust `wxOnAssert` defers (5028 of 9944 public cases), as in the
grid_geometry.cpp and include/font ports; a returning host records the exact arguments (header
line, `__FUNCTION__` such as `COLOR4D`, the stringified condition, an empty message) and every case
compares. The deferral names this unit because no unit ports the wx assertion handler.

## Compiled operand order differs between bodies

The NaN that survives a two-NaN `+` or `*` is the SSE2 destination operand, and GCC 13.3 chose it
differently per body and per channel: `Brighten` multiplies with `1.0 - aFactor` as destination,
`Brightened` with the component; `Brightened` adds `aFactor` as destination for blue only (red and
green share a packed instruction); `Mix` differs between red/green and blue in all three
operations. The port binds each site from the disassembly of the adapter object, in which each body
is compiled once in its own `noipa` function, and records the table in
`rust/kicad-gal-shim/AUDIT.md`. Inlined into another KiCad translation unit the same header body
may be compiled with another order; a later caller unit that observes a two-NaN result in a
different context must check its own reference object.

## Out-of-line members

The 32 members and functions declared in the header but defined in `common/gal/color4d.cpp`,
including the static `UNSPECIFIED`, `WHITE`, `BLACK` and `CLEAR` and `operator==`, are typed
deferrals naming `common.gal.application.ui.p001` (status `todo`).
