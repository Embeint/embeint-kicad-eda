<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# common.gal.application.ui.p001: audit

Pinned KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`. Port: `kicad_gal::color4d_source`
(`rust/kicad-gal/src/color4d_source.rs`). Oracle adapter: `port/oracle/shims/common_gal_p001.cpp`,
calling the unchanged `common/gal/color4d.cpp` that the `font-reference` archive already compiles.

## Scope

| Upstream | State |
| --- | --- |
| `common/gal/color4d.cpp` (1-652) | every body ported and compared |
| `common/gal/gal_display_options.cpp` (1-61) | not ported in this pass |
| `common/gal/cursors.cpp` (1-459) | not ported in this pass |
| `common/gal/bitmap_texture.cpp` (1-91) | not ported in this pass |

The three remaining files need the Rust types of `include.gal.application.pure.p001`
(`GalDisplayOptions`, the cursor store, the bitmap texture declarations), which reach `rust` with
#138 in batch #140; they are the remaining work of this unit, which is therefore `partial`.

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
host glibc 2.43 and wxWidgets 3.2.9): 5996 cases, 5984 exact, 0 deferred, 12 different. The 12 are
`wx-string-26-*`, `wx-string-53-*`, `hex-15-*` and `hex-42-*`: `#0xg23456` and `#0x\0123`, where
glibc 2.43's `swscanf( "%lx" )` converts nothing but glibc 2.39 (the reference) converts `0`, as the
port does (checked with a probe program under both libcs; see
`port/findings/common-gal-color4d-source-port.md`). 128 controls are refused identically by the
oracle and by Rust with both host configurations. The hosted live job (`rust-gal-common-live`,
glibc 2.39, wxWidgets 3.2.4) is the comparison of record.

The caller unit `include.gal.application.ui.p001`, rerun against the same oracle: 9944 cases, 4916
exact, 5028 deferred (its own production `wxOnAssert`), 0 failures; 9944 exact with the returning
assertion host; 21 controls. Unchanged: its corpus never reached the 32 wired members.
