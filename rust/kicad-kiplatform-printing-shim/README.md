# kicad-kiplatform-printing-shim

Native JSONL adapter for unit `libs.kiplatform.include.application.ui.p001`: the public
header `libs/kiplatform/include/printing.h` at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`, ported in `rust/kicad-kiplatform/src/printing.rs`.

The C++ side is `port/oracle/shims/kiplatform_printing_p001.cpp`, which includes the pinned
header unchanged and calls its inline `PrintResultToString` with the genuine `_()`
(`wxGetTranslation`). The declarations `PrintPDF` and `ResetPrintToFilePath` have their Linux
bodies in `libs/kiplatform/os/unix/printing.cpp` (unit
`libs.kiplatform.os.unix.application.ui.p001`), which is not linked. The default argument of
`PrintPDF` and the translation step are observed through
`port/oracle/reference/kiplatform_printing_probe.cpp`, which compiles the same pinned header
text with `namespace KIPLATFORM` renamed, `_()` bound to a recording translator and a recording
`PrintPDF` body. The probe defines no genuine `KIPLATFORM` symbol (the live workflow checks its
object with `nm`).

## Owned behaviour

| Upstream | Rust | Compared by |
| --- | --- | --- |
| `#define PRINTING_TRACE "KICAD_PRINT"` | `printing::PRINTING_TRACE` | `constants` |
| `enum class PRINT_RESULT` (`OK = 0` ... `UNKNOWN_ERROR`) | `printing::PrintResult`, an `i32` newtype: every `int` is a value of the scoped enumeration | `constants`, every `result` field |
| `inline const wxString PrintResultToString( PRINT_RESULT )` | `printing::print_result_to_string` over the `_()` boundary `printing::Translate` | `to_string` (genuine `_()`, no translations), `to_string_translated` (probe) |
| `PrintPDF( aFile, aCurrentPage = 0 )` default argument | `PrintingPlatform::print_pdf_without_current_page` | `print_pdf` (probe) |
| `PRINT_RESULT PrintPDF( const std::string&, int )` | `PrintingPlatform::print_pdf`; `UnixPrinting` defers | not compared: body owned by `libs.kiplatform.os.unix.application.ui.p001` |
| `void ResetPrintToFilePath( wxPrintData& )` | `PrintingPlatform::reset_print_to_file_path`; `UnixPrinting` defers | not compared: body owned by `libs.kiplatform.os.unix.application.ui.p001` |

`UnixPrinting` returns `PrintingError::Unported { upstream, unit }` with
`// UNPORTED(libs.kiplatform.os.unix.application.ui.p001)` for both bodies. No corpus case
reaches it: the header unit owns no body that calls them, only the default argument, which is
compared through the recording host.

`Untranslated` is the `_()` of a program with no `wxTranslations` object (no `wxLocale`), as
in the oracle (the adapter checks `wxTranslations::Get() == nullptr`): `wxGetTranslation`
returns `GetUntranslatedString`, the message id. Message ids are ASCII literals, converted one
unit per byte by `wxString( const char* )`.

## Operations

- `{"op":"constants"}`: `{"print_result": [[name, value], ...], "printing_trace": "KICAD_PRINT"}`,
  enumerators in declaration order.
- `{"op":"to_string","result":R}`: the genuine `PrintResultToString( static_cast<PRINT_RESULT>( R ) )`;
  `{"value": U}`.
- `{"op":"to_string_translated","result":R,"translation":U}`: the probe, with `_()` returning
  `U` for any message id; `{"msgids": [...], "value": U}` (the ids requested, in order).
- `{"op":"print_pdf","file":hex,"returned":R}` (default argument) or with `"current_page":P`:
  `PrintPDF` through the probe header, whose body returns `R`;
  `{"calls": 1, "current_page": P or 0, "file": hex, "returned": R}`.

`R` and `P` are int32. `U` is a `wxString` as its signed 32-bit `wchar_t` units (the pinned
wxGTK build), at most 4096. `file` is a `std::string` as lower-case even-length hex, at most
4096 bytes. Integers outside int32, non-integer numbers and non-numbers are
`integer out of range: <field>`; `-0` is an accepted zero (nlohmann stores it as a signed zero).

## Refusals

Validation order: `op` (`expected string: op`, then `unknown operation`); exact keys
(`unexpected or missing field`; `print_pdf` takes the explicit form when `current_page` is
present); then each field in the order listed above. The 110 controls in
`port/oracle/fixtures/kiplatform-printing-p001-controls.jsonl` are replayed on both programs
by `port/oracle/test_kiplatform_printing_p001_inputs.py` (also a ctest of the oracle build),
each followed by a successful request. They are malformed requests, not reference results: no
well-defined input of the header is refused.

## Corpus

`generate_cases.py` writes 244 fixed-seed public cases (`--check` verifies them): the
constants; every named result, the values around them and the int32 limits (and `-0`) through
the genuine body; each result with ASCII, empty, NUL, non-BMP, surrogate, negative and
4096-unit translations through the probe; `PrintPDF` with the default and explicit pages
(int32 limits), empty, NUL-bearing, non-UTF-8 and 4096-byte files and every named and
out-of-range returned result; and 88 splitmix64 requests (seed `0x7072696E74696E67`). No case
defers.
