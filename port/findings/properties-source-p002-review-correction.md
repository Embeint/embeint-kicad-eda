# Property source review corrections, 2026-12-05

This addendum updates the initial local checkpoint `f2f1778194b20d181ca4ca22853b8e120a00e18e`
described in `properties-source-p002-validation.md`. The independent review found
two reproducible P2 discrepancies.

## Complete wxString names

`PROPERTY_MANAGER::GetProperty` compares `wxString` names with `CmpNoCase`.
The Rust helper had truncated both names at the first NUL, so a descriptor named
`A\0X` incorrectly matched a lookup for `A`, or for `A\0Z`. The corrected helper
compares the complete ASCII unit sequences, including suffixes, embedded NULs and
lengths. Existing non-ASCII comparisons retain the precise wx host deferral.
Static and dynamic lookups now exercise a 12-name cross product, plus distinct
properties sharing the same prefix. No original public request was changed.

## Genuine object fixture classes

Registry-only operations permit arbitrary hexadecimal type IDs. The fixture can
construct only `P002Root`, `P002Base` and `P002Item`; C++ rejects other IDs with
`unknown class`. Rust now checks object types against those same three hashes
before reading dynamic properties. Named types and their hexadecimal aliases are
retained. Nine appended malformed controls cover three unknown IDs and multiple
dynamic-field shapes, including the matching validation order.

## Refusal continuations and validation

The source control runner now sends a successful request immediately after each
refusal and checks its full reply against a separately executed baseline. The
workflow and import-free wasm example replay the same ordered pairs.

- Source: **10,291 requests, 10,193 exact, 98 unchanged wx host deferrals, zero mismatches**.
- Source controls: **31 refusals and 31 immediate successful follow-ups**, exact
  in genuine C++ and Rust. The original 10,001 public and 22 control prefixes are
  byte-identical to the reviewed checkpoint.
- The review's six reduced requests and full 11,224-request independent stream
  pass (11,126 exact and the same 98 host deferrals).
- Both original header corpora and their controls pass; every Rust reply is
  unchanged from the independent review replay. The separate bootstrap executable
  agrees on all eight cases and eight controls.
- **10,369 native Rust/import-free wasm replies agree**, including the new
  control continuations. Rust 1.99.1; Node 22.22.1, V8 12.4.254.21-node.35.
- Scoped tests, fmt, clippy `-D warnings`, Rust 1.85.0 checks, generator check,
  five source-audit tests, all 47 live filters and unit accounting pass.

The unchanged saved genuine oracle ELF has SHA-256
`24aa0bbc39e8ae74c59537a00fc050f439ffc130462def1e70d86f22420e2fad`.
Its source manifest, provenance and compiled C++ overlay remain unchanged.
The original 30/30 CTest result is historical; no C++ rebuild or CTest rerun was
needed for these Rust/parser/control corrections. The runtime remains diagnostic
GCC 15.2 / glibc 2.43 / wxWidgets 3.2.9. Qualification on GCC 13.3 / glibc 2.39 /
wxWidgets 3.2.4 and a fresh independent corrected-checkpoint review remain pending.

Machine-readable results and artifact hashes are in
`rust/validation/2026-12-05-properties-source-p002/review-correction.json`.
Full requests, replies, corrected native/wasm binaries and the validation script
are retained outside Git under `%TEMP%/properties-source-p002-correction`.
The unit stays `partial`, with no source-unit self-deferrals or golden changes.
Source publication remains held until CI infrastructure PR #171 is accepted.
