# Batch output isolation after failure

The narrow review of `c179a6584cdf946887dafa0f2ad46eecf1f15cc3`
confirmed successful-overwrite preservation and both policy suites, but found
one remaining attribution defect: if the second core workflow failed before
writing its report, the old file remained at its shared temporary path and
could still be attributed to that failed job.

Each executor invocation now allocates a fresh session directory. Each original
job gets its own `RUNNER_TEMP` below that session. Its original upload selections
resolve against that same directory and are snapshotted before another job runs.
A failure before output therefore records a missing report rather than a report
from another job. The genuine native build and source export stay immutable and
shared through explicit attachments. The two baseline isolation replays use an
explicit shared baseline directory within the fresh session, with one build.

Both successful overwrite and failure-before-output regressions use the real
executor and artifact collector. All eleven batch tests pass. No numerical,
native build, corpus or unit-status input changed. A fresh independent correction
review remains required before publishing the combined PR.
