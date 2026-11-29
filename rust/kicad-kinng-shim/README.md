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

## Operations (`libs.kinng.src.application.ui.p001`)

`{"op":"scenario","url":B,"host":H,"steps":[S...]}` constructs `KINNG_REQUEST_SERVER( url )` and
runs the steps on it. The C++ listener is the genuine `std::thread` that `Start` creates; the
Rust listener is the resumable state the shim runs. After every step the listener runs until it
blocks again (C++: the adapter waits for it), which fixes what each step records:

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
- `{"do":"set_callback","callback":null|{"tag":T}|{"tag":T,"reply":B}}`: an empty function or
  a target that records the message it receives and, with `reply`, calls `Reply` from the
  listener.
- `{"do":"stop","recv":[R...]}` and `{"do":"destroy","recv":[R...]}`: `Stop()` or
  `~KINNG_REQUEST_SERVER`; any `nng_recv` the listener makes once `m_shutdown` is set takes the
  next `R` (C++: the gate releases only after it sees `m_shutdown`). `unused_recv` counts the rest.

`R` is `{"ret":int32,"data":B|null,"size":0..4294967295}`: the return value, the buffer
`nng_recv` writes (`null` leaves KiCad's `nullptr`) and the size. A successful result whose
buffer has fewer than `size` bytes is undefined in C++ (`assign` reads past it) and refused
(`undefined nng_recv reply`).

Each step reply has `do`, the step's own fields, `events` (every nng call with its arguments,
`wxLogTrace` mask and message, and callback invocation with the message, in order) and
`listener`. The result adds `unused_host`, the count of each script list left over. Buffers are
numbered in allocation order; `nng_free` reports the number (`null` for a null buffer) and size.

What is compared is therefore KiCad's own logic under that schedule: every call, argument,
return-value branch, trace text, state change and the order of all of them. The interleavings
this schedule excludes (for example `Stop` racing the loop's `m_shutdown` test, or timing of the
500 ms receive timeout) are not deterministic in C++ and are not compared.

## Refusals

Header validation order: `op` (missing, non-string or unknown: `unknown op`); exact keys
(`unexpected or missing field`); `url` (`invalid bytes: url`); `steps` (`invalid steps`); then
every step in order before any runs (`invalid step`, `invalid tag`, `invalid bytes: invoke`).

Scenario validation order: `op`; exact keys; `url`; `host` (exact keys, then `open`,
`listener_create`, `socket_set_ms`, `listener_start`, `send`, `close`: `invalid host`);
`steps` (`invalid steps`); every step in order (`invalid step`; `invalid recv`,
`undefined nng_recv reply`, `invalid bytes: data`, `invalid callback`, `invalid tag`,
`invalid bytes: reply`); the `destroy` position (`destroy must be the last step`). While
running: `deliver needs a pending nng_recv`; after running: `host replies exhausted: <call>`.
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
URLs with NULs and 120 splitmix64 schedules. No case defers.
