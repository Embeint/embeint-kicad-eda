# include.settings.application.ui.p001 audit (partial)

Pin 4cf939778df04d2b747bb2c4714fc5014a7565c7. All nine headers of the record are ported in the
portable crate `kicad-include-settings`; the unit is partial because bodies reach out-of-line
members of other units (`common.settings.application.ui.p001`, `p002`, `p003`,
`pcbnew.application.ui.p066`).

Corpus: 1204 cases, 1085 compared exactly, 119 deferred, 0 failures; 82 controls refused
identically by the oracle and Rust (6 undefined, 5 limit, 71 malformed). Every deferral is at
the callee the oracle's stand-in reports, except `WINDOW_SETTINGS{}`, where the oracle runs the
genuine `GRID_SETTINGS` initialisation and Rust defers to that struct's owner.

## Owned bodies and their evidence

| Upstream | Rust | Checked result | Gap |
| --- | --- | --- | --- |
| `ENV_VAR_ITEM` both constructors with default arguments, destructor, every accessor, `IsDefault` | `environment::EnvVarItem` | every private member after construction (13 texts incl. surrogates, out-of-range units, `INT32_MIN/MAX`) and after 80 random scripts, copies, default-argument setters, destroy | none |
| `JSON_SETTINGS( filename, loc, version )` (delegating) | `JsonSettings::new` | deferred at the six-argument constructor; the oracle reports the delegated `true, true, true` | constructor in p003 |
| `JSON_SETTINGS` accessors, `GetOwningProject`, `getFileExt`, `getLegacyFileExt`, `SetManager` | `JsonSettings` methods | values and all 15 member states over 40 getter fixtures and 80 random scripts, out-of-enumerator locations | none |
| `~JSON_SETTINGS` (and the empty destructors of `APP_SETTINGS_BASE`, `COLOR_SETTINGS`, `KICAD_SETTINGS`) | `destroy` | deferred at `~JSON_SETTINGS` after the derived bodies | destructor in p003 |
| `JSON_SETTINGS_INTERNALS()`, `CloneFrom` (other and self), `operator[]( json_pointer )` | `JsonSettingsInternals::new`, `clone_from`, `clone_from_self`, `index_pointer` | document and `m_original` after each, the referenced value, assignment through it, exception id/what and partial changes (106, 109, 404) over 17 documents x 36 pointers | pointer tokens of 3+ digits are a harness limit |
| `At`, `operator[]( std::string )`, `Get<T>`, `SetFromString<T>` | `at`, `index_string`, `get`, `set_from_string` | deferred at `PointerFromString` (value converted first for `SetFromString`); library continuation implemented | `PointerFromString` in p003 |
| `NESTED_SETTINGS::GetParent` | `NestedSettings::get_parent` | null and four parent handles | `~NESTED_SETTINGS` in p003 |
| `getLegacyFrameName` (base, CVPCB, KICAD), static and virtual dispatch | `LegacyFrameName` | `""`, `"CvpcbFrame"`, `"KicadFrame"` | `CVPCB_SETTINGS` destroy defers at `~PCB_VIEWERS_SETTINGS_BASE` (p066) |
| `m_TemplateFilterChoice = 0` | `TEMPLATE_FILTER_CHOICE_DEFAULT` | the KICAD fixture's member, applied by the (stand-in) constructor | the constructor itself in p003 |
| `COLOR_SETTINGS` name and override accessors | `ColorSettings` methods | 24 random scripts | constructors in p001 |
| `AutosaveUsesLocalHistory`, both `CsInternals` | `CommonSettings` methods | enabled x 6 formats incl. out-of-enumerator values; the returned reference is the owned object; null is a refusal control | `~COMMON_SETTINGS` in p002 |
| `COLOR_MAP_PARAM` constructor (with `PARAM_BASE` co-port), `GetKey`, `GetDefault`, `SetDefault` | `ColorMapParam` | path, read-only flag, cleared keys, key, default colour (NaN payloads, infinities, text) and the map after each call; null map refusals | none |
| `COLOR_MAP_PARAM::Load`, `Store`, `MatchesFile` | same | read-only `Load` returns compared; otherwise deferred at `JSON_SETTINGS::Get`/`Set` (`Store` inserts the default entry first); null settings/map refusals | `Get`/`Set<COLOR4D>` in p003 |
| Enums, `traceSettings`, `PCM_DEFAULT_REPOSITORY_URL`, `UNLIMITED_SIZE`, `WINDOW_STATE`, `LIB_OVERRIDE` | constants, `int_enum!` wrappers, `Default` | `constants` case: every enumerator, the literals, default initialisation | none |
| Struct layouts | `value_init()` | `T{}` of 30 structs | `WINDOW_SETTINGS{}` defers at `GRID_SETTINGS` (include.settings.application.pure.p001) |

## Harness notes

- The oracle compiles the pinned headers with the settings classes renamed; their out-of-line
  members are stand-ins (constructors leave members to fixtures, destructors record, the three
  library boundaries report their arguments, everything else fails closed).
- `pcbnew/pcbnew_settings.h` and `include/pcb_display_options.h` need glm and `common/io/idf`; the
  adapter uses documented stand-ins for them, and the `CVPCB_SETTINGS` bodies stay pinned text.
- JSON request documents have no floats (numbers compare as text), depth 8, 64 values, 64-byte
  strings.
