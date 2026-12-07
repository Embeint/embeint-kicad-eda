# Combined target run: shell preflight corrections

PR192's first combined run, `47925761695`, job `147000566851`, failed at
head `bbe1deaa5abbd002e5cef133f84bcd41c0c83929`. The executor preserved every
failure and continued other units: 489 shell steps passed, eight failed and
eighteen dependent steps were explicitly blocked. The original log and uploaded
evidence archive are preserved under
`D:/agent-port-scratch/combined-port-20261208/hosted-47925761695-attempt1`.

The failures are shell preflights:

* Two Clipper2 workflows record compiler/libc versions through `head -1`.
  The producer can receive SIGPIPE after the consumer exits early; `pipefail`
  correctly made that an exit141 failure. `sed -n '1p'` retains the first line
  while draining the producer, and still propagates genuine producer failures.
* Six archive/probe inspections call `find` on the shared build-directory
  symlink. Default find does not traverse that starting symlink, leaving the
  filename empty and causing `nm: '': No such file`. `find -H` follows only the
  command-line directory symlink. It keeps the exact original name/path filters
  and does not follow nested directory symlinks. Every nm/grep/wrapper predicate,
  comparison, refusal control and wasm step remains unchanged.

Focused regression tests exercise all six discovery commands through an attached
build directory, exclude a nested-symlink decoy, and reproduce the old empty
discovery. Runtime-recording tests drain a large producer, detect an early-closing
consumer and retain a nonzero producer exit. All thirteen batch tests pass on
Linux (Windows passes the eleven applicable tests). All six real symbol
preflights also pass against the retained diagnostic native graph; removing -H
reproduces all six failures. All 47 workflow filters and actionlint pass.

The hosted target's global corpus gate succeeded before those later preflights:
all 109 corpora, 402,916 requests, 385,927 exact comparisons, 16,989 genuine
deferrals, zero mismatches or unprocessed cases. Its phase-zero report is
COMPLETE with eight live green layer-zero units. Both accepted-base isolation
replays report 92 identical older units and 345,743 identical base requests, zero
differences. These are evidence for the first head, not a substitute for the
blocked per-unit controls or final-head qualification.

Only the eight workflow preflights and their tests change. Every numerical Rust
body, oracle/build input, corpus, golden, strict comparison and unit record stays
unchanged. The next head still requires the complete combined hosted gate and
an independent narrow correction review.
