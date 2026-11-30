# include/gal pure header port

Unit `include.gal.application.pure.p001` (`include/gal/bitmap_texture.h`, `compositor.h`,
`cursors.h`, `definitions.h`, `gal.h`, `gal_display_options.h`, `gal_print.h`, pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`), ported into `kicad-gal`. The evidence table is in
`rust/kicad-gal-pure-shim/AUDIT.md`.

## The only undefined evaluations

The header bodies evaluate no arithmetic. Two evaluations reachable from them are undefined for
some inputs, and both programs refuse them with `undefined gal operation`:

- `RENDER_TARGET` is an unscoped enumeration without a fixed underlying type whose enumerators
  span 0..4, so its values are those of the smallest bit-field holding them, 0..7; a
  `static_cast` from any other `int` is undefined (the same domain as the co-port in open PR
  #132). The `enum class` enumerations (`KICURSOR`, `GRID_STYLE`, `GAL_ANTIALIASING_MODE`,
  `GRID_SNAPPING` and the explicitly `int` `CROSS_HAIR_MODE`) have the underlying type `int`, so
  every `int` is a value and none is refused.
- A `PRINT_CONTEXT` member called through the null pointer `GAL_PRINT::GetPrintCtx()` returned.

`generate_cases.py` classifies both from the request alone.

## GAL_DISPLAY_OPTIONS without its constructor

The only constructor is defined in `common/gal/gal_display_options.cpp` (unit
`common.gal.application.ui.p001`), so the Rust port defers it. The oracle links the genuine
pinned file and assigns every public member after constructing; the Rust adapter builds the same
object from those members (`GalDisplayOptions::from_members`, a fixture constructor). The header
bodies compared (`SetCursorMode`, `GetCursorMode`, the destructor) read only those members, so
the comparison does not depend on the constructor's values. The constructor's own path reads no
`ADVANCED_CFG`: it calls only `DPI_SCALING::GetDefaultScaleFactor()`, which returns `1.0`.

## A default argument of a deferred static member

`CURSOR_STORE::GetCursor( KICURSOR aCursorType, bool aHiDPI = false )` is defined in
`cursors.cpp`. The default argument belongs to this header, so `reference/gal_pure_cursor_probe.cpp`
compiles the pinned header with the class renamed and defines a recording `GetCursor` for the
renamed class only; the Rust side is `CursorStoreApi::get_cursor_default`, compared against a
recording store. No genuine `CURSOR_STORE` symbol is defined or linked.

## Harness note

The oracle's kiplatform unix adapter requires `poppler-glib`. The shared WSL host lacks
`libpoppler-glib-dev`, so local builds extracted it (and its runtime library) into the owned
work root only; the hosted workflow installs the package.
