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

//! Portable port of KiCad `common/` sources at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! Unit `common.application.pure.p001`:
//!
//! - `common/dpi_scaling.cpp`: the three static `DPI_SCALING` limits ([`dpi_scaling`]);
//! - `common/executable_names.cpp`: the six executable name constants, in both of the
//!   file's preprocessor configurations ([`executable_names`]);
//! - `common/locale_io.cpp`: the `LOCALE_IO` constructor and destructor, in both of the
//!   file's configurations, with the process-global state they share passed in and the C
//!   library and wxWidgets calls made through a typed host ([`locale_io`]);
//! - `common/lseq.cpp`: `LSEQ::TestLayers` ([`lseq`]).
//!
//! [`layer_ids`] and the `LSEQ` type of [`lseq`] are minimum co-ports of declarations
//! owned by the header units (see [`HEADER_UNITS`]); those units adopt them as their
//! port.

extern crate alloc;

pub mod application_utilities;

pub mod dpi_scaling;
pub mod executable_names;
pub mod layer_ids;
pub mod locale_io;
pub mod lseq;
pub mod pcb_track_types;
pub mod ui_events;

/// The unit record's `rust_module`: the four ported sources of the unit.
pub mod p001 {
    pub use crate::{dpi_scaling, executable_names, locale_io, lseq};
}

/// The port unit implemented by this crate.
pub const UNIT: &str = "common.application.pure.p001";

/// The units owning the headers whose declarations are first co-ported here:
/// `include/layer_ids.h` (`PCB_LAYER_ID`) and `include/lseq.h` (`LSEQ`'s
/// constructors).
pub const HEADER_UNITS: [&str; 2] = [
    "include.application.ui.p009",
    "include.application.pure.p004",
];
pub mod numeric_format;
