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
and controls; no golden is blessed. Clean compiled checkpoint and evidence bindings follow below.

## Clean diagnostic validation

Compiled source `2cc7a34d6eddbd88401f05181f04ce459883f991`, tree
`a2bbbf7e8a9de66a52224782e161be27c7866ba2`, accepted base `81ef53d37291`.
All 42 CTests pass, including genuine PADS inputs and closure tests.
All 1,202 public programs compare exactly, with zero deferrals, failures or
unprocessed rows; 1,552 successful coordinate/size conversion pairs are observed.
All 37 refusal/protocol controls and 37 immediate successful followups match.
All 1,276 C++/Windows Rust/Linux Rust/import-free wasm replies agree; Windows and
Linux Rust reply bytes have identical SHA-256. Scoped Rust 1.85 and current
Windows/Linux tests (15), fmt, Clippy and wasm portability pass. Fifteen planner,
19 transport and 16 trigger regressions, all 47 filters, actionlint, accounting,
16 evidence-policy and two raw-export tests pass. All 94 corpus registrations
resolve. No golden was created or changed.

Raw Windows Git verifies all 1,300 pin files and 305 overlay files. The audited
native graph has 381 compilation entries; both final links and all eight closure
mutations pass. Embedded/file provenance agrees, and 146 ldd-resolved dependency
hashes (not a complete trace of lazily loaded modules) are preserved. Compact bindings are in `validation/2026-12-07-2cc7a34d/`.
Full build logs, binaries, requests, replies, provenance, compiler/link commands
and libraries remain at `~/pads-p001-native-20261207/evidence-2cc7` and
`C:/Users/KarlVonRichter/AppData/Local/Temp/pads-next/native-artifacts-2cc7.tar.gz`
(SHA-256 `ec06582f5e240642c776a38460bbe27611e72968668420e8f03a5d93d3d79f6b`).
The build and subsequent Rust locks were acquired/released normally, using only
the dedicated owned root; no lock remains held.

Local GCC 15.2/glibc 2.43/wx 3.2.9 evidence is diagnostic. Exact final-head
GCC 13.3/glibc 2.39/wx 3.2.4 CI and a separate independent review remain pending.
The unit remains partial with no golden. The initial evidence-only commit `2804ed42` preserved every
compiled source, input, workflow and native overlay byte.

## Raw integer byte correction after independent review

Independent review of `2804ed420064b75d0e07c792b56dc7f3bab1b796` found that
`Value::as_u64` alone rejects the preserved JSON integer spelling `-0`, while
the native byte parser accepts signed zero. The Rust shim now accepts bounded
signed or unsigned integer bytes. Floating spellings (`-0.0`, `0.0`, `0e0`,
`1e0`), negative bytes and values above 255 still fail exactly. No portable helper
body, native C++ source, corpus, dependency, workflow or comparison rule changed.

The raw protocol controls now contain 54 numeric-spelling probes across all six
byte-input paths, each with a successful followup. Together with the original
37 probes, there are 91 probes plus 91 immediate successes (182 replies).
The new controls reject the preserved pre-fix shim. Both genuine C++ and corrected
Rust pass every expected control. The original 1,276 requests/replies remain an
unchanged prefix of the expanded replay.

Fresh execution of the preserved genuine ELF and corrected Windows Rust matches
all 16,413 rows: 1,202 public programs, 182 controls/followups, all 15,008 independent
review requests and 21 reduced reproductions. Fresh import-free wasm agrees with
all genuine replies, including every previously mismatched byte path. Scoped
Rust/MSRV tests (15), fmt, Clippy, generator and all 47 workflow filters pass.
Bindings and hashes are in `validation/2026-12-07-byte-zero/correction.json`.

Original reference sources and frozen artifacts remain unchanged. This is a fresh
replay of the previously compiled diagnostic ELF, not a native rebuild, a full
CTest rerun or target qualification. The only oracle overlay delta is the raw
protocol regression script; original 42-CTest evidence stays bound to `2cc7a34d`.
Exact new-head target CI and a fresh independent correction review remain pending.
