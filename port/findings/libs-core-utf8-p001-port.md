<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# libs/core/utf8.cpp port

Owner: `libs.core.application.ui.p001`.
Source: KiCad pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`, `libs/core/utf8.cpp` (244 lines).
wxWidgets behaviour: 3.2.4 `src/common/strconv.cpp`, `include/wx/string.h` and
`src/common/string.cpp`, read for this port.

## Where the bodies are

| C++ | Rust | Notes |
| --- | --- | --- |
| `UTF8::uni_forward` | `kicad_core::utf8::Utf8::uni_forward` (`utf8_source.rs`) | `aResult` is `Option<&mut OnAssert>`: `None` is a null pointer, so the four `wxFAIL_MSG` sites are reachable only with a result. |
| `IsUTF8` | `kicad_core::utf8_source::is_utf8` | `int len = strlen( ... )` keeps the low 32 bits. |
| `UTF8( const wxString& )`, `operator=( const wxString& )` | `kicad_core_utf8::Utf8Wx` | `(const char*) o.utf8_str()` through the accepted `kicad_font::wx_conv::utf8_str`. |
| `UTF8( const wchar_t* )` | `Utf8Wx::from_wchar` | See below. |
| `operator+=( unsigned )` | `Utf8Wx::append_unicode` | |
| `wx_str()`, `operator wxString()` | `Utf8Wx::wx_str`, `Utf8Wx::to_wx_string` | See below. |
| `operator<<( std::ostream&, const UTF8& )` | `kicad_core_utf8::insert` | libstdc++'s string inserter on the accepted `kicad_wx_stl_compat::ostream::OStream`, through the new `OStream::insert_string`. |

`uni_forward` and `IsUTF8` stay in `kicad-core` beside the `uni_iter` members that call them, whose
production `++`, `++( int )`, `*` and `->` now use the genuine `uni_forward` (`Utf8::code_point`
takes the assertion handler, since `operator*` passes a result pointer). The members that need
the wx encoder (`kicad-font`) or the stream model (`kicad-wx-stl-compat`) are in the new portable
crate `kicad-core-utf8`, as an extension trait of the accepted `Utf8`: `kicad-core` deliberately
stays free of the `kicad-math` closure those crates bring (the include unit put
`json_serializers.h` in `kicad-core-json` for the same reason). No parallel string type exists.

## Observations a reader would not expect from the source

- **`UTF8( const wchar_t* )` keeps a partial conversion.** The body calls
  `wxConvUTF8.WC2MB( temp.data(), txt, temp.size() )` on a zeroed buffer of `wcslen * 4 + 1`
  bytes and ignores the result. `WC2MB` is one `wxMBConvStrictUTF8::FromWChar` with an implicit
  length, which writes each character before reading the next and, at a code above U+10FFFF,
  calls `wxFAIL_MSG` and returns `wxCONV_FAILED` with the earlier bytes already in the buffer.
  `m_s.assign( temp.data() )` then keeps that prefix: `{ 'A', 'B', 0x110000, 'C' }` gives `AB`.
  `UTF8( const wxString& )` differs: `utf8_str()` sizes first, so the same text gives the empty
  string. The encoder masks every unit to 31 bits (`0x80000041` encodes `A`) and a unit
  `0x80000000` encodes a NUL byte, which ends the C string.
- **`wx_str()` stops at an overlong NUL.** `wxString( const char*, const wxMBConv& )` builds its
  `std::wstring` from `ConvertStr( ... ).data`, the converted buffer's pointer alone, so the
  result ends at the first NUL unit. The strict decoder turns `E0 80 80` into such a unit, so
  `41 E0 80 80 42` gives `{ 'A' }`. (`wxString::FromUTF8`, the three-argument constructor that
  `kicad_map_helpers` ports, keeps the unit.)
- **`operator+=( unsigned )` above 0x7F goes through `wchar_t`.** `wide_chr[0] = w_ch` keeps the
  32 bits as a signed `wchar_t` (well defined since C++20), so values from 0x80000000 behave as
  their low 31 bits: `0x800000E9` appends `C3 A9`, `0x80000000` appends nothing.
- **`uni_forward` accepts surrogates and stores nothing on failure.** `ED A0 80` decodes to
  0xD800; C0, C1 and F5..FF are illegal leads; E0 below A0, F0 below 90 and F4 above 8F are
  rejected. An invalid sequence returns 0 without writing `*aResult` (the adapter reports its
  initial 0xFFFFFFFF, a value `uni_forward` never stores).
- **`IsUTF8`'s `int len`.** A string of 2^32 bytes counts as empty (true); a length that wraps to
  a smaller positive value is checked only that far; a length that wraps to a negative value forms
  `next + len` before the string, which is undefined and refused (`UiHeaderError::Undefined`).
  None of this is reachable in the corpus (the bound is 4096 bytes).

## Assertions

`wxFAIL_MSG` in `uni_forward` (`utf8.cpp:106`, `115`, `134`, `154`) and in the strict encoder
(`strconv.cpp:1165`) call the caller's handler, `kicad_core::ui_header::OnAssert`, with the
source named `utf8.cpp` or `strconv.cpp`. The shim's default handler records each call and
returns, as wx 3.2's default handler does in the reference process (no `wxApp`), so the
continuation is compared; `--assert-host=deferred` supplies the production callee, a typed
deferral naming this unit (`kicad_core_utf8::deferred_assert`).

## Evidence

Local diagnostic run: owned WSL work root, extracted Ubuntu g++-13 13.3.0, hosted
`GLIBC_TUNABLES`, glibc 2.39 libm preload; host wx 3.2.9 and glibc 2.43 (the reference is wx 3.2.4
and glibc 2.39 on ubuntu-24.04; the hosted live job is the comparison of record).

| Operation | Cases | Result |
| --- | --- | --- |
| `uni_forward` (every lead byte with 19 continuation shapes, every second byte after C2/E0/ED/EF/F0/F4, random) | 5,464 | exact |
| `IsUTF8` (valid, overlong, surrogate, beyond-Unicode, truncated, embedded NUL, random) | 1,470 | exact |
| `UTF8( const wxString& )`, `UTF8( const wchar_t* )`, `operator=( const wxString& )` | 1,250 | exact |
| `operator+=( unsigned )` (every value up to 0xFF, boundaries, values from 0x80000000) | 771 | exact |
| `wx_str()`, `operator wxString()` | 1,092 | exact |
| `operator<<` (every stream state and exception mask, adjustments, widths, fills, bounded and absent buffers) | 1,220 | exact |
| **Total** | **11,267** | **11,267 compared, 0 deferred, 0 failures** |

With `--assert-host=deferred`: 6,646 compared and 4,621 deferred at `wxOnAssert`, exactly the cases
whose returning reply records an assertion (`check_deferrals.py`). Controls: 44 (31 malformed, 13
harness limits), refused identically by the oracle and both Rust hosts; every evaluation the
protocol can express is defined in C++, so there is no undefined-behaviour control. Import-free
wasm32 replies equal the native replies for every case and control. The golden was blessed from
this run (`port/goldens/evidence/libs.core.application.ui.p001-baseline.json`).

Not modelled: a stream with a `tie()` or `unitbuf` (the adapter's stream has neither; the model
supports both), and the `catch( ... )` fallback of `UTF8( const wchar_t* )`, which runs only when
the conversion buffer cannot be allocated (reported as `UiHeaderError::Alloc`).
