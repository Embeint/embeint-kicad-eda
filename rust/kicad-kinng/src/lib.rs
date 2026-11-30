// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![no_std]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

//! Portable port of KiCad's `libs/kinng` at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7:
//! `KINNG_REQUEST_SERVER`, the request/reply server KiCad's IPC API listens on.
//!
//! - [`server`]: the class (`libs/kinng/include/kinng.h`, unit [`HEADER_UNIT`]) and its
//!   out-of-line bodies (`libs/kinng/src/kinng.cpp`, unit [`SOURCE_UNIT`]).
//! - [`nng`]: the nng library calls those bodies make, as a typed host trait. What nng then
//!   does (sockets, transports, the REP0 protocol) is the host's, not re-implemented here.
//! - [`production`]: the shipped host, a native REP0-over-IPC listener; a typed deferral until
//!   that follow-up lands.
//!
//! Portable code opens no socket and starts no thread. The C++ class runs `listenThread()` on
//! its own `std::thread`; here the listener is a resumable state the host runs, and the state
//! that `Reply` and `Stop` share with it (`m_shutdown`, `m_mutex`, `m_replyReady` and the reply
//! members) is a host-provided handle ([`server::ServerSync`]), so the same KiCad logic can run
//! on a native host's thread with concurrent `Reply`/`Stop`, or be replayed deterministically
//! at any chosen interleaving.

extern crate alloc;

pub mod nng;
pub mod production;
pub mod server;

/// The unit that owns `libs/kinng/include/kinng.h`.
pub const HEADER_UNIT: &str = "libs.kinng.include.application.pure.p001";
/// The unit that owns `libs/kinng/src/kinng.cpp`.
pub const SOURCE_UNIT: &str = "libs.kinng.src.application.ui.p001";
