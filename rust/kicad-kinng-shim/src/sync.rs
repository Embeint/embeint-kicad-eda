// SPDX-License-Identifier: GPL-3.0-or-later
//! A single-threaded [`ServerSync`]: the control state of a server whose listener the adapter
//! runs itself. `wait` suspends the listener (there is no other thread to notify it), and a
//! `Reply` that another thread would make while the listener holds `m_mutex` is queued and runs
//! when the guard drops, as a thread blocked on the mutex proceeds once it is unlocked. After an
//! unlock by the listener's own code (not inside the wait), an unlock hook runs: the adapter's
//! `unlocked` barrier.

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
    /// The listener's own code is running (not the callback, not another thread's operation).
    listener: Cell<bool>,
    /// The guard is being released inside `wait`.
    waiting: Cell<bool>,
    /// Runs after an unlock by the listener's own code.
    on_unlock: RefCell<Option<Rc<dyn Fn()>>>,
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

    /// Marks whether the listener's own code is what runs now; returns the previous value.
    pub fn set_listener(&self, running: bool) -> bool {
        self.0.listener.replace(running)
    }

    /// The hook to run after the listener's own unlocks.
    pub fn set_unlock_hook(&self, hook: Rc<dyn Fn()>) {
        *self.0.on_unlock.borrow_mut() = Some(hook);
    }
}

/// Runs the replies blocked on the mutex once it has been released.
pub struct Unlocked<'a>(&'a LocalSync);

impl Drop for Unlocked<'_> {
    fn drop(&mut self) {
        let control = &self.0 .0;
        // What follows is other threads (or the barrier they are held at), not the listener.
        let listener = control.listener.replace(false);
        let blocked = std::mem::take(&mut *control.blocked.borrow_mut());
        for data in blocked {
            reply(self.0, &data);
        }
        if listener && !control.waiting.get() {
            let hook = control.on_unlock.borrow().clone();
            if let Some(hook) = hook {
                hook();
            }
        }
        control.listener.set(listener);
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
        self.0.waiting.set(true);
        drop(guard);
        self.0.waiting.set(false);
        None
    }

    fn notify_all(&self) {}
}
