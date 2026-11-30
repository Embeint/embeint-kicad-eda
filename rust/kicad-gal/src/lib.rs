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

//! Portable port of KiCad's `include/gal` headers at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! Unit `include.gal.application.ui.p001`: `include/gal/color4d.h`, the legacy
//! `EDA_COLOR_T` enumeration, `StructColors` and `KIGFX::COLOR4D` ([`color4d`]).
//!
//! Unit `include.gal.application.pure.p001` ([`headers`]): `bitmap_texture.h`
//! ([`bitmap_texture`]), `compositor.h` ([`compositor`]), `cursors.h` ([`cursors`]),
//! `definitions.h` ([`definitions`]), `gal.h` (the `GAL_API` export attribute only),
//! `gal_display_options.h` ([`gal_display_options`]) and `gal_print.h` ([`gal_print`]). Inline
//! bodies, enumerations and constants are implemented; abstract classes are traits the toolkit
//! hosts implement; declarations defined in `common/gal` sources are typed
//! [`headers::HeaderError::Unported`] deferrals naming their units.
//!
//! The colour header's inline bodies are implemented; its out-of-line declarations, defined in
//! `common/gal/color4d.cpp` (unit `common.gal.application.ui.p001`), are typed
//! [`color4d::GalError::Unported`] deferrals. `wxASSERT` reaches the host's `wxOnAssert`
//! through a typed callee. `double` arithmetic follows the operand order of the bound
//! reference build through a private SSE2 model, so results agree bit for bit natively and on
//! `wasm32-unknown-unknown`.

extern crate alloc;

pub mod bitmap_texture;
pub mod color4d;
pub mod compositor;
pub mod cursors;
pub mod definitions;
pub mod gal_display_options;
pub mod gal_print;
pub mod headers;
mod sse2;

pub use color4d::{
    deferred_assert, Color4D, EdaColor, GalError, GalResult, OnAssert, StructColors, WxAssert, UNIT,
};

pub use headers::{HeaderError, HeaderResult, HEADERS_UNIT};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod header_tests;
