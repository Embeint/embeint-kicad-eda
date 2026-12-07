# Report-severity source audit

Unit `common.widgets.application.thin.replacement.p001` owns the complete single definition `formatSeverities(int)` in unchanged pinned `common/widgets/report_severity.cpp`, pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`.

| Source operation | Portable implementation / checks | Gap |
| --- | --- | --- |
| Select Error, Warning, Exclusion flags | Canonical `kicad_io::io_base::Severity` constants; full signed int32 parameter, never converted to the enum's uint8 carrier | None |
| Empty selected list | Literal `None`, including all ignored bits / INT_MIN | None |
| Nonempty item loop | Source order Errors, Warnings, Exclusions; comma-space only between items | None |
| wxString result | Owned portable String; fixed maximum 28 ASCII UTF8 bytes; fallible allocation | Source has no translation API call despite the header description |

The original `SEVERITY` enumeration was already co-ported by the IO header unit; no duplicate type or flags are introduced. The source int parameter has a wider domain than that enum and every int32 remains defined. Canonical `IoError::Alloc` reports a refused allocation; no unavailable owned body/callee is replaced with a fake result. No existing Rust formatter stub/caller was found to wire.

The native adapter only validates the shared wire contract, invokes the real unchanged formatter and encodes its real wxString as UTF8. The genuine source and adapter each compile once in a final reference archive after every accepted adapter. Both executable links and six missing/duplicate binding mutations are checked. No private constructor or source header override is used. All data are public fixed-seed masks; no design/customer inputs.

The generator covers all low-byte masks, each selected combination with every single high bit, signed boundaries and fixed-seed full-width random masks. Separate malformed/typed/raw controls each have an immediate genuine clean success; raw integer -0 is a defined successful probe. The import-free wasm example has a unique artifact name and checks every public/control/followup reply against freshly executed native Rust.

Native/target-runtime qualification and independent review remain pending. No golden is proposed.
