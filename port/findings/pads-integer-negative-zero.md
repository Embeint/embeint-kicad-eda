<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# PADS byte parser accepts integer negative zero

Independent review of PR185 head `2804ed42` found that the Rust shim rejected
literal JSON integer `-0` in byte arrays. The request parser intentionally keeps
that token, and its signed conversion is zero while its unsigned conversion
fails. The genuine nlohmann byte parser accepts the signed integer zero.

The shim now accepts both signed and unsigned integer bytes with the same 0..255
bounds. All six paths (`map.name`, `add.name`, `add.field`, `header.text`,
`code.text`, `push.text`) have raw-token regressions that retain spelling.
Floating zero/exponent spellings and out-of-range bytes remain refusals.
The updated controls fail against the old frozen Rust shim.

All 16,413 retained and independent genuine C++/Rust/wasm replies now agree,
with zero mismatches. Every original request/reply is retained. Native sources,
portable helper bodies and frozen evidence are unchanged; no native rebuild or
new full-CTest pass is claimed. See the audit correction section and compact
bindings in `rust/kicad-pads-shim/validation/2026-12-07-byte-zero/`.

Target CI and a new independent correction review remain required.
