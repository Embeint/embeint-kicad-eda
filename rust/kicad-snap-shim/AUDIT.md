<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# libs/snap header port audit

Unit `libs.snap.include.snap.application.pure.p001` (`libs/snap/include/snap/snap_resolver.h`
and `snap_inference.h`, pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`), ported into the new
portable crate `kicad-snap` (`snap_resolver`, `snap_inference`). The oracle adapter is
`port/oracle/shims/snap_headers_p001.cpp`, which compiles the pinned headers unchanged; this
crate mirrors it.

## Per-symbol audit

| Upstream symbol | Rust | Body and branches implemented | Successful operation checked | Remaining gap |
| --- | --- | --- | --- | --- |
| `SNAP_SCREEN_RADIUS`, `SNAP_DEFAULT_RANKING_HYSTERESIS` | same names | `25.0`; `5.0 / SNAP_SCREEN_RADIUS`, folded at compile time by both compilers to the correctly rounded quotient | `constants` (bits) | none |
| The eight `enum class` types | `SnapEditorProfile`, `SnapPriorityTier`, `SnapCandidateSubtype`, `SnapRelation`, `SnapResultStatus`, `SnapIdKind`, `SnapGuideStyle`, `SnapReferenceKind` | canonical `int` wrappers (as `GridKind`): every `int` is a value, `Default` is value initialization (0) | `constants`: every enumerator's value; any `int` kind, style and reference kind through the aggregates and `operator==` | none |
| `SNAP_TARGET_ID` | `SnapTargetId` (`[u8; 16]`) | source byte order | every byte position in `operator==`; 0 and 255 bytes | none |
| `SNAP_STABLE_ID` member initializers | `SnapStableId: Default` | `ITEM_GEOMETRY`, `target{}` (zero), 0, 0 | `default-SNAP_STABLE_ID-*`; aggregates of 0 to 4 leading members | none |
| `SNAP_STABLE_ID::operator==` (defaulted), rewritten `!=` | `PartialEq` (derived) | the four members in declaration order, the array element-wise | `stable_id_compare-*` (280): equal copies, each single-member difference (kind, both indices, each of the 16 target bytes), several differences, random pairs, the default against one-member neighbours | none |
| `SNAP_GUIDE`, `SNAP_REFERENCE_PREFERENCE` | `SnapGuide`, `SnapReferencePreference` | `SNAP_LINE`; `NONE`, -1, -1 | defaults under both initializations; aggregates of 0 to 3 members | none |
| `SNAP_SOURCE_CONTEXT`, `SNAP_CANDIDATE`, `SNAP_RESULT` | same, `Default` | every initializer (`PICKER`; `CURSOR`, `CURSOR`, `COINCIDENCE`, zeros, `false`; `SUCCESS`, `remainingDof` 2), every optional disengaged, every container empty | defaults under both initializations, every member encoded (doubles as bits) | none |
| `SNAP_OBJECT_BOUNDS`, `SNAP_ALIGNMENT_POINT` | same, `Default` | default id, `BOX2I()` / (0, 0), no parent | defaults; aggregates of 0 to 3 members with accepted `BOX2I( aPos, aSize )` boxes (negative sizes normalized, wrapped narrowing at the `int64_t` limits) and parents | none |
| `SNAP_OBJECT_PATH` | `SnapObjectPath::new` | no default constructor (`LINE` has none, checked by `static_assert` in the adapter); `intrinsic`, `activeExtension` false | aggregates of 2 to 4 members over `LINE`, `HALF_LINE`, `SEG` and `BOX2I` geometry (alternative index and members) | none |
| `SNAP_RESOLVER` member initializers | `SnapResolver: Default` | no candidates, no retained or sticky candidates, `SNAP_DEFAULT_RANKING_HYSTERESIS`, empty feasibility and trace callbacks, the clock lambda, `milliseconds( 8 )` | `default-SNAP_RESOLVER-*`: every private member (read through explicit member-pointer instantiation in C++, read-only views in Rust) | none |
| `m_clock = [] { return CLOCK::now(); }` | `ResolverClock::HeaderDefault`, `ResolverClock::now` | one reading of the host steady clock (`kicad_core::throttle::SteadyClock`) | `resolver_clock-*`: the default callback's reading lies between two direct readings of the same clock (unarmed `--wrap` forwards to libstdc++ in C++; a monotonic host natively and a counting host in wasm in Rust) | the absolute time is host state and is not compared |
| `SNAP_INFERENCE_PROVIDER` members | `SnapInferenceProvider: Default` | four empty lists | `default-SNAP_INFERENCE_PROVIDER-*` | none |

## Out-of-line declarations

Every function the headers only declare is defined in `snap_resolver.cpp` or
`snap_inference.cpp`, owned by `libs.snap.application.ui.p001`, and returns
`SnapError::Unported { upstream, unit: "libs.snap.application.ui.p001" }` with an
`UNPORTED(libs.snap.application.ui.p001)` tag: `operator<<( std::ostream&, SNAP_RESULT_STATUS )`,
`SNAP_STABLE_ID::operator<`, `MakeDerivedSnapId`, `MakeIntersectionSnapId`, `MakePointSnapId`,
`MakeCompositeSnapId`, `SNAP_CANDIDATE::Point`, `Line`, `AxisX`, `AxisY`,
`SNAP_RESULT::Accepted`, the eleven public `SNAP_RESOLVER` members and the ten public
`SNAP_INFERENCE_PROVIDER` members. No header body calls one, so no case reaches a deferral. The
private `SNAP_RESOLVER::hasHysteresis` and the three `SNAP_INFERENCE_PROVIDER::eligible`
overloads are called only by those bodies and arrive with them. The header's default arguments
(`aFeatureIndex = 0`, `aSolutionBranch = 0`) are the caller's; the Rust functions take every
argument.

`SNAP_CANDIDATE` and `SNAP_OBJECT_PATH` are not `Clone` because the accepted
`IntersectableGeom` is not; the C++ copy operations are reached only by the out-of-line bodies.
The empty `CLOCK_CALLBACK` that `SetClock( nullptr )` could install is left to the source unit,
with `SetClock`.

## Domain and controls

The header bodies are defined for every decodable input: identifiers and enumerations are any
`int`, bytes any `uint8_t`. The only arithmetic is the accepted `BOX2I( aPos, aSize )`
constructor of a `BOX2I` member: its range check adds `int64_t( m_Pos )` and the `int64_t` size
per axis and `Normalize` negates a negative size and subtracts it from the position, so it is
undefined exactly where one of those `int64_t` operations overflows. Both adapters refuse those
boxes as "undefined box operation" (Rust through the accepted `Box2::new`'s checked arithmetic;
C++ with `__builtin_*_overflow` before the constructor); `generate_cases.py` classifies them
independently with exact integers. A `SNAP_OBJECT_PATH` with fewer than two members is
ill-formed C++ and is refused as "too few fields"; its default initialization as "no default
constructor".

Controls (91): 20 undefined boxes (10 boxes, each as a `SNAP_OBJECT_BOUNDS` member and as
`SNAP_OBJECT_PATH` geometry; overflows of the range check, `-INT64_MIN` in `Normalize`) and 71
malformed inputs with identical messages, including the read order of multi-field inputs.

Cases (779): `aggregate` 475 (`SNAP_STABLE_ID` 97, `SNAP_GUIDE` 73, `SNAP_REFERENCE_PREFERENCE`
73, `SNAP_OBJECT_BOUNDS` 80, `SNAP_ALIGNMENT_POINT` 73, `SNAP_OBJECT_PATH` 79 including 7 boxes
at the `int64_t` limits each), `stable_id_compare` 280, `default` 20, `resolver_clock` 3,
`constants` 1.

## Floating point

No double is computed at run time by an owned body: the two constants are compile-time values
(GCC 13.3 folds the quotient), every other double is a member initializer of `0.0`, and the
adapters encode bits, so no NaN can arise. The adapter object built with the hosted flags has
one scalar double instruction, a `subsd` in nlohmann's `get_arithmetic_value<unsigned long>`
(its floating-to-unsigned conversion), which the readers never reach: they require integer
JSON before converting.

## Evidence

See the unit record notes for the local and hosted runs.
