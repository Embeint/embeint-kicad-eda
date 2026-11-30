// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]

//! Portable port of KiCad's symbol, footprint and design block library tables at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! This crate starts with unit `include.libraries.application.thin.replacement.p001`, the
//! inline bodies of `include/libraries/library_table.h`: the table type and scope enumerations,
//! [`library_table::LibraryError`] (`LIBRARY_ERROR`) and `LIBRARY_TABLE_OK`, the result alias
//! `LIBRARY_RESULT`, [`library_table::LibraryTableRow`] (`LIBRARY_TABLE_ROW`) and
//! [`library_table::LibraryTable`] (`LIBRARY_TABLE`). See the [`library_table`] module for the
//! shape later library-table units build on.
//!
//! Unit `include.libraries.application.ui.p001` ([`LIBRARY_MANAGER_UNIT`]) adds the inline
//! bodies and class layouts of `include/libraries/library_manager.h` in the [`library_manager`]
//! module: the load status types, the library cache entry `LIB_DATA`, the adapter interface
//! `LIBRARY_MANAGER_ADAPTER` and `LIBRARY_MANAGER`.
//!
//! Out-of-line bodies belong to the units named in [`LIBRARY_TABLE_CPP_UNIT`]
//! (`library_table.cpp`, and `library_manager.cpp` from line 2041) and
//! [`LIBRARY_MANAGER_CPP_UNIT`] (`library_manager.cpp` up to line 2040); their methods return
//! [`LibraryTableError::Unported`] naming the owner. The crate does no I/O and runs no threads:
//! file names, output formatters, projects, windows and load tasks are host objects.

extern crate alloc;

pub mod library_manager;
pub mod library_table;

/// The `library_table.h` unit ([`library_table`]).
pub const UNIT: &str = "include.libraries.application.thin.replacement.p001";

/// The `library_manager.h` unit ([`library_manager`]).
pub const LIBRARY_MANAGER_UNIT: &str = "include.libraries.application.ui.p001";

/// The unit owning `common/libraries/library_table.cpp` (with `library_table_parser.cpp` and
/// part of `library_manager.cpp`): `LIBRARY_TABLE_ROW::TABLE_TYPE_NAME`, `operator==` and
/// `GetOptionsMap`, and every `LIBRARY_TABLE` member that is not inline in the header.
pub const LIBRARY_TABLE_CPP_UNIT: &str = "common.libraries.application.ui.p003";

/// The unit owning `common/libraries/library_manager.cpp` lines 1-2040: the `LIBRARY_MANAGER`
/// members and the `LIBRARY_MANAGER_ADAPTER` constructor, destructor and members up to
/// `RunPreload`.
pub const LIBRARY_MANAGER_CPP_UNIT: &str = "common.libraries.application.ui.p002";

/// The unit records' `rust_module`s.
pub mod include_libraries {
    pub use crate::library_manager;
    pub use crate::library_table;
}

/// Why a library table operation did not produce the reference result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryTableError {
    /// The port could not allocate a copy the reference would allocate (where the reference
    /// would throw `std::bad_alloc`).
    Alloc { upstream: &'static str },
    /// The body is out-of-line in a unit whose port is not available yet.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

impl core::fmt::Display for LibraryTableError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Alloc { upstream } => write!(formatter, "{upstream} could not allocate"),
            Self::Unported { upstream, unit } => {
                write!(formatter, "{upstream} is unported ({unit})")
            }
        }
    }
}
