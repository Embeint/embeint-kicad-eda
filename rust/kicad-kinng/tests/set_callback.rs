// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rust side of a recorded coverage gap of `libs.kinng.include.application.pure.p001`
//! (`port/findings/kinng-include-p001-port.md`, "Coverage gap"); not a corpus case and no golden.

use std::cell::Cell;
use std::num::NonZeroI32;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use kicad_kinng::nng::{LogTrace, NngHost, NngSize, NngStatus, Received};
use kicad_kinng::server::{
    reply, CallbackControl, KinngRequestServer, ReplySlot, RequestCallback, ServerSync,
};

/// `m_shutdown`, `m_mutex` (with the members it guards) and `m_replyReady` as the std types.
#[derive(Default)]
struct StdControl {
    shutdown: AtomicBool,
    slot: Mutex<ReplySlot>,
    ready: Condvar,
}

#[derive(Clone, Default)]
struct StdSync(Arc<StdControl>);

impl ServerSync for StdSync {
    type Guard<'a> = MutexGuard<'a, ReplySlot>;

    fn load_shutdown(&self) -> bool {
        self.0.shutdown.load(Ordering::SeqCst)
    }
    fn store_shutdown(&self, value: bool) {
        self.0.shutdown.store(value, Ordering::SeqCst);
    }
    fn lock(&self) -> MutexGuard<'_, ReplySlot> {
        self.0.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }
    fn wait<'a>(&'a self, guard: MutexGuard<'a, ReplySlot>) -> Option<MutexGuard<'a, ReplySlot>> {
        Some(
            self.0
                .ready
                .wait(guard)
                .unwrap_or_else(PoisonError::into_inner),
        )
    }
    fn notify_all(&self) {
        self.0.ready.notify_all();
    }
}

/// An nng library the test never reaches: no listener is started.
struct NoHost;

impl NngHost for NoHost {
    type Socket = u32;
    type Listener = u32;
    type Buffer = Vec<u8>;

    fn rep0_open(&mut self) -> Result<u32, NonZeroI32> {
        Err(NonZeroI32::MIN)
    }
    fn listener_create(&mut self, _: u32, _: &[u8]) -> Result<u32, NonZeroI32> {
        Err(NonZeroI32::MIN)
    }
    fn socket_set_ms(&mut self, _: u32, _: &str, _: i32) -> NngStatus {
        Err(NonZeroI32::MIN)
    }
    fn listener_start(&mut self, _: u32, _: i32) -> NngStatus {
        Err(NonZeroI32::MIN)
    }
    fn recv(&mut self, _: u32, _: i32) -> Received<Vec<u8>> {
        Received {
            status: Err(NonZeroI32::MIN),
            buffer: None,
            size: 0,
        }
    }
    fn buffer_bytes<'a>(&'a self, buffer: &'a Vec<u8>, _: NngSize) -> &'a [u8] {
        buffer
    }
    fn free(&mut self, _: Option<Vec<u8>>, _: NngSize) {}
    fn send(&mut self, _: u32, _: &[u8], _: i32) -> NngStatus {
        Err(NonZeroI32::MIN)
    }
    fn close(&mut self, _: u32) -> NngStatus {
        Err(NonZeroI32::MIN)
    }
}

impl LogTrace for NoHost {
    fn log_trace(&mut self, _: &str, _: &str) {}
}

thread_local! {
    /// True only while the replacement is installed: its drop replies once then.
    static ARMED: Cell<bool> = const { Cell::new(false) };
}

/// The callback targets: the installed one (a plain function pointer in C++), which replies B and
/// then installs the replacement, and the replacement, whose drop replies D while armed (as the
/// C++ test's destructor does). Both reach the server through its control state, as a C++
/// target reaches it through a global.
enum Target {
    ReplyThenInstall(StdSync),
    DropReplies(StdSync),
}

impl RequestCallback for Target {
    fn call(&mut self, _: &mut Vec<u8>, control: &mut CallbackControl<Self>) {
        if let Self::ReplyThenInstall(sync) = self {
            reply(sync, b"B");
            let replacement = Some(Self::DropReplies(sync.clone()));
            ARMED.with(|armed| armed.set(true));
            control.set_callback(replacement);
            ARMED.with(|armed| armed.set(false));
        }
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        if let Self::DropReplies(sync) = self {
            if ARMED.with(|armed| armed.replace(false)) {
                reply(sync, b"D");
            }
        }
    }
}

/// Records a known difference, not equivalence (the header unit is `partial` for it). C++'s
/// `SetCallback` takes its `std::function` by value and copies the target into `m_callback`;
/// the parameter's copy is destroyed when the call ends, so its destructor's D overwrites the
/// earlier B and the listener sends D (`port/oracle/test_kinng_setcallback_copy.cpp` asserts
/// that against the pinned kinng.h). Here the target is moved into storage: nothing is copied
/// or dropped, so `m_pendingReply` stays B. The callback is called through the probe, as the
/// C++ test does, in place of the listener. This asserts the current Rust outcome so that
/// changing it is deliberate; it is no evidence that the two agree.
#[test]
fn set_callback_moves_its_target_and_keeps_the_earlier_reply() {
    let sync = StdSync::default();
    let mut server: KinngRequestServer<NoHost, Target, StdSync> =
        KinngRequestServer::new(NoHost, sync.clone(), b"ipc:///tmp/kicad/api.sock");
    server.set_callback(Some(Target::ReplyThenInstall(sync)));
    assert!(server.invoke_callback(&mut b"one".to_vec()));

    let members = server.members();
    assert!(members.callback_set);
    assert!(members.has_reply);
    assert_eq!(members.pending_reply, b"B");
}
