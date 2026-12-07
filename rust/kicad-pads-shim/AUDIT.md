<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# PADS attribute mapping and unit conversion

Unit `common.io.pads.application.pure.p001` owns all 25 definitions in
`common/io/pads/pads_attribute_mapper.{cpp,h}` and `pads_unit_converter.{cpp,h}`
at `4cf939778df04d2b747bb2c4714fc5014a7565c7`. No dependency, owned body or
continuation is deferred. No existing Rust UNPORTED caller names these classes.

| Upstream definitions | Portable implementation and observations | Remaining qualification |
| --- | --- | --- |
| Attribute mapper constructor, normalizeAttrName, GetKiCadFieldName | `kicad_io::pads::AttributeMapper`: all 30 aliases; byte strings, C-locale lowercase, no trim/Unicode folding, unknown original spelling preserved | Locale variants beyond the oracle's initial C locale |
| AddMapping, GetMappings | Custom replacement takes precedence, normalized keys, unsigned byte lexical order, raw values including NUL/high bytes; borrowed map and independently owned returned field copies | Standard allocator/node identity traces |
| IsStandardField, IsReferenceField, IsValueField, IsFootprintField | All four actual public predicates executed; standard means only Reference/Value/Footprint, including custom remaps to these exact spellings | None in defined input domain |
| Unit constructor, all five getters, SetBaseUnits, SetBasicUnitsMode, SetBasicUnitsScale, updateScaleFactor | `UnitConverter`: exact constants/defaults, signed fixed-int UnitType stores, unknown values preserve effective scale, latent BASIC scale and overrides survive switching | Allocation traces |
| ParseFileHeader, ParseUnitCode | Exact case-sensitive substring priority BASIC/MILS/METRIC/INCHES and exact code aliases, N/invalid/empty handling | None |
| PushUnitOverride, PopUnitOverride | Nested stack, invalid push preserves state, empty pop, base changes while hidden, BASIC takes precedence | None |
| ToNanometers, ToNanometersSize | Source-order multiply then round halfway away from zero, then checked int64 conversion; both genuine functions observed | C++ undefined conversions are precise refusals |

The existing GPL-compatible, vendored MIT `libm` 0.2.16 supplies `round`; no new
external library or lockfile version is introduced. The portable module has no
unsafe, global state, host imports, I/O or panics. Input-driven allocations use
fallible reservation. Private custom maps use a sorted Vec; callers borrow the
map and receive owned field copies with typed allocation errors.

The adapter's public contract is a program of at most 1,024 operations, with byte
arrays at most 16,384 bytes. Double values are 16 hexadecimal binary64 bits,
including signalling/quiet NaNs and signed zeros. Such values remain legal stores;
only conversions whose rounded result is outside [-2^63,2^63) are refused. Native
enum casts retain all int32 values because `enum class PADS_UNIT_TYPE` has fixed
underlying type int. The guard alone mirrors the private effective scale from
actual getters and successful stack operations; reported conversions come only
from the unchanged native functions. It never replaces a defined native result.

Both unchanged source files compile once in `pads-reference`. The adapter is
registered in both genuine executables; a closure CTest checks both final links,
source ownership and eight missing/duplicate/wrong-link mutation controls. Only
the four owned raw pinned files extend the reference export. Accepted archives,
wrapper order and initialization remain intact.

Generated public programs exercise aliases, all byte values, custom replacement,
long strings, case/NUL behavior, nested/masked overrides, unknown fixed-int units,
exact rounding boundaries and legal int64 endpoints. Refusal/protocol controls
retain malformed requests and every forbidden conversion, each followed by a
genuine successful conversion. Native and import-free wasm use the same corpus
and controls; no golden is blessed. Validation counts and artifact bindings will
be added after the clean compiled checkpoint has run.
