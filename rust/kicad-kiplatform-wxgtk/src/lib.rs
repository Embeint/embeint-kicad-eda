// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![no_std]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

//! Portable port of KiCad's `libs/kiplatform/port/wxgtk` sources at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! - [`pointer_constraints`]: the wayland-scanner output
//!   `wayland-pointer-constraints-unstable-v1.c` and `.h` (unit [`UNIT`]): the protocol's
//!   interface tables and the client-side request and listener wrappers over libwayland-client.
//!
//! `touchpad.cpp`, `ui.cpp` and `webview.cpp` of the same directory are unit
//! [`owners::PORT_WXGTK_UI`] and are not ported here.

pub mod pointer_constraints;

/// The unit that owns `libs/kiplatform/port/wxgtk/wayland-pointer-constraints-unstable-v1.{c,h}`.
pub const UNIT: &str = "libs.kiplatform.port.wxgtk.application.pure.p001";

/// Units related to this crate's sources.
pub mod owners {
    /// `libs/kiplatform/port/wxgtk/{touchpad,ui,webview}.cpp`, the callers of the
    /// pointer-constraints wrappers (`ui.cpp` locks and confines the pointer on Wayland).
    pub const PORT_WXGTK_UI: &str = "libs.kiplatform.port.wxgtk.application.ui.p001";
}
