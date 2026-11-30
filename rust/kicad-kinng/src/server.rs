// SPDX-License-Identifier: GPL-3.0-or-later
//! `KINNG_REQUEST_SERVER` (`libs/kinng/include/kinng.h`, `libs/kinng/src/kinng.cpp`).
//!
//! The header ([`crate::HEADER_UNIT`]) declares the class, its members (with the
//! `m_hasReply = false` default member initializer) and two inline bodies, `SetCallback` and
//! `SocketPath`. The source ([`crate::SOURCE_UNIT`]) has the constructor (co-ported with the
//! header and adopted), the destructor, `Running`, `Start`, `Stop`, `Reply` and `listenThread`.
//!
//! # Threads and the shared control state
//!
//! The C++ `Start` runs `listenThread()` on a new `std::thread`. That thread blocks in
//! `nng_recv` and on `m_replyReady`, and runs the callback, while other threads call `Reply` and
//! `Stop` on the same object. `Reply` and `Stop` touch only the control state: `m_shutdown` (an
//! atomic) and, under `m_mutex`, `m_pendingReply` and `m_hasReply`, with `m_replyReady` to wake
//! the listener. The listener holds `m_mutex` only from its `std::unique_lock` after the callback
//! to the end of the loop body (the wait, the shutdown test, `nng_send` and the clear), so a
//! `Reply` or `Stop` may run while it receives, runs the callback, or waits.
//!
//! That control state is [`ServerSync`], a host-provided handle with C++'s primitives and
//! protocol: `load_shutdown`/`store_shutdown` are the atomic, `lock` is `m_mutex` (its guard
//! derefs to the members it protects, [`ReplySlot`]), and `wait`/`notify_all` are
//! `m_replyReady`. [`reply`] and [`request_shutdown`] are the bodies of `Reply` and of `Stop`'s
//! signalling half; they take only the handle, so any thread holding one can call them while
//! the listener runs, exactly where C++ allows it. The listener keeps the guard from its lock
//! through `nng_send` and the clear, as C++ keeps `m_mutex`.
//!
//! Portable code starts no thread. The listener is a resumable state: `Start` creates it (the
//! thread object, joinable from then on) and the host runs it with
//! [`KinngRequestServer::run_listener`], which executes `listenThread()`'s body until the point
//! where the C++ thread would block and reports that point ([`Park`]):
//!
//! - [`Park::Recv`]: the loop has tested `m_shutdown` and is about to block in `nng_recv`; the
//!   next run makes that call (a native host blocks in it).
//! - [`Park::Reply`]: the host's [`ServerSync::wait`] suspended the listener in the wait with
//!   `m_mutex` released (a single-threaded host); the next run re-locks and re-tests
//!   `m_shutdown || m_hasReply`, as a woken C++ waiter does. A host whose `wait` blocks never
//!   reports it.
//! - [`Park::Exited`]: `listenThread()` returned; the thread stays joinable until `Stop`.
//!
//! A native host moves the server to its own thread and runs it there; other threads keep a
//! clone of the [`ServerSync`] handle for `Reply` and `Stop` (`request_shutdown`, then wait for
//! that thread and call [`KinngRequestServer::join`]). A single-threaded host replays any
//! interleaving by calling `reply`/`request_shutdown` from the callback or from host calls at
//! the point it chooses.

use alloc::format;
use alloc::vec::Vec;
use core::ops::DerefMut;

use crate::nng::{LogTrace, NngHost, NNG_ETIMEDOUT, NNG_FLAG_ALLOC, NNG_OPT_RECVTIMEO};

/// `static const wxChar TraceNng[] = wxT( "KINNG" )`: the trace mask of every message.
pub const TRACE_NNG: &str = "KINNG";

/// The receive timeout `listenThread` sets, `nng_socket_set_ms( socket, NNG_OPT_RECVTIMEO, 500 )`.
pub const RECV_TIMEOUT_MS: i32 = 500;

/// `std::function<void( std::string* )> m_callback`: called on the listener with a pointer to
/// `m_sharedMessage`.
///
/// A C++ callback reaches the server through its captures (or a global) and may call `Reply`
/// (KiCad's own caller posts an event and replies later from the main thread instead). A Rust
/// callback does the same with a captured [`ServerSync`] handle and [`reply`].
///
/// It may also call `SetCallback` on the server that is running it, which the listener thread
/// may do without a race. `control` is that call ([`CallbackControl::set_callback`]); see
/// [`CallbackControl`] for when the replacement takes effect.
pub trait RequestCallback: Sized {
    fn call(&mut self, message: &mut Vec<u8>, control: &mut CallbackControl<Self>);
}

/// `SetCallback` called by the running callback on its own server, from the listener thread.
///
/// In C++ `m_callback = aFunc` replaces the stored target at once, while the old target is still
/// executing; that is defined when the target does not use state the assignment destroyed (a
/// plain function pointer, or a lambda that touches none of its captures afterwards). The
/// running invocation then completes, and the listener reads `m_callback` afresh at its next
/// `if( m_callback )`, so the replacement is what the next received request calls (an empty one
/// calls nothing). Nothing else reads `m_callback` in between: the listener is the only reader,
/// and a `SetCallback` from another thread while it runs is a data race.
///
/// A Rust target owns its state and cannot be destroyed while it runs, so the request is held
/// here and applied by the listener as soon as the target returns, before anything else reads
/// the field: the same field value at every read. The last request of one invocation wins, as
/// successive assignments do.
///
/// The replaced target is dropped then, not in the middle of its call. That is equivalent only
/// for targets whose destruction has no observable effect, such as a function pointer (the
/// compared domain). It is a recorded coverage gap otherwise: C++ runs the old target's
/// destructor inside the assignment, so a destructor that calls `Reply( "D" )`, followed by the
/// running call's `Reply( "B" )`, leaves B for the listener to send, while here B is written
/// first and the drop's D is sent (`tests/threads.rs`,
/// `a_self_clearing_target_with_a_replying_drop_sends_its_drop_reply`).
pub struct CallbackControl<C> {
    replacement: Option<Option<C>>,
}

impl<C> CallbackControl<C> {
    fn new() -> Self {
        Self { replacement: None }
    }

    /// `SetCallback( aFunc )`: `None` is an empty function, which clears the callback.
    pub fn set_callback(&mut self, func: Option<C>) {
        self.replacement = Some(func);
    }
}

/// `if( m_callback ) m_callback( aMessage );` on `callback`, applying any `SetCallback` the
/// target made on its own server once it returns. Returns whether a target was called.
fn call_callback<C: RequestCallback>(callback: &mut Option<C>, message: &mut Vec<u8>) -> bool {
    let mut control = CallbackControl::new();
    let called = match callback.as_mut() {
        Some(target) => {
            target.call(message, &mut control);
            true
        }
        None => false,
    };
    if let Some(replacement) = control.replacement {
        *callback = replacement;
    }
    called
}

/// The members `m_mutex` guards: `std::string m_pendingReply` and `bool m_hasReply = false`
/// ("an empty reply is valid, so emptiness cannot signal readiness").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReplySlot {
    pub pending_reply: Vec<u8>,
    pub has_reply: bool,
}

/// The server's control state and its synchronization: `std::atomic<bool> m_shutdown`,
/// `std::mutex m_mutex` with the [`ReplySlot`] it guards, and `std::condition_variable
/// m_replyReady`. Shared by the listener and every thread that calls `Reply` or `Stop`, so
/// the methods take `&self`.
pub trait ServerSync {
    /// A held `m_mutex`: dropping it unlocks.
    type Guard<'a>: DerefMut<Target = ReplySlot>
    where
        Self: 'a;

    /// `m_shutdown.load()` (sequentially consistent).
    fn load_shutdown(&self) -> bool;

    /// `m_shutdown.store( value )` (sequentially consistent).
    fn store_shutdown(&self, value: bool);

    /// Locks `m_mutex` (`std::lock_guard` / `std::unique_lock` construction), blocking while
    /// another thread holds it.
    fn lock(&self) -> Self::Guard<'_>;

    /// One `m_replyReady.wait( lock )`: atomically unlocks and blocks until notified (or a
    /// spurious wakeup), then relocks and returns the guard. A single-threaded host, which has
    /// no thread to notify it, returns `None` instead: the listener is suspended in the wait
    /// with the mutex released, and its next run relocks as a woken waiter does.
    fn wait<'a>(&'a self, guard: Self::Guard<'a>) -> Option<Self::Guard<'a>>;

    /// `m_replyReady.notify_all()`.
    fn notify_all(&self);
}

/// The body of `KINNG_REQUEST_SERVER::Reply( const std::string& aReply )`:
/// `std::lock_guard<std::mutex> lock( m_mutex ); m_pendingReply = aReply; m_hasReply = true;
/// m_replyReady.notify_all();` (the notify happens with the lock held).
pub fn reply<S: ServerSync + ?Sized>(sync: &S, data: &[u8]) {
    let mut guard = sync.lock();
    guard.pending_reply.clear();
    guard.pending_reply.extend_from_slice(data);
    guard.has_reply = true;
    sync.notify_all();
    drop(guard);
}

/// `Stop()`'s signalling half, after its joinability test: `{ std::lock_guard<std::mutex>
/// lock( m_mutex ); m_shutdown.store( true ); } m_replyReady.notify_all();` ("set under the
/// lock so the listener cannot test the flag and then miss this wakeup"). The join follows
/// ([`KinngRequestServer::join`]).
pub fn request_shutdown<S: ServerSync + ?Sized>(sync: &S) {
    {
        let _guard = sync.lock();
        sync.store_shutdown(true);
    }
    sync.notify_all();
}

/// Where the listener stopped: the point at which the C++ thread blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Park {
    /// About to block in `nng_recv`.
    Recv,
    /// Suspended in `m_replyReady.wait` with `m_mutex` released (single-threaded hosts only).
    Reply,
    /// `listenThread()` has returned.
    Exited,
}

/// Program points of `listenThread()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ListenAt<S> {
    /// Entry, before `nng_rep0_open`.
    Begin,
    /// The `while( !m_shutdown.load() )` test.
    LoopHead(S),
    /// The `nng_recv` call.
    Recv(S),
    /// `std::unique_lock<std::mutex> lock( m_mutex )` and the
    /// `m_replyReady.wait( lock, [&]() { return m_shutdown.load() || m_hasReply; } )`, also the
    /// relock of a suspended waiter.
    AwaitReply(S),
    /// Returned.
    Exited,
}

/// `std::thread m_thread` running `listenThread()`: where the listener is.
#[derive(Debug)]
pub struct ListenThread<S> {
    at: ListenAt<S>,
}

/// `KINNG_REQUEST_SERVER`. `H` is the nng library ([`NngHost`]) and the trace sink, `C` the
/// callback type and `S` the shared control state ([`ServerSync`]).
///
/// Members, in the header's order: `m_thread` (`thread`, `Some` while joinable), `m_shutdown`
/// (in `sync`), `m_socketUrl`, `m_callback` (`None` is an empty `std::function`),
/// `m_sharedMessage`, `m_pendingReply` and `m_hasReply` (in `sync`, under its lock), and
/// `m_replyReady` and `m_mutex` (`sync`).
pub struct KinngRequestServer<H: NngHost + LogTrace, C: RequestCallback, S: ServerSync> {
    pub(crate) host: H,
    pub(crate) thread: Option<ListenThread<H::Socket>>,
    pub(crate) sync: S,
    pub(crate) socket_url: Vec<u8>,
    pub(crate) callback: Option<C>,
    pub(crate) shared_message: Vec<u8>,
}

/// A view of every member, for tests (the oracle reads the same members).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Members<'a> {
    pub joinable: bool,
    pub shutdown: bool,
    pub socket_url: &'a [u8],
    pub callback_set: bool,
    pub shared_message: &'a [u8],
    pub pending_reply: Vec<u8>,
    pub has_reply: bool,
}

/// The C string `m_socketUrl.c_str()` passes: the bytes before the first NUL.
fn c_str(bytes: &[u8]) -> &[u8] {
    match bytes.iter().position(|b| *b == 0) {
        Some(end) => bytes.get(..end).unwrap_or(bytes),
        None => bytes,
    }
}

impl<H: NngHost + LogTrace, C: RequestCallback, S: ServerSync> KinngRequestServer<H, C, S> {
    /// `KINNG_REQUEST_SERVER( const std::string& aSocketUrl ) : m_socketUrl( aSocketUrl ),
    /// m_callback() {}`. The other members take their declarations' initialization: no thread,
    /// empty strings, `m_hasReply = false`, and `m_shutdown` value-initialized to false (C++20
    /// `std::atomic` default construction). `sync` is the new object's control state, in that
    /// initial state (`load_shutdown()` false, an empty pending reply, `has_reply` false).
    ///
    /// Owned by [`crate::SOURCE_UNIT`]; first co-ported with [`crate::HEADER_UNIT`] so an object
    /// can exist, and adopted here (the control members moved into `sync`).
    pub fn new(host: H, sync: S, socket_url: &[u8]) -> Self {
        Self {
            host,
            thread: None,
            sync,
            socket_url: socket_url.to_vec(),
            callback: None,
            shared_message: Vec::new(),
        }
    }

    /// `void SetCallback( std::function<void(std::string*)> aFunc ) { m_callback = aFunc; }`.
    /// `None` is an empty function, which clears the callback. The running callback calls it
    /// through its [`CallbackControl`] instead.
    ///
    /// The target is moved into `m_callback`, here and through [`CallbackControl`]. C++ takes the
    /// `std::function` by value, copies its target into `m_callback` and destroys the
    /// parameter's copy when the call ends; nothing here copies or drops the new target. That is
    /// equivalent only for targets whose copy and destruction have no observable effect, such as
    /// a function pointer (the compared domain). It is a recorded coverage gap of the header unit
    /// otherwise: a callback that replies B and then installs a copyable target whose destructor
    /// replies D leaves D for the listener to send in C++ and B here (`tests/set_callback.rs`).
    pub fn set_callback(&mut self, func: Option<C>) {
        self.callback = func;
    }

    /// `const std::string& SocketPath() const { return m_socketUrl; }`: the URL exactly as
    /// constructed, embedded NULs included.
    pub fn socket_path(&self) -> &[u8] {
        &self.socket_url
    }

    /// The control state `Reply` and `Stop` use; a host clones its handle for other threads.
    pub fn sync(&self) -> &S {
        &self.sync
    }

    /// `bool Running() const { return m_thread.joinable(); }`: true from `Start` until `Stop`
    /// joins, including after the listener has returned on its own.
    pub fn running(&self) -> bool {
        self.thread.is_some()
    }

    /// `bool Start()`: a joinable thread is left alone; otherwise `m_shutdown.store( false )`,
    /// `m_pendingReply.clear()`, `m_hasReply = false` and the listener thread is created (it
    /// runs when the host runs it). Always returns true.
    ///
    /// C++ writes the two reply members without `m_mutex`; any concurrent `Reply` would be a
    /// data race, so taking the lock here is not observable.
    pub fn start(&mut self) -> bool {
        if self.thread.is_some() {
            return true;
        }
        self.sync.store_shutdown(false);
        {
            let mut guard = self.sync.lock();
            guard.pending_reply.clear();
            guard.has_reply = false;
        }
        self.thread = Some(ListenThread {
            at: ListenAt::Begin,
        });
        true
    }

    /// `void Stop()`: with no joinable thread, nothing. Otherwise [`request_shutdown`] and
    /// `m_thread.join()` ([`Self::join`]).
    pub fn stop(&mut self) {
        if self.thread.is_none() {
            return;
        }
        request_shutdown(&self.sync);
        self.join();
    }

    /// `m_thread.join()`, `Stop`'s second half: the listener runs to its exit (at most one more
    /// `nng_recv` once `m_shutdown` is set, since the loop and the wait both test it) and the
    /// thread is gone. A host that ran the listener on its own thread calls this after that
    /// thread has finished. Nothing when no thread exists.
    pub fn join(&mut self) {
        while let Some(Park::Recv | Park::Reply) = self.run_listener() {}
        self.thread = None;
    }

    /// `void Reply( const std::string& aReply )` ([`reply`] on this server's control state).
    pub fn reply(&self, data: &[u8]) {
        reply(&self.sync, data);
    }

    /// Runs `listenThread()` from where it is to the next point at which the C++ thread
    /// blocks, making its nng and trace calls through the host. `None` when no thread exists.
    pub fn run_listener(&mut self) -> Option<Park> {
        loop {
            let at = self.thread.as_ref()?.at;
            let (next, park) = self.listen_step(at);
            if let Some(thread) = self.thread.as_mut() {
                thread.at = next;
            }
            if let Some(park) = park {
                return Some(park);
            }
        }
    }

    fn trace(&mut self, message: &str) {
        self.host.log_trace(TRACE_NNG, message);
    }

    /// `wxLogTrace( TraceNng, "KINNG_REQUEST_SERVER shutting down" ); nng_close( socket );`
    /// after the loop.
    fn shut_down(&mut self, socket: H::Socket) -> ListenAt<H::Socket> {
        self.trace("KINNG_REQUEST_SERVER shutting down");
        let _ = self.host.close(socket);
        ListenAt::Exited
    }

    /// One stretch of `listenThread()`: the next program point and, if the thread blocks or
    /// returns there, how.
    fn listen_step(&mut self, at: ListenAt<H::Socket>) -> (ListenAt<H::Socket>, Option<Park>) {
        match at {
            ListenAt::Begin => {
                self.trace("KINNG_REQUEST_SERVER starting");
                let socket = match self.host.rep0_open() {
                    Ok(socket) => socket,
                    Err(code) => {
                        self.trace(&format!("Got error code {code} from nng_rep0_open!"));
                        return (ListenAt::Exited, None);
                    }
                };
                let listener = {
                    let url = c_str(&self.socket_url);
                    self.host.listener_create(socket, url)
                };
                let listener = match listener {
                    Ok(listener) => listener,
                    Err(code) => {
                        self.trace(&format!("Got error code {code} from nng_listener_create!"));
                        let _ = self.host.close(socket);
                        return (ListenAt::Exited, None);
                    }
                };
                // The result is ignored, as in the C++.
                let _ = self
                    .host
                    .socket_set_ms(socket, NNG_OPT_RECVTIMEO, RECV_TIMEOUT_MS);
                if let Err(code) = self.host.listener_start(listener, 0) {
                    self.trace(&format!("Got error code {code} from nng_listener_start!"));
                    let _ = self.host.close(socket);
                    return (ListenAt::Exited, None);
                }
                self.trace("KINNG_REQUEST_SERVER listener has started");
                (ListenAt::LoopHead(socket), None)
            }
            ListenAt::LoopHead(socket) => {
                if self.sync.load_shutdown() {
                    (self.shut_down(socket), None)
                } else {
                    (ListenAt::Recv(socket), Some(Park::Recv))
                }
            }
            ListenAt::Recv(socket) => {
                let received = self.host.recv(socket, NNG_FLAG_ALLOC);
                match received.status {
                    Err(code) if code.get() == NNG_ETIMEDOUT => (ListenAt::LoopHead(socket), None),
                    Err(code) => {
                        if received.buffer.is_some() {
                            self.host.free(received.buffer, received.size);
                        }
                        self.trace(&format!("Got error code {code} from nngc_recv!"));
                        (self.shut_down(socket), None)
                    }
                    Ok(()) => {
                        // m_sharedMessage.assign( buf, sz ): a null buffer has size 0 (host contract).
                        self.shared_message.clear();
                        if let Some(buffer) = received.buffer.as_ref() {
                            let bytes = self.host.buffer_bytes(buffer, received.size);
                            self.shared_message.extend_from_slice(bytes);
                        }
                        self.host.free(received.buffer, received.size);
                        // `if( m_callback ) m_callback( &m_sharedMessage );`, read afresh on
                        // every request, so a target's own SetCallback applies to the next one.
                        call_callback(&mut self.callback, &mut self.shared_message);
                        (ListenAt::AwaitReply(socket), None)
                    }
                }
            }
            ListenAt::AwaitReply(socket) => self.await_reply(socket),
            ListenAt::Exited => (ListenAt::Exited, Some(Park::Exited)),
        }
    }

    /// From `std::unique_lock<std::mutex> lock( m_mutex )` to the end of the loop body, with
    /// the lock held throughout except inside the wait:
    ///
    /// ```text
    /// m_replyReady.wait( lock, [&]() { return m_shutdown.load() || m_hasReply; } );
    /// if( m_shutdown.load() ) break;
    /// retCode = nng_send( socket, m_pendingReply.c_str(), m_pendingReply.length(), 0 );
    /// if( retCode != 0 ) wxLogTrace( ... "from nng_send!" );
    /// m_pendingReply.clear(); m_hasReply = false;
    /// ```
    fn await_reply(&mut self, socket: H::Socket) -> (ListenAt<H::Socket>, Option<Park>) {
        let sync = &self.sync;
        let mut guard = sync.lock();
        while !(sync.load_shutdown() || guard.has_reply) {
            guard = match sync.wait(guard) {
                Some(guard) => guard,
                None => return (ListenAt::AwaitReply(socket), Some(Park::Reply)),
            };
        }
        if sync.load_shutdown() {
            // `break` destroys the lock before the shutdown trace.
            drop(guard);
            return (self.shut_down(socket), None);
        }
        if let Err(code) = self.host.send(socket, &guard.pending_reply, 0) {
            self.host
                .log_trace(TRACE_NNG, &format!("Got error code {code} from nng_send!"));
        }
        guard.pending_reply.clear();
        guard.has_reply = false;
        drop(guard);
        (ListenAt::LoopHead(socket), None)
    }

    /// Every member's value.
    pub fn members(&self) -> Members<'_> {
        let shutdown = self.sync.load_shutdown();
        let guard = self.sync.lock();
        Members {
            joinable: self.thread.is_some(),
            shutdown,
            socket_url: &self.socket_url,
            callback_set: self.callback.is_some(),
            shared_message: &self.shared_message,
            pending_reply: guard.pending_reply.clone(),
            has_reply: guard.has_reply,
        }
    }

    /// Calls the stored callback with `message`, as `m_callback( &message )` would, if one is
    /// set; returns whether it was. A test probe: KiCad calls it only from the listener. A
    /// `SetCallback` the target makes on this server applies as on the listener.
    pub fn invoke_callback(&mut self, message: &mut Vec<u8>) -> bool {
        call_callback(&mut self.callback, message)
    }

    /// The nng host.
    pub fn host(&self) -> &H {
        &self.host
    }
}

/// `~KINNG_REQUEST_SERVER() { Stop(); }`.
impl<H: NngHost + LogTrace, C: RequestCallback, S: ServerSync> Drop
    for KinngRequestServer<H, C, S>
{
    fn drop(&mut self) {
        self.stop();
    }
}
