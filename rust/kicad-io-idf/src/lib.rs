// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2013-2017  Cirilo Bernardo
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]

//! Portable IDFv3 canonical types at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//! The accepted header unit owns the inline methods and enumerations. The common/helper
//! source unit adds all 49 definitions in `idf_common.cpp` and `idf_helpers.cpp`:
//! constructors, geometry, outline ownership, parsing, formatting and source exceptions.
//!
//! [`stream`] exposes input/output services and classic-locale memory implementations.
//! Quoted tokens use the reference's initial C-locale wx conversion and the accepted
//! string unescaper. Production locale/stream-buffer binding remains partial; no filesystem,
//! global locale or GUI state enters this crate. The diagnostic source paths are explicitly
//! mapped at native compilation for these two owned files and retained in source errors.
//!
//! [`outlines`] still defers out-of-line bodies to [`IDF_OUTLINES_P001_UNIT`] (lines
//! 1-2000 of `idf_outlines.cpp`) and [`IDF_OUTLINES_P002_UNIT`] (lines 2001-3655).
//! Existing `from_members` header fixtures remain distinct from genuine source constructors.
//!
//! `std::string` is a byte vector, including embedded NULs. An [`common::IdfOutline`]
//! owns optional boxed segments; [`common::IdfOutline::push`] takes an ownership slot and
//! transfers it only on success. Its owning container cannot be cloned. Rust borrows
//! constrain live aliases; null dereferences and undefined C++ casts are explicit errors.

pub mod common;
pub mod helpers;
pub mod idf3;
pub mod outlines;
mod source_sites;
pub mod stream;

/// The unit record's `rust_module`: every module of the unit.
pub mod common_io_idf {
    pub use crate::{common, helpers, idf3, outlines};
}

/// This unit's identifier in the port records.
pub const UNIT: &str = "common.io.idf.application.pure.p001";

/// The unit owning `common/io/idf/idf_common.cpp` and `idf_helpers.cpp`.
pub const IDF_COMMON_UNIT: &str = "common.io.idf.application.thin.replacement.p001";

/// The unit owning `common/io/idf/idf_outlines.cpp` lines 1-2000 (`BOARD_OUTLINE`,
/// `OTHER_OUTLINE`, and `ROUTE_OUTLINE`'s constructor and `SetLayers`).
pub const IDF_OUTLINES_P001_UNIT: &str = "common.io.idf.application.ui.p001";

/// The unit owning `common/io/idf/idf_outlines.cpp` lines 2001-3655 (the rest of
/// `ROUTE_OUTLINE`, `PLACE_OUTLINE`, the keepouts, `GROUP_OUTLINE` and `IDF3_COMP_OUTLINE`).
pub const IDF_OUTLINES_P002_UNIT: &str = "common.io.idf.application.ui.p002";

/// Why an operation of this crate did not complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdfError {
    /// A genuine source IDF_ERROR, including its full public message bytes.
    Source { message: Vec<u8> },
    /// An explicit portable resource limit.
    Limit { operation: &'static str },
    /// The body is out of line and belongs to another unit.
    Unported {
        /// The C++ symbol.
        upstream: &'static str,
        /// The owning unit.
        unit: &'static str,
    },
    /// The C++ evaluation is undefined (for example `std::list::front` of an empty list).
    Undefined {
        /// The operation that would reach undefined behaviour.
        operation: &'static str,
    },
}

impl core::fmt::Display for IdfError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Source { message } => write!(f, "{}", String::from_utf8_lossy(message)),
            Self::Limit { operation } => write!(f, "resource limit: {operation}"),
            Self::Unported { upstream, unit } => write!(f, "unported: {upstream} ({unit})"),
            Self::Undefined { operation } => write!(f, "undefined: {operation}"),
        }
    }
}

/// The deferral of an out-of-line body.
pub(crate) fn unported<T>(upstream: &'static str, unit: &'static str) -> Result<T, IdfError> {
    Err(IdfError::Unported { upstream, unit })
}

#[cfg(test)]
mod tests;
