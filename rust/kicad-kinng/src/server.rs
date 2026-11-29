// SPDX-License-Identifier: GPL-3.0-or-later
//! `KINNG_REQUEST_SERVER` (`libs/kinng/include/kinng.h`).
//!
//! The header declares the class, its members (with the `m_hasReply = false` default member
//! initializer) and two inline bodies, `SetCallback` and `SocketPath`
//! ([`crate::HEADER_UNIT`]). The constructor is co-ported here as the minimum needed to make
//! an object; its owner is [`crate::SOURCE_UNIT`], which also owns every other body.

use alloc::vec::Vec;
use core::marker::PhantomData;

use crate::nng::NngHost;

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
}

/// `std::thread m_thread` running `listenThread()`. The listener's body is
/// [`crate::SOURCE_UNIT`]'s and is not part of this unit; no constructor here starts one.
#[derive(Debug)]
pub struct ListenThread<S> {
    _socket: PhantomData<S>,
}

/// `KINNG_REQUEST_SERVER`. `H` is the nng library ([`NngHost`]); `C` the callback type.
///
/// Members, in the header's order: `m_thread` (`thread`, `Some` while joinable), `m_shutdown`,
/// `m_socketUrl`, `m_callback` (`None` is an empty `std::function`), `m_sharedMessage`,
/// `m_pendingReply` and `m_hasReply` (`replies`). `m_replyReady` and `m_mutex` have no state of
/// their own here: the listener is resumed rather than woken, and nothing runs concurrently.
pub struct KinngRequestServer<H: NngHost, C> {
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

impl<H: NngHost, C: RequestCallback> KinngRequestServer<H, C> {
    /// `KINNG_REQUEST_SERVER( const std::string& aSocketUrl ) : m_socketUrl( aSocketUrl ),
    /// m_callback() {}`. The other members take their declarations' initialization: no thread,
    /// empty strings, `m_hasReply = false`, and `m_shutdown` value-initialized to false (C++20
    /// `std::atomic` default construction).
    ///
    /// Co-port: owned by [`crate::SOURCE_UNIT`] (kinng.cpp), ported with the header so an
    /// object can exist; the source unit adopts it unchanged.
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
    ///
    /// The target is moved into `m_callback`. C++ takes the `std::function` by value, copies its
    /// target into `m_callback` and destroys the parameter's copy when the call ends; nothing
    /// here copies or drops the new target. That is equivalent only for targets whose copy and
    /// destruction have no observable effect, such as a function pointer (the compared domain).
    /// It is a recorded coverage gap otherwise: a callback that replies B and then installs a
    /// copyable target whose destructor replies D leaves D for the listener in C++ and B here
    /// (`tests/set_callback.rs`).
    pub fn set_callback(&mut self, func: Option<C>) {
        self.callback = func;
    }

    /// `const std::string& SocketPath() const { return m_socketUrl; }`: the URL exactly as
    /// constructed, embedded NULs included.
    pub fn socket_path(&self) -> &[u8] {
        &self.socket_url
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
