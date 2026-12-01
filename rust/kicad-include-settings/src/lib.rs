// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2020 Jon Evans <jon@craftyjon.com>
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

//! Portable port of the headers of unit [`UNIT`] at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7:
//! every enum, constant, macro, struct layout, default member initializer, default argument and
//! inline body of
//!
//! - [`json_settings`], from `include/settings/json_settings.h` (`SETTINGS_LOC`, `traceSettings`,
//!   `JSON_SETTINGS`);
//! - [`json_settings_internals`], from `include/settings/json_settings_internals.h`
//!   (`JSON_SETTINGS_INTERNALS`, an `nlohmann::json` with the original file contents);
//! - [`nested_settings`], from `include/settings/nested_settings.h` (`NESTED_SETTINGS`);
//! - [`app_settings`], from `include/settings/app_settings.h` (`APP_SETTINGS_BASE`, its nested
//!   structs, `WINDOW_STATE`, `WINDOW_SETTINGS`, `CROSS_PROBING_SETTINGS`, `CURSOR_SETTINGS`,
//!   `ARC_EDIT_MODE`, `FIELDS_TABLE_SETTINGS`);
//! - [`color_settings`], from `include/settings/color_settings.h` (`COLOR_SETTINGS`,
//!   `COLOR_MAP_PARAM`);
//! - [`common_settings`], from `include/settings/common_settings.h` (`COMMON_SETTINGS`, its nested
//!   structs and enums);
//! - [`cvpcb_settings`], from `include/settings/cvpcb_settings.h` (`CVPCB_SETTINGS`);
//! - [`environment`], from `include/settings/environment.h` (`ENV_VAR_ITEM`, `ENV_VAR_MAP`);
//! - [`kicad_settings`], from `include/settings/kicad_settings.h` (`KICAD_SETTINGS`,
//!   `LIB_OVERRIDE`, `PCM_DEFAULT_REPOSITORY_URL`).
//!
//! The settings classes' constructors, file I/O, parameter registration, migrations and other
//! out-of-line members are defined in `common/settings/*.cpp` and return [`Error::Unported`]
//! naming their owners ([`JSON_SETTINGS_CPP_UNIT`], [`APP_SETTINGS_CPP_UNIT`],
//! [`COMMON_SETTINGS_CPP_UNIT`]). An object of such a class is built here from explicitly given
//! members ([`json_settings::JsonSettings::from_members`] and the like): a fixture standing in for
//! the deferred constructor, not a port of it. [`parameters`] holds the minimum co-port of
//! `PARAM_BASE` (`include/settings/parameters.h`, unit [`PARAMETERS_H_UNIT`]) that
//! `COLOR_MAP_PARAM` derives from.
//!
//! `nlohmann::json` is the vendored library's value type; it is a host type implementing
//! [`json_settings_internals::NlohmannJson`], whose operations are exactly the library calls the
//! headers make. Members whose types belong to other unported headers are [`foreign`] slots
//! naming their owning units.

extern crate alloc;

pub mod app_settings;
pub mod color_settings;
pub mod common_settings;
pub mod cvpcb_settings;
pub mod environment;
pub mod foreign;
pub mod json_settings;
pub mod json_settings_internals;
pub mod kicad_settings;
pub mod nested_settings;
pub mod parameters;

use alloc::string::String;
use kicad_map_helpers::wx_string::WxError;

/// The unit whose headers this crate ports.
pub const UNIT: &str = "include.settings.application.ui.p001";

/// The unit owning `common/settings/json_settings.cpp` (the `JSON_SETTINGS` constructor,
/// destructor, `Load`, `Store`, the `Get`/`Set` templates, `JSON_SETTINGS_INTERNALS::
/// PointerFromString`), `nested_settings.cpp` (`NESTED_SETTINGS`) and `kicad_settings.cpp`
/// (`KICAD_SETTINGS`'s constructor and `MigrateFromLegacy`).
pub const JSON_SETTINGS_CPP_UNIT: &str = "common.settings.application.ui.p003";

/// The unit owning `common/settings/app_settings.cpp` (`APP_SETTINGS_BASE`'s constructor and
/// out-of-line members) and `color_settings.cpp` (`COLOR_SETTINGS`'s).
pub const APP_SETTINGS_CPP_UNIT: &str = "common.settings.application.ui.p001";

/// The unit owning `common/settings/common_settings.cpp` (`COMMON_SETTINGS`'s constructor,
/// destructor and out-of-line members) and `cvpcb_settings.cpp` (`CVPCB_SETTINGS`'s).
pub const COMMON_SETTINGS_CPP_UNIT: &str = "common.settings.application.ui.p002";

/// The unit owning `include/settings/parameters.h` (`PARAM_BASE` and the `PARAM` templates).
pub const PARAMETERS_H_UNIT: &str = "include.settings.application.ui.p002";

/// The unit owning `pcbnew/pcbnew_settings.h` (`PCB_VIEWERS_SETTINGS_BASE`, `CVPCB_SETTINGS`'s
/// base class, whose constructor and destructor are inline there).
pub const PCBNEW_SETTINGS_H_UNIT: &str = "pcbnew.application.ui.p066";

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
    /// The reference evaluation is undefined (a null pointer dereference); the port refuses it
    /// instead of choosing a result.
    Undefined(&'static str),
    /// A refused `wxString` allocation (the reference would throw `std::bad_alloc`).
    Wx(WxError),
    /// An `nlohmann::json::exception` the library threw: its `id` and `what()`.
    Json {
        /// `exception::id`.
        id: i32,
        /// `exception::what()`.
        what: String,
    },
    /// A host-imposed bound on a caller-controlled size (an array index the library would grow
    /// an array to); the reference would allocate or throw `std::length_error`/`bad_alloc`.
    Limit(&'static str),
    /// A refused allocation of a standard library object (the reference would throw
    /// `std::bad_alloc`).
    Alloc,
}

impl From<WxError> for Error {
    fn from(error: WxError) -> Self {
        Self::Wx(error)
    }
}

/// Shorthand for this crate's results.
pub type Result<T> = core::result::Result<T, Error>;

/// Returns the typed deferral of an out-of-line member.
pub(crate) const fn unported<T>(upstream: &'static str, unit: &'static str) -> Result<T> {
    Err(Error::Unported { upstream, unit })
}

/// Declares a scoped enumeration (`enum class`) of these headers. None declares an underlying
/// type, so it is `int`: every `int` is one of its values and the wrapper is a canonical `i32`;
/// the enumerators are associated constants in declaration order, listed with their names in
/// `NAMED`.
macro_rules! int_enum {
    (
        $(#[$meta:meta])*
        $name:ident { $( $(#[$vmeta:meta])* $variant:ident = $value:expr ),+ $(,)? }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(i32);

        #[allow(non_upper_case_globals)]
        impl $name {
            $( $(#[$vmeta])* pub const $variant: Self = Self($value); )+

            /// The enumerators in declaration order, with their names.
            pub const NAMED: &'static [(&'static str, Self)] =
                &[ $( (stringify!($variant), Self::$variant) ),+ ];

            /// `static_cast<...>( aValue )`: every `int` is a value of the enumeration.
            pub const fn new(value: i32) -> Self {
                Self(value)
            }

            /// The underlying `int` value.
            pub const fn value(self) -> i32 {
                self.0
            }

            /// Value initialisation (`T{}`): zero.
            pub const fn value_init() -> Self {
                Self(0)
            }
        }
    };
}
pub(crate) use int_enum;

/// A `std::string`: a sequence of `char` bytes (not necessarily UTF-8).
pub type StdString = alloc::vec::Vec<u8>;

/// `std::string( aBytes )`: a copy, with a refused allocation reported.
pub fn std_string(bytes: &[u8]) -> Result<StdString> {
    let mut out = StdString::new();
    out.try_reserve_exact(bytes.len())
        .map_err(|_| Error::Alloc)?;
    out.extend_from_slice(bytes);
    Ok(out)
}

#[cfg(test)]
mod tests;
