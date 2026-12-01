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

//! Portable port of KiCad's IDFv3 header types at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7, unit `common.io.idf.application.pure.p001`:
//! `common/io/idf/idf_common.h`, `idf_helpers.h` and `idf_outlines.h`.
//!
//! - [`idf3`]: the `IDF3` namespace's enumerations (scoped, so each holds every `int`) and its
//!   free functions;
//! - [`common`]: `IDF_ERROR`, `IDF_NOTE`, `IDF_DRILL_DATA`, `IDF_POINT`, `IDF_SEGMENT` and
//!   `IDF_OUTLINE`;
//! - [`helpers`]: the `idf_helpers.h` constants and parsing/formatting functions;
//! - [`outlines`]: `BOARD_OUTLINE` and its subclasses.
//!
//! # What is ported here and what is deferred
//!
//! The unit owns the inline bodies of the three headers: the `IDF_POINT` constructors, every
//! inline member of `IDF_OUTLINE` (constructor, destructor, `Clear`, `size`, `empty`, `front`,
//! `back`, `begin`, `end`), `IDF_DRILL_DATA::GetDrillOwner` and `BOARD_OUTLINE::GetError`, plus
//! the macros and enumerations. Every out-of-line member returns [`IdfError::Unported`] naming
//! its owner: `idf_common.cpp` and `idf_helpers.cpp` are
//! [`IDF_COMMON_UNIT`] (`common.io.idf.application.thin.replacement.p001`), and `idf_outlines.cpp`
//! is split between [`IDF_OUTLINES_P001_UNIT`] (lines 1-2000) and [`IDF_OUTLINES_P002_UNIT`]
//! (lines 2001-3655).
//!
//! A class whose constructors are all out of line (`IDF_NOTE`, `IDF_DRILL_DATA`,
//! `BOARD_OUTLINE` and its subclasses) also has `from_members`, a fixture standing in for the
//! deferred constructor that takes every member. It is not a constructor port.
//!
//! # Representation
//!
//! `std::string` is a byte vector (`Vec<u8>`): it may hold any byte, NUL included. An owning
//! `IDF_SEGMENT*` or `IDF_OUTLINE*` in a `std::list` is a `Box` in a `Vec`: every genuine path
//! that adds one dereferences it first (`IDF_OUTLINE::push` reads `item->IsCircle()`), so no
//! list holds a null pointer, and `delete` of each element front to back is the `Vec`'s drop
//! order. The `IDF3_BOARD*` parent of an outline (`idf_parser.h`, unit
//! `common.io.idf.application.pure.p002`) is a type parameter supplied by that port. Stream
//! parameters (`std::istream&`, `std::ostream&`) of deferred members are type parameters too:
//! the owners of those bodies choose the stream model.

pub mod common;
pub mod helpers;
pub mod idf3;
pub mod outlines;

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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdfError {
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
