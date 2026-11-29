# kicad-kinng-shim

Native JSONL adapter for the `libs/kinng` units at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`, ported in `rust/kicad-kinng`:

- `libs.kinng.include.application.pure.p001`: `libs/kinng/include/kinng.h`.
- `libs.kinng.src.application.ui.p001`: `libs/kinng/src/kinng.cpp`.

The C++ side is `port/oracle/shims/kinng_include_p001.cpp` and `kinng_src_p001.cpp`. Their
objects come from the genuine pinned `kinng.cpp`, compiled unchanged by
`port/oracle/reference/kinng_recorded.cpp` against the system nng headers (libnng-dev) with the
eight nng functions it calls and `wxLogTrace` renamed to recorders; nothing of libnng is linked
and no socket is opened. The header operations start no listener, so no recorder runs (the Rust
host reports any call as an `execution_error`). Private members are read through
explicit-instantiation member access.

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

## Operations (`libs.kinng.src.application.ui.p001`)

`{"op":"scenario","url":B,"host":H,"steps":[S...]}` constructs `KINNG_REQUEST_SERVER( url )` and
runs the steps on it. The C++ listener is the genuine `std::thread` that `Start` creates; the
Rust listener is the resumable state the shim runs, sharing its control state (`ServerSync`)
with `Reply` and `Stop`. After every step the listener runs until it blocks again (C++: the
adapter waits for it), which fixes what each step records:

- `recv`: blocked in `nng_recv` (C++: a gate in the recorder holds the thread);
- `wait`: waiting on `m_replyReady` (C++: detected from glibc's waiter count, then ordered by
  taking `m_mutex`);
- `exited`: `listenThread()` returned (C++: a thread-local destructor), still joinable;
- `none`: no joinable thread.

`H` scripts the nng results in call order: `open` and `listener_create` are `[ret, id]` lists
(`ret` int32, the socket or listener id written, u32); `socket_set_ms`, `listener_start`,
`send` and `close` are int32 lists. Each list has at most 64 entries. A call whose list is
exhausted returns `NNG_ECLOSED` (7) and the case is refused afterwards
(`host replies exhausted: <call>`).

Steps (at most 64; the last, and only the last, is `destroy`):

- `{"do":"start"}`, `{"do":"running"}`: `returned` is the call's result.
- `{"do":"socket_path"}`: `socket_path`.
- `{"do":"deliver","recv":R}`: answers the pending `nng_recv` with `R`; refused unless the
  listener is in `recv` (`deliver needs a pending nng_recv`).
- `{"do":"reply","data":B}`: `Reply( data )`.
- `start`, `deliver` and `reply` may add `"during":[{"at":P,"ops":[O...]}...]`: barriers that
  hold the listener at point `P` of that step's stretch while other threads run the operations
  `O`, then release it (see below).
- `{"do":"set_callback","callback":null|C}`: an empty function or a target
  `C = {"tag":T,"reply"?:B,"set_callback"?:null|C}` that records the message it receives; with
  `set_callback`, calls `SetCallback` on the server running it from the listener thread (`null`
  clears the callback, a nested target replaces it; at most 4 targets in a chain), which is what
  the listener calls for the next request; then, with `reply`, calls `Reply` from the listener.
  C++: each target is a plain function pointer from a fixed table, so the running target
  destroys nothing it still uses when it replaces itself. Rust: the target's `CallbackControl`.
- `{"do":"stop","recv":[R...]}` and `{"do":"destroy","recv":[R...]}`: `Stop()` or
  `~KINNG_REQUEST_SERVER`; any `nng_recv` the listener makes once `m_shutdown` is set takes the
  next `R` (C++: the gate releases only after it sees `m_shutdown`). `unused_recv` counts the rest.

`R` is `{"ret":int32,"data":B|null,"size":0..18446744073709551615}`: the return value, the
buffer `nng_recv` writes (`null` leaves KiCad's `nullptr`) and the size, the reference's 64-bit
`size_t` carried losslessly (also in wasm32). Only a successful receive reads `size` bytes; an
error result passes it to `nng_free` and nothing else, whatever its value. A successful result
whose buffer has fewer than `size` bytes is undefined in C++ (`assign` reads past it) and
refused (`undefined nng_recv reply`).

### Barriers: `Reply` and `Stop` while the listener runs

C++ lets other threads call `Reply` and `Stop` while the listener receives, runs the callback
or waits; it holds `m_mutex` only from its lock after the callback to the end of the loop
body. A barrier makes one such interleaving deterministic: the listener is held at a point,
the operations run on other threads, and the listener is released. Points, in the order a
stretch passes them (each at most once per step, in that order; `start` allows `started`,
`deliver` all but `started`, `reply` `send` and `unlocked`):

- `started`: in the `listener has started` trace, before the first `m_shutdown` test.
- `recv`: in `nng_recv` once it has its result, before it returns (also a timeout or error).
- `callback`: in the callback after it records the message, before its own `Reply`.
- `callback_end`: at the end of the callback, after its own `Reply`. The listener locks
  `m_mutex` next with no shared-state access in between, so this is also "before the lock"
  (`recv` is, when no callback is set).
- `send`: in `nng_send`, with `m_mutex` held by the listener.
- `unlocked`: just after the listener unlocks `m_mutex` (end of the loop body, or the `break`
  on shutdown), before its next `m_shutdown` test.

An operation `O` is `{"do":"reply","data":B}` (`Reply( data )`) or `{"do":"stop"}`
(`Stop()`), at most 8 per barrier. C++: a `Reply` runs on the adapter's driver thread, or, at
`send`, on a helper thread the adapter sees blocked on `m_mutex` (glibc's lock word) before it
releases the listener; it then completes after the listener's clear and unlock, before any
`unlocked` operation. `Stop` runs on a helper thread: the adapter waits for its `m_shutdown`
store; the helper's join returns when the listener exits, within the step. The `unlocked`
point is the recording unit's `pthread_mutex_unlock`, which forwards every call to glibc's
`__pthread_mutex_unlock` and holds only the listener loop's own unlock of the scenario's
`m_mutex` (not the callback's `Reply`, not the wait's internal release). Rust: the same calls
go to the shared control state from the host call, callback or guard release at that point; a
`Reply` at `send` is queued until the guard drops, as a thread blocked on the mutex is.

Refused as racy (`racy schedule`): two `Stop`s in one step (concurrent joins), and anything but
a single `Reply` at `send` (two replies blocked on `m_mutex` race for it once it is unlocked;
a blocked `Stop`'s store races with the listener's unlocked `m_shutdown` test). Every outcome
of those races is compared as the schedule with the operations at `unlocked` in the order they
won (a `Stop` there is seen at the loop head; one that loses is seen at the next `nng_recv`, a
`Stop` at `recv` of the next step). A barrier the listener does not reach in its step is
refused after the step (`barrier not reached: <point>`).

Each step reply has `do`, the step's own fields, `events` (every nng call with its arguments,
`wxLogTrace` mask and message, and callback invocation with the message, in order) and
`listener`. The result adds `unused_host`, the count of each script list left over. Buffers are
numbered in allocation order; `nng_free` reports the number (`null` for a null buffer) and size.

What is compared is therefore KiCad's own logic under those schedules: every call, argument,
return-value branch, trace text, state change and the order of all of them. Not compared: which
outcome a genuine race picks (each outcome is compared, above); C++ data races, which are
undefined (`SetCallback` from another thread while the listener runs, `Reply` concurrent with
`Start`'s unlocked writes, two `Stop`s, destruction concurrent with other calls; a callback
target that uses state its own `SetCallback` destroyed); and real time (the 500 ms
timeout and blocking are nng's; the `NNG_ETIMEDOUT` branch is compared). See
`port/findings/kinng-src-p001-port.md` for the full list.

One defined input is outside the compared domain, so `libs.kinng.src.application.ui.p001` is
`partial` and has no golden (CI compares every case live, `kicad-difftest compare --partial`):
a callback target with an observable destructor that replaces or clears itself from inside its
own call. C++ runs the old target's destructor during the `SetCallback` assignment, Rust drops
it when the call returns. The reviewer's target, whose destructor calls `Reply( "D" )` and
whose call clears the callback and then calls `Reply( "B" )`, makes the C++ listener send B and
the Rust listener send D. The scenario targets here are plain function pointers (C++) whose
destruction has no effect, and for them the comparison is exact. The gap is recorded in
`rust/kicad-kinng/tests/threads.rs` (Rust sends D) and
`port/oracle/test_kinng_destructor_order.cpp` (C++ sends B), not in the corpus.

## Refusals

Header validation order: `op` (missing, non-string or unknown: `unknown op`); exact keys
(`unexpected or missing field`); `url` (`invalid bytes: url`); `steps` (`invalid steps`); then
every step in order before any runs (`invalid step`, `invalid tag`, `invalid bytes: invoke`).

Scenario validation order: `op`; exact keys; `url`; `host` (exact keys, then `open`,
`listener_create`, `socket_set_ms`, `listener_start`, `send`, `close`: `invalid host`);
`steps` (`invalid steps`); every step in order (`invalid step`; `invalid recv`,
`undefined nng_recv reply`, `invalid bytes: data`; a target's keys, `tag`, `reply`, then its
`set_callback` (`invalid callback` for the shape, a non-target or a fifth target in the chain,
`invalid tag`, `invalid bytes: reply`); then its `during` list: `invalid during` for its shape, points and
operations, then `racy schedule`); the `destroy` position (`destroy must be the last step`).
While running: `deliver needs a pending nng_recv`, after each step
`barrier not reached: <point>`; after running: `host replies exhausted: <call>`.
The controls in `port/oracle/fixtures/kinng-controls.jsonl` are replayed on both programs by
`port/oracle/test_kinng_inputs.py`, each followed by a successful request.

## Corpus

`generate_cases.py` writes the fixed-seed public cases (`--check` verifies them): URLs that are
empty, KiCad's Unix and Windows API endpoints, with embedded and leading NULs, non-UTF-8, every
byte value, either side of the 15-byte short-string boundary and 4096 bytes; callback set,
replace, clear, re-set, repeated and binary invocations, stable `SocketPath` references, a `-0`
tag, 64 steps; and splitmix64 requests. For the source unit: every `listenThread` failure branch
(each nng call failing with a range of codes, including INT32_MIN/MAX), ignored results,
timeouts (with and without a buffer, which is not freed), request/reply cycles, replies from
the callback, stale and overwritten replies, empty, binary and 4096-byte messages and replies,
null buffers and sizes below the data length, send and receive failures, `Stop`/destroy in every
listener state (including a message arriving during `Stop`), restarts, `Start` while running,
URLs with NULs and 120 splitmix64 schedules; receive sizes beyond 32 bits up to `SIZE_MAX` on
error and timeout results; and barrier schedules: `Reply` before, during and after the callback
and its own reply, after the receive, during `nng_send` and after the unlock, several in order,
`Stop` at every point (with replies before and after it, then restarts), and 60 splitmix64
barrier schedules; and callbacks that clear or replace themselves (`self-set-*`), with and
without their own reply, in chains, across `Stop`/`Start`, during `Stop`'s and the destructor's
join, and at every barrier point. No case defers.
