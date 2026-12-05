# Register the include.preview_items.application.pure.p001 live gate executable

The hosted rust-port job for PR172 at 352f23aaa011eeb40339dfbcdddf5a48d3f34c60
stopped with `add [difftest] rust_package/rust_binary to its unit record`.
The gate enumerates every public case file and requires this metadata before
building and dispatching its Rust shim. The same omission was found in this
batch topic's unit record.

The record now names the existing `kicad-preview-items-shim` package and executable.
This is gate registration only: production and adapter code, public cases,
controls, goldens, comparison rules and partial status remain unchanged.
The gate continues to compare every case and report precise dependency deferrals.

Prior independently reviewed source head: `352f23aaa011eeb40339dfbcdddf5a48d3f34c60`. Its source and native
validation remains the recorded evidence; this metadata change requires no
native rebuild. Final-head hosted target-runtime qualification remains pending.

Registration validation dispatches the full 1003-case public corpus through
the real kicad-difftest runner against the saved genuine native oracle:
995 exact, 8 precise deferrals, zero failures. The normal
goldens-policy report verifier accepts the report. Every case-bearing record
has a package/executable mapping. Unit validation, golden change policy, all
47 live filters and diff checks pass. No native rebuild or CTest rerun.
