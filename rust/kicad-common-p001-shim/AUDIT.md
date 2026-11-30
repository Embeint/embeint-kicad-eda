# common.application.pure.p001 port audit

Unit `common.application.pure.p001`: `common/dpi_scaling.cpp`, `common/executable_names.cpp`,
`common/locale_io.cpp` and `common/lseq.cpp` at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`,
ported in the new portable crate `kicad-common` (`rust/kicad-common`, `kicad_common::p001`).

## Owned bodies

| Upstream | Rust | Branches and operations |
| --- | --- | --- |
| `DPI_SCALING::GetMaxScaleFactor()` | `dpi_scaling::get_max_scale_factor` | `return 6.0;` |
| `DPI_SCALING::GetMinScaleFactor()` | `dpi_scaling::get_min_scale_factor` | `return 1.0;` |
| `DPI_SCALING::GetDefaultScaleFactor()` | `dpi_scaling::get_default_scale_factor` | `return 1.0;` |
| `CVPCB_EXE` ... `PL_EDITOR_EXE` (six `const wxString` globals) | `executable_names::{Executable, ExecutableNames}` | `#ifdef __WINDOWS__`: the `.exe` literals, else the bare names; each `wxString( wxS( "..." ) )`, in declaration order |
| `LOCALE_IO::LOCALE_IO()` | `locale_io::LocaleIoGlobals::construct` | `locale_count++ == 0` (unsigned, wrapping); `USE_WXLOCALE` 1: `locale_wxLocale = new wxLocale( "C", "C", "C", false )`; 0: `locale_user_locale = setlocale( LC_NUMERIC, nullptr )`, then `setlocale( LC_NUMERIC, "C" )` |
| `LOCALE_IO::~LOCALE_IO()` | `locale_io::LocaleIoGlobals::destruct` | `--locale_count == 0` (wrapping); `USE_WXLOCALE` 1: `delete locale_wxLocale` (no call for null), `locale_wxLocale = nullptr`; 0: `setlocale( LC_NUMERIC, locale_user_locale.c_str() )` |
| `LSEQ::TestLayers( PCB_LAYER_ID, PCB_LAYER_ID )` | `lseq::Lseq::test_layers` | 0 for equal layers before any search; `std::find` of each (first occurrence, `end()` when absent); `std::distance( itRhs, itLhs )` (`ptrdiff_t`) returned as `int` |

The six USRs of the unit record are these functions. The executable name globals and the
`locale_io.cpp` file-statics have no USR of their own but are the source's other definitions;
they are ported and compared too.

## Configurations

Both preprocessor configurations of `executable_names.cpp` (`__WINDOWS__`) and `locale_io.cpp`
(`USE_WXLOCALE`, 1 exactly when `_WIN32` is defined) are ported, selected by
`ExecutableConfig` and `LocaleIoConfig`, and compared:

- the Linux configurations are the reference's own: `common/executable_names.cpp` is compiled
  directly into the oracle and `common/locale_io.cpp` is included unchanged by
  `port/oracle/reference/common_p001_locale_io.cpp`, so the adapter can inject and read its
  file-statics;
- the Windows configurations are the same unchanged files compiled on the Linux host by
  `port/oracle/reference/common_p001_windows.cpp`, with `__WINDOWS__` and `_WIN32` defined after
  every header the sources include (so the macros reach only the pinned bodies), each inside its
  own namespace. `LOCALE_IO` is renamed to a copy of its pinned declaration in that namespace and
  `wxLocale` to the recording `ORACLE_WX_LOCALE`; the three `"C"` arguments are converted by the
  genuine `wxString( const char* )`.

The `_WIN32 && DEBUG` assert filter (`KiAssertFilter`, `wxSetAssertHandler`,
`wxSetDefaultAssertHandler`) is inside `#if !USE_WXLOCALE`, false whenever `_WIN32` is defined:
it is compiled in no configuration, and has no body to port.

## Host boundary and state

`locale_io.cpp`'s statics (`locale_count`, `locale_user_locale`, `locale_wxLocale`) are the
host-owned `LocaleIoGlobals`, passed by exclusive reference; that borrow is the serialisation
`std::lock_guard<std::mutex>` gives, which is otherwise unobservable. `setlocale` and
`new`/`delete wxLocale` are `LocaleIoHost` callees with the source's arguments, in its order;
their effect on the process is the host's reply. In the oracle, `setlocale` is redirected with
`-Wl,--wrap=setlocale` to the adapter's reply script (unarmed calls reach the C library).

## Undefined domain and refusals

The only undefined operation is the constructor's `std::string` assignment from a null
`setlocale( LC_NUMERIC, nullptr )` reply (`LocaleIoError::NullLocaleName`, after the count has
been incremented). The oracle's wrapper never hands the genuine body that null: it answers the
query with a non-null empty name and the adapter refuses the request after the step, as Rust
does. Unsigned count wrapping in both directions is defined and is public corpus (destruction at
count 0, construction at `UINT_MAX`). `delete` of a null `wxLocale*` is defined (no call). A
construction that replaces a live `wxLocale*` leaks it, without a host call. `PCB_LAYER_ID` has the
fixed underlying type `int`, so every `int` layer is defined; the distance of two positions in a
bounded sequence always fits `int`.

Adapter-level refusals (controls, identical in both adapters): a destruction with no live
`LOCALE_IO` object (C++ cannot destroy an object that does not exist; the request's `live` count
supplies the objects of the injected history), a reply script shorter than the calls made, a
reply or injected user locale holding a NUL byte (no C string can), and malformed requests.

## Evidence

`generate_cases.py` (seed 2026112911) writes 2444 public cases: the three DPI limits, both
executable name configurations, 2021 `TestLayers` requests (equal layers present and absent, each
side found or absent, duplicates, every sign of distance, `INT_MIN`/`INT_MAX` layers, a 4096-layer
sequence, signed zero tokens) and 363 `LOCALE_IO` histories in both configurations (single and
nested scopes, deep nesting, destruction first, both wraps, injected counts and user locales,
injected and absent `wxLocale` objects, replacement leaks, empty, non-ASCII and 4096-byte names,
null replies to the `"C"` and restore calls, unused replies). 82 controls hold the refusals.
Local comparison (GCC 13.3 oracle) and the wasm runtime results are in the PR.

## Co-ports and callers

Minimum type co-ports, adopted by their header units: `PCB_LAYER_ID` as
`kicad_common::layer_ids::PcbLayerId` (`include/layer_ids.h`, `include.application.ui.p009`) and
`LSEQ`'s constructors as `kicad_common::lseq::Lseq::{new, from_layers}` (`include/lseq.h`,
`include.application.pure.p004`). `wxString` is the accepted `kicad_map_helpers::WxString`. No
body calls a function owned by another unit, so there are no deferrals; no accepted unit defers
to this one (0 before and after).
