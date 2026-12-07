# Combined batch review corrections

Independent review of `6dcd4619081b4367910a4bacb9ee89275bb2831f`
found two P2 defects in the new batching infrastructure, with no missing input
history or shared-file union:

1. The core source and header workflows reuse `core-native/compare.json`.
   Collecting all artifacts at the end attributed the second report to both.
   The executor now snapshots each original upload selection at that job's
   upload step. Content-addressed blobs and a cumulative selection manifest
   preserve both reports even when their original path is identical. A regression
   uses the real executor and collector with two distinct reports at one path.
2. Bypassing the legacy shared planner omitted its transport and selection policy
   suites. The combined workflow explicitly invokes both `test_shared_oracle.py`
   and `test_plan_shared_oracle.py` before any native build. The routing test
   requires both commands.

All ten batch tests and actionlint pass after correction. The independent first
review also passed 66 Python tests, all 47 workflow filters, 515 retained shell
syntax checks, failure/timeout/source-identity controls and 54 wasm loader
controls. A fresh narrow recheck is required for these corrections.

Additional combined diagnostic validation: workspace formatting, all-target
Clippy, all 1,284 Rust tests (six existing ignores) and workspace binary builds
pass. The native checkpoint passes all 72 CTests. Native Windows Git independently
verifies all 1,349 pinned files and 365 current overlay files; the graph has 409
compilation entries and 146 runtime library bindings. Numerical/caller/wasm
replays are in progress. Local GCC15.2/glibc2.43/wx3.2.9 observations do not qualify
the required GCC13.3/glibc2.39/wx3.2.4 runtime.
