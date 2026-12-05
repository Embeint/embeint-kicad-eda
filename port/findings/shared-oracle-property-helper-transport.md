# Transport the property constructor and baseline executables

Hosted properties-source run 47478111436 at source c912c3c717 passed the full
10,291-program source corpus (10,193 exact and 98 precise deferrals), both
accepted header corpora and their controls. It then failed with FileNotFoundError
for oracle-properties-bootstrap. The shared producer built and tested both
property helpers, but its fixed transport payload included only kicad-oracle.
Standalone builds retained the helpers, hiding this consumer-only packaging gap.

The fixed same-run bundle now carries kicad-oracle, oracle-properties-bootstrap
and oracle-properties-probe. Producer staging and consumer unpacking preserve
executable permissions. The existing bundle manifest hashes every helper, and
all three embedded provenance records must match the current source manifest.
Runtime verification covers the union of all three resolved library maps;
a digest change at the same path during those checks fails. Missing/altered
members are rejected before consumer oracle paths are installed. No fallback
build, check omission, comparison change or source-body edit is introduced.
The properties consumer also uploads both helper executables for retained evidence.

Validation:

- Nineteen transport tests pass on Windows and Linux. The consumer contract
  explicitly requires all three filenames; missing/altered helpers, wrong
  embedded provenance, runtime drift and failed validation cannot install paths.
- Twelve planner and sixteen trigger regressions pass; all 47 filters match.
- Actual diagnostic binaries were staged with the production helper function,
  retaining exact SHA-256 values, execute bits and identical embedded provenance.
  The staged bootstrap passes eight constructor cases and eight controls; the
  staged baseline probe preserves 5,758 replies and detects all 20 leak controls.
- The latter are fresh diagnostic execution of saved GCC15.2/glibc2.43/wx3.2.9
  binaries from source73316fc2, not a new native build, CTest run or qualified
  final-head producer/consumer transport run. Source/corpus/Rust bytes are unchanged.

Full failure artifacts, diagnostic staging/runtime hashes and helper logs are
retained under %TEMP%/properties170-helper-transport. Compact evidence is in
rust/validation/2026-12-05-properties-source-p002/helper-transport.json.
Independent transport review and final-head hosted complete qualification remain
pending. Existing partial status and precise deferrals are retained.
