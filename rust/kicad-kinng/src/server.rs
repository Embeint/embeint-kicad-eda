// SPDX-License-Identifier: GPL-3.0-or-later
//! `KINNG_REQUEST_SERVER` (`libs/kinng/include/kinng.h`, `libs/kinng/src/kinng.cpp`).
//!
//! The header ([`crate::HEADER_UNIT`]) declares the class, its members (with the
//! `m_hasReply = false` default member initializer) and two inline bodies, `SetCallback` and
//! `SocketPath`. The source ([`crate::SOURCE_UNIT`]) has the constructor (co-ported with the
//! header and adopted unchanged), the destructor, `Running`, `Start`, `Stop`, `Reply` and
//! `listenThread`.
//!
//! # Threads
//!
//! The C++ `Start` runs `listenThread()` on a new `std::thread`, which blocks in `nng_recv` and
//! on `m_replyReady` while the caller's thread calls `Reply` and `Stop`. Portable code has no
//! threads, so the listener is a resumable state: `Start` creates it (the thread object, joinable
//! from then on) and the host runs it with [`KinngRequestServer::run_listener`], which executes
//! `listenThread()`'s body until the point where the C++ thread would block and reports that
//! point ([`Park`]):
//!
//! - [`Park::Recv`]: the loop has tested `m_shutdown` and is about to block in `nng_recv`; the
//!   next run makes that call.
//! - [`Park::Reply`]: waiting on `m_replyReady` for `m_shutdown || m_hasReply`; a run after
//!   `Reply` or `Stop` continues.
//! - [`Park::Exited`]: `listenThread()` returned; the thread stays joinable until `Stop`.
//!
//! `Stop` sets `m_shutdown`, then joins: it runs the listener to its exit, exactly as the C++
//! join waits for the thread to finish. A native host gives the listener its own thread and
//! serializes access to the server (the `m_mutex` role); the results the C++ code can produce
//! under any schedule are reproduced by the corresponding sequence of calls here.

use alloc::format;
use alloc::vec::Vec;

use crate::nng::{LogTrace, NngHost, NNG_ETIMEDOUT, NNG_FLAG_ALLOC, NNG_OPT_RECVTIMEO};

/// `static const wxChar TraceNng[] = wxT( "KINNG" )`: the trace mask of every message.
pub const TRACE_NNG: &str = "KINNG";

/// The receive timeout `listenThread` sets, `nng_socket_set_ms( socket, NNG_OPT_RECVTIMEO, 500 )`.
pub const RECV_TIMEOUT_MS: i32 = 500;

/// `std::function<void( std::string* )> m_callback`: called on the listener with a pointer to
/// `m_sharedMessage`.
///
/// A C++ callback can reach the server through its captures and call `Reply` (KiCad's own
/// caller posts an event and replies later from the main thread instead). Here that server
/// state is `replies`, the members `Reply` writes, so a callback can reply the same way.
pub trait RequestCallback {
    fn call(&mut self, message: &mut Vec<u8>, replies: &mut ReplySlot);
}

/// The members `Reply` writes and the listener waits on, guarded by `m_mutex` in C++:
/// `std::string m_pendingReply` and `bool m_hasReply = false` ("an empty reply is valid, so
/// emptiness cannot signal readiness").
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReplySlot {
    pub(crate) pending_reply: Vec<u8>,
    pub(crate) has_reply: bool,
}

impl ReplySlot {
    /// `m_pendingReply`.
    pub fn pending_reply(&self) -> &[u8] {
        &self.pending_reply
    }

    /// `m_hasReply`.
    pub fn has_reply(&self) -> bool {
        self.has_reply
    }

    /// The body of `KINNG_REQUEST_SERVER::Reply( const std::string& aReply )`: under the lock,
    /// `m_pendingReply = aReply; m_hasReply = true;` then `m_replyReady.notify_all()` (a waiting
    /// listener continues at its next run).
    pub fn reply(&mut self, reply: &[u8]) {
        self.pending_reply.clear();
        self.pending_reply.extend_from_slice(reply);
        self.has_reply = true;
    }
}

/// Where the listener stopped: the point at which the C++ thread blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Park {
    /// About to block in `nng_recv`.
    Recv,
    /// Waiting on `m_replyReady` for `m_shutdown || m_hasReply`.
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
    /// The `m_replyReady.wait( lock, [&]() { return m_shutdown.load() || m_hasReply; } )`.
    AwaitReply(S),
    /// Returned.
    Exited,
}

/// `std::thread m_thread` running `listenThread()`: where the listener is.
#[derive(Debug)]
pub struct ListenThread<S> {
    at: ListenAt<S>,
}

/// `KINNG_REQUEST_SERVER`. `H` is the nng library ([`NngHost`]) and the trace sink; `C` the
/// callback type.
///
/// Members, in the header's order: `m_thread` (`thread`, `Some` while joinable), `m_shutdown`,
/// `m_socketUrl`, `m_callback` (`None` is an empty `std::function`), `m_sharedMessage`,
/// `m_pendingReply` and `m_hasReply` (`replies`). `m_replyReady` and `m_mutex` have no state of
/// their own here: the listener is resumed rather than woken, and nothing runs concurrently.
pub struct KinngRequestServer<H: NngHost + LogTrace, C: RequestCallback> {
    pub(crate) host: H,
    pub(crate) thread: Option<ListenThread<H::Socket>>,
    pub(crate) shutdown: bool,
    pub(crate) socket_url: Vec<u8>,
    pub(crate) callback: Option<C>,
    pub(crate) shared_message: Vec<u8>,
    pub(crate) replies: ReplySlot,
}

/// A read-only view of every member, for tests (the oracle reads the same members).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Members<'a> {
    pub joinable: bool,
    pub shutdown: bool,
    pub socket_url: &'a [u8],
    pub callback_set: bool,
    pub shared_message: &'a [u8],
    pub pending_reply: &'a [u8],
    pub has_reply: bool,
}

/// The C string `m_socketUrl.c_str()` passes: the bytes before the first NUL.
fn c_str(bytes: &[u8]) -> &[u8] {
    match bytes.iter().position(|b| *b == 0) {
        Some(end) => bytes.get(..end).unwrap_or(bytes),
        None => bytes,
    }
}

impl<H: NngHost + LogTrace, C: RequestCallback> KinngRequestServer<H, C> {
    /// `KINNG_REQUEST_SERVER( const std::string& aSocketUrl ) : m_socketUrl( aSocketUrl ),
    /// m_callback() {}`. The other members take their declarations' initialization: no thread,
    /// empty strings, `m_hasReply = false`, and `m_shutdown` value-initialized to false (C++20
    /// `std::atomic` default construction).
    ///
    /// Owned by [`crate::SOURCE_UNIT`]; first co-ported with [`crate::HEADER_UNIT`] so an object
    /// can exist, and adopted unchanged.
    pub fn new(host: H, socket_url: &[u8]) -> Self {
        Self {
            host,
            thread: None,
            shutdown: false,
            socket_url: socket_url.to_vec(),
            callback: None,
            shared_message: Vec::new(),
            replies: ReplySlot::default(),
        }
    }

    /// `void SetCallback( std::function<void(std::string*)> aFunc ) { m_callback = aFunc; }`.
    /// `None` is an empty function, which clears the callback.
    pub fn set_callback(&mut self, func: Option<C>) {
        self.callback = func;
    }

    /// `const std::string& SocketPath() const { return m_socketUrl; }`: the URL exactly as
    /// constructed, embedded NULs included.
    pub fn socket_path(&self) -> &[u8] {
        &self.socket_url
    }

    /// `bool Running() const { return m_thread.joinable(); }`: true from `Start` until `Stop`
    /// joins, including after the listener has returned on its own.
    pub fn running(&self) -> bool {
        self.thread.is_some()
    }

    /// `bool Start()`: a joinable thread is left alone; otherwise `m_shutdown = false`, the
    /// pending reply is cleared, `m_hasReply = false` and the listener thread is created (it
    /// runs when the host runs it). Always returns true.
    pub fn start(&mut self) -> bool {
        if self.thread.is_some() {
            return true;
        }
        self.shutdown = false;
        self.replies.pending_reply.clear();
        self.replies.has_reply = false;
        self.thread = Some(ListenThread {
            at: ListenAt::Begin,
        });
        true
    }

    /// `void Stop()`: with no joinable thread, nothing. Otherwise `m_shutdown = true` (under the
    /// lock), `notify_all`, and `m_thread.join()`: the listener runs to its exit (at most one more
    /// `nng_recv`, since the loop and the wait both test `m_shutdown`) and the thread is gone.
    pub fn stop(&mut self) {
        if self.thread.is_none() {
            return;
        }
        self.shutdown = true;
        while let Some(Park::Recv | Park::Reply) = self.run_listener() {}
        self.thread = None;
    }

    /// `void Reply( const std::string& aReply )` ([`ReplySlot::reply`]).
    pub fn reply(&mut self, reply: &[u8]) {
        self.replies.reply(reply);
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
                if self.shutdown {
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
                        if let Some(callback) = self.callback.as_mut() {
                            callback.call(&mut self.shared_message, &mut self.replies);
                        }
                        (ListenAt::AwaitReply(socket), None)
                    }
                }
            }
            ListenAt::AwaitReply(socket) => {
                if !(self.shutdown || self.replies.has_reply) {
                    return (ListenAt::AwaitReply(socket), Some(Park::Reply));
                }
                if self.shutdown {
                    return (self.shut_down(socket), None);
                }
                if let Err(code) = self.host.send(socket, &self.replies.pending_reply, 0) {
                    self.trace(&format!("Got error code {code} from nng_send!"));
                }
                self.replies.pending_reply.clear();
                self.replies.has_reply = false;
                (ListenAt::LoopHead(socket), None)
            }
            ListenAt::Exited => (ListenAt::Exited, Some(Park::Exited)),
        }
    }

    /// Every member's value.
    pub fn members(&self) -> Members<'_> {
        Members {
            joinable: self.thread.is_some(),
            shutdown: self.shutdown,
            socket_url: &self.socket_url,
            callback_set: self.callback.is_some(),
            shared_message: &self.shared_message,
            pending_reply: &self.replies.pending_reply,
            has_reply: self.replies.has_reply,
        }
    }

    /// Calls the stored callback with `message`, as `m_callback( &message )` would, if one is
    /// set; returns whether it was. A test probe: KiCad calls it only from the listener.
    pub fn invoke_callback(&mut self, message: &mut Vec<u8>) -> bool {
        match self.callback.as_mut() {
            Some(callback) => {
                callback.call(message, &mut self.replies);
                true
            }
            None => false,
        }
    }

    /// The nng host.
    pub fn host(&self) -> &H {
        &self.host
    }
}

/// `~KINNG_REQUEST_SERVER() { Stop(); }`.
impl<H: NngHost + LogTrace, C: RequestCallback> Drop for KinngRequestServer<H, C> {
    fn drop(&mut self) {
        self.stop();
    }
}
