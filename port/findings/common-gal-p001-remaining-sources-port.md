# common/gal p001: gal_display_options.cpp, bitmap_texture.cpp and cursors.cpp

Unit `common.gal.application.ui.p001`, pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`. Second pass
after `common-gal-color4d-source-port.md`: the unit's three remaining sources, ported into
`kicad-gal` (`gal_display_options_source`, `bitmap_texture_source`, `cursors_source`). The evidence
table is in `rust/kicad-gal-common-shim/AUDIT.md`.

## The oracle calls genuine code for every body

- `GAL_DISPLAY_OPTIONS()` and `NotifyChanged` are the pinned `gal_display_options.cpp` that the
  `gal-display-options-reference` archive of the include/gal pure adapter already compiles; no second
  copy is compiled.
- `bitmap_texture.cpp` and `cursors.cpp` were compiled nowhere. The new `common-gal-reference`
  archive compiles both unchanged, linked after every accepted archive in both executables and in
  the audit loop (`check_common_gal_reference` requires exactly these sources and the link).
- `cursors.cpp` calls `KIPLATFORM::UI::IsStockCursorOk`, whose only oracle definition is the pinned
  `libs/kiplatform/port/wxgtk/ui.cpp` that the wxgtk application ui recording unit compiles by
  inclusion (it must not be compiled on its own). That adapter is built only with
  `libwayland-client`, so `cursors.cpp` is in the archive exactly then, and the unit's live job now
  installs `libwayland-dev`. Without it the two cursor requests fail with a harness limit, a visible
  mismatch.
- `cursors.cpp` also calls `Pgm()` (`common/pgm_base.cpp`, unit `common.generated.ui.p002`, not
  ported). `reference/common_gal_pgm_deferred.cpp` defines a fail-closed `Pgm()` in the archive that
  throws `COMMON_GAL_PGM_DEFERRED`; the adapter reports it as the deferral boundary (`{"deferred":
  "Pgm"}`), where Rust returns `Unported { upstream: "Pgm", unit: "common.generated.ui.p002" }`.
  `PGM_BASE::GetCommonSettings` is virtual, so nothing else of `pgm_base.cpp` is referenced.

## Toolkit calls

- `wxImage::Scale` (`FitImageToTexture`) is a `--wrap` fake while a request is armed: it records
  `(width, height, quality)` and returns a new 1x1 image tagged with an option, so the reply names the
  returned image (`input` or `scaled`) and every call. The other `wxImage` members are genuine
  (`GetWidth`, `GetData`, `HasAlpha`, `GetAlpha`, `HasMask`, `GetMask*` on images built from the
  request); the Rust `WxImageHost` serves the same values.
- `wxCursor( const wxImage& )` (`CURSOR_STORE`'s constructor) is a `--wrap` fake while a
  `get_cursor` request is armed: it constructs an empty `wxCursor`, because building a GTK cursor
  needs a display. The XPM decoding (`wxImage( xpm )`) and `SetOption` are genuine.
- `wxLogTrace( traceGalDispOpts, ... )` goes to a recording log target with the
  `KICAD_GAL_DISPLAY_OPTIONS` mask allowed or not, as the request says. wxWidgets prefixes a trace
  message with its mask when it delivers it (`"(KICAD_GAL_DISPLAY_OPTIONS) Change notification"`);
  the Rust shim's host reproduces that delivery, as the kiplatform Unix shim does.

## Behaviour worth knowing

- `NotifyChanged` releases an unmanaged subscription list: `OBSERVABLE_BASE::leave_iteration`
  resets `impl_` when only this observable holds it (see
  `port/upstream-issues/core-observable-unmanaged-release.md`). A second `NotifyChanged` without a
  new subscription therefore calls no observer (`notify-twice-released-*`), and an `Unsubscribe`
  after a notification dereferences the null list: undefined, refused as
  `undefined: OBSERVABLE_BASE::remove_observer without a list` (three controls). An observer that
  throws ends the notification after `leave_iteration()`, which releases the list too.
- `RgbToRgba` allocates `std::vector<uint8_t>( aPixelCount * 4 )` before reading: the `size_t`
  product wraps, `std::length_error` above `PTRDIFF_MAX` (compared, with its `what()`),
  `std::bad_alloc` above 2^56 bytes (compared: no x86-64 address space holds it, so it fails in every
  reference process and the port reports `Alloc` on every target). Anything else whose loop would
  access outside the vector or the buffers is undefined, whether or not the reference's allocation
  would succeed, and refused before allocating (nine controls, including wrapped sizes and a 2^42-byte
  request with an empty buffer).
- `FitImageToTexture` cannot produce a NaN or reach `KiROUND`'s overflow with a genuine image
  (dimensions are at least 1); `std::clamp( v, 1, aMaxTextureSize )` is defined because the guard
  leaves `aMaxTextureSize >= 1`. `KiROUND( 1.5 )` rounds away from zero (`fit-16`: 3x4 into 2).
- `GetStockCursor` on wxGTK 3.2: `wxCURSOR_MAX` is 29 (after `wxCURSOR_DEFAULT` and
  `wxCURSOR_ARROWWAIT`), and `IsStockCursorOk` rejects `wxCURSOR_SIZING`, so `MOVING` has no stock
  cursor; only `ARROW`, `BULLSEYE` and `HAND` do.
- No body reads `ADVANCED_CFG`: the constructor calls only `DPI_SCALING::GetDefaultScaleFactor()`
  (accepted `kicad_common`), `GetCursor` reaches `Pgm()` and nothing else outside the file.

## What remains

`CURSOR_STORE::GetCursor` always defers at `Pgm()` (12 deferred cases). Its static store is
constructed first on both sides, but neither reply contains the construction: the C++ store is a
function-local static, built once per process, so a reply that recorded it would depend on case
order. The constructor (`CursorMaps::construct`, including the `wxCHECK2` fallback for empty
definitions), `storeGetCursor` (with its `wxASSERT_MSG` and `wxNullCursor`) and the continuation
after `Pgm()` (the stock-cursor fallbacks) are implemented and unit-tested in Rust, but not compared;
they become comparable when `common.generated.ui.p002` provides `Pgm()`. The unit stays `partial`.
