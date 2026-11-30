# Audit: include.libraries.application.thin.replacement.p001

Pinned KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`: `include/libraries/library_table.h`
(266 lines). Rust: `rust/kicad-libraries` (portable, `kicad_libraries::library_table`);
adapters: `rust/kicad-libraries-shim` and `port/oracle/shims/library_table_p001.cpp`.

## Shape (for the later library-table units)

- `LIBRARY_TABLE_TYPE` and `LIBRARY_TABLE_SCOPE` are `enum class` with the fixed underlying type
  `int`, so every `int` is a value of them (C++20 [dcl.enum]/8): `LibraryTableType(pub i32)` and
  `LibraryTableScope(pub i32)` with the enumerators as associated constants. The corpus sets and
  reads values outside the enumerators (`-1`, `4`, `INT_MIN`, `INT_MAX`).
- `LIBRARY_ERROR` is `LibraryError { message, details }`; `LIBRARY_TABLE_OK` (a derived struct
  that adds only a constructor) is `LibraryTableOk(pub LibraryError)` with `into_error` as the
  slicing conversion. `LIBRARY_RESULT<T>` is `LibraryResult<T> = Result<T, LibraryError>`; a
  member returning one returns `Result<LibraryResult<T>, LibraryTableError>` (port error outside,
  reference error inside).
- `LIBRARY_TABLE_ROW` is `LibraryTableRow`, `LIBRARY_TABLE` is `LibraryTable`. Private members
  are `pub(crate)` fields: `LIBRARY_TABLE` is the row's friend and the out-of-line
  `library_table.cpp` bodies will be ported into this crate and set them as the C++ does; other
  crates use the accessors. `LibraryTable::initialised( scope )` (crate-private) is the state both
  constructors start from (default member initializers plus `m_scope( aScope )`); it is not a C++
  constructor and is the entry point for the constructor ports.
- The rows are a `VecDeque<LibraryTableRow>` (`std::deque`). C++ keeps a deque so raw row
  pointers cached elsewhere (`LIB_DATA::row`, `LIBRARY_MANAGER::m_rowCache`) survive `push_back`,
  `pop_back` and erasure at the end. Rust holders keep a row index instead: exactly those
  operations keep every other row's index, and a middle erasure (which invalidates the C++
  pointers) renumbers the rows after it.
- `const wxFileName&` is the file name's full path as a `WxString` (no `wxFileName` port exists);
  `OUTPUTFORMATTER*` and `const PROJECT&` are host identity handles (`OutputFormatterHandle`,
  `ProjectHandle`), `None` a null formatter. `std::map<std::string, UTF8>` and `UTF8` reuse
  `kicad_io::io_base::{LibraryProperties, Utf8}`; `wxString` is `kicad_map_helpers::WxString`.
- Setters taking `const wxString&` copy and return `LibraryTableError::Alloc` on a refused
  allocation, leaving the object unchanged (the `std::wstring` copy assignment's strong
  guarantee; `SetPath` copies before resetting the stamp, as C++ assigns before `reset()`).
- Default arguments are separate methods (`set_disabled_default`, `set_hidden_default`,
  `set_ok_default`, `open_any_type`, `has_row_with_uri_default`, `save_default`). Implicit copy
  constructors are `try_clone`; `~LIBRARY_TABLE() = default` and the other implicit destructors
  are `Drop`. No derived `PartialEq`: both `operator==` are out-of-line and compare only some
  members (`equals`, deferred).

## Evidence

Local diagnostic run (tested tree: this branch's head; oracle: extracted Ubuntu g++-13
13.3.0-6ubuntu2~24.04.1 in WSL with the hosted `GLIBC_TUNABLES` and the shared glibc 2.39 libm
preload, ctest 26/26; native Rust on Linux; `kicad-difftest compare --partial`): 723 public cases,
393 compared exactly, 330 deferred, 0 failures, 0 unprocessed; all 156 controls refused as
recorded by both programs (26 of them by Rust at the constructor deferral first); every one of the
723 public cases is a genuine result on the oracle; every case and control replayed identically
in import-free wasm32. The hosted `rust-library-table-live` run is the reference.

| Upstream symbol | Rust | Observable result checked | Gap |
| --- | --- | --- | --- |
| `LIBRARY_TABLE_TYPE`, `LIBRARY_TABLE_SCOPE` | `LibraryTableType`, `LibraryTableScope` | enumerator values and out-of-range ints through `SetScope`/`Scope` (rows) | table `SetType` values: deferred |
| `LIBRARY_ERROR( msg )`, `LIBRARY_ERROR( msg, details )` | `LibraryError::{new, with_details}` | both members for every text kind (NULs, negative, surrogate and out-of-range units, 4096 units), argument order (`error-*`) | none |
| `LIBRARY_TABLE_OK()` | `LibraryTableOk::new` | message `Table_OK`, empty details (`table-ok`) | none |
| `LIBRARY_TABLE_ROW() = default` | `LibraryTableRow::{new, default}` | every member (`row-default`) | none |
| `SetNickname`/`Nickname`, `SetURI`/`URI`, `SetType`/`Type`, `SetOptions`/`Options`, `SetDescription`/`Description`, `SetErrorDescription`/`ErrorDescription` | setters and getters | value and full state after each call, overwrite, every text kind (`row-*`) | none |
| `SetScope`/`Scope` (row) | `set_scope`, `scope` | eight values incl. out of range | none |
| `SetDisabled( bool = true )`, `SetHidden( bool = true )`, `SetOk( bool = true )` and getters | `set_*`, `set_*_default`, getters | both explicit values and the default after each | none |
| implicit row copy | `LibraryTableRow::try_clone` | the copy's state (`copy` calls) | none |
| `Path`, `SetPath`, `Type`, `SetType`, `Scope`, `SetScope`, `Version`, `SetVersion`, `IsOk`, `ErrorDescription`, `SetOk`, both `Rows`, implicit table copy | `LibraryTable` accessors, `rows`, `rows_mut`, `try_clone` | oracle runs them on tables from the genuine buffer constructor; Rust defers at that constructor (330 cases); Rust unit tests cover the bodies | constructor in `common.libraries.application.ui.p003` |
| `m_loadedStamp` reset by `SetPath` | `set_path` | Rust unit test only: no C++ getter, and the buffer constructor never sets it | file constructor (same unit) |

## Deferred calls (typed `Unported`)

Every one names `common.libraries.application.ui.p003` (`common/libraries/library_table.cpp`):
both `LIBRARY_TABLE` constructors (`open`/`open_any_type`, `from_buffer`), both `operator==`
(`equals`), `LIBRARY_TABLE_ROW::TABLE_TYPE_NAME` (`table_type_name`), `GetOptionsMap`,
`MakeRow`, `InsertRow`, `DiskChanged`, `IsReadOnly`, `Format`, `HasRow`, `HasRowWithURI` (both
argument forms), both `Row`, `Save` (both forms), `ParseOptions`, `FormatOptions`. The private
`initFromIR`, `addRowFromIR` and `diskStamp` have no counterpart yet (same unit). No owned body
calls a deferred member, so every deferral is reached only through the table constructor.

Caller deferrals naming this unit before this PR: 0 (`git grep -n
include.libraries.application.thin.replacement` finds only extractor evidence and other units'
`depends_on`); after: 0.

## Oracle construction and domain

`LIBRARY_TABLE` has no inline constructor, so the adapter builds tables with the genuine buffer
constructor of the unchanged pinned `library_table.cpp`, which parses with the unchanged
`library_table_parser.cpp` (PEGTL grammar of `library_table_grammar.h`); `trace_helpers.cpp`
supplies `traceLibraries` (`library-table-reference` archive, function sections, linked after
every earlier archive; the adapter follows every earlier adapter in both executables). Nothing
is stubbed: `--gc-sections` drops every member the adapter does not reach (the file constructor,
`Format`, `Save`, `HasRowWithURI` and with them XNODE, the formatters, `LIBRARY_MANAGER` and
`KIPLATFORM::IO`). The adapter refuses to run (a harness failure, not a case result) if a
`wxTranslations` object is installed (`_()` then returns its argument), if the `KICAD_LIBRARIES`
trace mask is enabled, or if a wx assertion fires while a table is built (none is reachable from
the parser's actions). The buffer is converted with `ToStdString()` in the oracle's C locale:
non-ASCII text converts to the empty string (`table-non-ascii`).

Every inline body is defined for every decoded input. The only undefined operations are the
`std::deque` ones a script performs on `Rows()`: `operator[]` past the last row and `pop_back`
on no rows, refused with "undefined library table operation" (26 controls; the C++ adapter
checks the live row count, Rust defers at the constructor first, so `compare_controls.py`
checks Rust against the recorded deferral). The generator writes every buffer from a known row
count (a malformed buffer has none, which the oracle confirms) and indexes and pops only rows it
knows exist. Bounds: 4096 units per text, 16384 per buffer, 64 calls, index at most 4095.
