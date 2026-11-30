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

//! Portable port of headers of unit [`UNIT`] at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! The unit's record lists eight headers. This crate ports the inline bodies, enums, constants
//! and macros of three of them, whole:
//!
//! - [`page_info`]: `include/page_info.h` (`PAGE_INFO`, `PAGE_SIZE_TYPE`, the page size limit
//!   macros).
//! - [`printout`]: `include/printout.h` (`PRINTOUT_SETTINGS`).
//! - [`logging`]: `include/logging.h` (`WX_LOG_TRACE_ONLY`), whose `wxLogInterposerTemp` base
//!   is wxWidgets library code reached through the typed host [`logging::LogHost`].
//!
//! Members declared in these headers but defined in `common/page_info.cpp` or
//! `common/printout.cpp` return [`Error::Unported`] naming [`PAGE_INFO_CPP_UNIT`] or
//! [`PRINTOUT_CPP_UNIT`]. The remaining headers of the unit (`lib_tree_model_adapter.h`,
//! `lockfile.h`, `origin_viewitem.h`, `panel_hotkeys_editor.h`, `pcb_base_frame.h`) are not
//! ported here; the unit record lists them as remaining work.

extern crate alloc;

pub mod logging;
pub mod page_info;
pub mod printout;

use kicad_map_helpers::wx_string::WxError;

/// The unit whose headers this crate ports.
pub const UNIT: &str = "include.application.ui.p010";

/// The unit owning `common/page_info.cpp` (the `PAGE_INFO` constructors, `SetType`,
/// `GetTypeAsString`, `IsCustom`, `SetPortrait`, `SetWidthMils`, `SetHeightMils`,
/// `SetCustomWidthMils`, `SetCustomHeightMils`, `Format`, `GetPageFormatsList`,
/// `updatePortrait` and the static `standardPageSizes`, `s_user_width` and `s_user_height`).
pub const PAGE_INFO_CPP_UNIT: &str = "common.application.ui.p029";

/// The unit owning `common/printout.cpp` (`PRINTOUT_SETTINGS::Save` and `Load`).
pub const PRINTOUT_CPP_UNIT: &str = "common.application.ui.p030";

/// Why a body did not complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A call into code no accepted unit implements (`// UNPORTED(<unit>): <symbol>`).
    Unported {
        /// The C++ symbol.
        upstream: &'static str,
        /// The unit that owns it.
        unit: &'static str,
    },
    /// The reference evaluation is undefined (a floating-point to integer conversion whose
    /// truncated value is not representable, an enumeration value outside its range); the port
    /// refuses it instead of choosing a result.
    Undefined(&'static str),
    /// A refused `wxString` allocation (the reference would throw `std::bad_alloc`).
    Wx(WxError),
    /// The host could not answer a call (a scripted host without a reply). A native host never
    /// returns it.
    Host(&'static str),
}

impl From<WxError> for Error {
    fn from(error: WxError) -> Self {
        Self::Wx(error)
    }
}

/// Shorthand for this crate's results.
pub type Result<T> = core::result::Result<T, Error>;

/// `static_cast<int>( aValue )` (an implicit floating-integral conversion) of a `double`:
/// defined only when the value truncated toward zero is representable in `int`
/// ([conv.fpint]), so NaN, infinities and values at or beyond `2^31` or at or below
/// `-2^31 - 1` are refused.
pub fn double_to_int(value: f64) -> Result<i32> {
    if value > -2_147_483_649.0 && value < 2_147_483_648.0 {
        // In range, so the truncating conversion is exact C++ semantics.
        Ok(value as i32)
    } else {
        Err(Error::Undefined("double to int conversion out of range"))
    }
}

#[cfg(test)]
mod tests;
