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

//! Portable port of KiCad's IO plugin base at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! This crate starts with unit `include.io.generated.ui.p001`, the inline bodies of
//! `include/io/io_base.h`: [`io_base::IoFileDesc`] (`IO_BASE::IO_FILE_DESC`) and
//! [`io_base::IoBase`], the object-safe trait every schematic, board and library file plugin
//! (`SCH_IO`, `PCB_IO` and their subclasses) implements in place of deriving from `IO_BASE`.
//! The members every plugin carries are [`io_base::IoBaseState`].
//!
//! The unit's `generated` source category is a false positive of the extractor's
//! `"_base." in path` test, which targets wxFormBuilder `*_base.cpp/.h` output:
//! `io_base.h` is hand-written application code (`port/findings/io-base-header-port.md`).
//!
//! Out-of-line bodies (`common/io/io_base.cpp`) belong to the unit named in
//! [`IO_BASE_CPP_UNIT`]; their trait methods return [`IoError::Unported`] naming it. The
//! crate does no I/O: reporters, progress reporters, windows and configuration dialogs are
//! host objects, which the plugin sees as the handles of [`io_base`].

extern crate alloc;

pub mod common_io;
pub mod easyeda;
pub mod easyedapro;
pub mod io_base;
pub mod pads;
mod rapidcsv_compat;
/// Source-owned report-mask formatting on the canonical Severity declarations.
pub mod report_severity;

/// The unit this crate ports so far.
pub const UNIT: &str = "include.io.generated.ui.p001";

/// The unit owning `common/io/io_base.cpp` (`IO_FILE_DESC::FileFilter`, `CanReadLibrary`,
/// `CreateLibrary`, `DeleteLibrary`, `IsLibraryWritable`, `GetLibraryOptions`, `Report`,
/// `AdvanceProgressPhase`).
pub const IO_BASE_CPP_UNIT: &str = "common.io.generated.ui.p001";

/// The unit owning `include/widgets/report_severity.h` (`SEVERITY`), whose enumeration is
/// co-ported here as [`io_base::Severity`].
pub const REPORT_SEVERITY_UNIT: &str = "include.widgets.application.pure.p001";

/// The unit record's `rust_module`.
pub mod include_io {
    pub use crate::io_base;
}

/// Why an IO operation did not produce the reference result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IoError {
    /// The port could not allocate a copy the reference would allocate (where the reference
    /// would throw `std::bad_alloc`).
    Alloc { upstream: &'static str },
    /// The body is out-of-line in a unit whose port is not available yet.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

impl core::fmt::Display for IoError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Alloc { upstream } => write!(formatter, "{upstream} could not allocate"),
            Self::Unported { upstream, unit } => {
                write!(formatter, "{upstream} is unported ({unit})")
            }
        }
    }
}
