<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# common.gal.application.ui.p001: audit

Pinned KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`. Port: `kicad_gal::color4d_source`,
`bitmap_texture_source`, `cursors_source` and `gal_display_options_source` (`rust/kicad-gal/src/`).
Oracle adapter: `port/oracle/shims/common_gal_p001.cpp`, calling the unchanged `common/gal/color4d.cpp`
that the `font-reference` archive already compiles, the unchanged `gal_display_options.cpp` of
`gal-display-options-reference`, and the unchanged `bitmap_texture.cpp` and `cursors.cpp` of the new
`common-gal-reference` archive. The shim's `src/rest.rs` mirrors the adapter's second section.

## Scope

| Upstream | State |
| --- | --- |
| `common/gal/color4d.cpp` (1-652) | every body ported and compared |
| `common/gal/gal_display_options.cpp` (1-61) | every body ported and compared |
| `common/gal/bitmap_texture.cpp` (1-91) | every body ported and compared |
| `common/gal/cursors.cpp` (1-459) | every body ported; `GetStockCursor` compared; `GetCursor` defers at `Pgm()` (`common.generated.ui.p002`), so its constructor, `storeGetCursor` and continuation are Rust-tested only |

The unit is `partial`: 12 `GetCursor` cases defer at `Pgm()`.

## Evidence table (color4d.cpp)

| Upstream symbol | Implemented | Successful operation checked | Refusals | Gap |
| --- | --- | --- | --- | --- |
| `colorRefs()` | static table, 35 entries | `color-refs` (every field) | none | none |
| `UNSPECIFIED`, `WHITE`, `BLACK`, `CLEAR` | associated consts | `statics` | none | none |
| `COLOR4D( EDA_COLOR_T )` | range test, table search | `eda-*` (all 39 enumerators, both range ends, combined flags) | value outside the 21-bit range (controls) | none |
| `COLOR4D( const wxString& )` | hex, then `SetFromWxString`, then `m_text` | `wx-string-*` (252: hex, named, empty, NUL, non-ASCII, four scripts) | none | none |
| `COLOR4D( const wxColour& )` | channels over 255 | `wx-colour-*` | none | none |
| `SetFromWxString` | `WxColourHost` callee | `set-wx-*` (text kept or cleared, true/false) | none | none |
| `SetFromHexString` | `Trim`, length, `#`, glibc 2.39 `swscanf %lx` | `hex-*` (white space, signs, `0x`, overflow, NUL, non-ASCII, 6/8+ digits) | none | none |
| `ToHexString` | `KiROUND` right to left (a, b, g, r), `%02X` | `hex-string-*` (NaN, infinities, huge: logged overflow order) | none | none |
| `ToCSSString` | `ToColour`, `rgb(...)`/`rgba(...)`, `FromCDouble( x, 3 )` | `css-*`, `css-alpha-*` (every alpha byte) | channel cast out of range (controls) | none |
| `ToColour` | `x * 255 + 0.5` to `unsigned char` | `colour-*` | out of range or NaN (controls) | none |
| `LegacyMix` | `(unsigned)` OR, `( a + a ) / 2` | `legacy-mix-*` (alpha NaN pairs) | `(unsigned)` out of range (controls) | none |
| `ToHSL` | min/max, lightness, saturation, hue, loop | `to-hsl-*` (300, specials incl. NaN payloads) | loop guard unreachable (hue is NaN or >= 300) | none |
| `FromHSL` | inline x87 `fprem` remainder, P/Q sextants | `from-hsl-*` (300) | none (defined everywhere) | none |
| `ToHSV` | min/max, NAN or 0 hue | `to-hsv-*` (300, both `aAlwaysDefineHue`) | none | none |
| `FromHSV` | loop, `(int)`, p/q/t, sextant switch | `from-hsv-*` | stagnant or > 360 * 2^24 loop, `(int)` out of range (controls) | none |
| `Saturate` | equal test, `ToHSV(true)`, `FromHSV` | `saturate-*` | undefined `(int)` of a NaN hue (controls) | none |
| `Desaturate` | equal test, `ToHSL`, `FromHSL( h, 0, l )` | `desaturate-*` (300) | none | none |
| `Distance` | three squares, two sums | `distance-*` (300) | none | none |
| `Compare`, `operator==`, `!=`, `<` | text first, then channels | `compare-*`, `equals-*`, `not_equals-*`, `less-*` (1200, texts incl. empty/NUL/negative units) | none | none |
| `RelativeLuminance`, `ContrastRatio` | `reference_libm::pow`; inline copy for `aRight` | `luminance-*`, `contrast-*` (600) | none | none |
| `FindNearestLegacyColor` | index of the nearest table entry | `nearest-*` | `int` overflow (controls) | none |
| `FromCSSRGBA` | clamps, alpha `std::clamp` | `css-rgba-*` (NaN alpha kept) | none | none |
| `operator<<` | text or `ToCSSString` through `insert_wx_string` | `insert-*` (108: widths, fill, null/short buffers, states, exception masks, UTF-8, NUL, assertion above U+10FFFF) | channel cast without a text (controls) | none |
| `to_json` | `ToStdString` (C locale) of the text or CSS | `json-*`, `json-text-*` | channel cast without a text (controls) | none |
| `from_json` | `get<std::string>`, `wxString( std::string )`, `SetFromWxString` | `from-json-*` (strings, non-ASCII, every JSON type: `type_error` 302) | none | none |

## Evidence table (gal_display_options.cpp, bitmap_texture.cpp, cursors.cpp)

| Upstream symbol | Implemented | Successful operation checked | Refusals | Gap |
| --- | --- | --- | --- | --- |
| `GAL_DISPLAY_OPTIONS()` | `GalDisplayOptions::new`: null observer list, member initializers, `DPI_SCALING::GetDefaultScaleFactor()` (accepted `kicad_common`) | `display-new` (every member, exact bits) | none | none |
| `GAL_DISPLAY_OPTIONS::NotifyChanged` | `GalDisplayOptions::notify_changed` over `NotifyChangedHost`: `wxLogTrace( traceGalDispOpts, ... )`, then the accepted `Notify` template | `notify-*` (180: every scripted subscription program, null entries, duplicates, observers unsubscribing themselves/others/absent ones during the loop, throwing observers, repeated notifications after the unmanaged list is released, trace mask allowed or not, NaN payloads in the member observers read) | `Unsubscribe` with no subscription list (3 controls) | none |
| `KIGFX::FitImageToTexture` | `bitmap_texture_source::fit_image_to_texture` over `WxImageHost` | `fit-*` (186: no limit, exact fit, either side over, rounding to 0 clamped to 1, `KiROUND( 1.5 )`, 2^22-pixel images, `INT_MIN`/`INT_MAX` limits; the recorded `Scale` arguments, which image is returned, and for the 177 that scale the real returned image: size, RGB and alpha bytes or their fingerprint, mask colour, hot spots) | the undefined `int` overflows of wxWidgets' `Scale` (32 box-accumulator controls, 30 of them former `fit-random-*` cases, and 2 hot-spot controls); an out-of-range bicubic `unsigned char` conversion (exact preflight of the sums; proven unreachable on this path, so no control) | none |
| `wxImage::Scale` (wxWidgets 3.2.4, reached by `FitImageToTexture`) | `wx_image::scale`: `wxCHECK_MSG`s, same-size `*this`, `wxIMAGE_QUALITY_HIGH`'s choice, `ResampleBox`, `ResampleBicubic` (B-spline weights, edge clamping, centre pixel for a one-pixel side), alpha-weighted sums, mask colour, hot-spot scaling | through the 177 scaling `fit-*` cases: box with and without alpha (zero, opaque, seeded), bicubic with no alpha, a uniform alpha (zero, half, opaque) and 26 varying seeded or run-length alphas (`fit-bicubic-alpha-*`, including a spline weight rounded below zero with a negative alpha sum), saturated channels, masks, hot spots (negative, one axis, near `INT_MAX`) | `int` overflows and out-of-range `unsigned char` conversions as `Undefined` | `ResampleNearest`/`ShrinkBy`, `ResampleBilinear` and `wxOnAssert` are typed deferrals naming this unit (never reached by `FitImageToTexture`) |
| `KIGFX::RgbToRgba` | `bitmap_texture_source::rgb_to_rgba` (`u64` `size_t`, wrapping size, fallible reservation) | `rgba-*` (77: empty, extra bytes, alpha, an empty (null) alpha taking the opaque branch, `std::length_error` with its `what()` incl. wrapped sizes, `std::bad_alloc` from 2^56 bytes incl. exactly 2^56) | loop access outside the buffers after an allocation of at most 1 MiB (7 controls: short buffers, a non-null short alpha, wrapped sizes, exactly 1 MiB); a resource-dependent allocation above 1 MiB and below 2^56 bytes (3 harness limits) | none |
| `KIGFX::ImageToRgba` | `bitmap_texture_source::image_to_rgba` | `image-rgba-*` (69: genuine images with data, alpha, mask colours hitting some/all/no pixels, alpha over mask, 4096-pixel images) | none | none |
| `CURSOR_STORE::GetStockCursor` | `cursors_source::get_stock_cursor` with the accepted wxgtk `is_stock_cursor_ok` | `stock-cursor-*` (81: every `KICURSOR`, ints outside it) | none | none |
| `CURSOR_STORE::GetCursor` | `CursorStore::get_cursor` (store constructed on the first call, then `Pgm()` through `PgmHost`, then the continuation) | `get-cursor-*` (12) are deferred at `Pgm()` on both sides | none | `Pgm()` (`common.generated.ui.p002`): the continuation is Rust-tested only |
| `CURSOR_STORE::CURSOR_STORE()`, `storeGetCursor`, `cursors_defs` | `CursorMaps::construct`/`construct_from` (map key order, first of equal keys, `wxCHECK2( !defs.empty(), continue )`), `CursorMaps::store_get_cursor` (`wxASSERT_MSG`, `wxNullCursor`), `CURSOR_DEFS`/`XPM_NAMES` (non-Windows images) | executed before the deferral in both programs, not in any reply; Rust unit tests check the 48-cursor construction sequence, the empty-definition check, the HiDPI fallback, lookups and the not-found assertion | none | the construction is comparable before `Pgm()` (a fresh process or fork per request recording the constructor's toolkit calls, or a construction snapshot) but not compared yet; `storeGetCursor` and the continuation need `Pgm()` |

Hosts of these bodies: while a request is armed (`ORACLE_COMMON_GAL_WRAPS`; unarmed calls reach
wxWidgets), the oracle's `wxImage::Scale` is a `--wrap` recorder that refuses wxWidgets' undefined
`int` overflows and (defensively, from an exact preflight of the sums) an out-of-range bicubic
`unsigned char` conversion and otherwise forwards to the real `Scale`, and `wxCursor( const
wxImage& )` is a fake building an empty cursor (no display). The request's images are genuine and
initialized (black, or public seeded, uniform or run-length bytes); every other
`wxImage` member, the XPM decoding and `wxLogTrace` are genuine, the trace going to a recording log
target (wxLog prefixes the message with its mask). The Rust host serves `Scale` with the wxWidgets
3.2.4 model `kicad_gal::wx_image`. `cursors.cpp` is built only with the wxgtk
application ui adapter, whose pinned `ui.cpp` defines `IsStockCursorOk`; the fail-closed `Pgm()` of
`reference/common_gal_pgm_deferred.cpp` throws the deferral marker. No path reads `ADVANCED_CFG`.

## Compiled operand order

From the disassembly of `color4d.cpp.o` in `font-reference` (GCC 13.3 `-O3 -ffp-contract=off
-fno-fast-math`, built locally with the extracted Ubuntu g++-13 13.3.0; object sha256 `7ee87219...`
for this build path). Only a `+` or `*` with two possibly NaN operands needs an order; each such site
is a named constant in `color4d_source.rs`:

- `ToHSL`: `( max + min )` keeps `min` (`addsd %xmm1,%xmm0`). Both operands are the same NaN when both
  are NaN, since only `r` can make `std::min`/`std::max` NaN.
- `FromHSL`: `P = ( ... ) * S` keeps the parenthesis; `Q = P * ( ... )` keeps the parenthesis; every
  channel sum keeps `P` or `Q` (`addpd %xmm1,%xmm3`/`%xmm1,%xmm0`). `2.0 * L` is `L + L`, `P / 2.0`
  is `0.5 * P`; both give the same bits.
- `FromHSV`: `aInV * ( ... )` keeps the parenthesis for p, q and t; `aInS * ff` keeps `aInS`,
  `aInS * ( 1.0 - ff )` keeps the parenthesis (`ff` is never NaN on a defined path).
- `LegacyMix`: `aColor.a + a` keeps `aColor.a`, then `* 0.5`.
- `Distance`: both sums keep the left sum.
- `RelativeLuminance` (out of line): the first sum keeps the red term, the second the blue term.
  `ContrastRatio` computes `aLeft` through that call and `aRight` through an inline copy whose two
  sums both keep the left sum.
- `FromHSL`'s `std::fmod( scaled_hue, 2.0 )` is `fld 2.0; fld x; fprem` until C2 clears, then `fstpl`:
  the exact remainder for finite `x`, the quieted NaN, or the x87 default NaN for an infinity. When
  the result is NaN the code calls `fmod` and discards its value (only `errno`).
- `ToHSV`'s `NAN` is `.LC16` = `0x7ff8000000000000`.

## Hosts

`wxColour::FromString` is called directly by `SetFromWxString` (devirtualized on its local
`wxColour`), so the oracle links `-Wl,--wrap=_ZN8wxColour10FromStringERK8wxString`: armed, the fake
records the string and returns the request's script; the Rust `WxColourHost` replays the same
script and records the same calls. `KiROUND`'s overflow report is recorded by `kimath_log::Logged`
and the shim's `RecordingLog`; `--kimath-log=deferred` gives the production deferral. The strict
UTF-8 assertion of `operator<<` is recorded by a handler wrapping the process's (which returns);
`--assert-host=deferred` gives the production deferral. The shim's own tests check that the
production hosts change exactly the requests that reached those calls.

## Comparison

Local diagnostic (WSL; extracted g++-13 13.3.0; hosted `GLIBC_TUNABLES`; glibc 2.39 libm preload;
host glibc 2.43 and wxWidgets 3.2.9; oracle sha256 `09067574...`, all 27 oracle ctests pass; every
reply diffed): 6602 cases, 6578 exact, 12 deferred (`GetCursor` at `Pgm()`), 12 different. The 12 are
`wx-string-26-*`, `wx-string-53-*`, `hex-15-*` and `hex-42-*`: `#0xg23456` and `#0x
3`, where
glibc 2.43's `swscanf( "%lx" )` converts nothing but glibc 2.39 (the reference) converts `0`, as the
port does (checked with a probe program under both libcs; see
`port/findings/common-gal-color4d-source-port.md`). By family: color4d.cpp 5996 cases (5984 exact
locally, 12 glibc-2.43 only), display options 1 + 180, FitImageToTexture 186 (177 of them scaled by
the real `wxImage::Scale` and compared image for image), RgbToRgba 77, ImageToRgba 69,
GetStockCursor 81, all exact; GetCursor 12 deferred. wxWidgets 3.2.9's `image.cpp` differs from
3.2.4 only in `ResampleNearest`'s two start offsets and an `IsOk()` check added to
`wxImage::InitAlpha()`, neither reached, so the local `Scale`
results are representative. 220 controls (128 color4d.cpp, 92 new: 44 undefined, 5 harness limits,
43 malformed) are refused identically by the oracle and by Rust with both host configurations. The
hosted live job (`rust-gal-common-live`, glibc 2.39, wxWidgets 3.2.4) is the comparison of record.
Scaled images above 96 bytes are compared by their 64-bit FNV-1a hashes (both sides hash every byte
with the same parameters): equal replies there are matching fingerprints, not a lossless byte
comparison.

Before the review fixes of 2026-12-01 the corpus had 6545 cases and 168 controls, and `Scale` was a
fake returning a tagged 1x1 image. By family the cases moved as follows: FitImageToTexture 131 to
160 (30 former `fit-random-*` cases whose box resampling overflows an `int` in wxWidgets became
controls; 19 named and 40 random scaling cases were added; every scaling case now carries pixels and
compares the returned image), RgbToRgba 75 to 77 (`rgba-empty-alpha-null`, formerly
`control-rgba-alpha-empty`, and `rgba-bad-alloc-at-bound`, exactly 2^56 bytes), every other family
unchanged. Controls 168 to 212: `control-rgba-alpha-empty` left, `control-rgba-below-bound` is now
2^56 - 4 bytes and with `control-rgba-large` a harness limit, `control-rgba-resource-bound` (undefined)
and `control-rgba-above-resource-bound` (harness limit) mark the 1 MiB bound, and 32 box-overflow, 2
hot-spot-overflow, 1 bicubic-alpha and 8 malformed `fit_image_to_texture` controls were added. The
5996 color4d cases and 128 color4d controls are an unchanged byte prefix.

After the re-check of 2026-12-01 (head `e90d991fe5`) the bicubic harness limit, which refused every
bicubic request with a varying alpha, is replaced by an exact preflight of `ResampleBicubic`'s
`unsigned char` conversions, which cannot fail on `FitImageToTexture`'s path (proof in the
findings). FitImageToTexture 160 to 186: `fit-bicubic-alpha-seed` (formerly
`control-fit-bicubic-alpha-seed`, 1x9 into 1x4, RGB `9b39d742df7ed878527c1ab9`, alpha `8d97899f`)
and 25 more varying-alpha bicubic cases (seeded and run-length alphas, masks, hot spots, the
one-pixel centre branch, and a 3x31167 image whose destination row 1 has a spline weight rounded
below zero and a negative alpha sum). Controls 212 to 220: that control left, 9 malformed
run-length fills were added. Every other id, request and reply is unchanged; the 5996 color4d
cases and 128 color4d controls remain the byte prefix.

Caller units rerun against the same oracle: `include.gal.application.pure.p001` (whose seven
deferrals to this unit are wired) 705 cases, 705 exact, 0 deferred; 48 controls identical.
`include.gal.application.ui.p001` 9944 cases, 4916 exact, 5028 deferred (its own production
`wxOnAssert`), 0 failures; 21 controls. `include.plotters.application.ui.p001` 810 cases, 797 exact,
13 deferred (its own boundaries), 0 failures. None of their corpora reached the wired bodies.
