# library_manager.h header port (include.libraries.application.ui.p001)

Status: partial. Confirmation: local WSL diagnostic run; the hosted `rust-library-manager-live`
job is the reference.

## What was ported

`include/libraries/library_manager.h` at pin `4cf939778df0` has seven inline members (the record's
functions): `LIBRARY_MANAGER::IsProjectScoped`, `GlobalTablesGeneration`, `LockGlobalTables`,
`LIBRARY_MANAGER_ADAPTER::CheckLibrary`, `SupportsConfigurationDialog`, `ShowConfigurationDialog`
and `LIB_SOURCE::operator== = default`. They, the `LOAD_STATUS` enumeration, the implicitly defined
special members of `LIB_STATUS`, `LIB_SOURCE` and `LIB_DATA`, and the layouts of both classes are
in `kicad_libraries::library_manager`, extending the accepted `library_table.h` crate rather than a
parallel type.

## Findings

1. The header has no inline constructor for either class. The oracle therefore links the
   unchanged pinned `common/libraries/library_manager.cpp` for the genuine constructors and
   LIBRARY_MANAGER_ADAPTER's vtable. With function sections and `--gc-sections`, the closure the
   vtable keeps needs only five symbols outside that file: `LIBRARY_TABLE_ROW::TABLE_TYPE_NAME` and
   `traceLibraries` (library-table-reference), and `Pgm()`, `SETTINGS_MANAGER::Prj()` and
   `ExpandEnvVarSubstitutions`, which only `LIBRARY_MANAGER::Project()` and URI expansion reach.
   Those three are fail-closed aborts; no request reaches them.
2. The Rust production constructors defer to `common.libraries.application.ui.p002`, so every
   manager and adapter case is deferred in the canonical comparison (43 cases). The same scripts
   under `_fixture` op names run on constructor stand-ins (feature `fixture`) and compare exactly:
   state comparisons of the inline bodies, not constructor comparisons. The unit stays partial
   until p002 ports the constructors; the fixture twins then become redundant.
3. `common/libraries/library_manager.cpp` is split at line 2040/2041 between p002 and p003; each
   deferral names the unit of its definition's line (`RunPreload` at 1994 is p002,
   `BlockUntilLoaded` at 2043 p003).
4. `~LIBRARY_MANAGER` (p002) destroys the adapters before the tables and row cache. A destructor
   cannot be deferred, so `Drop for LibraryManager` carries that order; recorded as a co-port in
   the p002 record.
4a. `~LIBRARY_MANAGER_ADAPTER` (p002) has an empty body, after which C++ destroys the members in
   reverse declaration order: the futures, `m_loading`, `m_heldGlobalLibs`, then `m_libraries`. Rust
   would drop its fields the other way round, so `Drop for LibraryManagerAdapterState` co-ports that
   order (a held global plugin goes before the project cache's), unit-tested; no corpus case observes
   it.
5. Moves of `LIB_DATA` are observable through plugin destruction and moved-from members. The port
   models libstdc++ 13 (the oracle's library): moved-from `wxString`s (`std::wstring` move, which
   wxWidgets 3.2 forwards) and vectors are empty, an engaged `std::optional<LIBRARY_ERROR>` stays
   engaged with empty texts. Self move assignment (valid but unspecified for strings and vectors)
   is outside the request language and cannot be expressed through the Rust API.
6. `LockGlobalTables` exposes a recursive mutex. The portable port has no threads, so the guard
   models only the calling thread's recursion depth; contention is not claimed. The C++ side
   releases every guard before the manager is destroyed, so no request destroys a locked mutex.
7. `GetLibraryLoadErrors` returns `std::vector<KI_ERROR>`; `KI_ERROR` (`include/ki_error.h`, unit
   `include.application.ui.p008`) has no port yet, so its deferral returns `Infallible` until the
   owner gives it a result type. `pluginMutex` likewise has no portable result type.

## Next step

Port `common.libraries.application.ui.p002` (constructors, destructor, table loading) to turn the
43 deferred cases into compared cases, then drop the `_fixture` twins.
