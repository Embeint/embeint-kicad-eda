# Audit: include.libraries.application.ui.p001

Pinned KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`: `include/libraries/library_manager.h`
(709 lines). Rust: `rust/kicad-libraries` (portable, `kicad_libraries::library_manager`, extending
the crate of the accepted `library_table.h` port); adapters: `rust/kicad-library-manager-shim` and
`port/oracle/shims/library_manager_p001.cpp`.

## Shape (for the library_manager.cpp and per-editor adapter units)

- `LOAD_STATUS` is `LoadStatus(pub i32)` with the enumerators as constants: a scoped enumeration's
  underlying type is `int`, so every `int` is a value of it.
- `LIB_STATUS`, `LIB_SOURCE`, `LIB_DATA` are `LibStatus`, `LibSource`, `LibData` with public
  fields. Implicit special members: `new`/`Default` (default constructors), `try_clone` (copies;
  `LIB_DATA`'s copy is deleted), `move_construct` (move constructors) and `LibData::move_assign`
  (move assignment, members in declaration order; the `unique_ptr` assignment destroys the old
  plugin before any later member is assigned). Moved-from state is libstdc++'s: strings and
  vectors empty, `unique_ptr` null, an engaged `optional` engaged with empty texts, scalars and
  pointers unchanged. `LIB_SOURCE::operator== = default` is the derived `PartialEq`.
- Raw pointers the header only stores, compares or passes on are identity handles:
  `LibraryRowHandle` (`const LIBRARY_TABLE_ROW*`, resolved by the manager that owns the tables),
  `LibraryManagerAdapterHandle` (`global_owner`), `LibraryManagerHandle` (`m_manager`),
  `ProjectHandle`, `WindowHandle`, `HostTaskHandle` (`std::future<void>`). `LIB_DATA*` arguments
  are `Option<&mut LibData>`.
- `LIBRARY_MANAGER_ADAPTER` is the object-safe `LibraryManagerAdapter` trait (the `IoBase`
  pattern): protected data in `LibraryManagerAdapterState`; pure virtuals are required methods;
  the inline virtuals `CheckLibrary`, `SupportsConfigurationDialog` and `ShowConfigurationDialog`
  are provided methods with the header's bodies; every out-of-line member is a provided method
  returning `Unported` naming its owner. `LOAD_WORK`, `LOADING_KEY`, `GLOBAL_ENTRY` and
  `ROW_INDEX` are `LoadWork`, `LoadingKey`, `GlobalEntry` and `RowIndex`.
- `LIBRARY_MANAGER` is `LibraryManager` with `pub(crate)` members. `IsProjectScoped` and
  `GlobalTablesGeneration` read members; `LockGlobalTables` returns `GlobalTablesLock`, which
  owns one level of the recursive `m_globalTablesMutex` for the calling thread until dropped
  (`GlobalTablesLockError::ResourceUnavailableTryAgain` where `std::unique_lock` would throw
  `EAGAIN`, at `u32::MAX` levels).
- The crate runs no threads: mutexes that only serialise threads are not represented, atomics are
  plain values, and no contention or timing behaviour is claimed or compared.
- `~LIBRARY_MANAGER` (library_manager.cpp:130, unit p002) destroys the adapters before every other
  member; Rust cannot defer a destructor, so `Drop for LibraryManager` carries that order (co-port
  recorded in the p002 record).
- Feature `fixture` adds `LibraryManager::fixture` and `LibraryManagerAdapterState::fixture`:
  the state the deferred constructors' mem-initializers and default member initializers produce.
  They are comparison stand-ins, never constructor ports; only this shim enables the feature.

## Evidence

Local diagnostic run (tested tree: this branch's head; oracle: extracted Ubuntu g++-13
13.3.0-6ubuntu2~24.04.1 in WSL with the hosted `GLIBC_TUNABLES` and the shared glibc 2.39 libm
preload, ctest 27/27; native Rust on Linux; `kicad-difftest compare --partial`): 287 public cases,
244 compared exactly, 43 deferred, 0 failures, 0 unprocessed. Every public case is a genuine
oracle result (287/287), and on the oracle each `manager`/`adapter` case equals its `_fixture`
twin (43 pairs). All 109 controls are refused as recorded by both programs (2 by Rust at the
constructor deferral first). The `include.libraries.application.thin.replacement.p001` corpus
replays unchanged on the new oracle (723 cases, 393 compared, 330 deferred, 0 failures; 156
controls). Every case and control replays identically in import-free wasm32. The hosted
`rust-library-manager-live` run is the reference.

| Upstream symbol | Rust | Observable result checked | Gap |
| --- | --- | --- | --- |
| `LOAD_STATUS` | `LoadStatus` | the four values (`load-status`), out-of-range ints stored and copied (`status-load-*`, `data-*`) | none |
| `LIB_STATUS` default, copy, move | `LibStatus::{new, try_clone, move_construct}` | state after every call, moved-from state (`status-*`) | none |
| `LIB_SOURCE` aggregate, `operator== = default`, rewritten `!=`, copy, move | `LibSource`, derived `PartialEq`, `try_clone`, `move_construct` | both directions, against default, each member differing, prefixes, NULs, 4096 units (`source-*`) | none |
| `LIB_DATA` default, move constructor, move assignment, `= LIB_DATA{}` | `LibData::{new, move_construct, move_assign}` | every member of up to 8 slots after each call, plugin destruction order per call and at the end (`data-*`) | self move assignment is outside the request language (controls) |
| `LIBRARY_MANAGER::IsProjectScoped`, `GlobalTablesGeneration`, `LockGlobalTables` | `LibraryManager::{is_project_scoped, global_tables_generation, lock_global_tables}` | values and nested locks up to 64 on genuine managers; Rust compares on the stand-in (`manager_fixture-*`, 28 cases) | production constructor deferred (`manager-*`, 28 cases) |
| `LIBRARY_MANAGER_ADAPTER::CheckLibrary`, `SupportsConfigurationDialog`, `ShowConfigurationDialog` | trait provided methods | forwarding of null and non-null `LIB_DATA*` to `LoadOne`, its result returned, `false`, `5101` for every scope, through the base interface on genuine adapters; Rust compares on the stand-ins (`adapter_fixture-*`, 15 cases) | production constructors deferred (`adapter-*`, 15 cases) |
| class layouts (`LIB_DATA`, adapter and manager members, `LOAD_WORK`, `ROW_INDEX`) | structs above | `LIB_DATA` fully observed; others by construction only | mutexes, atomics' concurrency and futures not modelled (threads) |

## Deferred calls (typed `Unported`)

`common.libraries.application.ui.p002` (library_manager.cpp lines 1-2040): both constructors
(`LibraryManager::new`/`new_default`, `LibraryManagerAdapterState::new`), `LIBRARY_MANAGER::Project`,
`DefaultGlobalTablePath`, `StockTablePath`, `StockTableTokenizedURI`, `StockTableReferenceURI`,
`IsTableValid`, `GlobalTablesValid`, `InvalidGlobalTables`, `CreateGlobalTable`, `LoadGlobalTables`,
both `LoadProjectTables`, `ReloadTables`, `ReloadChangedTables`, `ProjectChanged`, both
`AbortAsyncLoads`, `RestartAsyncLoads`, `LeakCachesAtExit`, `RegisterAdapter`, `RemoveAdapter`,
`Adapter`, `Table`, `Rows`, `GetRow`, `FindRowByURI`, `ReloadLibraryEntry`, `LoadLibraryEntry`,
both `GetFullURI`, `ExpandURI`, `FileStamp`, `UrisAreEquivalent`, `IsPcmManagedRow`,
`ApplyLibOverrides`, `SetLibOverride`, `ClearLibOverride`; adapter `Manager`, `GlobalTable`,
`ProjectTable`, `FindLibraryByURI`, `GetLibraryNames`, `HasLibrary`, `DeleteLibrary`,
`GetLibraryDescription`, `Rows`, `GetRow`, `FindRowByURI`, `ProjectChanged`, `GlobalTablesChanged`,
`GlobalTablesReloaded`, `ProjectTablesChanged`, `ProjectTablesReloaded`, `CheckTableRow`,
`AsyncLoadProgress`, `RunPreload`, `AbortAsyncLoad`, `RestartAsyncLoad`, `LeakCachesAtExit`,
`extractGlobalEntries`, `evictOwnedGlobalEntries`, `retireAllLibraries`, `stopRefreshThreads`,
`abortLoad`, `resetProjectCache`, `pluginMutex`, `loadingSnapshot`, `cancelLoadingPlugins`,
`resumeLoadingPlugins`, `withPlugin`.

`common.libraries.application.ui.p003` (lines 2041-2744): adapter `AsyncLoad`, `BlockUntilLoaded`,
`IsLibraryLoaded`, `GetLibraryStatus`, `LoadedFileStamp`, `GetLibraryStatuses`,
`GetLibraryLoadErrors` (its `KI_ERROR` result type is unported, unit `include.application.ui.p008`,
so the deferral returns `Infallible`), `ReloadLibraryEntry`, `LoadLibraryEntry`, `IsWritable`,
`CreateLibrary`, `LibraryError`, `getUri`, `setStatus`, both `fetchIfLoaded`, `loadIfNeeded`,
`loadFromScope`.

Private members no inline body calls have no counterpart yet (same units): manager `loadTables`,
`loadNestedTables`, `loadGlobalTables`, `maintainPcmLibraries`, `applyLibOverrides`,
`tableFileName`, `createEmptyTable`, `listRows`, `tableShape`; adapter `handles`,
`asyncLoadLocked`, `loadQueuedRow`, `queuedRowEntry`, `scopeMutex`. The pure virtual members are
implemented by the symbol (`eeschema.libraries.application.ui.p001`), footprint
(`pcbnew.application.ui.p023`) and design block (`common.application.ui.p005`) adapters.

Caller deferrals naming this unit before this PR: 0 (`git grep -n
include.libraries.application.ui.p001` finds only extractor evidence and other units'
`depends_on`); after: 0. No accepted unit co-ported its types.

## Oracle construction and domain

`LIB_STATUS`, `LIB_SOURCE` and `LIB_DATA` are the header's own types. `LIB_DATA` plugins are an
`IO_BASE` subclass recording its name when destroyed (IO_BASE's vtable is io-base-reference's);
rows are four genuine default `LIBRARY_TABLE_ROW`s and owners two genuine adapters, named by
index. Managers and adapters are built by the genuine constructors of the unchanged pinned
`library_manager.cpp` (library-manager-reference archive, function sections, linked after every
earlier archive; the adapter follows every earlier adapter in both executables, after
`common_gal_p001.cpp`). The adapter subclass overrides only `LoadOne` (recording and replying) and
the never-called pure virtuals (fail-closed aborts), so `CheckLibrary` and the dialog members run
the header's bodies through a `LIBRARY_MANAGER_ADAPTER&`. A non-null `const PROJECT*` points at
aligned storage: `LIBRARY_MANAGER` only stores and compares the pointer. `--gc-sections` keeps the
vtable's out-of-line virtuals and what they reach; of those, only `Pgm()`,
`SETTINGS_MANAGER::Prj()` and `ExpandEnvVarSubstitutions` are not part of the oracle, and
`reference/library_manager_unreachable.cpp` defines them as fail-closed aborts (audited). No
request calls a member that reaches them.

No request reaches undefined behaviour. The request language excludes a self move assignment
(defined but unspecified for strings and vectors; Rust's `move_assign` cannot alias), slots that do
not exist, a ninth slot and releasing a lock none holds; these are controls with identical
refusals. Bounds: 4096 units per text, 64 calls, 8 slots.
