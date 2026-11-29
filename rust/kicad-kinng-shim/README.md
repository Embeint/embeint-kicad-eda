# kicad-kinng-shim

Native JSONL adapter for the `libs/kinng` units at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`, ported in `rust/kicad-kinng`:

- `libs.kinng.include.application.pure.p001`: `libs/kinng/include/kinng.h`.

The C++ side is `port/oracle/shims/kinng_include_p001.cpp`. Its objects come from the genuine
pinned `kinng.cpp`, compiled unchanged by `port/oracle/reference/kinng_recorded.cpp` against
the system nng headers (libnng-dev) with the eight nng functions it calls and `wxLogTrace`
renamed to recorders; nothing of libnng is linked and no socket is opened. The header operations
start no listener, so no recorder runs (each aborts if called; the Rust host reports an
`execution_error`). Private members are read through explicit-instantiation member access.

## Operations (`libs.kinng.include.application.pure.p001`)

- `{"op":"construct","url":B}`: constructs `KINNG_REQUEST_SERVER( url )` and reports
  `SocketPath()` and every member (`members`): `joinable` (`m_thread.joinable()`), `shutdown`,
  `socket_url`, `callback_set` (`bool( m_callback )`), `shared_message`, `pending_reply` and
  `has_reply`. `m_shutdown` is a C++20 value-initialized `std::atomic<bool>`.
- `{"op":"callbacks","url":B,"steps":[S...]}`: constructs a server and runs the steps; the
  reply has one entry per step and the final `members`:
  - `{"set":null|T}`: `SetCallback` with an empty function or a target tagged `T` (0..7) that
    records what it receives; reports `callback_set`.
  - `{"invoke":B}`: calls the stored `m_callback( &message )` directly, if set (a probe; KiCad
    calls it from the listener); reports `called` and what the targets `received`
    (`{"tag","message"}`).
  - `{"socket_path":true}`: `SocketPath()` and `same_reference` (whether the reference is the
    one the first call returned).

`B` is lower-case, even-length hex of at most 4096 bytes. At most 64 steps. A tag is a JSON
integer; `-0` is an accepted zero (nlohmann stores it as an integer).

One defined input is outside the compared domain, so `libs.kinng.include.application.pure.p001`
is `partial` and has no golden (CI compares every case live, `kicad-difftest compare --partial`):
a copyable callback target whose copy constructor or destructor has an observable effect.
C++'s `SetCallback` takes its `std::function` by value, copies the target into `m_callback` and
destroys the parameter's copy when the call ends; Rust moves the target into storage. The
reviewer's schedule, a callback that replies B and then installs a target whose destructor
replies D, leaves D for the C++ listener and B for the Rust one. The targets here (C++ lambdas
capturing the tag and a log reference) are copied and destroyed with no effect, and for them
the comparison is exact. The gap is recorded in `rust/kicad-kinng/tests/set_callback.rs`
(Rust keeps B) and `port/oracle/test_kinng_setcallback_copy.cpp` (C++ leaves D), not in the
corpus.

## Refusals

Validation order: `op` (missing, non-string or unknown: `unknown op`); exact keys
(`unexpected or missing field`); `url` (`invalid bytes: url`); `steps` (`invalid steps`); then
every step in order before any runs (`invalid step`, `invalid tag`, `invalid bytes: invoke`).
The controls in `port/oracle/fixtures/kinng-controls.jsonl` are replayed on both programs by
`port/oracle/test_kinng_inputs.py`, each followed by a successful request.

## Corpus

`generate_cases.py` writes the fixed-seed public cases (`--check` verifies them): URLs that are
empty, KiCad's Unix and Windows API endpoints, with embedded and leading NULs, non-UTF-8, every
byte value, either side of the 15-byte short-string boundary and 4096 bytes; callback set,
replace, clear, re-set, repeated and binary invocations, stable `SocketPath` references, a `-0`
tag, 64 steps; and splitmix64 requests. No case defers.
