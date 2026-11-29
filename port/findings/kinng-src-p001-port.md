# kinng.cpp: the listener, its shared control state, barrier schedules and the nng host

Unit: `libs.kinng.src.application.ui.p001`, `libs/kinng/src/kinng.cpp` (183 lines) at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7` (byte identical to the fork's tree). Stacked on the
`kinng.h` port (`libs.kinng.include.application.pure.p001`), whose class it implements.

## Bodies

| C++ | Rust (`kicad_kinng::server`) |
| --- | --- |
| `KINNG_REQUEST_SERVER( const std::string& )` | `KinngRequestServer::new` (the header unit's co-port, adopted; takes the control state) |
| `~KINNG_REQUEST_SERVER() { Stop(); }` | `Drop` |
| `Running()` (`m_thread.joinable()`) | `running` |
| `Start()` | `start` |
| `Stop()` | `stop` = `request_shutdown` (the locked store and notify) + `join` (`m_thread.join()`) |
| `Reply()` | `reply( &sync, data )` (also `KinngRequestServer::reply`) |
| `listenThread()` | `run_listener` (the program points of the body as `ListenAt`) |
| `TraceNng` (`"KINNG"`) | `TRACE_NNG` |

Every branch of `listenThread` is ported in order: the `starting` trace; `nng_rep0_open` failure
(trace, return, no close); `nng_listener_create` with `m_socketUrl.c_str()` (the bytes before the
first NUL) and its failure (trace, close, return); `nng_socket_set_ms( RECVTIMEO, 500 )` with its
result ignored; `nng_listener_start( listener, 0 )` and its failure; the `listener has started`
trace; the loop's `m_shutdown` test; `nng_recv( NNG_FLAG_ALLOC )` with `NNG_ETIMEDOUT` looping
(a buffer it returns is not freed), any other error freeing a non-null buffer, tracing
`... from nngc_recv!` (KiCad's spelling) and breaking, and success assigning `sz` bytes to
`m_sharedMessage`, freeing the buffer (also when null), calling the callback if set, locking
`m_mutex` and waiting for `m_shutdown || m_hasReply`; shutdown winning over a pending reply
(`break` unlocks); `nng_send` of the pending reply with the lock held and its failure traced,
then the reply cleared and the lock released; and the `shutting down` trace and `nng_close`
after the loop. The trace texts are KiCad's `wxString::Format( "... %d ..." )` formatting of the
`int` return value. `Start` leaves a joinable thread alone (also one whose listener has returned)
and otherwise resets `m_shutdown`, the pending reply and `m_hasReply`; `Stop` sets `m_shutdown`
under the lock, notifies, then joins.

## Threads and the shared control state (review fix)

The first version ran the listener through `run_listener(&mut self)`, so the whole server was
exclusively borrowed across `nng_recv`, the callback, the predicate and `nng_send`: another
thread's `Reply` or `Stop` could not run where C++ allows it, and a callback waiting for an
external `Reply` deadlocked. C++ protects only the control state: `m_shutdown` is atomic, and
`m_mutex` guards `m_pendingReply`/`m_hasReply` and is held by the listener only from its lock
after the callback to the end of the loop body.

That state is now `kicad_kinng::server::ServerSync`, a host-provided handle with C++'s
primitives: `load_shutdown`/`store_shutdown` (the atomic), `lock` (`m_mutex`; its guard derefs to
`ReplySlot`, the members it guards), and `wait`/`notify_all` (`m_replyReady`). `reply()` and
`request_shutdown()` take only the handle, so any thread holding a clone calls them while the
listener runs. The listener keeps its guard from the lock through `nng_send` and the clear, as
C++ keeps `m_mutex`; the `break` on shutdown drops it before the trace, as the `unique_lock`
destructor does. `Start` takes the lock for its two reply writes, which C++ makes without it;
any concurrent `Reply` would be a C++ data race, so this is not observable.

Portable code still starts no thread. A native host moves the server to its own thread, runs
`run_listener` there (its `recv` and `wait` block), and gives other threads the handle for
`Reply` and `Stop` (`request_shutdown`, then join that thread and call `join`).
`rust/kicad-kinng/tests/threads.rs` does this with `std::sync`, including the reviewed
interleavings: a callback that replies A and is held while the test thread replies B sends B;
a callback that waits for the test thread's `Reply` completes; `Stop` while the callback runs
wins over its reply. A single-threaded host (the shim, wasm) has `wait` return `None`: the
listener parks with the mutex released and relocks on its next run, as a woken waiter does.

KiCad's own use (`common/api/api_server.cpp`) is exactly this shape: the callback replies
`AS_NOT_READY` itself or posts an event, and the main thread replies later while the listener
waits. The main thread reads the request through the pointer the callback passed; the listener
does not touch `m_sharedMessage` again until its next receive's `assign`, so a native host that
copies the message out of the callback is indistinguishable.

## `SetCallback` from the running callback (re-check fix)

The previous revision called `SetCallback` from inside the callback undefined. That was too
broad (re-check of `1eed0c8e6e`): a target that is a plain function pointer, reaching the server
through a global, may clear or replace `m_callback` and then reply. `std::function`'s call has
already loaded the pointer, the assignment destroys nothing the executing function uses, and it
happens on the listener thread, the only reader of `m_callback`. The reviewer ran
`server->SetCallback( {} ); server->Reply( "ok" ); return;` through the unchanged pinned body
under ASan/UBSan: the first request runs the callback once and sends `ok`, the second runs none
and waits, an external `Reply` sends `second`, and `Stop` completes.

The listener reads the field at `if( m_callback ) m_callback( &m_sharedMessage );` (kinng.cpp
line 158), once per received request, after `nng_free` and before taking `m_mutex`: an empty
function is skipped, and whatever the field holds then is what is called. So a replacement takes
effect for the next request (also across `Stop` and `Start`, which leave `m_callback` alone), the
running call completes, and a cleared callback leaves the listener waiting for an external
`Reply`.

Rust cannot let the running target reach `set_callback`, which needs the exclusive borrow the
listener holds while it calls the target. `RequestCallback::call` now receives a
`CallbackControl`, whose `set_callback( Option<C> )` is that call. The listener (and the
`invoke_callback` probe) apply it as soon as the target returns, before anything else can read
the field, so every read of `m_callback` sees the C++ value; the last request in one call wins,
as successive assignments do. The control is a plain value: `no_std`, no thread, and the same
for a native REP0 host running the server on its own thread (`tests/threads.rs`:
`a_callback_replaces_and_then_clears_itself_from_the_listener_thread`, with a real listener
thread and `std::sync`, replaces A by B, B clears itself, and the third request is answered by
the test thread's `Reply`).

Both adapters' callback targets take an optional `set_callback` (`null` clears, a nested target
replaces; up to four targets in a chain), made right after the target records the message and
before its own `Reply` (the order is not observable: `SetCallback` touches no state `Reply`,
`Stop` or a barrier reads). The C++ adapter stores every target as a plain function pointer from
a fixed template table (`scriptedTarget<I>`), with the target table and driver as globals that
outlive the call, so clearing or replacing `m_callback` destroys nothing the running target uses;
a target running during `~KINNG_REQUEST_SERVER`'s join reaches the server through the pointer the
listener runs in (`DRIVER::SetCallbackFromListener`). Cases `self-set-*` (30) compare: clear then
reply; replace then reply; replace or clear without a reply (an external `Reply` answers);
replacement by itself and by a target that replaces itself again; a four-target chain ending in a
clear; `Stop` with no further request, in `nng_recv` and in the wait; persistence across `Stop`
and `Start`; the driver's `SetCallback` after a self-clear and while waiting; the callback run for
the request received during `Stop`'s and the destructor's join; timeouts, receive and send errors
around it; and each barrier point (`recv`, `callback`, `callback_end`, `send`, `unlocked`) with
`Reply` or `Stop`. Twelve controls refuse malformed or overlong chains.

## What is compared, exactly

The C++ listener is a real thread, so the adapter fixes the schedule and both programs follow
it: after every step the listener runs until it blocks again, and a step's barriers hold it at
named points on the way while other threads call `Reply` or `Stop`. The C++ driver
(`port/oracle/reference/kinng_recorded.cpp`) does this without changing KiCad's code:

- blocking points: a gate in the `nng_recv` recorder holds the thread until the scenario answers
  it (during `Stop`, only after it has seen `m_shutdown` set); the `m_replyReady` wait is seen in
  glibc's condition-variable waiter count (`__wrefs`), after which taking `m_mutex` orders
  everything the listener did before; the thread's end is a thread-local destructor;
- barriers: `started` (in the `listener has started` trace), `recv` (in `nng_recv` once it has
  its result), `callback` and `callback_end` (in the callback before and after its own `Reply`),
  `send` (in `nng_send`, `m_mutex` held) and `unlocked` (just after the listener loop's own unlock
  of `m_mutex`, before its next `m_shutdown` test). `unlocked` is the recording unit's
  `pthread_mutex_unlock`, which forwards every call to glibc's `__pthread_mutex_unlock` (the same
  function) and holds only an unlock of the scenario's `m_mutex` on the listener thread outside
  the callback's `Reply`; the wait's internal release is not a public unlock and is not held;
- operations: a `Reply` runs on the driver thread, or at `send` on a helper the driver sees
  blocked on `m_mutex` (glibc's lock word) before releasing the listener, which completes after
  the listener's clear and unlock and before any `unlocked` operation; a `Stop` runs on a helper
  thread, the driver waits for its `m_shutdown` store, and the helper's join returns when the
  listener exits, within the step.

The Rust adapter runs the same operations against the shared control state from the host call,
callback or guard release at each point; a `Reply` at `send` is queued until the listener's
guard drops, as the blocked thread proceeds once the mutex is unlocked.

Under these schedules every nng call and argument, return-value branch, trace text, callback
invocation, step result and the order of all of them is compared exactly. Defined interleavings
covered (cases `barrier-*`): `Reply` after the receive, inside the callback before and after its
own `Reply` (the last write wins: the reviewed callback-`A`/external-`B` schedule sends `B`),
before the lock, during the wait (a `reply` step), while the listener holds the lock in
`nng_send` (it becomes the next request's reply) and after the unlock; several replies in
order; `Stop` at `started`, `recv` (message, timeout, error), `callback`, `callback_end` and
`unlocked`, at the wait (a `stop` step) and at the next `nng_recv` (a `stop` step), with replies
before and after it, and restarts afterwards; and 60 fixed-seed barrier schedules.

### Not compared, and why

- **Which outcome a genuine race picks.** A `Stop` blocked on `m_mutex` during `nng_send`
  stores `m_shutdown` after the listener unlocks, unordered with the listener's unlocked
  loop-head test; two `Reply`s blocked there race for the mutex. The adapters refuse these
  schedules (`racy schedule`), and every outcome is compared on its own: `Stop` at `unlocked`
  (seen at the loop head) or at the next `nng_recv`, and the replies at `unlocked` in either
  order.
- **C++ data races (undefined behaviour).** `SetCallback` from another thread while the listener
  tests or calls `m_callback`; `Reply` concurrent with `Start`'s unlocked writes; two concurrent `Stop`s (both
  join); destroying the server while another thread calls it. Steps never overlap the listener
  except through barriers, which offer only `Reply` and one `Stop` per step.
- **Real time.** The 500 ms receive timeout and blocking are nng's behaviour (the host's); the
  `NNG_ETIMEDOUT` branch is compared.
- **Calls from the callback into the server other than `Reply` and `SetCallback`.** `Stop` there
  joins its own thread, which throws out of the thread function (`std::terminate`, which the
  oracle protocol cannot report); `Running`, `SocketPath` and `Start` return fixed values while
  the listener runs (true, the URL, true with no effect), which a Rust callback obtains by
  capturing them. A Rust callback reaches the control state (`reply`, `request_shutdown`) and its
  own `SetCallback` (`CallbackControl`); KiCad's callback calls only `Reply`.
- **A target that `SetCallback` destroys while it still uses it.** A lambda (or other functor)
  that replaces or clears `m_callback` destroys its own captures; using them afterwards is
  undefined. Only that use is excluded; the defined self-clear and self-replace are compared
  above.
- **A target with an observable destructor that replaces or clears itself.** Not an exclusion:
  a recorded coverage gap, for which the unit is `partial` (next section).
- **Interleavings equivalent to compared ones.** A `Reply` or `Stop` at another point before the
  first `m_shutdown` test is the `started` schedule (no shared state is touched in between); a
  `Reply` during a `stop`/`destroy` step changes only reply state nothing reads afterwards
  (`Start` clears it); a `Reply` racing the listener's lock is atomic under the mutex, so it is
  the `callback_end`, `send` or wait schedule; a spurious wakeup re-tests the predicate; `Running` and
  `SocketPath` from another thread read members the listener never writes.

Refused inputs are only those whose C++ evaluation is not defined: a successful `nng_recv`
result whose buffer has fewer than `size` bytes (`assign` reads past it, including a null buffer
with a nonzero size). `size` is the reference's 64-bit `size_t`, carried losslessly on every
target (`kicad_kinng::nng::NngSize`): an error or timeout result with any size, including
`2^32` and `SIZE_MAX`, is a compared case (the review's `{ret:2,data:null,size:4294967296}`
control is now `recv-fails-size-null-2pow32`). Steps with no C++ meaning (`deliver` when nothing
is in `nng_recv`, a barrier the listener does not reach), racy schedules and scripts too short
for the calls the listener makes are refused as malformed scenarios.

## Coverage gap: when a self-replaced target is destroyed (the unit is partial)

The confirmation of `2ed585aacc` (P2) showed that the point at which a replaced target is
destroyed is observable through this unit, and the earlier claim that kinng.cpp never observes
it was wrong. `SetCallback` accepts any copyable `std::function<void( std::string* )>` target,
and a functor whose destructor calls the thread-safe public `Reply` on the still-live server is a
defined input. The reviewer's target (`armed` is a global, false while the target is installed
and copied):

```cpp
struct Target {
    ~Target() { if( armed ) { armed = false; server->Reply( "D" ); } }
    void operator()( std::string* ) const {
        armed = true;
        server->SetCallback( {} );
        server->Reply( "B" ); // only globals from here on
    }
};
```

C++ destroys the stored target inside `SetCallback`'s assignment, so the writes to
`m_pendingReply` are **D, then B**, and `listenThread` sends **B**. The Rust equivalent copies its
`ServerSync` handle, calls `control.set_callback( None )` and replies B; `call_callback` applies
the clear and drops the old target only after `call` returns, so the writes are **B, then D**,
and the listener sends **D**. Both end with an empty callback; the sent byte differs.

Safe Rust cannot destroy a closure while it is executing, so the generic deferred drop stays.
The compared domain is the pinned plain function-pointer targets (`scriptedTarget<I>`), whose
destruction has no effect; there the deferred drop is exact, and every corpus case is compared.
Outside it, a target whose destructor has an observable effect and which replaces or clears
itself differs as above: C++ runs the destructor during the assignment, Rust when the call
returns. A Rust target that must release state at the `SetCallback` point can release it itself
before calling `set_callback`; that is an adaptation a caller makes, not equivalence.

The gap is recorded, not blessed, and no corpus case or golden contains it:

- `rust/kicad-kinng/tests/threads.rs`,
  `a_self_clearing_target_with_a_replying_drop_sends_its_drop_reply`, asserts that Rust currently
  sends D, so changing that order is deliberate;
- `port/oracle/test_kinng_destructor_order.cpp` (ctest `oracle-kinng-destructor-order`, built
  with `kicad-oracle`) runs the reviewer's target against the unchanged pinned kinng.cpp through
  the recording driver and asserts that C++ sends B.

Partial units carry no golden, so this unit's golden and its three evidence artifacts were
withdrawn with the status change (they were added on this branch and never reached a base);
`rust-kinng-live.yml` compares every case live with `kicad-difftest compare --partial`. The
header unit is partial too, for its own coverage gap (SetCallback's copy of its target, in
`kinng-include-p001-port.md`), and is compared the same way.

## The nng host and the production follow-up

Every nng call goes through `kicad_kinng::nng::NngHost` (see the header unit's finding for the
shapes). The oracle records the calls instead of opening sockets (the nng declarations from the
system libnng-dev headers are renamed to recorders; libnng is not linked). What nng itself does
is a host reply the cases script.

The shipped host is native Rust, not the C library and not an nng binding crate: a REP0 listener
over the IPC transport (Unix socket / Windows named pipe) beside `embeint-ipc`'s `nng` module,
reusing its framing, wire-tested against pynng and real nng. It needs sockets and threads, so it
is out of this portable unit's scope and is a typed deferral:
`kicad_kinng::production::NativeRep0Host` (uninhabited) whose `open` returns
`Unported { upstream: "nng_rep0_open", unit: "libs.kinng.src.application.ui.p001" }` with an
`UNPORTED` tag. No case uses it; a unit test covers it. Follow-up: **native REP0 listener beside
embeint-ipc's nng module, wire-tested against pynng and real nng**, running this server on its
own thread with a `std::sync` `ServerSync` (the shape `tests/threads.rs` exercises).

## Deferral wiring

`git grep -n "libs.kinng"` finds no accepted `Unported` naming either kinng unit (only the
`depends_on` entries of `common.api.application.ui.p004`), so no caller is rewired and there are
no before/after counts. The header unit's constructor co-port is adopted here; its corpus is
unchanged and is still compared exactly (106 cases).
