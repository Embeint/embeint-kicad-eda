# include.settings.application.ui.p001: the include/settings application headers

Unit `include.settings.application.ui.p001` lists nine headers: `include/settings/app_settings.h`,
`color_settings.h`, `common_settings.h`, `cvpcb_settings.h`, `environment.h`, `json_settings.h`,
`json_settings_internals.h`, `kicad_settings.h` and `nested_settings.h`. This finding records the
port of all of them into the new portable crate `kicad-include-settings`, and why the unit is
`partial`.

## What the headers own

The headers are mostly struct layouts and class declarations; their constructors, destructors,
file I/O, migrations and parameter registration are in `common/settings/*.cpp`, which other units
own. The record's 63 functions are the inline bodies:

- `ENV_VAR_ITEM` (environment.h): both constructors with their default arguments, the destructor
  and every accessor, including `IsDefault`'s wxString comparison. Ported whole; every case
  compares.
- `JSON_SETTINGS` (json_settings.h): the delegating three-argument constructor, the accessors
  (`GetFilename`, `SetFilename`, `Get/SetLocation`, `GetOwningProject`, `SetLegacyFilename`,
  `IsReadOnly`, `SetReadOnly`, `ResetsParamsIfMissing`, `IsFileSynced`, `LastSaveFailed`,
  `IsFutureFormat`, `SetManager`) and the protected virtual `getFileExt` / `getLegacyFileExt`.
- `JSON_SETTINGS_INTERNALS` (json_settings_internals.h): the constructor, `CloneFrom`, both
  `operator[]`s, `At`, and the `Get` / `SetFromString` templates.
- `NESTED_SETTINGS::GetParent`; `APP_SETTINGS_BASE`, `CVPCB_SETTINGS` and `KICAD_SETTINGS`'s
  `getLegacyFrameName` overrides and empty destructors; `COLOR_SETTINGS`'s name and override
  accessors and empty destructor; `COMMON_SETTINGS::AutosaveUsesLocalHistory` and both
  `CsInternals`.
- `COLOR_MAP_PARAM` (color_settings.h): wholly inline (constructor, `Load`, `Store`, `GetKey`,
  `GetDefault`, `SetDefault`, `MatchesFile`).

Every enum (`SETTINGS_LOC`, `ARC_EDIT_MODE`, `SEARCH_PANE::SELECTION_ZOOM`, `ICON_THEME`,
`APP_THEME`, `BACKUP_FORMAT`, `BACKUP_LOCATION`, `TOUCHPAD_MODE`), macro (`traceSettings`,
`PCM_DEFAULT_REPOSITORY_URL`), constant (`AUTO_BACKUP::UNLIMITED_SIZE`), default member
initializer (`WINDOW_STATE`, `LIB_OVERRIDE`, `KICAD_SETTINGS::m_TemplateFilterChoice`) and default
argument is ported, and every struct's layout with its value initialisation (`T{}`).

## Decisions

- The settings classes cannot be built in the oracle with their genuine constructors: those live in
  `common/settings/*.cpp`, whose closures (SETTINGS_MANAGER, wxConfig, paths, the parameter
  system) the oracle does not link. As the plotter header port did, the adapter compiles the
  unchanged pinned headers with the classes that have out-of-line members renamed
  (`ORACLE_SETTINGS_P001_*`) and defines the renamed out-of-line members as stand-ins: the
  constructors leave the members to the request's fixture, the destructors record that they ran,
  and `JSON_SETTINGS_INTERNALS::PointerFromString` and the `JSON_SETTINGS::Get<COLOR4D>` /
  `Set<COLOR4D>` instantiations are deferral boundaries that report their arguments. Fixture
  objects compare state; they are not constructor comparisons. Rust builds the same states from
  public fields.
- Every enumeration here is scoped without a fixed type, so its underlying type is `int` and every
  `int` is a value: the port holds each as an `i32` wrapper and the corpus stores values outside
  the enumerators (`SetLocation`, `BACKUP_FORMAT` in `AutosaveUsesLocalHistory`).
- `nlohmann::json` is the vendored library. Following `kicad-core-json`, the portable crate takes
  it as a host type (`NlohmannJson`) whose methods are exactly the library calls the headers make.
  The shim's host models the pinned v3.11.3 `json_pointer::split`, `get_unchecked`, `get_checked`
  and `array_index` with their exception ids and `what()` texts (`JSON_DIAGNOSTICS` 0), and the
  corpus compares `operator[]( json_pointer )` on null, scalar, array and object documents,
  including the conversions of `null`, array growth, `-`, escaped tokens and every exception path
  (106, 109, 404) together with the partial changes made before the throw.
- Request documents carry no floating-point numbers: the protocol compares numbers as text, and
  nlohmann's and serde's shortest float forms differ. A pointer token of three or more digits is
  refused before running (a harness limit, with controls): the library would grow an array to that
  index.
- `PARAM_BASE` belongs to `include/settings/parameters.h` (`include.settings.application.ui.p002`).
  `COLOR_MAP_PARAM` cannot exist without its layout and inline constructor, so the crate co-ports
  exactly those (`kicad_include_settings::parameters::ParamBase`); the co-port is recorded in that
  unit's notes.
- Undefined evaluations are refused before running, with controls: `CsInternals()` with a null
  `m_csInternals`; `SetDefault` and `Store` dereferencing a null `m_map`; `Store` calling `Set`
  through a null `JSON_SETTINGS*` (the object expression is evaluated before the arguments, so
  that refusal wins when both are null). `Load` and `MatchesFile` call `Get` before touching
  `m_map`, so a null map with a deferred `Get` is a deferral, not a refusal.
- `cvpcb_settings.h` includes `pcbnew/pcbnew_settings.h` and `include/pcb_display_options.h`,
  whose closure (`project/board_project_settings.h`) needs glm and `common/io/idf`, which the oracle
  build does not provide. The adapter defines `pcb_display_options.h`'s guard with an empty
  stand-in member type and finds a documented stand-in `pcbnew_settings.h`
  (`port/oracle/shims/include_settings_p001_include/`) holding the genuine `snap_settings.h` and a
  stand-in `PCB_VIEWERS_SETTINGS_BASE` whose destructor records, so `CVPCB_SETTINGS`'s destroy
  reports the same first unowned destructor Rust defers at. The `CVPCB_SETTINGS` bodies themselves
  are the pinned text.
- Members whose types other unported headers declare (`GRID_SETTINGS`, `TEMPLATES`,
  `BOARD_OPACITY_DEFAULTS`, `PCB_DISPLAY_OPTIONS`, `MAGNETIC_SETTINGS`,
  `COMMON_SETTINGS_INTERNALS`, `PCB_VIEWERS_SETTINGS_BASE`'s members) are `foreign` slots naming
  their owners; their value initialisation defers, so `WINDOW_SETTINGS{}` is a deferral (the oracle
  initialises the genuine `GRID_SETTINGS`). `ARC_DRAW_MODE` and `MOUSE_DRAG_ACTION` keep their
  `int` values.

## Why partial

Out-of-line members belong to `common.settings.application.ui.p001` (app_settings.cpp,
color_settings.cpp), `p002` (common_settings.cpp, cvpcb_settings.cpp) and `p003`
(json_settings.cpp, nested_settings.cpp, kicad_settings.cpp), and `PCB_VIEWERS_SETTINGS_BASE`'s
destructor to `pcbnew.application.ui.p066`. The bodies here that reach them defer there and
implement the continuation: the three-argument `JSON_SETTINGS` constructor; every
`JSON_SETTINGS_INTERNALS` path member (`At`, `operator[]( std::string )`, `Get`, `SetFromString`,
all through `PointerFromString`); `COLOR_MAP_PARAM::Load` (unless read-only), `Store` and
`MatchesFile`; and every settings class's destruction. Those cases are deferred; the rest compare.

## Callers

No accepted deferral named this unit before this port (`git grep include.settings.application.ui.p001`
in `rust/` and the oracle found none; the unit appears only in other records' dependency lists), so
no caller was rewired.

## Review follow-ups

Sol 6.1's review of a0db38e085 found two defects in the library continuation behind the deferred
`PointerFromString`, both fixed and unit-tested directly (no corpus case reaches them yet):
`Get<int>` narrows a stored `number_unsigned` straight to `int` (modular, as C++20's `static_cast`
does; an intermediate clamp to `INT64_MAX` gave -1 for values above it), and the wrong-type
`type_error.302` texts carry the library's `, but is <type>` suffix.

Two coverage gaps remain open, recorded here rather than counted: floating-point numbers in
request documents are an excluded defined domain (a later revision could compare them with an
exact numeric-type and IEEE-bits encoding instead of shortest decimal text), and the oracle
compiles `cvpcb_settings.h` against layout stand-ins for `pcbnew_settings.h` and
`PCB_DISPLAY_OPTIONS`; the genuine headers need `libglm-dev` and the pinned
`pcbnew/pcbnew_settings.h` and `common/io/idf/idf_settings.h` exported, which a follow-up should do.
