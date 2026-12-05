<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Local reference observation: directory prefix probe does not terminate

**State:** confirmed on diagnostic wxWidgets 3.2.9 / GCC15.2 / glibc2.43.
Target wxWidgets 3.2.4 qualification is pending, and is a required hosted gate.
This local per-entry record is not an upstream issue submission.

At pinned KiCad `4cf939778df04d2b747bb2c4714fc5014a7565c7`,
`common/io/io_utils.cpp`, `IO_UTILS::fileStartsWithPrefix` checks `IsOk` and
`!Eof`, reads a line, and for ignoreWhitespace loops while `!Eof && IsEmpty`.
An opened directory is IsOk=true on the observed runtime. ReadLine returns an
empty string with READ_ERROR=3; Eof remains false. The empty result is read and
trimmed repeatedly, so the prefix comparison is never reached.

Exact original stalled requests (now retained as explicit refusal controls,
with successful decoder followups):

```json
{"unit":"common.io.application.ui.p001","case":"prefix-directory-813","input":{"op":"prefix","mode":"directory","bytes":"","prefix":[],"ignore":true}}
{"unit":"common.io.application.ui.p001","case":"prefix-directory-815","input":{"op":"prefix","mode":"directory","bytes":"","prefix":[97],"ignore":true}}
```

The original batch's owned Linux oracle PID **8116** was stopped with
`kill -TERM 8116` after observing it stalled in the initial replay (the initial
subprocess had a 120s timeout). Only this owned PID was signaled. That initial
run was not counted as passing and no output was blessed.

The reproducible isolated probe in `port/oracle/test_common_io_liveness.cpp`
links the unchanged genuine source archive. A trace process opens a disposable
directory with wxFFileInputStream and observes three consecutive genuine
wxTextInputStream ReadLine calls:

```json
{"open_ok":true,"trace":[{"before_eof":false,"empty":true,"after_eof":false,"error":3},{"before_eof":false,"empty":true,"after_eof":false,"error":3},{"before_eof":false,"empty":true,"after_eof":false,"error":3}]}
```

A separate Popen-owned process then calls the original helper. The Python
driver requires it to remain live for 0.25s, kills only that child, reaps it and
saves PID/status/trace/runtime. Latest diagnostic example: PID **16310**,
SIGKILL return code **-9**, empty stdout/stderr, wx **3.2.9**, glibc **2.43**.
This bounded liveness observation plus repeated genuine stream state confirms
the narrow local trigger; it is not an all-platform proof.

The adapter refuses precisely `mode=directory, op=prefix, ignore=true` as a
**HARNESS NONTERMINATION** limit. It does not evaluate these as false, deferred,
or successful. The production Rust loop and its evaluation order are unchanged.
Directory ignore=false, empty/missing/normal files, blank lines and both prefix
values remain in the successful public corpus. The controls remain in the
native/wasm replay, each followed by a successful operation in the same process.

The standalone liveness CTest runs on the actual hosted target before the
producer publishes the oracle. The new consumer checks its verified CTest log
for the exact trace and wx3.2.4/glibc2.39 runtime; the local diagnostic report
cannot pass `verify_liveness.py`. If the target helper returns or its state
differs, qualification fails rather than silently extending the guard.

Local final oracle SHA256:
`67444cf735d7c58e884ad34e878a93a93a57e59058b69b46903d839fbb1c6da9`.
Provenance identifies the claim revision with dirty overlay export; raw pinned
source/overlay hashes, compile/link commands and the liveness report are retained
in the worker's dedicated evidence directory. Unit status stays partial.
