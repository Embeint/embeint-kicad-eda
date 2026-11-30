# kinng.h: audit, constructor co-port and the typed nng host

Unit: `libs.kinng.include.application.pure.p001`, `libs/kinng/include/kinng.h` (73 lines) at
KiCad pin `4cf939778df04d2b747bb2c4714fc5014a7565c7` (byte identical to the fork's tree).

## What the header defines

| Definition | Rust (`kicad_kinng::server`) |
| --- | --- |
| `class KINNG_REQUEST_SERVER` and its members, in order | `KinngRequestServer<H, C, S>` fields |
| `bool m_hasReply = false` (default member initializer) | `ReplySlot::has_reply` in the `S: ServerSync` control state, false initially |
| `std::atomic<bool> m_shutdown` (C++20: value-initialized, false) | `ServerSync::load_shutdown`, false initially |
| inline `SetCallback( std::function<void(std::string*)> aFunc ) { m_callback = aFunc; }` | `set_callback(Option<C>)` (`None` is an empty function) |
| inline `const std::string& SocketPath() const { return m_socketUrl; }` | `socket_path() -> &[u8]` |
| `m_callback`'s type `std::function<void(std::string*)>` | `RequestCallback` trait |

The other declarations (constructor, destructor, `Start`, `Stop`, `Running`, `Reply`,
`listenThread`) have their bodies in `kinng.cpp` (`libs.kinng.src.application.ui.p001`). The
constructor is co-ported here as the minimum needed for an object to exist:
`KINNG_REQUEST_SERVER( aSocketUrl ) : m_socketUrl( aSocketUrl ), m_callback() {}` is
`KinngRequestServer::new`; the source unit adopts it unchanged. No other body is ported here,
and no header body calls another unit, so there are no `UNPORTED` tags and no deferrals.

Mapping notes, each a deliberate shape rather than a behaviour change:

- `m_socketUrl` is bytes (`Vec<u8>`), not text: `std::string` holds any bytes, including NULs,
  and `SocketPath()` returns them all (cases cover embedded and leading NULs, non-UTF-8, every
  byte value).
- `m_callback` holds the target by value; `SetCallback`'s by-value parameter and its copy into
  `m_callback` are a move here. That is exact for targets whose copy and destruction have no
  effect (the compared domain) and a recorded coverage gap otherwise
  (see "Coverage gap" below).
- A C++ callback may reach the server through its captures and call `Reply`. The Rust callback
  captures a handle to the server's control state and calls `server::reply` on it.
- `m_thread` is `Option<ListenThread>` (`Some` while joinable). Portable code starts no thread;
  the listener is a resumable state the host runs (the source unit's design).
- Amended by the source unit's review fix: `m_shutdown`, `m_mutex` with the members it guards
  (`m_pendingReply`, `m_hasReply`) and `m_replyReady` are one host-provided handle,
  `S: ServerSync`, which `new` takes, so `Reply` and `Stop` reach them while the listener runs.
  This unit's corpus and golden are unchanged by it.

## The nng host (`kicad_kinng::nng`)

The struct owns its nng library as `H: NngHost`, one method per nng function `kinng.cpp` calls
(`nng_rep0_open`, `nng_listener_create`, `nng_socket_set_ms`, `nng_listener_start`, `nng_recv`,
`nng_free`, `nng_send`, `nng_close`), plus `LogTrace` for `wxLogTrace`. Shapes follow the C API
(`nng_errno` statuses, value-type socket/listener handles, the `nng_recv` out-parameters) so a
native REP0 listener over the IPC transport can implement it with the framing `embeint-ipc`'s
`nng` module already speaks for REQ0. No nng binding crate is a dependency; the shipped host
will be native Rust. The constants KiCad compiles against (`NNG_ETIMEDOUT = 5`,
`NNG_FLAG_ALLOC = 1`, `NNG_OPT_RECVTIMEO = "recv-timeout"`) are recorded from `nng/nng.h`.
The header unit makes no nng call; the source unit exercises the host.

## Oracle

`port/oracle/reference/kinng_recorded.cpp` compiles the pinned `kinng.cpp` by inclusion,
unchanged, against the system nng headers (libnng-dev), with the eight nng declarations and
`wxLogTrace` renamed to recorders (in this unit every recorder aborts: no listener is started).
Nothing of libnng is linked (the live workflow checks `nm -u` and `ldd`). Private members are
read through explicit-instantiation member access, as `resistors_access.cpp` does.
`shims/kinng_include_p001.cpp` constructs servers with the genuine constructor and observes
`SetCallback` by calling the stored `m_callback` directly.

CMake builds the adapter only when the nng headers are found; without them the oracle omits
the kinng units and nothing else changes. The unit's live workflow installs libnng-dev and fails
unless the adapter, the pinned `kinng.cpp` and no nng symbol are present. The rust-port gate
compares every unit's corpus, so its oracle apt line gains libnng-dev. The reference
environment's candidate-3 image had no nng headers, so its all-corpus difftest
([run 46324151602](https://github.com/Embeint/embeint-kicad-eda/actions/runs/46324151602),
`candidate-probe`) built the oracle without the adapter (`kinng adapter omitted`) and failed this
unit with oracle errors (`unit has no registered shim`), which ended the run before later units. candidate-4 (`port/reference-env/README.md`) adds libnng-dev `1.7.2-1build2` to the
lock, so the reference-image difftest builds the adapter and compares both kinng units; a
candidate-4 run is pending, and the candidate remains unqualified.

## Evidence (local; the hosted live run is pending)

Own WSL tree, oracle exported from the committed overlay `1def4f53cf` (clean), extracted Ubuntu
g++-13 13.3.0 with the hosted `GLIBC_TUNABLES`; local wx 3.2.9, glibc 2.43 and libnng-dev
1.11-3, not the hosted 3.2.4 / 2.39 / noble package (results contain no floating point and no
wx formatting). Oracle sha256 `36f2c824f83934b647939a6c1aad0a10e58f64f101edb9566cd6679788aba2dd`.

- `kicad-difftest compare`: 106 cases, 106 compared exactly, 0 deferred, 0 failures. Reply
  streams are equal as JSON (oracle sha256 `a1c1f311…a6`, Rust `4bc1f792…e3`; key order
  differs, which the comparison ignores). A golden blessed from that run was withdrawn with its
  evidence when the unit became partial (see below); the live workflow compares every case with
  `kicad-difftest compare --partial`.
- 34 malformed-request controls refused identically by both programs, each followed by a
  successful request (`test_kinng_inputs.py`, also a ctest).
- Import-free wasm32 replay equals the native C++ replies on every case.

## Coverage gap: SetCallback's copy of its target (the unit is partial)

The review of PR #123 at `656f86a4e0` (P2, for this unit) showed that the earlier claim here,
that copy counts of a user's callable cannot be observed through KiCad's code, was wrong.
`SetCallback( std::function<void(std::string*)> aFunc ) { m_callback = aFunc; }` takes the
function by value and assigns from the named parameter, so it copies the target into
`m_callback`, and the parameter's target is destroyed when the call ends. The public interface
admits any copyable target, and a copy constructor or destructor that calls the thread-safe
public `Reply` on the live server is a defined input whose effect reaches `m_pendingReply`,
which the listener sends. The Rust port moves `Option<C>` into storage: it copies nothing and
destroys no temporary.

The reviewer's schedule, all on the listener thread: an initially installed plain-function-
pointer callback replies B, then installs a new copyable target whose destructor replies D. A
global guard lets the destructor reply only while that installation runs and is cleared
afterwards; the new target is never invoked, no `SetCallback` comes from another thread, and no
destroyed state is used (replacing the running plain function pointer destroys nothing it uses).

```cpp
struct COPYABLE {
    ~COPYABLE() { if( armed ) { armed = false; server->Reply( "D" ); } }
    void operator()( std::string* ) const {}
};

void replyThenInstall( std::string* ) {   // the installed callback
    server->Reply( "B" );
    std::function<void( std::string* )> replacement{ COPYABLE{} };
    armed = true;
    server->SetCallback( replacement );
    armed = false;
}
```

C++ destroys the parameter's copy at the call boundary, so the writes to `m_pendingReply` are
**B, then D**, and the listener sends **D**. In Rust the replacement is moved into the field
with no copy or drop, so the only write is **B**, and the listener sends **B**. Both end with
the replacement installed; the sent byte differs. A copy constructor with an effect differs the
same way.

The constructor (`kinng.cpp:34`) initializes an empty `m_callback` and copies no callable, so
the gap is `SetCallback`'s value/copy contract, owned here; that the source unit's `Reply` and
listener make the consequence visible does not move it out of this unit.

Rust's move-only callback storage stays. The compared domain is the targets whose copy and
destruction have no observable effect: plain function pointers, and the corpus's tagged
targets (lambdas capturing an `int` tag and a reference to the adapter's log, trivially copied
and destroyed). There `SetCallback` is compared exactly, and every one of the 106 cases is
compared.

The gap is recorded, not blessed, and no corpus case or golden contains it:

- `rust/kicad-kinng/tests/set_callback.rs`,
  `set_callback_moves_its_target_and_keeps_the_earlier_reply`, asserts that Rust currently
  keeps B, so changing that is deliberate. Stacked on the source unit, it runs the schedule as
  the C++ test does: the installed target replies B with the source unit's `reply` and installs
  the replacement through its `CallbackControl`, called through the probe; `m_pendingReply`
  stays B. (Without the source unit there is no `Reply` and no `CallbackControl`, so #122's
  version of the test records the writes in a log and installs the replacement after the B
  callback returns.)
- `port/oracle/test_kinng_setcallback_copy.cpp` (ctest `oracle-kinng-setcallback-copy`, built
  with `kicad-oracle`) runs the schedule against the unchanged pinned kinng.h (with the pinned
  kinng.cpp's `Reply` through the recording unit), calling the callback through the adapters'
  probe in place of the listener, and asserts that C++ leaves D.

This unit's golden and its baseline evidence were withdrawn with the status change: both were
added on this branch and never reached a base. `rust-kinng-live.yml` compares every case live
with `kicad-difftest compare --partial`.
