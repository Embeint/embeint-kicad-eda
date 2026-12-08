// SPDX-License-Identifier: GPL-3.0-or-later
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]
//! Portable fabrication helpers at KiCad pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
pub mod fab_model;
pub mod u3d;
