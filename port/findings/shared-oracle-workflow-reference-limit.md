# Shared oracle reusable-workflow reference limit

GitHub rejected `.github/workflows/rust-shared-oracle-live.yml` before creating
jobs: `too many workflows are referenced, total: 51, limit: 50`. Confirmed in
run `48230803288` for PR202 and in the prior accepted parser head's run
`48210983873`. Such a validation failure has no check runs, so the ordinary
61-check notification did not include it. The independent combined workflow
executed every retained source consumer successfully and supplied qualification.

`generate_shared_consumers.py` retains the first 40 same-commit reusable calls
and expands later single-job consumers from their unchanged source specifications.
All consumers still wait on one `plan` and one audited `oracle` producer, using
the same run, attempt and checksum. The generated jobs preserve environment,
timeouts, commands, transport verification, controls, numerical comparisons, wasm
and artifact uploads. Only the standalone `oracle_artifact == ''` fallback build
is removed from an expanded job, which always receives its producer's artifact.
No verification failure may become a local fallback build.

The source check workflows remain authoritative and support standalone/manual
runs. All their paths remain generated-entrypoint inputs even when a consumer is
expanded. Generation fails on unsupported inheritance, multi-job graphs or
unexpected fallback conditions. New consumers beyond the reference budget are
expanded automatically; the complete entrypoint has an explicit 256-job budget.

The existing combined batch route still skips this shared entrypoint and uses
the original consumer specifications through its one-build executor. Its routing,
source-step accounting and failure/evidence isolation remain unchanged. Generation
and full source-job conservation checks run in both the ordinary shared plan and
the batch's policy stage. Mutation controls reject missing steps/members, altered
admission/runtime/checksum bindings and reintroduced fallback builds.
