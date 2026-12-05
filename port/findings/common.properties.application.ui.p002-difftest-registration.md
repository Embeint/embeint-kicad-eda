# Register the common.properties.application.ui.p002 live gate executable

The hosted rust-port job for PR172 at 352f23aaa011eeb40339dfbcdddf5a48d3f34c60
stopped with `add [difftest] rust_package/rust_binary to its unit record`.
The gate enumerates every public case file and requires this metadata before
building and dispatching its Rust shim. The same omission was found in this
batch topic's unit record.

The record now names the existing `kicad-properties-shim` package and executable.
This is gate registration only: production and adapter code, public cases,
controls, goldens, comparison rules and partial status remain unchanged.
The gate continues to compare every case and report precise dependency deferrals.

Prior independently reviewed source head: `f1377807be3bdf0d414b9da8640849b0cea2755a`. Its source and native
validation remains the recorded evidence; this metadata change requires no
native rebuild. Final-head hosted target-runtime qualification remains pending.

Full gate dispatch against the genuine saved oracle through wsl.exe and the
reviewed corrected Windows shim passes: 10291 public programs, 10193
exact, 98 precise deferrals, zero failures. The normal policy report
verifier accepts the report. Unit accounting, golden change policy, all47
live filters and diff checks pass. No native rebuild or CTest rerun.

An initial replay selected the old, pre-correction Linux Rust binary and
reproduced the already resolved NUL-name mismatch; its failed report is
retained separately. The corrected Windows executable is hash-bound to the
clear-reviewed correction. A reverse WSL-to-Windows runner attempt is kept
separately; the successful Windows runner calls the genuine Linux ELF through
wsl.exe and binds the actual ELF independently of the launcher hash.
