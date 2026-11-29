// SPDX-License-Identifier: GPL-3.0-or-later
//! A single-threaded [`ServerSync`]: the control state of a server whose listener the adapter
//! runs itself. `wait` suspends the listener (there is no other thread to notify it), and a
//! `Reply` that another thread would make while the listener holds `m_mutex` is queued and runs
//! when the guard drops, as a thread blocked on the mutex proceeds once it is unlocked.

use std::cell::{Cell, RefCell, RefMut};
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

use kicad_kinng::server::{reply, ReplySlot, ServerSync};

#[derive(Default)]
pub struct Control {
    shutdown: Cell<bool>,
    slot: RefCell<ReplySlot>,
    /// Replies blocked on `m_mutex`, in the order they blocked.
    blocked: RefCell<Vec<Vec<u8>>>,
}

/// A shared handle to one server's control state (the server and its callbacks hold clones).
#[derive(Clone, Default)]
pub struct LocalSync(Rc<Control>);

impl LocalSync {
    /// Whether `m_mutex` is held.
    pub fn locked(&self) -> bool {
        self.0.slot.try_borrow_mut().is_err()
    }

    /// `Reply( data )` from another thread while the listener holds `m_mutex`: it proceeds when
    /// the listener unlocks.
    pub fn reply_when_unlocked(&self, data: Vec<u8>) {
        self.0.blocked.borrow_mut().push(data);
    }
}

/// Runs the replies blocked on the mutex once it has been released.
pub struct Unlocked<'a>(&'a LocalSync);

impl Drop for Unlocked<'_> {
    fn drop(&mut self) {
        let blocked = std::mem::take(&mut *self.0 .0.blocked.borrow_mut());
        for data in blocked {
            reply(self.0, &data);
        }
    }
}

/// A held `m_mutex`. The fields drop in order: the slot borrow (the unlock), then the replies
/// that were blocked on it.
pub struct Guard<'a> {
    slot: RefMut<'a, ReplySlot>,
    _unlocked: Unlocked<'a>,
}

impl Deref for Guard<'_> {
    type Target = ReplySlot;
    fn deref(&self) -> &ReplySlot {
        &self.slot
    }
}

impl DerefMut for Guard<'_> {
    fn deref_mut(&mut self) -> &mut ReplySlot {
        &mut self.slot
    }
}

impl ServerSync for LocalSync {
    type Guard<'a> = Guard<'a>;

    fn load_shutdown(&self) -> bool {
        self.0.shutdown.get()
    }

    fn store_shutdown(&self, value: bool) {
        self.0.shutdown.set(value);
    }

    /// Callers lock only while the mutex is free: the adapter queues a reply that would block
    /// ([`LocalSync::reply_when_unlocked`]) and nothing else can contend.
    fn lock(&self) -> Guard<'_> {
        Guard {
            slot: self.0.slot.borrow_mut(),
            _unlocked: Unlocked(self),
        }
    }

    fn wait<'a>(&'a self, guard: Guard<'a>) -> Option<Guard<'a>> {
        drop(guard);
        None
    }

    fn notify_all(&self) {}
}
