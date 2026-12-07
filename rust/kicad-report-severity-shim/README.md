# Report severity formatter

Implements the complete pinned `formatSeverities(int)` in `kicad_io::report_severity`, using the existing canonical Severity bits. The input remains a signed int32 mask, including negative values and ignored high bits. The literal labels are ordered Errors, Warnings, Exclusions, separated by comma-space; when no selected bit is set, the result is None. The pinned body calls no translation API.

The portable library returns an owned String or a typed allocation error. The JSONL shim accepts `{"mask":32}` and returns `{"text":"Errors"}` in the shared envelope. The genuine native adapter calls the unchanged wxString formatter, without supplying its own labels or overriding pinned headers.

All 2,529 fixed-seed public masks and 60 protocol/control/followup rows compare exactly in C++, Windows Rust and import-free wasm; zero failures or deferrals. 42 CTests and all 13 IO tests pass. No existing Rust formatter stub/caller was found to wire. [Body audit](AUDIT.md) and [evidence](validation/2026-12-07-30cf1626/README.md) record source, binary and runtime bindings.

The reusable consumer invokes this formatter's own controls and preserves their artifacts. Publication changes only that workflow correction, evidence and own records/documentation after the clean compiled checkpoint. Target-runtime CI and independent review remain pending; partial, without a golden.
