# IDF header audit

Scope: `common.io.idf.application.pure.p001`, KiCad
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. The source ranges own 13 explicit
inline definitions. Geometry, text parsing and formatting bodies are out of line.

| Owned symbols | Rust implementation and observed result | Remaining limit |
| --- | --- | --- |
| `IDF_POINT()`, `IDF_POINT(double,double)` | `IdfPoint::new`, `with_xy`; both coordinate bit patterns read back, including signed zero and signalling/quiet NaN payloads | No geometry calculation is implied |
| `IDF_OUTLINE()` | `IdfOutline::new`; empty list and positive-zero `dir` | Fixtures that inject segments are not `push` comparisons |
| `~IDF_OUTLINE()` | `Drop` calls the ported `clear`; reconstructed populated/empty/null-containing objects run the actual C++ destructor | Allocation/free counts and external pointer aliases are not observable corpus outputs |
| `IDF_OUTLINE::Clear` | Reset `dir` first, drain and drop front to back; inspect complete empty state | Null segments are defined and represented as `None`; aliased owning non-null pointers are excluded by safe Rust ownership |
| `size`, `empty` | Exact length and boolean before/after writes, clear and reconstruction | Harness limits segments and steps to 4096 each |
| `front`, `back` | Return mutable nullable owning pointer slots; read and replace both, including single-element lists | Empty-list access is refused at the actual call path (10 undefined-domain controls across access and iteration) |
| `begin`, `end` | Mutable ordered range and empty tail range; visit each pointer, measure distance and replace indexed slots | Iterator writes at/past end are refused before dereference; arbitrary invalid/stale C++ iterators are not a harness input |
| `IDF_DRILL_DATA::GetDrillOwner` | Return the stored scoped-enum `i32`, including unnamed and extreme values | Drill fixture uses genuine C++ default construction plus member injection, not a constructor comparison |
| `BOARD_OUTLINE::GetError` | Borrow bytes of the stored string; compare empty, embedded-NUL, all-byte and 65536-byte strings | Board fixture uses genuine C++ default construction plus member injection, not a constructor comparison |
| Header declarations | Twelve scoped enum types and all enumerators; numeric macros | `ERROR_IDF` is the out-of-line owners' host stderr diagnostic; no owned inline body invokes it |

`idf_common.cpp` and `idf_helpers.cpp` are owned by
`common.io.idf.application.thin.replacement.p001`. All their declared operations
return typed `Unported` errors at the unavailable call. `idf_outlines.cpp` lines
1–2000 belong to `common.io.idf.application.ui.p001`; lines 2001–3655 belong to
`common.io.idf.application.ui.p002`. The split includes `ROUTE_OUTLINE`'s
constructor/`SetLayers` in p001 and its remaining methods in p002. No owned inline
continuation is left behind a dependency stub: only `~IDF_OUTLINE` calls another
owned member, `Clear`, and both are implemented.

Portable code forbids unsafe code, indexing, explicit panic, unwrap, expect and
unreachable. The owned methods allocate nothing. Fixtures transfer preallocated
storage rather than allocating from a caller count. No allocating `Clone` is
derived for byte-owning types. The native adapter bounds strings/steps/segments
and reserves its fixture vector fallibly. Scoped enumerations retain every i32.
The standard-container representation is not an ABI or raw-pointer interoperability
claim; the safe API prevents dangling references and duplicated ownership.

The C++ adapter includes the three unchanged headers. Explicitly instantiated
member pointers access private fixture state without changing access qualifiers
or source bytes. `io-idf-reference` compiles each of the genuine pinned
`idf_common.cpp`, `idf_helpers.cpp`, `idf_outlines.cpp` once. No fabricated C++
constructor, wx assertion override, Pgm stand-in or mathematical implementation is
introduced. The two explicit constructor probes execute genuine C++ constructors;
Rust defers at those calls. The fixture twins independently exercise the getter
continuations. Two malformed constructor controls reject extra fields before
calling a constructor, so a production deferral cannot hide input validation.

The adapter follows `SHAPE_FILE_IO_P001_SHIM` in both executables, with the shared
registry in the same order. The reference archive links the vendored nlohmann_json
target and participates in strict-FP/source-closure auditing. New header source
roots are confined to this adapter and archive.

Fixed-seed generation retains the original 470 cases byte for byte and adds four.
Families: constants 1, point 241, outline 170, drill getter 35, board getter 25,
drill constructor 1, board constructor 1. The 49 controls comprise 10 undefined
outline programs and 39 malformed inputs. Float payloads travel as hex IEEE bits,
strings as hex bytes and enumeration values as integers. Generator `--check`
compares raw bytes on either host; corpus and controls have LF attributes.

No existing accepted Rust implementation/corpus defers to this unit (searched
unit identifiers and IDF type/symbol names). The IDF out-of-line and parser/export
consumers are unported inventory entries; no other unit's record is modified and
there is no minimum-body co-port. This unit remains `partial`, with no golden.

See [the finding](../../port/findings/io-idf-header-port.md) for reference hashes,
executed checks and the precise host qualification limit.
