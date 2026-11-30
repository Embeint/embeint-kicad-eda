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

- `wxImage::Scale` (`FitImageToTexture`) is a `--wrap` recorder while a request is armed: it
  records `(width, height, quality)` and forwards to wxWidgets' `Scale`, whose result
  `FitImageToTexture` returns. The request's image is genuine and initialized: black, or filled
  from public seeded, uniform or run-length (`{"runs": [[length, byte], ...]}`) RGB and alpha
  bytes, with an optional mask colour and cursor hot spots. The reply names the returned image
  (`input` when it shares the request's data, else `scaled`) and describes a scaled one: `IsOk()`,
  its size, its RGB and alpha bytes (hex up to 96 bytes, else their 64-bit FNV-1a hash), its mask
  colour and its hot-spot options. The other `wxImage` members are genuine too. Both sides hash
  every byte with the same parameters and the buffer lengths follow from the size and alpha
  presence, but for buffers over 96 bytes equal replies are matching fingerprints, not a lossless
  byte comparison: a 64-bit hash cannot detect every possible difference.
- No KiCad unit owns wxWidgets, so the deterministic wxWidgets 3.2.4 code the body reaches is
  ported where it is reached, as `kicad_kiplatform_unix::wx` does: `kicad_gal::wx_image` is
  `src/common/image.cpp`'s `Scale` with `ResampleBox` and `ResampleBicubic` (the two resamplers
  `wxIMAGE_QUALITY_HIGH` selects: box when both dimensions shrink, else bicubic), the mask colour
  and the scaled hot spots, in the source's `double` operation order. The Rust shim's
  `WxImageHost` serves its images with it. `ResampleNearest`/`ShrinkBy`, `ResampleBilinear` and
  `wxOnAssert` (an invalid size, a result `Create` refuses), which `FitImageToTexture` never
  reaches, are typed deferrals naming this unit. Between wxWidgets 3.2.4 and 3.2.9 (the local
  diagnostic host) `image.cpp` changed only `ResampleNearest`'s two start offsets and added an
  `IsOk()` check to `wxImage::InitAlpha()`; neither is reached, so the local results are
  representative for `Scale`.
- The wrapper refuses before forwarding what wxWidgets would evaluate with undefined behaviour:
  `ResampleBoxPrecalc` accumulates `oldDim * newDim` in an `int` (`undefined: wxImage::ResampleBox
  int overflow`, e.g. a 2^21-pixel-wide image box-averaged to 2^20) and the hot-spot product
  `GetOptionInt( ... ) * width` is an `int` (`undefined: wxImage::Scale hotspot int overflow`).
  Before a bicubic resampling the wrapper also recomputes `ResampleBicubic`'s `double` sums in
  wxWidgets 3.2.4's expression order and refuses the request if any `unsigned char` conversion
  would not truncate into 0..255 (`undefined: wxImage resample unsigned char conversion`); the
  image itself still comes from wxWidgets. The Rust model checks each conversion as it makes it
  and refuses with the same message, so both refuse exactly the same set. On
  `FitImageToTexture`'s path that set is empty (below), so the check is defensive and no control
  exercises it; the earlier harness limit, which refused every bicubic request with a varying
  alpha, is gone. Box sums are exact integers.
- `wxCursor( const wxImage& )` (`CURSOR_STORE`'s constructor) is a `--wrap` fake while a
  `get_cursor` request is armed: it constructs an empty `wxCursor`, because building a GTK cursor
  needs a display. The XPM decoding (`wxImage( xpm )`) and `SetOption` are genuine.
- `wxLogTrace( traceGalDispOpts, ... )` goes to a recording log target with the
  `KICAD_GAL_DISPLAY_OPTIONS` mask allowed or not, as the request says. wxWidgets prefixes a trace
  message with its mask when it delivers it (`"(KICAD_GAL_DISPLAY_OPTIONS) Change notification"`);
  the Rust shim's host reproduces that delivery, as the kiplatform Unix shim does.

## Bicubic conversions cannot leave 0..255 on FitImageToTexture's path

`FitImageToTexture` resamples bicubically only when one side keeps its size: it scales only when a
side exceeds the limit, the scale is below one, and `std::clamp( KiROUND( side * scale ), 1, limit )`
of the other side is at most that side, so wxIMAGE_QUALITY_HIGH picks `ResampleBicubic` (not both
sides shrink) exactly when the other side is unchanged. Along that side `scale_factor` is 1 (or the
side is 1 pixel, the centre branch), every `srcpixd` is an integer and `dd` is 0, so its weights are
the binary64 roundings of 1/6, 4/6 and 1/6 (`0x1.5555555555555p-3`, `0x1.5555555555555p-1`,
`0x1.5555555555555p-3`) and an exact 0 (`spline_weight` of -1, 0, 1, 2 sums small integers before
its final division by 6, which rounds). Their exact real sum is `1 - 2^-54`, and a sequential sum
rounds again; that error is far below the margins used below, and the bound needs no exact
partition of unity: the weights stay positive and the smallest stays above 0.166.
Along the shrinking side, `spline_weight( -1 - dd )` is a single non-negative cube; the weights of
`-dd` and `1 - dd` are at least 1/6 in exact arithmetic (`(2 - dd)^3 - 4 (1 - dd)^3 >= 1` and
`1 + 3dd + 3dd^2 - 3dd^3 >= 1` for `0 <= dd < 1`, over 6), far above their rounding error (at most
a few 1e-14); only `spline_weight( 2 - dd )`, exactly `dd^3 / 6`, can round below zero, when `dd`
is below about 1e-4 (it does: 3 x 31167 into 3 x 31166 gives -2.2e-16 for destination row 1), and
then its magnitude is at most about 1e-13 while the other three weights of that side are each
above 0.166.

The weights of each side total 1 up to 1e-13. If no weight of a destination pixel is negative,
every sum is a sum of non-negative terms: `sum + 0.5` is at most 255 (1 + 1e-12) + 0.5 without
alpha, `sum_a` at most 255 (1 + 1e-12), and `sum_c / sum_a` a weighted average of channel bytes up
to a relative rounding error of 1e-14, so each conversion truncates into 0..255. If one is
negative, every pixel weight `v * h` is 0, at least 0.166 * (1/6) > 0.027, or a negative of
magnitude below 1e-13. With channel and alpha bytes in 0..255 and 16 terms per destination pixel:

- without alpha, `sum + 0.5` lies within (0.5 - 1e-9, 255.5 + 1e-9);
- with alpha, if a positive-weight term has a non-zero alpha, `sum_a >= 0.027 - 1e-9` and the
  negative terms change `sum_c / sum_a` (a weighted average of channel bytes otherwise) by under
  1e-6, so `sum_c / sum_a + 0.5` lies within (0.49, 255.51); `sum_a` itself is below 255 times the
  weight total (1 + 1e-12), so it truncates into 0..255;
- if every positive-weight term is transparent, `sum_a` is 0 (black, alpha 0) or a negative above
  -1e-9 (alpha truncates to 0), and `sum_c / sum_a` is a ratio of same-signed sums, a weighted
  average of channel bytes up to a relative rounding error of 1e-14.

Every conversion therefore truncates into 0..255. The generator evaluates the exact sums for every
bicubic case with a varying alpha (`bicubic_conversions`) and finds none out of range;
`fit-bicubic-alpha-negative-weight` and `-white` are built so that destination row 1 has the
negative weight and a negative alpha sum (asserted by the generator), and they are compared like
every other case. A general `Scale` that resamples both sides (not reachable here) can have
products of two small weights and is not covered by this argument; the Rust model keeps its
per-conversion check there.

## Behaviour worth knowing

- `NotifyChanged` releases an unmanaged subscription list: `OBSERVABLE_BASE::leave_iteration`
  resets `impl_` when only this observable holds it (see
  `port/upstream-issues/core-observable-unmanaged-release.md`). A second `NotifyChanged` without a
  new subscription therefore calls no observer (`notify-twice-released-*`), and an `Unsubscribe`
  after a notification dereferences the null list: undefined, refused as
  `undefined: OBSERVABLE_BASE::remove_observer without a list` (three controls). An observer that
  throws ends the notification after `leave_iteration()`, which releases the list too.
- `RgbToRgba` allocates `std::vector<uint8_t>( aPixelCount * 4 )` before reading: the `size_t`
  product wraps, `std::length_error` above `PTRDIFF_MAX` (compared, with its `what()`), and
  `std::bad_alloc` from 2^56 bytes (compared, including exactly 2^56: that is the whole user address
  space of x86-64 with 5-level paging, part of which the process already maps, so it fails in every
  reference process and the port reports `Alloc` on every target). Below 2^56 the allocation still
  comes before any access, so a loop that would access outside the vector or the buffers is
  undefined only once the allocation succeeds. Up to 1 MiB it is taken to succeed and the request
  is refused as undefined (seven controls: short buffers, a non-null alpha shorter than the pixel
  count, wrapped sizes, and exactly 1 MiB); above 1 MiB the outcome (`std::bad_alloc` or the
  undefined loop) depends on the reference's memory, so the request is a harness limit that
  neither program attempts (`harness limit: RgbToRgba allocation`: 1 MiB + 4, 4 TiB and
  2^56 - 4 bytes). The adapter passes `alpha->data()`, which is `nullptr` for an empty
  `std::vector` that never allocated (libstdc++), so an empty alpha takes the opaque branch: the
  former `control-rgba-alpha-empty` is the compared case `rgba-empty-alpha-null` (`010203ff`).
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
constructed first on both sides, but neither reply records the construction, so the constructor
(`CursorMaps::construct`, including the `wxCHECK2` fallback for empty definitions) is executed in
both programs and compared in neither; the oracle's toolkit cursors are the empty cursors of its
`wxCursor( const wxImage& )` wrapper. This gap does not depend on `Pgm()`: the C++ store is a
function-local static, built once per process, but a harness can still compare the construction now,
by running each such request in a fresh process (or a fork taken before the first `GetCursor`) and
recording the constructor's toolkit calls (the XPM images, their `SetOption` hot spots and scale
factors, each `wxCursor( image )`), or by returning a deterministic snapshot of the constructed store.
That needs recorders for `wxImage( xpm )` and `wxImage::SetOption` and is not done here. What does
need `Pgm()` (or an authorized settings host) is everything after it: `storeGetCursor` (with its
`wxASSERT_MSG` and `wxNullCursor`) and the stock-cursor continuation, which are implemented and
unit-tested in Rust only. The unit stays `partial`.
