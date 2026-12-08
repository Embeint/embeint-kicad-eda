// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
//! Portable PCB model types. Hosts, rendering and GUI state live outside this crate.
pub mod stackup;
pub mod teardrop;
