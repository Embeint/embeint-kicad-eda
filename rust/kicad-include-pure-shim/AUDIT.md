# include.application.pure.p003 audit

Unit `include.application.pure.p003`: the pinned (KiCad 4cf939778df0) `include/` headers
`frame_type.h`, `gal_display_options_common.h`, `gr_basic.h`, `hash_eda.h`, `hashtables.h`,
`hotkeys_basic.h`, `i18n_utility.h`, `id.h`, `import_export.h`, `increment.h`,
`item_realignment.h`, `json_common.h`, `json_conversions.h`, `json_schema_validator.h` and
`ki_any.h`, ported into `kicad-include-pure` (one module per header). The oracle adapter is
`port/oracle/shims/include_pure_p003.cpp` with the probes `port/oracle/reference/include_pure_p003_*`;
this crate mirrors them, and `generate_cases.py` writes the corpus and controls. Findings:
`port/findings/include-pure-p003-headers-port.md`.

## Status: partial

Every inline body, enumeration, constant, macro and default argument is ported and compared. The
13 `schema_validator` cases defer `JSON_SCHEMA_VALIDATOR`'s constructor to
`common.application.ui.p024`, so the unit is partial and has no golden.

## Typed deferrals

Each is tagged `// UNPORTED(<unit>): <symbol>`; only the first item of p024 is reached by cases.

- `common.application.ui.p024` (`common/json_schema_validator.cpp`, `item_realignment.cpp`,
  `json_conversions.cpp`): `JSON_SCHEMA_VALIDATOR::JSON_SCHEMA_VALIDATOR(const nlohmann::json&)`
  (13 cases), `JSON_SCHEMA_VALIDATOR(const wxFileName&)`, `Validate`, `setRootSchema`,
  `ORTHO_ITEM_REALIGNER::GetTransform`, `to_json(nlohmann::json&, const wxString&)`,
  `from_json(const nlohmann::json&, wxString&)`.
- `common.application.ui.p023` (`common/hash_eda.cpp`, `hotkeys_basic.cpp`, `increment.cpp`):
  `hash_fp_item`, `KeyCodeFromKeyName`, `KeyNameFromKeyCode`, `AddHotkeyName`,
  `DisplayHotkeyList`, `ReadHotKeyConfig`, `ReadHotKeyConfigIntoActions`, `WriteHotKeyConfig`,
  `ReadLegacyHotkeyConfigFile`, `ReadLegacyHotkeyConfig`, `STRING_INCREMENTER::Increment`,
  `STRING_INCREMENTER::incrementPart`, `IncrementString`, `IndexFromAlphabetic`,
  `AlphabeticFromIndex`.
- `common.application.ui.p021` (`common/gr_basic.cpp`): `GRResetPenAndBrush`, `GRSetColorPen`,
  `GRSetBrush`, `GRForceBlackPen`, `GetGRForceBlackPenState`, both `GRLine`, `GRMoveTo`,
  `GRLineTo`, `GRPoly`, `GRClosedPoly`, `GRFilledCircle`, `GRCircle`, `GRArc`, `GRFilledArc`,
  `GRFilledSegment`, `GRCSegm`, `GRFilledRect`, `GRRect`, `GRSFilledRect`, `g_XorMode`.
- `common.application.ui.p020` (`common/gal_display_options_common.cpp`):
  `GAL_DISPLAY_OPTIONS_IMPL::GAL_DISPLAY_OPTIONS_IMPL`, `ReadWindowSettings`, `ReadCommonConfig`,
  `ReadConfig`, `WriteConfig`, `UpdateScaleFactor`.

Caller wiring: on accepted `rust` (91906b6884) no `UNPORTED` tag, `Unported` error or co-port names
this unit (only `depends_on` lists do), so no caller was rewired.

## Evidence

| Upstream | Rust | Successful operation and observable result compared | Gap |
| --- | --- | --- | --- |
| `FRAME_T`, `main_id`, `HASH_FLAGS`, `GRLineStypeType`, `HOTKEY_ACTION_TYPE` | `FrameT`, `MainId`, `HashFlags`, `GrLineStypeType`, `HotkeyActionType` (`unscoped_enum!`) | every enumerator value (`constants`); casts of every enumerator, the domain edges and random values read back with every equal enumerator name (`enum-*`) | values outside the domain are undefined: refusal controls |
| `ROOM_FOR_*`, `DEFAULT_FILE_HISTORY_SIZE`, `MAX_FILE_HISTORY_SIZE`, `PSEUDO_WXK_*`, `EESCHEMA_HOTKEY_NAME`, `PCBNEW_HOTKEY_NAME`, `_HKI` | constants, `hki`, `hki_expansion` | values, the hotkey names as `wxString` units, and the stringised expansions (`L"Eeschema"`) | none |
| `APIEXPORT`, `APIIMPORT`, `APILOCAL`, `APIVISIBLE`, `KIFACE_API`, `KIFACE_LOCAL` | `import_export::macros` | stringised expansions on GCC 13 Linux, with and without `COMPILING_DLL` | Windows and non-GCC branches ported, not compared |
| `GR_DRAWMODE` and `operator~`, `operator|`, `operator&` | `GrDrawMode::{not, or, and}` | every enumerator pair and random/edge unsigned values (`drawmode-*`) | none |
| `GRSetColorPen`, `GRSetBrush`, both `GRLine` default arguments | `GrBasicApi` provided methods | the arguments a call with omitted trailing arguments passes, on a recording host (`defaults-*`) | the bodies are deferred |
| `KeyNameFromKeyCode`'s `aIsFound = nullptr`, `AddHotkeyName`'s `aStyle = IS_HOTKEY` | `HotkeysApi` provided methods | as above, with scripted replies written through a non-null `aIsFound` | the bodies are deferred |
| `KiHashCombine`, `iequal_to`, `fnv_1a`, `KEYWORD_MAP` | `hashtables` | edge and random `size_t` values; C strings with high bytes and embedded NULs; map programs of emplace/find/count/erase/size | the unordered map's iteration order is not modelled |
| `STRING_INCREMENTER` members, `SetSkipIOSQXZ`, `SetAlphabeticMaxIndex`, implicit constructors | `StringIncrementer` | default and value initialisation, setter programs, copies (private members read through explicit-instantiation member pointers) | `STRING_PART_TYPE` is private and unobservable; `Increment` deferred |
| `ITEM_REALIGNER_BASE::TRANSFORM`, `ITEM_REALIGNER_BASE` | `Transform`, `ItemRealignerBase` | default and value initialisation, assignment of IEEE bit patterns and ints, virtual calls through the base with scripted replies and the recorded point lists (`realign-*`) | `ORTHO_ITEM_REALIGNER::GetTransform` deferred |
| `ALLOW_EXCEPTIONS`, `IGNORE_COMMENTS`, `JSON_COMMON_EXPORT_STUB` | constants, `JsonCommonExportStub` | values; a default-constructed stub dumps `null`; the libc++ branch is not selected on libstdc++ | none |
| `std::char_traits<wxUniChar>` (libc++ >= 19.1.2 branch) | `json_common::char_traits` | every member (`assign`, `eq`, `lt`, `compare`, `length`, `find`, `move`, `copy`, `assign(n)`, `not_eof`, `to_char_type`, `to_int_type`, `eq_int_type`, `eof`) on edge and random code values, overlapping and empty ranges (`char-traits-*`) | out-of-array accesses are undefined: refusal controls; the `off_type`/`pos_type`/`state_type` typedefs have no runtime counterpart |
| `ki::any` (constructors, assignments, `emplace`, `reset`, `swap`, `has_value`, `type`, `make_any`, `ki::swap`) | `KiAny`, `make_any`, `make_any_il`, `swap` | programs over up to 8 slots with `int`, `double`, `std::vector<int>` and the recording `SMALL`/`BIG`/`THROWING_MOVE`: each step's result and the exact sequence of the contained objects' constructions, copies, moves, throws and destructions (internal transfers move and destroy, external ones hand over), self assignment and self swap, the strong guarantees on throwing copies, `emplace`'s reset before a throwing construction, `make_any`'s temporary versus `in_place` ordering (`any-*`) | `Op_Access` is unreachable from the header's members |
| `any_cast` (pointer, reference, value, rvalue forms), `any_caster`, `bad_any_cast`, `is_valid_any_cast`, `is_in_place_type_v` | `any_cast_ptr`, `any_cast_ptr_mut`, `any_cast_ref`, `any_cast_mut`, `any_cast_copy`, `any_cast_move`, `CastTarget`, `BadAnyCast`, `is_valid_any_cast`, `IsInPlaceType` | every target against every contained type (const and non-const, null `any*`, `const T`, `int[2]`, function and `unique_ptr` targets), thrown `bad_any_cast` and its `what()`, the copy/move a value cast performs; the trait tables (`constants`) | a cross-library match through equal `hash_code`s cannot be built in one binary |
| `type_info::name`, `type_info::hash_code` (libstdc++) | `TypeInfo`, `hash_bytes` | mangled names and `_Hash_bytes` hashes of `void` and every contained type | none |
| `JSON_SCHEMA_VALIDATOR` (defaulted destructor, `Validate`'s default `aInitialUri`) | `JsonSchemaValidator`, `validate_default`, `VALIDATE_DEFAULT_INITIAL_URI` | deferred: the oracle runs the genuine constructor, `Validate` and destructor (`schema-validator-*`, 13 cases) | constructor deferred to p024 |
| `GAL_DISPLAY_OPTIONS_IMPL` | `GalDisplayOptionsImpl` | none: the header has no inline body | every member deferred to p020 |
| `to_json`, `from_json` (`wxString`) | `json_conversions` | none | deferred to p024 |

## Corpus

792 public cases (fixed seed 20261201): `constants` 1, `enum` 603, `drawmode` 10, `hashtables`
29, `increment` 11, `realign` 15, `defaults` 21, `char_traits` 17, `any` 72, `schema_validator` 13
(deferred). 96 controls: 30 enum values outside their enumeration, 19 out-of-array
`char_traits` accesses, 4 `wxPenStyle`/`HOTKEY_ACTION_TYPE` values outside their enumerations, 43
malformed requests.

## Local evidence

Owned WSL work root `~/kicad-port-pure-p003`, extracted Ubuntu g++-13 13.3.0 with the hosted
`GLIBC_TUNABLES`, the glibc 2.39 libm preload, local glibc 2.43 and distribution wx 3.2.9 (not the
hosted wx 3.2.4 build); poppler-glib extracted into the work root only. All 27 oracle ctests
passed. `kicad-difftest compare --partial`: 792 cases, 779 compared exactly, 13 deferred
(`common.application.ui.p024`), 0 failures; `compare_controls.py`: 96 controls refused identically
by both programs.
