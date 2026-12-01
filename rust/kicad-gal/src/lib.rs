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

//! Portable port of KiCad's `include/gal` headers and GAL colour code at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! Unit `include.gal.application.ui.p001` owns [`color4d`]: `include/gal/color4d.h`, the legacy
//! `EDA_COLOR_T` enumeration, `StructColors` and the inline bodies of `KIGFX::COLOR4D`.
//! `wxASSERT` reaches the host's `wxOnAssert` through a typed callee.
//!
//! Unit `include.gal.application.pure.p001` ([`headers`]): `bitmap_texture.h`
//! ([`bitmap_texture`]), `compositor.h` ([`compositor`]), `cursors.h` ([`cursors`]),
//! `definitions.h` ([`definitions`]), `gal.h` (the `GAL_API` export attribute only),
//! `gal_display_options.h` ([`gal_display_options`]) and `gal_print.h` ([`gal_print`]). Inline
//! bodies, enumerations and constants are implemented; abstract classes are traits the toolkit
//! hosts implement; declarations defined in `common/gal` sources are typed
//! [`headers::HeaderError::Unported`] deferrals naming their units.
//!
//! Unit `common.gal.application.ui.p001` owns [`color4d_source`]: `common/gal/color4d.cpp`, the
//! out-of-line members the header declares (string, `wxColour`, HSV/HSL and JSON conversions,
//! comparisons, the static colours and `colorRefs()`). Its toolkit service (`wxColour`'s string
//! parser) is a typed host callee; `KiROUND`'s overflow report uses the accepted math host and
//! `std::pow` the accepted glibc port. The same unit owns [`bitmap_texture_source`]
//! (`common/gal/bitmap_texture.cpp`, over a `wxImage` host, with the wxWidgets 3.2.4
//! `wxImage::Scale` it reaches in [`wx_image`]), [`cursors_source`]
//! (`common/gal/cursors.cpp`: the cursor table and `CURSOR_STORE`, over a toolkit host, deferring
//! at `Pgm()`) and [`gal_display_options_source`] (`common/gal/gal_display_options.cpp`).
//!
//! `double` arithmetic follows the operand order of the bound reference build through a private
//! SSE2 model, so results agree bit for bit natively and on `wasm32-unknown-unknown`.

extern crate alloc;

pub mod bitmap_texture;
pub mod bitmap_texture_source;
pub mod color4d;
pub mod color4d_source;
pub mod compositor;
pub mod cursors;
pub mod cursors_source;
pub mod definitions;
pub mod gal_display_options;
pub mod gal_display_options_source;
pub mod gal_print;
pub mod headers;
mod sse2;
pub mod wx_image;

pub use color4d::{
    deferred_assert, Color4D, EdaColor, GalError, GalResult, OnAssert, StructColors, WxAssert, UNIT,
};
pub use color4d_source::{
    color_refs, JsonTypeError, JsonValue, StreamInsertError, WxColourHost, COLOR_REFS,
};

pub use headers::{HeaderError, HeaderResult, HEADERS_UNIT};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod header_tests;

#[cfg(test)]
mod common_gal_source_tests;
