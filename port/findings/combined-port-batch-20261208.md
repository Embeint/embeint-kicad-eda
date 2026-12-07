# Combined port batch, 2026-12-08

The user requested one large port PR and one combined validation run to avoid
serial qualification and duplicate oracle builds. This batch therefore merges
the sixteen open topics into a branch from accepted `rust`
`81ef53d372919879e215c2778244fc1cc9af33e7`. This is an explicit exception to the
usual one-unit/open-topic integration rule, not a change to that rule.

The immutable input heads, trees and unit identities are recorded in
`port/validation/combined-20261208/topics.json`. Original topic histories,
per-unit findings, cases, controls and compact evidence remain in the ancestry.
Independent source reviews and correction rechecks remain component evidence;
they do not qualify the combined tree.

## Integration and preservation

All 439 topic-changed paths were compared to their input heads. At the initial
combined checkpoint, 424 retain an exact input blob. Fifteen shared paths are
semantic unions: Cargo manifests/lockfile and module registrations, CMake and
adapter registry, the source export closure, workflow/catalog/planner tests,
LF rules, layer constants and their co-port owner notes. No numerical body or
request row was rewritten during integration. Both final native links retain
the accepted archive prefix, append every new adapter, and compile the genuine
KIID owner once. Both layer constant additions coexist in the canonical type.

The first combined CMake configure exposed a duplicated link-list ending;
`23caeb2410` corrects both final links. Fresh genuine native build at that
checkpoint passed all 72 CTests. The export contains 1,349 raw pinned files.
The local GCC15.2/glibc2.43/wx3.2.9 runtime is diagnostic, not target
qualification. New CI does not reuse this local binary.

## One combined CI run

`.github/workflows/rust-port-batch.yml` owns checks for the exact branch
`port/combined-port-batch`. Other topics and accepted `rust` pushes retain their
existing routes. This branch bypasses the separate native global job, standalone
live jobs and shared producer/consumer fanout. The existing exact MSRV job remains.

The batch retains the global workspace fmt, Clippy, tests, portable wasm builds,
strict resistor/runtime gate, evidence policy and live phase-zero gate. It builds
the shared native oracle once, runs all CTests, and binds the artifact through
the unchanged shared-oracle raw-source/runtime checks. All consumers then run on
that same host, preventing producer/consumer package drift without relaxing
library-byte checks.

`port/tools/run_port_batch.py` derives its plan from all 53 reusable member
workflows and 46 remaining standalone workflows. All 822 original source steps
have an explicit execution or replacement record with workflow SHA256. Checkout,
installation and artifact transport are shared; default workspace Cargo checks
are covered once. Every remaining shell command is retained, including
generators, controls, caller comparisons, wasm execution, ELF/closure checks,
assert-host checks, liveness gates and package/runtime diagnostics. Feature and
vendored checks are distinct. The two small sanitized header harnesses remain
separate tests; the two cross-unit isolation replays share one accepted-base
oracle build. Golden generation remains restricted to its separate manual flow.

Unit deadlines remain bounded. A failed unit blocks its dependent steps, reports
failure, and lets other units expose their own failures in the same run. Original
artifact path selections are retained in a content-addressed collection, so
identical binaries need only be uploaded once. Missing optional selections are
recorded explicitly.

The planner union initially placed four new tests under the traversal class;
they now reside in their original selection class. All 22 planner, 19 transport
and 16 trigger tests pass, as do all 47 generated workflow filters, source/unit
accounting and the batch coverage/routing tests. Combined Rust formatting and
all-target Clippy pass. Complete numerical/caller/wasm replay, fresh independent
integration/CI review and exact-head hosted target qualification remain gates.

Units retain their recorded partial statuses and genuine dependency deferrals.
No golden, tolerance, successful substitute or case exclusion is introduced.
Newly implemented dependencies must be allowed to expose caller continuations;
any resulting mismatch or obsolete count expectation must be resolved using
fresh genuine reference observations.
