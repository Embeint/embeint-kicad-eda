# io_base.h header port audit

Unit `include.io.generated.ui.p001`: `include/io/io_base.h` (272 lines) at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. It is ported in the new portable crate `kicad-io`:
`kicad_io::io_base`, in `rust/kicad-io/src/io_base.rs`.

## Owned bodies

Every function in the unit record is an inline body of the header.

| Upstream | Rust | Body |
| --- | --- | --- |
| `IO_FILE_DESC( aDescription, aFileExtensions, aExtsInFolder = {}, aIsFile = true, aCanRead = true, aCanWrite = true )` | `IoFileDesc::new`, `IoFileDesc::with_options`, `FileDescOptions::DEFAULT` | copies of the description and both lists, the three flags; omitted trailing arguments take the header defaults |
| `IO_FILE_DESC()` | `IoFileDesc::empty` (`Default`) | delegates to `IO_FILE_DESC( wxEmptyString, {} )` |
| `IO_FILE_DESC::operator bool` | `IoFileDesc::as_bool` | `!m_Description.empty()` |
| `IO_BASE( const wxString& )` (protected) | `IoBaseState::new` | copy of the name, null reporter and progress reporter |
| `~IO_BASE` | `Drop` of the implementor | defaulted: destroys the members |
| `GetName` | `IoBase::get_name` | returns `m_name` (not virtual: not to be overridden) |
| `IsPCB_IO`, `UsesOtherLibraries`, `SupportsConfigurationDialog` | provided methods | `false` |
| `SetReporter`, `SetProgressReporter` | provided methods | store the pointer (handle) |
| `GetLibraryFileDesc` | provided method | `return GetLibraryDesc();` through the implementor |
| `CancelLoad`, `ResumeLoad`, `LeakCacheAtExit`, `StopBackgroundRefresh` | provided methods | empty |
| `CreateConfigurationDialog` | provided method | `nullptr` (`None`) |

`IO_BASE() = delete` has no counterpart. `GetLibraryDesc` is pure virtual, so it is the trait's
required method.

## Rust shape

IO_BASE is the base class of every file plugin, so it becomes the object-safe trait `IoBase`:

- Each virtual function is a provided method whose body is the header default. A plugin
  overrides exactly what its C++ class overrides, and `dyn IoBase` is a plugin object.
- The protected members are `IoBaseState`, owned by the plugin and exposed through
  `io_base`/`io_base_mut`.
- `REPORTER*`, `PROGRESS_REPORTER*` and `wxWindow*` are non-owning, nullable pointers that
  IO_BASE only stores and compares. They are therefore host identity handles
  (`ReporterHandle`, `ProgressReporterHandle`, `WindowHandle`), with `None` as null.
- The configuration dialog is created for its caller, so it is an owned
  `Box<dyn ConfigurationDialog>`.
- `std::string` is `Vec<u8>`, and `UTF8` is its `std::string` bytes (`Utf8`) until its unit
  ports the class. The property map is a `BTreeMap`, whose byte order is `std::less<std::string>`.
- `CancelLoad` and `ResumeLoad` take `&self`, since `CancelLoad` is called from another thread
  during a load.

See the module documentation for the details.

## Deferrals and co-ports

The bodies declared in the header but defined in `common/io/io_base.cpp` are provided methods
returning `IoError::Unported` naming `common.io.generated.ui.p001`, tagged
`UNPORTED(common.io.generated.ui.p001)`:

- `IO_FILE_DESC::FileFilter`
- `CanReadLibrary`
- `CreateLibrary`
- `DeleteLibrary`
- `IsLibraryWritable`
- `GetLibraryOptions`
- `Report`
- `AdvanceProgressPhase`

These are not bodies this unit owns, and no inline body calls them, so no case reaches one.
`report_default_severity` is the declaration's default argument (`RPT_SEVERITY_UNDEFINED`)
in front of the deferred `Report`.

`SEVERITY` (`include/widgets/report_severity.h`, unit `include.widgets.application.pure.p001`,
todo) is co-ported as `kicad_io::io_base::Severity`, the minimum `Report`'s declaration needs.
That unit's notes record this.

## Oracle

The adapter is `port/oracle/shims/include_io_p001.cpp`.

- It builds genuine `IO_FILE_DESC` objects, calling the constructor with exactly the
  supplied arguments.
- `ORACLE_IO` overrides only `GetLibraryDesc`. Each scripted call goes through `IO_BASE&`, and
  the protected members are read after each call.
- IO_BASE's key function is the out-of-line `CanReadLibrary`, so its vtable and typeinfo are
  emitted in `io_base.cpp`. The unchanged pinned file is compiled into a new audited
  `io-base-reference` archive, one section per function, linked with `--gc-sections`.
  `nm` on the oracle shows `vtable for IO_BASE` and `CanReadLibrary`, and no `FileFilter` or
  `AddFileExtListToFilter`.
- `THROW_IO_ERROR` and `THROW_IO_CANCELLED` resolve to the pinned `exceptions.cpp` already in
  `calculator-reader-reference`.
- The adapter follows every accepted adapter in both `kicad-oracle` and
  `oracle-dispatch-test`.

## Input contract

Every inline body is defined for every decoded input. The only undefined operation is a member
call through a null `IO_BASE*`, the non-virtual `GetName` included. The `null_plugin` op
decodes the call, then both programs refuse it with `invalid_input`
"undefined io operation".

Inputs are bounded: 4096 units per text, 64 strings of at most 256 bytes, and 64 calls.
Out-of-bound or malformed input is refused with the same message on both sides. Allocation is
fallible (`try_reserve_exact`, `WxString::try_clone`). There are no floating-point results, so
no instruction order or libm question arises.

## Evidence

- `generate_cases.py` (seed 20261129, integers only) writes 755 public cases and 92
  controls: 13 calls through a null `IO_BASE*` and 79 malformed inputs.
- The cases cover:
  - every argument count 2 to 6 with every flag combination, over 15 texts (empty, NUL,
    negative, `INT_MIN`/`INT_MAX`, surrogates, above U+10FFFF, 4096 random units) and 8
    extension lists (empty string, `00`/`ff` bytes, a 256-byte string, 64 strings)
  - the default constructor
  - every call alone on five descriptor shapes
  - reporter replacement and clearing
  - a 4096-unit name, 64 calls, and 150 random sequences
- The local live difftest against the GCC 13.3 oracle (WSL; glibc 2.43, wx 3.2.9) gives:
  755 compared, 0 deferred, 0 failures. `compare_controls.py` checks all 92 controls on both
  programs. The golden was blessed from that run
  (`port/goldens/evidence/include.io.generated.ui.p001-baseline.json`).
- `rust-io-base-live` checks the golden on the hosted reference (GCC 13.3, glibc 2.39,
  wx 3.2.4), and replays every case and control in import-free WebAssembly.

## Callers

On accepted `rust` (`5631a04eef`), `git grep -n "include.io.generated.ui.p001"` finds no
`UNPORTED` tag or `Unported` error naming this unit. It appears only in extractor data, unit
records and one validation record, so caller deferrals are 0 before and 0 after. Every
dependent plugin unit is `todo`.
