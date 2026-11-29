// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rust side of a recorded coverage gap of `libs.kinng.include.application.pure.p001`
//! (`port/findings/kinng-include-p001-port.md`, "Coverage gap"); not a corpus case and no golden.

use std::cell::{Cell, RefCell};
use std::num::NonZeroI32;

use kicad_kinng::nng::{NngHost, NngStatus, Received};
use kicad_kinng::server::{KinngRequestServer, ReplySlot, RequestCallback};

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
    fn buffer_bytes<'a>(&'a self, buffer: &'a Vec<u8>, _: usize) -> &'a [u8] {
        buffer
    }
    fn free(&mut self, _: Option<Vec<u8>>, _: usize) {}
    fn send(&mut self, _: u32, _: &[u8], _: i32) -> NngStatus {
        Err(NonZeroI32::MIN)
    }
    fn close(&mut self, _: u32) -> NngStatus {
        Err(NonZeroI32::MIN)
    }
}

thread_local! {
    /// The replies written, in order: `Reply` is the source unit's, so this stands in for
    /// `m_pendingReply`, whose last write is what the listener sends.
    static WRITES: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    /// True only while the replacement's `set_callback` runs.
    static ARMED: Cell<bool> = const { Cell::new(false) };
}

fn write(reply: &'static str) {
    WRITES.with(|writes| writes.borrow_mut().push(reply));
}

/// The callback targets: the installed plain function pointer, which replies B, and the
/// replacement, whose drop replies D while armed (as the C++ test's destructor does).
enum Target {
    ReplyB,
    DropReplies,
}

impl RequestCallback for Target {
    fn call(&mut self, _: &mut Vec<u8>, _: &mut ReplySlot) {
        if let Self::ReplyB = self {
            write("B");
        }
    }
}

impl Drop for Target {
    fn drop(&mut self) {
        if let Self::DropReplies = self {
            if ARMED.with(|armed| armed.replace(false)) {
                write("D");
            }
        }
    }
}

/// Records a known difference, not equivalence (the unit is `partial` for it). C++'s
/// `SetCallback` takes its `std::function` by value and copies the target into `m_callback`;
/// the parameter's copy is destroyed when the call ends, so its destructor's D overwrites the
/// earlier B and the listener sends D (`port/oracle/test_kinng_setcallback_copy.cpp` asserts
/// that against the pinned kinng.h). Here the target is moved into storage: nothing is copied
/// or dropped, so the last reply stays B. In this unit a callback cannot call `set_callback`
/// itself, so the replacement is installed once the B callback returns. This asserts the
/// current Rust outcome so that changing it is deliberate; it is no evidence that the two agree.
#[test]
fn set_callback_moves_its_target_and_keeps_the_earlier_reply() {
    let mut server: KinngRequestServer<NoHost, Target> =
        KinngRequestServer::new(NoHost, b"ipc:///tmp/kicad/api.sock");
    server.set_callback(Some(Target::ReplyB));
    assert!(server.invoke_callback(&mut b"one".to_vec()));

    let replacement = Some(Target::DropReplies);
    ARMED.with(|armed| armed.set(true));
    server.set_callback(replacement);
    let dropped = !ARMED.with(|armed| armed.replace(false));

    assert!(!dropped);
    assert!(server.members().callback_set);
    assert_eq!(WRITES.with(|writes| writes.borrow().clone()), ["B"]);
}
