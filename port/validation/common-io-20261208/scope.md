# Common utilities and JSON I/O bucket

Base: accepted `rust` after PR192, tree
`4274f38ee42aa8df994b07ca625bf14322d27b2b`.

This bucket follows the user's request for larger port batches and one combined
qualification run. It claims these previously unclaimed records:

- `common.application.thin.replacement.p001`: ARRAY_AXIS, jumper groups, model
  preview policy/classification, canonical electrical pin names.
- `common.io.easyeda.application.pure.p001`: EasyEDA value declarations.
- `common.io.easyeda.application.thin.replacement.p001`: eight JSON conversion
  and envelope-unwrapping bodies.
- `common.io.pads.application.thin.replacement.p001`: RELATED_FILES predicates.
- `common.io.application.thin.replacement.p001`: CSV_WRITER header setters.
- `include.git.application.pure.p001`: FILE_STAMP comparison and snapshot values.

Implementation reuses canonical WxString, ARRAY_AXIS, CSV_WRITER, frame and PADS
types. Shared edits include their existing crates, a bucket shim, native adapters,
source closure/registry, case generators, records and workflows. Batch routing
will support `port/batch-*` while retaining the original batch branch and normal
non-batch routes. No upstream source is modified.

ARRAY_AXIS's AlphabeticFromIndex dependency remains owned by
`common.application.ui.p023`; unavailable calls must defer precisely while
surrounding arithmetic and continuations remain implemented. Production platform
services, inactive Windows UI prompt bodies, native allocation traces and any
other unqualified boundaries remain explicit. No declaration-only record earns
body-coverage credit.

Acceptance requires owned-body/branch audit, defined-domain native guards,
boundary/control probes, affected caller replays, fmt/Clippy/MSRV, portable wasm
execution, exact native comparison, independent review and one combined hosted
target qualification run. Until then this is a draft claim, not acceptance.
