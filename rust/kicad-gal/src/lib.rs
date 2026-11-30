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

//! Portable port of KiCad's GAL colour code at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! Unit `include.gal.application.ui.p001` owns [`color4d`]: `include/gal/color4d.h`, the legacy
//! `EDA_COLOR_T` enumeration, `StructColors` and the inline bodies of `KIGFX::COLOR4D`.
//! `wxASSERT` reaches the host's `wxOnAssert` through a typed callee.
//!
//! Unit `common.gal.application.ui.p001` owns [`color4d_source`]: `common/gal/color4d.cpp`, the
//! out-of-line members the header declares (string, `wxColour`, HSV/HSL and JSON conversions,
//! comparisons, the static colours and `colorRefs()`). Its toolkit service (`wxColour`'s string
//! parser) is a typed host callee; `KiROUND`'s overflow report uses the accepted math host and
//! `std::pow` the accepted glibc port.
//!
//! `double` arithmetic follows the operand order of the bound reference build through a private
//! SSE2 model, so results agree bit for bit natively and on `wasm32-unknown-unknown`.

extern crate alloc;

pub mod color4d;
pub mod color4d_source;
mod sse2;

pub use color4d::{
    deferred_assert, Color4D, EdaColor, GalError, GalResult, OnAssert, StructColors, WxAssert, UNIT,
};
pub use color4d_source::{
    color_refs, JsonTypeError, JsonValue, StreamInsertError, WxColourHost, COLOR_REFS,
};

#[cfg(test)]
mod tests;
