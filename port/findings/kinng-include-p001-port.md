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
- `m_callback` holds the target by value; `SetCallback`'s copy of the `std::function` is a move
  here. Copy counts of a user's callable are not observable through KiCad's code and are not
  compared.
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

libnng-dev is not in the locked reference image. CMake builds the adapter only when the nng
headers are found; without them the oracle omits the kinng units and nothing else changes. The
unit's live workflow installs libnng-dev and fails unless the adapter, the pinned `kinng.cpp`
and no nng symbol are present. The rust-port gate compares every unit's corpus, so its oracle
apt line gains libnng-dev. Known gap: a reference-image difftest (`rust-port-reference-env`
with `with_difftest`) lacks the kinng units until libnng-dev joins a future lock.

## Evidence (local; the hosted live run is pending)

Own WSL tree, oracle exported from the committed overlay `1def4f53cf` (clean), extracted Ubuntu
g++-13 13.3.0 with the hosted `GLIBC_TUNABLES`; local wx 3.2.9, glibc 2.43 and libnng-dev
1.11-3, not the hosted 3.2.4 / 2.39 / noble package (results contain no floating point and no
wx formatting). Oracle sha256 `36f2c824f83934b647939a6c1aad0a10e58f64f101edb9566cd6679788aba2dd`.

- `kicad-difftest compare`: 106 cases, 106 compared exactly, 0 deferred, 0 failures; the
  blessed golden then `check`s as matched. Reply streams are equal as JSON (oracle sha256
  `a1c1f311…a6`, Rust `4bc1f792…e3`; key order differs, which the comparison ignores).
- 34 malformed-request controls refused identically by both programs, each followed by a
  successful request (`test_kinng_inputs.py`, also a ctest).
- Import-free wasm32 replay equals the native C++ replies on every case.
