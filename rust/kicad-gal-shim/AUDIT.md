# color4d.h header port audit

Unit `include.gal.application.ui.p001`: `include/gal/color4d.h` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`, ported in `kicad_gal::color4d`
(`rust/kicad-gal/src/color4d.rs`), a new portable `no_std` crate. No accepted Rust deferral named
this unit before (`git grep include.gal.application.ui.p001` finds only generated extractor data),
so no caller was wired.

## Owned bodies

| Upstream | Rust | Branches and operations |
| --- | --- | --- |
| `EDA_COLOR_T` | `EdaColor`, `EDA_COLORS` | all 39 enumerators by value; the value is private and `from_underlying` accepts exactly the enumeration's range, -2^20 to 2^20 - 1 (21-bit bit-field, [dcl.enum]/8), refusing the values whose conversion is undefined |
| `StructColors` | `StructColors` | declaration only (fields `m_Blue`, `m_Green`, `m_Red`, `m_Numcolor`, `m_ColorName`, `m_LightColor`) |
| `COLOR4D()` and the in-class member defaults | `Color4D::new`, `Default` | `r = g = b = 0`, `a = 1.0`, no text |
| `COLOR4D( double, double, double, double )` | `from_rgba`, `from_rgba_with` | members, then the four `wxASSERT`s in order (lines 124-127) |
| `Brighten` / `Darken` | `brighten(_with)`, `darken(_with)` | factor `wxASSERT` (208 / 225), `1.0 - aFactor` once, then r, g, b in place; returns the receiver (`self` in the reply); `m_text` kept |
| `Invert` | `invert` | `1.0 - x` for r, g, b; alpha kept; returns the receiver |
| `Brightened` / `Darkened` / `Mix` | `brightened(_with)`, `darkened(_with)`, `mix(_with)` | factor `wxASSERT` (267 / 281 / 295), the arithmetic, then the four-component constructor and its assertions; the result has no text |
| `WithAlpha` | `with_alpha(_with)` | alpha `wxASSERT` (311), then `COLOR4D( r, g, b, aAlpha )` |
| `Inverted` | `inverted(_with)` | `COLOR4D( 1.0 - r, 1.0 - g, 1.0 - b, a )` with its assertions |
| `GetBrightness` | `get_brightness` | `r * 0.299 + g * 0.587 + b * 0.117` left to right |
| `std::hash<KIGFX::COLOR4D>` | `impl StdHash` | `hash_val( r, b, g, a )` (blue before green) through the accepted `kicad_hash::hash_val` (libstdc++ `std::hash<double>`: both zeros hash to 0, NaN bytes hashed) |

`m_text` (`std::shared_ptr<wxString>`) is `Option<Rc<WxString>>` over the accepted
`kicad_map_helpers::wx_string::WxString` co-port; `Clone` shares it as the copy constructor does.

## Assertions

`wxASSERT( cond )` (wx 3.2.4, `wxDEBUG_LEVEL` 1) calls `wxOnAssert( __FILE__, __LINE__,
__WXFUNCTION__, #cond, (const char*) NULL )` when a handler is installed. The `*_with` variants take
the host callee; the production `deferred_assert` returns `Unported { upstream: "wxOnAssert", unit:
include.gal.application.ui.p001 }` (no unit ports the handler and the call is reached from this
unit's bodies, as in the grid_geometry.cpp and include/font ports). The shim's
`--assert-host=returning` records each call and returns, as wx's default handler does without a
`wxApp`; the oracle wraps the process's handler the same way and reports line, function
(`__FUNCTION__`: `COLOR4D`, `Brighten`, ...), condition and message (empty), and rejects any
assertion from another file.

## Floating point

Each body runs in its own `[[gnu::noipa]]` function of `port/oracle/shims/color4d_p001.cpp`, so it
is compiled once in a fixed context. Disassembled from `color4d_p001.cpp.o` (GCC 13.3, `-O3
-ffp-contract=off`, sha256 `25f65706b76223b7483fc2b971f2a8cef8c3a4d69d2d98d5badbb4cd6340228e`); r
and g share one packed instruction, b is scalar; AT&T `op src, dst`:

| Body | Destination operand |
| --- | --- |
| `Brighten` | `x * keep`: `keep` (`mulsd 0x10(%rbx),%xmm1`, `mulpd %xmm4,%xmm2`); `+ aFactor`: the product |
| `Brightened` | `x * keep`: `x`; `+ aFactor`: the product for r, g (`addpd %xmm3,%xmm1`), `aFactor` for b (`addsd %xmm1,%xmm0`) |
| `Darken` | `keep` |
| `Darkened` | `x` |
| `Mix` | r, g: `aColor.x * keep` has `keep`, `x * aFactor` has `x`, the sum has `x * aFactor`; b: `aColor.b`, `aFactor`, `aColor.b * keep` |
| `GetBrightness` | both sums: the left sum (products with a constant have one possible NaN operand) |
| `Invert`, `Inverted`, every `1.0 - v` | `subsd`/`subpd` with `1.0` as destination (fixed by the encoding) |

`keep` is `1.0 - aFactor`. The crate's private `sse2` model (the rules of the accepted
`kicad_math::sse2` and `kicad_hash::sse2`: destination NaN quieted, else source NaN quieted, else
the default NaN `0xfff8000000000000` for an invalid operation) applies each order, so NaN sign and
payload agree natively and in wasm. No libm call is reached; nothing rounds to an integer.

## Deferrals (out-of-line members)

Declared here, defined in `common/gal/color4d.cpp` (unit `common.gal.application.ui.p001`, `todo`):
each returns `Unported { upstream: <C++ symbol>, unit: common.gal.application.ui.p001 }` with an
`UNPORTED(common.gal.application.ui.p001)` tag: `COLOR4D( EDA_COLOR_T )`, `FromCSSRGBA` (default
alpha 1.0 documented), `COLOR4D( const wxString& )`, `COLOR4D( const wxColour& )`,
`SetFromWxString`, `ToCSSString`, `SetFromHexString`, `ToHexString`, `ToColour`, `LegacyMix`,
`ToHSL`, `FromHSL`, `Saturate`, `Desaturate`, `ToHSV` (default `aAlwaysDefineHue = false`
documented), `FromHSV`, `Distance`, `Compare`, `RelativeLuminance`, `ContrastRatio`,
`FindNearestLegacyColor`, `UNSPECIFIED`, `WHITE`, `BLACK`, `CLEAR`, `operator==`, `operator!=`,
`operator<`, `operator<<`, `to_json`, `from_json`, `colorRefs()`. `wxColour`, `std::ostream` and
`nlohmann::json` are host values, generic as the accepted kiplatform UI host's `Colour`. The unit
tests check every deferral's symbol and unit and `include_str!` both unit records.

## Input contract

Every inline body is defined for every input (double arithmetic, comparisons, `std::hash`; no
integer conversion, loop or allocation an input controls), so nothing is refused. Controls are the
21 malformed requests of `port/oracle/fixtures/color4d-controls.jsonl`.

## Cases

`generate_cases.py` writes 9944 public cases (seed 20261129, byte-identical on every host): the
default constructor and the enumerators; the constructor with 26 special values (signed zeros,
subnormals, 1 ± ulp, ±2, ±max, ±inf, quiet and signalling NaNs of both signs with payloads) in each
position and in all four, plus random in-range and random-bit components; every factor body over 38
colours (random, one special per channel, NaN-payload triples) and 32 factors; Mix over colour pairs
including NaN triples against each other; one-colour bodies over 438 colours plus 216 NaN triples
for `GetBrightness` and the hash.

Local diagnostic comparison against the GCC 13.3 oracle (glibc 2.39 libm bound, oracle sha256
`99268788...`): 9944 cases, 4916 compared exactly, 5028 deferred at the production `wxOnAssert`
(exactly the cases `check_deferrals.py` derives from the inputs), 0 failures; with the returning
assertion host all 9944 compared with exact decoded protocol equality (every component's bit
string, the assertion sequence, case identity and array order; the raw streams differ only in JSON
object key order, which the oracle sorts and Rust keeps in insertion order); 6874 NaN-valued result
fields. 21 controls refused identically by the oracle and both Rust hosts. Every case and control
replays identically in import-free wasm. The unit is `partial` (the deferrals are the production
`wxOnAssert`); no golden.

Two-NaN operand orders reached by the production host: `GetBrightness` and the hash. Those of
`Brighten`, `Brightened`, `Darken`, `Darkened` and `Mix` follow a failed assertion (a NaN factor, or
NaN components reaching the constructor), so they are compared with the returning host only.
