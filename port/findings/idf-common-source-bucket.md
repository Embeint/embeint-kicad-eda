# IDF common and helper source bucket

Unit `common.io.idf.application.thin.replacement.p001` owns all 49 definitions in
`common/io/idf/idf_common.cpp:1:1336` and `idf_helpers.cpp:1:324` at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. The accepted `kicad-io-idf` types are
the canonical objects; the source runner constructs genuine notes, drills,
segments and outlines. Existing header fixtures and their inputs remain intact.

## Body and operation audit

| Definitions | Implementation and checked observations | Remaining boundary |
|---|---|---|
| `IDF_ERROR` constructor, destructor, `what` (3) | Nullable C-string file/method, decimal line, complete public message including NUL, truncated `what`; owned Rust byte storage supplies destruction. `error-*`. | Allocation failure in a native `noexcept` constructor is not modeled as a successful result. |
| `IDF_NOTE` constructor, `SetText`, `SetPosition`, `SetSize`, `GetText`, `GetPosition`, `GetSize` (7) | Genuine default construction, complete bytes and exact member bits. `real-default-constructors`, `note-output-*`, every snapshot. | None in the bodies. |
| `IDF_NOTE::readNote`, `writeNote` (2) | Fetch loop, comments/end marker, every missing/quoted/nonnumeric field, partial assignment, FILE_INVALID before source exception, thou scaling only after complete parse; fixed flags/precision, complete text bytes and `!bad`. `note-field-*`, `note-incomplete-*`, `note-conversion-*`, `note-output-*`, `read-state-*`, `numeric-rounding-*`. | Production stream/locale services remain unbound. |
| `IDF_DRILL_DATA` constructors (2) | Default enumerators, strict diameter clamp, case-sensitive predefined ref/hole names, full unknown strings, owner/plating values. `drill-constructor-*`. | None in the bodies. |
| `IDF_DRILL_DATA::Matches`, `GetDrillDia`, `GetDrillXPos`, `GetDrillYPos`, `GetDrillPlating`, `GetDrillRefDes`, `GetDrillHoleType` (7) | Strict diameter window, squared coordinate test, getters' exact values and lazy string mutations. `drill-field-*`, `drill-constructor-*`; snapshots observe private members without invoking lazy getters. | None in the bodies. |
| `IDF_DRILL_DATA::read`, `write` (2) | Every token failure/source exception and preceding mutation, minimum diameter per unit, v2/v3 token reversal, plating/owner defaults, unit validation after metadata changes, mm/thou/TNM conversions; default switch branches and `.c_str()` truncation in output. `drill-field-*`, `drill-domain-*`, `drill-conversion-*`, `drill-constructor-*`, `read-state-*`, `numeric-rounding-*`. | Production stream/locale services remain unbound. |
| `IDF_POINT::Matches`, `CalcDistance` (2) | Source subtraction/order, squared comparison, sqrt including IEEE invalid/NaN behavior. `point-*`. | None in the bodies. |
| `IDF3::CalcAngleRad`, `CalcAngleDeg` (2) | Pinned libm atan2, exact expression order, source integer truncation then division. `geometry-*`, undefined-cast controls. | Undefined casts are precise refusals. |
| `IDF_SEGMENT` constructors (3) | Default/member initialization, line, IDF arc, KiCad arc, strict MIN_ANG and full-circle tolerances, zero-length and extreme geometry. `geometry-*`, `degenerate-*`, `real-default-constructors`. | None in defined bodies. |
| `IDF_SEGMENT::MatchesStart`, `MatchesEnd`, `CalcCenterAndRadius`, `IsCircle`, `GetMinX`, `SwapEnds` (6) | Accepted point calls, triangle clamp, arc direction/quadrants, source `std::min` first-NaN/equal-zero behavior, circle-only direction change and offset recomputation. `geometry-*`, `degenerate-*`, `segment-fields-*`. | Undefined angle conversions are precise refusals. |
| `IDF_OUTLINE::push`, `IsCCW`, `IsCircle` (3) | Source admission order, caller ownership retained on refusal, ordered winding accumulator, 0/1/2/many-segment orientation branches. `ownership-*`, `outline-*`, `outline-special-*`. Rust `push` now takes `&mut Option<Box<IdfSegment>>`; `push_slot` is its explicit ownership API. | Empty/null dereferences are refused; owning outlines cannot be cloned. |
| `IDF3::GetOutline` (1) | Clear first, first-leftmost selection, start pass before end pass, circle skipping, reversal, transfer/removal, synthesized closing line, bad single-line cleanup and retained leftovers. `outline-*`, `outline-special-*`. | Empty input dereferences an end iterator in C++ and is refused. |
| `IDF3::FetchIDFLine`, `GetIDFString`, `CompareToken` (3) | tellg/sentry/eof/fail mutations, first-byte comment rule, reached trims, unchanged outputs on invalid index/unterminated quote, source unescape, NUL retention, complete input uppercasing. `fetch-*`, `fetch-position-*`, `token-*`, `token-random-*`, `helper-*`. | C-locale byte/wx services; reached negative signed-char ctype arguments other than EOF are refused. |
| `IDF3::ParseOwner`, `ParseIDFLayer`, `WriteLayersText`, `GetPlacementString`, `GetLayerString`, `GetOwnerString` (6) | Every enum/default branch, owner retention vs invalid-layer assignment, source exception before output, exact formatting/return state. `helper-*`, `note-output-*`. | Production stream/locale services remain unbound. |

Total: **49 source definitions**. No owned continuation remains an `Unported` stub.
The record remains `partial` because the supplied memory/classic-C-locale services
are diagnostic implementations, not a production application host integration.
The separate `idf_outlines.cpp` units retain their precise deferrals. The accepted
caller corpus exposes one such deferral (`board-constructor-deferred`) and now
executes its previously deferred drill constructor successfully.

## Reference ownership and defined-domain checks

The unchanged three-source `io-idf-reference` archive remains the sole genuine
source owner. The new adapter archive follows every accepted direct object and
adapter archive. Both oracle drivers link it. Standard explicit-instantiation
member pointers observe private fields/call private methods; no constructor,
header, private state, or successful source result is fabricated.

Only the two owned source files receive
`-ffile-prefix-map=<reference-root>/=reference/`. Their `__FILE__` exception values
are therefore reproducible as `reference/common/io/idf/...`. The unowned outline
source does not receive this mapping. Diagnostic sites and static messages are
generated directly from raw pinned Git bytes, retaining exact source line numbers.

The preflight projection has private namespace types and the same complete pinned
bodies. Generation substitutes only the reached `isspace`, `toupper` and one
floating-to-int cast with checked wrappers; its output never supplies a reference
reply. It executes actual constructors and partial mutations. If preflight completes,
the genuine source program runs independently. Empty/null ownership operations
are checked at their exact adapter entry. Each request is isolated. Source errors,
undefined-operation refusals, dependency deferrals and child execution failures
remain distinct. The closure test hashes all five source/header files, checks the
exact projection, unique owners, mapping, header dependencies, both link commands
and negative mutations.

## Reproduction and qualification

```text
python port/tools/generate_idf_common_support.py --check
python port/tools/generate_idf_common_cases.py --check
python -m unittest discover -s port/tools -p test_generate_idf_common_cases.py -v
cargo test --locked --manifest-path rust/Cargo.toml -p kicad-io-idf -p kicad-io-idf-shim
cargo clippy --locked --manifest-path rust/Cargo.toml -p kicad-io-idf -p kicad-io-idf-shim --all-targets -- -D warnings
python port/tools/validate_idf_common.py --oracle <oracle> --rust <shim> --output <evidence>
```

The validator conserves **3,620 public source programs**, **17 exact undefined
controls**, **23 malformed controls/followups**, and **523 unchanged header
caller/control requests**. It binds executable hashes before/after replay, checks
identities/counts, source/refusal partitions and the one permitted caller deferral,
and retains both complete streams. The wasm example embeds that fresh Rust stream
and checks every request without imports. No golden is introduced or changed.

Local GCC13 with glibc2.43/wx3.2.9 is diagnostic. Exact published-head hosted
GCC13.3/glibc2.39/wx3.2.4 qualification, complete CTest/runtime replay and independent
review are required before acceptance. The reusable IDF workflow is a member of
the existing combined-bucket planner, preserving the accepted caller workflow and
running this bucket in the same single-build CI session.

## Independent-review corrections

The frozen implementation review found successful-result NaN payload differences in
`IDF_OUTLINE::push`. The reduced case uses a genuine line constructor with start
`(0, QNaN:0x7ff8000000000001)` and end `(1, QNaN:0xfff8000000000002)`.
GCC13's source object computes the y sum with `start.y` as the SSE2 destination,
then computes the new winding term before adding the old accumulator. Its result
is `0x7ff8000000000001`. Ordinary Rust arithmetic selected the other NaN.

The correction reuses the already accepted `kicad_math::sse2` primitives, exposing
that existing module publicly without changing any primitive body. The winding
calls state the source object's instruction operand order, including arc midpoint
products before their centers and the two ordered chord contributions. All finite
operations retain their expression order. No nonfinite result is excluded.
Seventy-three appended public programs cover distinct signed quiet/signaling NaN
payloads in genuine lines and arc fields. The previously generated programs retain
all identities and bytes. A portable unit regression reproduces the reduced line.
The full 5,724-program independent geometry stream was rerun against the corrected
shim and its retained genuine C++ stream: zero mismatches remain.

The second review found that an isolated closure-script edit did not select the
new live consumer. Its explicit unit marker now gives the closure check its real
owner. Generated filters and a selection regression cover the closure script,
support generator, corpus and stream implementation on `rust`, reject `main`, and
reject the closure-script backup near-match. Existing broad CTest gates remain.
Independent parsing/stream validation found no code defect in 4,746 additional
requests. Production-host and exact hosted-runtime qualification limits above
still apply.

The additional complete independent stream also ran in import-free wasm. It exposed
ordinary wasm arithmetic canonicalizing a point-distance NaN that native builds
retained. Observable distance, circle min-X, KiCad endpoint and output conversion
sites now use the same explicit target arithmetic; 105 further appended portable
programs cover these paths. All 10,470 independent geometry/parsing requests agree
in fresh Linux Rust and import-free wasm, including the original 173 winding cases.
The C++ sources, wrappers, domains and all earlier requests remain unchanged.
