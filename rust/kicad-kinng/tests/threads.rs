// SPDX-License-Identifier: GPL-3.0-or-later
//! Native concurrent use: the listener runs on its own thread against a `std::sync` control
//! state, while the test thread calls `Reply` and `Stop` at points the callback holds it at.
//! These are the interleavings a server serialized behind one exclusive borrow could not
//! express (a callback waiting for an external `Reply` would deadlock).

use std::collections::VecDeque;
use std::num::NonZeroI32;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

use kicad_kinng::nng::{LogTrace, NngHost, NngSize, NngStatus, Received};
use kicad_kinng::server::{
    reply, request_shutdown, CallbackControl, KinngRequestServer, Park, ReplySlot, RequestCallback,
    ServerSync,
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

/// A host that answers `nng_recv` from a list (then `NNG_ECLOSED`) and records every call.
struct ListHost {
    recv: VecDeque<Vec<u8>>,
    log: Arc<Mutex<Vec<String>>>,
    /// Told each request `nng_recv` returns, if set.
    received: Option<Sender<Vec<u8>>>,
}

impl ListHost {
    fn note(&self, event: String) {
        self.log
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(event);
    }
}

impl NngHost for ListHost {
    type Socket = u32;
    type Listener = u32;
    type Buffer = Vec<u8>;

    fn rep0_open(&mut self) -> Result<u32, NonZeroI32> {
        Ok(1)
    }
    fn listener_create(&mut self, _: u32, _: &[u8]) -> Result<u32, NonZeroI32> {
        Ok(2)
    }
    fn socket_set_ms(&mut self, _: u32, _: &str, _: i32) -> NngStatus {
        Ok(())
    }
    fn listener_start(&mut self, _: u32, _: i32) -> NngStatus {
        Ok(())
    }
    fn recv(&mut self, _: u32, _: i32) -> Received<Vec<u8>> {
        let next = self.recv.pop_front();
        if let (Some(bytes), Some(received)) = (&next, &self.received) {
            let _ = received.send(bytes.clone());
        }
        match next {
            Some(bytes) => Received {
                status: Ok(()),
                size: bytes.len() as NngSize,
                buffer: Some(bytes),
            },
            None => Received {
                // NNG_ECLOSED: the listener traces it and exits.
                status: NonZeroI32::new(7).map_or(Ok(()), Err),
                buffer: None,
                size: 0,
            },
        }
    }
    fn buffer_bytes<'a>(&'a self, buffer: &'a Vec<u8>, _: NngSize) -> &'a [u8] {
        buffer
    }
    fn free(&mut self, _: Option<Vec<u8>>, _: NngSize) {}
    fn send(&mut self, _: u32, data: &[u8], _: i32) -> NngStatus {
        self.note(format!("send {}", String::from_utf8_lossy(data)));
        Ok(())
    }
    fn close(&mut self, _: u32) -> NngStatus {
        self.note("close".into());
        Ok(())
    }
}

impl LogTrace for ListHost {
    fn log_trace(&mut self, _: &str, message: &str) {
        self.note(message.into());
    }
}

/// A callback that optionally replies, then tells the test thread it is held and waits until
/// released, then optionally replies again.
struct Held {
    sync: StdSync,
    before: Option<&'static [u8]>,
    held: Sender<()>,
    release: Receiver<()>,
}

impl RequestCallback for Held {
    fn call(&mut self, _: &mut Vec<u8>, _: &mut CallbackControl<Self>) {
        if let Some(data) = self.before {
            reply(&self.sync, data);
        }
        let _ = self.held.send(());
        let _ = self.release.recv();
    }
}

type Server = KinngRequestServer<ListHost, Held, StdSync>;

struct Running {
    sync: StdSync,
    log: Arc<Mutex<Vec<String>>>,
    held: Receiver<()>,
    release: Sender<()>,
    listener: thread::JoinHandle<Server>,
}

/// `Start()` and the listener's own thread, with one request queued.
fn start(before: Option<&'static [u8]>) -> Running {
    let sync = StdSync::default();
    let log = Arc::new(Mutex::new(Vec::new()));
    let (held_tx, held) = channel();
    let (release, release_rx) = channel();
    let host = ListHost {
        recv: VecDeque::from([b"request".to_vec()]),
        log: Arc::clone(&log),
        received: None,
    };
    let mut server = Server::new(host, sync.clone(), b"ipc:///tmp/kicad/api.sock");
    server.set_callback(Some(Held {
        sync: sync.clone(),
        before,
        held: held_tx,
        release: release_rx,
    }));
    assert!(server.start());
    let listener = thread::spawn(move || {
        while let Some(Park::Recv | Park::Reply) = server.run_listener() {}
        server
    });
    Running {
        sync,
        log,
        held,
        release,
        listener,
    }
}

impl Running {
    /// Lets the callback return, waits for the listener thread and joins it.
    fn finish(self) -> Vec<String> {
        let _ = self.release.send(());
        let mut server = match self.listener.join() {
            Ok(server) => server,
            Err(_) => return vec!["listener panicked".into()],
        };
        server.join();
        assert!(!server.running());
        let log = self.log.lock().unwrap_or_else(PoisonError::into_inner);
        log.clone()
    }
}

fn sends(log: &[String]) -> Vec<&str> {
    log.iter().filter_map(|e| e.strip_prefix("send ")).collect()
}

#[test]
fn an_external_reply_while_the_callback_runs_replaces_its_reply() {
    // The callback replies A, is held, the test thread replies B: the listener sends B.
    let running = start(Some(b"A"));
    assert_eq!(running.held.recv(), Ok(()));
    reply(&running.sync, b"B");
    let log = running.finish();
    assert_eq!(sends(&log), ["B"]);
}

#[test]
fn a_callback_can_wait_for_an_external_reply() {
    let running = start(None);
    assert_eq!(running.held.recv(), Ok(()));
    reply(&running.sync, b"from main");
    let log = running.finish();
    assert_eq!(sends(&log), ["from main"]);
}

#[test]
fn stop_while_the_callback_runs_wins_over_its_reply() {
    let running = start(Some(b"A"));
    assert_eq!(running.held.recv(), Ok(()));
    request_shutdown(&running.sync);
    let log = running.finish();
    assert!(sends(&log).is_empty(), "{log:?}");
    assert_eq!(
        log.iter().rev().take(2).collect::<Vec<_>>(),
        ["close", "KINNG_REQUEST_SERVER shutting down"]
    );
}

#[test]
fn a_reply_after_the_callback_wakes_the_waiting_listener() {
    // The callback returns at once; the listener then waits on the condition variable (or
    // finds the reply already set): either way it sends what the test thread replied.
    let running = start(None);
    assert_eq!(running.held.recv(), Ok(()));
    let _ = running.release.send(());
    reply(&running.sync, b"late");
    let log = running.finish();
    assert_eq!(sends(&log), ["late"]);
}

/// A callback that records what it receives, replies, and then calls `SetCallback` on its own
/// server: with `next` (`None` clears it).
struct Chain {
    name: &'static str,
    sync: StdSync,
    seen: Sender<String>,
    reply: &'static [u8],
    next: Option<Box<Chain>>,
}

impl RequestCallback for Chain {
    fn call(&mut self, message: &mut Vec<u8>, control: &mut CallbackControl<Self>) {
        let _ = self.seen.send(format!(
            "{}:{}",
            self.name,
            String::from_utf8_lossy(message)
        ));
        control.set_callback(self.next.take().map(|next| *next));
        reply(&self.sync, self.reply);
    }
}

#[test]
fn a_callback_replaces_and_then_clears_itself_from_the_listener_thread() -> Result<(), String> {
    // Request one runs A, which replaces itself with B and replies; request two runs B, which
    // clears the callback and replies; request three runs no callback, so the listener waits
    // for the test thread's Reply. Then nng_recv fails and the listener exits.
    let sync = StdSync::default();
    let log = Arc::new(Mutex::new(Vec::new()));
    let (seen_tx, seen) = channel();
    let (received_tx, received) = channel();
    let host = ListHost {
        recv: VecDeque::from([b"one".to_vec(), b"two".to_vec(), b"three".to_vec()]),
        log: Arc::clone(&log),
        received: Some(received_tx),
    };
    let b = Chain {
        name: "B",
        sync: sync.clone(),
        seen: seen_tx.clone(),
        reply: b"b",
        next: None,
    };
    let a = Chain {
        name: "A",
        sync: sync.clone(),
        seen: seen_tx,
        reply: b"a",
        next: Some(Box::new(b)),
    };
    let mut server: KinngRequestServer<ListHost, Chain, StdSync> =
        KinngRequestServer::new(host, sync.clone(), b"ipc:///tmp/kicad/api.sock");
    server.set_callback(Some(a));
    assert!(server.start());
    let listener = thread::spawn(move || {
        while let Some(Park::Recv | Park::Reply) = server.run_listener() {}
        server
    });
    for expected in [&b"one"[..], b"two", b"three"] {
        assert_eq!(received.recv().as_deref(), Ok(expected));
    }
    // Request three: "b" has been sent and cleared before this nng_recv, so this Reply is the
    // only one the listener can send for it.
    reply(&sync, b"external");
    let mut server = listener
        .join()
        .map_err(|_| String::from("listener panicked"))?;
    assert!(!server.members().callback_set);
    server.join();
    let log = log.lock().unwrap_or_else(PoisonError::into_inner).clone();
    assert_eq!(sends(&log), ["a", "b", "external"]);
    assert_eq!(seen.try_iter().collect::<Vec<_>>(), ["A:one", "B:two"]);
    Ok(())
}

/// A target with an observable destructor: its `Drop` calls `Reply( "D" )`. Its call clears
/// the callback on its own server and then calls `Reply( "B" )` through a handle it copied
/// first, touching nothing of itself afterwards.
struct DropReplies(StdSync);

impl RequestCallback for DropReplies {
    fn call(&mut self, _: &mut Vec<u8>, control: &mut CallbackControl<Self>) {
        let sync = self.0.clone();
        control.set_callback(None);
        reply(&sync, b"B");
    }
}

impl Drop for DropReplies {
    fn drop(&mut self) {
        reply(&self.0, b"D");
    }
}

/// Records a known difference, not equivalence (the unit is `partial` for it; see
/// `port/findings/kinng-src-p001-port.md`, "Coverage gap"). C++ destroys the stored target
/// inside `SetCallback`'s assignment, so the equivalent `std::function` target writes D, then B,
/// and the listener sends B (`port/oracle/test_kinng_destructor_order.cpp` asserts that against
/// the pinned kinng.cpp). Rust cannot destroy a closure while it runs: the cleared target is
/// dropped when its call returns, so the writes are B, then D, and the listener sends D. This
/// asserts the current Rust order so that changing it is deliberate; it is no evidence that the
/// two agree.
#[test]
fn a_self_clearing_target_with_a_replying_drop_sends_its_drop_reply() {
    let sync = StdSync::default();
    let log = Arc::new(Mutex::new(Vec::new()));
    let host = ListHost {
        recv: VecDeque::from([b"one".to_vec()]),
        log: Arc::clone(&log),
        received: None,
    };
    let mut server: KinngRequestServer<ListHost, DropReplies, StdSync> =
        KinngRequestServer::new(host, sync.clone(), b"ipc:///tmp/kicad/api.sock");
    server.set_callback(Some(DropReplies(sync)));
    assert!(server.start());
    while let Some(Park::Recv | Park::Reply) = server.run_listener() {}
    assert!(!server.members().callback_set);
    server.join();
    let log = log.lock().unwrap_or_else(PoisonError::into_inner).clone();
    assert_eq!(sends(&log), ["D"]);
}
