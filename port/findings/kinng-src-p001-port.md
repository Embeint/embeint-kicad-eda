# kinng.cpp: the listener as a resumable state, the deterministic schedule and the nng host

Unit: `libs.kinng.src.application.ui.p001`, `libs/kinng/src/kinng.cpp` (183 lines) at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7` (byte identical to the fork's tree). Stacked on the
`kinng.h` port (`libs.kinng.include.application.pure.p001`), whose class it implements.

## Bodies

| C++ | Rust (`kicad_kinng::server::KinngRequestServer`) |
| --- | --- |
| `KINNG_REQUEST_SERVER( const std::string& )` | `new` (the header unit's co-port, adopted unchanged) |
| `~KINNG_REQUEST_SERVER() { Stop(); }` | `Drop` |
| `Running()` (`m_thread.joinable()`) | `running` |
| `Start()` | `start` |
| `Stop()` | `stop` |
| `Reply()` | `reply` / `ReplySlot::reply` |
| `listenThread()` | `run_listener` (the program points of the body as `ListenAt`) |
| `TraceNng` (`"KINNG"`) | `TRACE_NNG` |

Every branch of `listenThread` is ported in order: the `starting` trace; `nng_rep0_open` failure
(trace, return, no close); `nng_listener_create` with `m_socketUrl.c_str()` (the bytes before the
first NUL) and its failure (trace, close, return); `nng_socket_set_ms( RECVTIMEO, 500 )` with its
result ignored; `nng_listener_start( listener, 0 )` and its failure; the `listener has started`
trace; the loop's `m_shutdown` test; `nng_recv( NNG_FLAG_ALLOC )` with `NNG_ETIMEDOUT` looping
(a buffer it returns is not freed), any other error freeing a non-null buffer, tracing
`... from nngc_recv!` (KiCad's spelling) and breaking, and success assigning `sz` bytes to
`m_sharedMessage`, freeing the buffer (also when null), calling the callback if set and waiting
for `m_shutdown || m_hasReply`; shutdown winning over a pending reply; `nng_send` of the pending
reply with its failure traced, then the reply cleared; and the `shutting down` trace and
`nng_close` after the loop. The trace texts are KiCad's `wxString::Format( "... %d ..." )`
formatting of the `int` return value. `Start` leaves a joinable thread alone (also one whose
listener has returned) and otherwise resets `m_shutdown`, the pending reply and `m_hasReply`;
`Stop` sets `m_shutdown`, then joins.

## Threads in portable code

Portable crates start no thread. The C++ `std::thread` is modelled as a resumable state: `Start`
creates it, and `run_listener` runs the body from where it is to the next point where the C++
thread blocks (`Park::Recv`: about to block in `nng_recv`; `Park::Reply`: waiting on
`m_replyReady`; `Park::Exited`). `Stop` runs it to its exit, as `join` waits for the thread; at
most one more `nng_recv` happens after `m_shutdown` is set, because the loop and the wait both
test it. `m_mutex` and `m_replyReady` have no state of their own: their role is the host's
serialization of calls and the resumption of the listener. A C++ callback can call `Reply`
through its captures; the Rust callback receives `&mut ReplySlot` for that.

## What is compared, exactly

The C++ listener is a real thread, so the adapter fixes a schedule and both programs follow it:
after every step, the listener runs until it blocks again. The C++ driver
(`port/oracle/reference/kinng_recorded.cpp`) detects each blocking point without changing KiCad's
code: a gate in the `nng_recv` recorder holds the thread until the scenario answers it (during
`Stop`, only after it has seen `m_shutdown` set); the `m_replyReady` wait is seen in glibc's
condition-variable waiter count (`__wrefs`), after which taking `m_mutex` orders everything the
listener did before; the thread's end is a thread-local destructor. Under this schedule every
nng call and argument, return-value branch, trace text, callback invocation, step result and the
order of all of them is compared exactly. Interleavings the schedule excludes (`Stop` racing the
loop's `m_shutdown` test, the real 500 ms timeout, a reply arriving while the listener runs) are
not deterministic in C++ and are not compared. Nothing in a reply depends on timing.

Refused inputs are only those whose C++ evaluation is not defined: a successful `nng_recv`
result whose buffer has fewer than `size` bytes (`assign` reads past it, including a null buffer
with a nonzero size). Steps with no C++ meaning (`deliver` when nothing is in `nng_recv`) and
scripts too short for the calls the listener makes are refused as malformed scenarios.
`SetCallback` while the listener is about to test `m_callback` would be a data race; the
schedule never allows it (the listener is always blocked when a step runs).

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
embeint-ipc's nng module, wire-tested against pynng and real nng**.

## Deferral wiring

`git grep -n "libs.kinng"` finds no accepted `Unported` naming either kinng unit (only the
`depends_on` entries of `common.api.application.ui.p004`), so no caller is rewired and there are
no before/after counts. The header unit's constructor co-port is adopted here; its corpus is
unchanged and still matches its golden.
