# Register the libs.kimath.include.geometry.application.ui.p006 live gate executable

The hosted rust-port job for PR172 at 352f23aaa011eeb40339dfbcdddf5a48d3f34c60
stopped with `add [difftest] rust_package/rust_binary to its unit record`.
The gate enumerates every public case file and requires this metadata before
building and dispatching its Rust shim. The same omission was found in this
batch topic's unit record.

The record now names the existing `kicad-shape-basic-shim` package and executable.
This is gate registration only: production and adapter code, public cases,
controls, goldens, comparison rules and partial status remain unchanged.
The gate continues to compare every case and report precise dependency deferrals.

Prior independently reviewed source head: `8a658751c57fb2f7b8827192394acd280886aadb`. Its source and native
validation remains the recorded evidence; this metadata change requires no
native rebuild. Final-head hosted target-runtime qualification remains pending.

Registration validation dispatches the full 2128-case public corpus through
the real kicad-difftest runner against the saved genuine native oracle:
1999 exact, 129 precise deferrals, zero failures. The normal
goldens-policy report verifier accepts the report. Every case-bearing record
has a package/executable mapping. Unit validation, golden change policy, all
47 live filters and diff checks pass. No native rebuild or CTest rerun.
