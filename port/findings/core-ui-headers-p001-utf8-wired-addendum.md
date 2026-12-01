<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Addendum: the utf8.cpp deferrals of the libs/core UI-class headers are wired

Addendum to `core-ui-headers-p001-port.md` (unit `libs.core.include.core.application.ui.p001`).

The nine typed `Unported` deferrals that `kicad_core::utf8` returned for the `utf8.h` members
defined in `libs/core/utf8.cpp` (unit `libs.core.application.ui.p001`: `IsUTF8`,
`UTF8( const wxString& )`, `UTF8( const wchar_t* )`, `operator+=( unsigned )`,
`operator=( const wxString& )`, `wx_str`, `operator wxString`, `uni_forward`, `operator<<`) are
removed. `uni_forward` and `IsUTF8` are `kicad_core::utf8_source`; the other seven extend
`kicad_core::utf8::Utf8` from the new crate `kicad_core_utf8` (see `libs-core-utf8-p001-port.md`).
The `uni_iter` bodies' production forms now pass the genuine `uni_forward`; `operator*`'s,
`Utf8::code_point`, takes the assertion handler. `kicad-core` no longer depends on
`kicad-map-helpers` (it was used only by the deferral signatures).

The header unit's shim runs the genuine bodies in its UTF8 scripts and reports what the C++
adapter reports for them (`["is_utf8", ...]`, `["wx", units]`, `["stream", hex]`, the conversions'
bytes); `uni_forward` with a result on an invalid sequence and the strict encoder's code above
U+10FFFF reach its own assertion host, as the adapter's recording handler sees them. Before
`operator*` it refuses an invalid sequence exactly as the adapter does (`uni_forward` without a
result returns 0), so the uninitialized read is never reached. The stand-in `uni_forward` its unit
test used is gone. `check_deferrals.py` now expects only `wxOnAssert` deferrals under the
production host and none with a returning host.

Rerun of its unchanged corpus against the oracle that includes the new adapter (local diagnostic,
extracted g++-13 13.3.0, host wx 3.2.9): 1159 cases; production host 1075 compared and 84
deferred at its `wxOnAssert` (1 of them a UTF8 script, whose `uni_forward` asserts), 0 failures;
returning host 1159 compared, 0 deferred, 0 failures; 105 controls identical on all three programs.
Before: 1032/127 and 1115/44. The unit stays `partial` because of its production `wxOnAssert`
deferrals, as before; its record is unchanged.
