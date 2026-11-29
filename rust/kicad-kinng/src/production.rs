// SPDX-License-Identifier: GPL-3.0-or-later
//! The production nng host: not yet implemented, a typed deferral.
//!
//! KiCad links the C nng library; the port's shipped host is native Rust instead: a REP0
//! listener over nng's IPC transport (Unix socket / Windows named pipe) beside `embeint-ipc`'s
//! `nng` module, which already speaks the transport's framing for REQ0, wire-tested against
//! pynng and real nng. That listener needs sockets and threads, so it cannot live in this
//! portable crate. Until it exists, [`NativeRep0Host::open`] defers with [`Unported`];
//! [`NativeRep0Host`] has no values, so no server can run on it by accident.

use core::num::NonZeroI32;

use crate::nng::{LogTrace, NngHost, NngSize, NngStatus, Received};

/// A call the portable build cannot make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unported {
    pub upstream: &'static str,
    pub unit: &'static str,
}

/// The native REP0-over-IPC nng host (follow-up work).
#[derive(Debug)]
pub enum NativeRep0Host {}

impl NativeRep0Host {
    /// Opens the host for `url` (KiCad's `ipc://` API endpoint).
    pub fn open(_url: &[u8]) -> Result<Self, Unported> {
        // UNPORTED(libs.kinng.src.application.ui.p001): nng_rep0_open
        Err(Unported {
            upstream: "nng_rep0_open",
            unit: crate::SOURCE_UNIT,
        })
    }
}

impl NngHost for NativeRep0Host {
    type Socket = u32;
    type Listener = u32;
    type Buffer = alloc::vec::Vec<u8>;

    fn rep0_open(&mut self) -> Result<u32, NonZeroI32> {
        match *self {}
    }
    fn listener_create(&mut self, _: u32, _: &[u8]) -> Result<u32, NonZeroI32> {
        match *self {}
    }
    fn socket_set_ms(&mut self, _: u32, _: &str, _: i32) -> NngStatus {
        match *self {}
    }
    fn listener_start(&mut self, _: u32, _: i32) -> NngStatus {
        match *self {}
    }
    fn recv(&mut self, _: u32, _: i32) -> Received<Self::Buffer> {
        match *self {}
    }
    fn buffer_bytes<'a>(&'a self, _: &'a Self::Buffer, _: NngSize) -> &'a [u8] {
        match *self {}
    }
    fn free(&mut self, _: Option<Self::Buffer>, _: NngSize) {
        match *self {}
    }
    fn send(&mut self, _: u32, _: &[u8], _: i32) -> NngStatus {
        match *self {}
    }
    fn close(&mut self, _: u32) -> NngStatus {
        match *self {}
    }
}

impl LogTrace for NativeRep0Host {
    fn log_trace(&mut self, _: &str, _: &str) {
        match *self {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_production_host_defers_to_the_follow_up() {
        assert_eq!(
            NativeRep0Host::open(b"ipc:///tmp/kicad/api.sock").err(),
            Some(Unported {
                upstream: "nng_rep0_open",
                unit: crate::SOURCE_UNIT,
            })
        );
    }
}
