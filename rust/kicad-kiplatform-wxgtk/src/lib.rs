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
//! - [`ui`], [`touchpad`] and [`webview`]: `ui.cpp`, `touchpad.cpp` and `webview.cpp` (unit
//!   [`UI_UNIT`]), the Linux/GTK bodies of `KIPLATFORM::UI` and `KIPLATFORM::WEBVIEW`. Every
//!   GTK/GDK/GLib/X11/Wayland/WebKitGTK/wxWidgets call they make is a method of the typed host
//!   boundary [`host::WxgtkHost`]; the Wayland requests go through the accepted wrappers of
//!   [`pointer_constraints`].

extern crate alloc;

pub mod host;
pub mod pointer_constraints;
pub mod touchpad;
pub mod ui;
pub mod webview;

/// The unit that owns `libs/kiplatform/port/wxgtk/wayland-pointer-constraints-unstable-v1.{c,h}`.
pub const UNIT: &str = "libs.kiplatform.port.wxgtk.application.pure.p001";

/// The unit that owns `libs/kiplatform/port/wxgtk/{touchpad,ui,webview}.cpp`.
pub const UI_UNIT: &str = owners::PORT_WXGTK_UI;

/// Units related to this crate's sources.
pub mod owners {
    /// `libs/kiplatform/port/wxgtk/{touchpad,ui,webview}.cpp`, the callers of the
    /// pointer-constraints wrappers (`ui.cpp` locks and confines the pointer on Wayland).
    pub const PORT_WXGTK_UI: &str = "libs.kiplatform.port.wxgtk.application.ui.p001";
}
