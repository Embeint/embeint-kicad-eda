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

//! Portable port of unit `include.gal.application.ui.p001` at KiCad pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7: `include/gal/color4d.h`, the legacy
//! `EDA_COLOR_T` enumeration, `StructColors` and `KIGFX::COLOR4D` ([`color4d`]).
//!
//! The header's inline bodies are implemented; its out-of-line declarations, defined in
//! `common/gal/color4d.cpp` (unit `common.gal.application.ui.p001`), are typed
//! [`color4d::GalError::Unported`] deferrals. `wxASSERT` reaches the host's `wxOnAssert`
//! through a typed callee. `double` arithmetic follows the operand order of the bound
//! reference build through a private SSE2 model, so results agree bit for bit natively and on
//! `wasm32-unknown-unknown`.

extern crate alloc;

pub mod color4d;
mod sse2;

pub use color4d::{
    deferred_assert, Color4D, EdaColor, GalError, GalResult, OnAssert, StructColors, WxAssert, UNIT,
};

#[cfg(test)]
mod tests;
