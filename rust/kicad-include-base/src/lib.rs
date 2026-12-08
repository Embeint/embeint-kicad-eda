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

//! Portable port of the headers of unit [`UNIT`] at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! One module per header of the record:
//!
//! - [`three_d_enums`] ports `include/3d_enums.h` (the 3D viewer's enum classes).
//! - [`array_axis`] ports `include/array_axis.h` (`ARRAY_AXIS::NUMBERING_TYPE`,
//!   `TypeIsNumeric` and the source bodies of `common/array_axis.cpp`; item numbering
//!   retains the actual-owner AlphabeticFromIndex deferral).
//! - [`array_options`] ports `include/array_options.h` (`ARRAY_OPTIONS` with its inline members,
//!   `TRANSFORM`, the `ARRAY_GRID_OPTIONS` and `ARRAY_CIRCULAR_OPTIONS` constructors).
//! - [`base_set`] ports `include/base_set.h` (`BASE_SET` over the `sul::dynamic_bitset<uint64_t>`
//!   storage it derives from, its iterators, operators and `std::hash<BASE_SET>`).
//! - [`base_units`] re-exports `include/base_units.h` (`EDA_IU_SCALE`, the scales and
//!   `ARC_LOW_DEF`/`ARC_HIGH_DEF`) from `kicad_math::base_units`, where it is ported so that
//!   `kicad-math` reads it without a dependency cycle.
//! - [`bitmap_tracing`] ports `include/bitmap_tracing.h` (declarations only, deferred).
//! - `include/bitmaps.h` only includes `bitmaps/bitmaps_list.h` and `bitmaps/bitmap_types.h`,
//!   which belong to other units; it declares nothing of its own.
//! - [`board_design_settings_defaults`] ports `include/board_design_settings_defaults.h` (its
//!   macros as constants).
//! - [`build_version`] ports `include/build_version.h` (declarations with
//!   `GetVersionInfoData`'s default arguments).
//! - [`clipboard`] ports `include/clipboard.h` (`CLIPBOARD_MIME_DATA` and the declarations, with
//!   `AddPngToClipboardData`'s default argument).
//! - [`column_formatter`] ports `include/column_formatter.h` (`COLUMN_FORMATTER::BOOL_FORMAT`, its
//!   constructor and destructor).
//! - [`common`] ports `include/common.h` (`RESOLUTION_CONTEXT` and the declarations with their
//!   default arguments).
//! - [`config_map`] ports `include/config_map.h` (`UTIL::CFG_MAP`, `GetConfigForVal`,
//!   `GetValFromConfig`).
//!
//! Members declared here but defined in another unit's source return [`Error::Unported`]
//! naming that unit (each call site carries `// UNPORTED(<unit>): <symbol>`).
//!
//! The sibling crate `kicad-include-pure` ports unit `include.application.pure.p003` (other
//! `include/` headers); the two units share no header, so they are separate crates.

extern crate alloc;

pub mod array_axis;
pub mod array_options;
pub mod base_set;
pub mod bitmap_tracing;
pub mod board_design_settings_defaults;
pub mod build_version;
pub mod clipboard;
pub mod column_formatter;
pub mod common;
pub mod config_map;
pub mod host;
pub mod three_d_enums;

pub use kicad_math::base_units;

use kicad_map_helpers::wx_string::WxError;
use kicad_math::base_units::BaseUnitsError;

/// The unit whose headers this crate ports.
pub const UNIT: &str = "include.application.pure.p001";

/// The unit owning `common/array_axis.cpp` (the `ARRAY_AXIS` members).
pub const ARRAY_AXIS_UNIT: &str = "common.application.thin.replacement.p001";

/// The unit owning `common/array_options.cpp` (the `ARRAY_GRID_OPTIONS` and
/// `ARRAY_CIRCULAR_OPTIONS` overrides).
pub const ARRAY_OPTIONS_UNIT: &str = "common.application.ui.p001";

/// The unit owning `common/bitmap_tracing.cpp` and `common/build_version.cpp`.
pub const BITMAP_BUILD_VERSION_UNIT: &str = "common.application.ui.p002";

/// The unit owning `common/clipboard.cpp`, `common/column_formatter.cpp` and
/// `common/common.cpp`.
pub const CLIPBOARD_COMMON_UNIT: &str = "common.application.ui.p003";

/// The unit owning `common/searchhelpfilefullpath.cpp` (`SearchHelpFileFullPath`).
pub const SEARCH_HELP_UNIT: &str = "common.application.ui.p034";

/// Why a body of these headers did not complete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The declaration's body is defined in a unit not yet ported.
    Unported {
        /// The C++ symbol.
        upstream: &'static str,
        /// The unit that owns it.
        unit: &'static str,
    },
    /// The operation's C++ evaluation is undefined; it is refused instead.
    Undefined {
        /// What would have been evaluated.
        operation: &'static str,
    },
    /// The host could not allocate storage the caller sized (the reference would throw
    /// `std::bad_alloc` or `std::length_error`); not a reference result.
    ResourceLimit {
        /// What could not be allocated.
        operation: &'static str,
    },
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unported { upstream, unit } => write!(f, "unported {upstream} ({unit})"),
            Self::Undefined { operation } => write!(f, "undefined {operation}"),
            Self::ResourceLimit { operation } => write!(f, "resource limit: {operation}"),
        }
    }
}

impl From<BaseUnitsError> for Error {
    fn from(e: BaseUnitsError) -> Self {
        Self::Undefined {
            operation: e.operation,
        }
    }
}

impl From<WxError> for Error {
    fn from(_: WxError) -> Self {
        Self::ResourceLimit {
            operation: "wxString allocation",
        }
    }
}

/// The result of a body of these headers.
pub type Result<T> = core::result::Result<T, Error>;

pub(crate) fn unported<T>(upstream: &'static str, unit: &'static str) -> Result<T> {
    Err(Error::Unported { upstream, unit })
}

/// Declares an unscoped enumeration without a fixed underlying type. Its values are those of
/// the smallest bit-field holding every enumerator ([dcl.enum]/8): `MIN..=MAX`. A
/// `static_cast` from an `int` outside that range is undefined and refused by `try_new`. The
/// enumerators are associated constants in declaration order, listed with their names in
/// `NAMED`.
macro_rules! unscoped_enum {
    (
        $(#[$meta:meta])*
        $name:ident ($min:expr, $max:expr) {
            $( $(#[$vmeta:meta])* $variant:ident = $value:expr ),+ $(,)?
        }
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

            /// The smallest value of the enumeration.
            pub const MIN: i32 = $min;

            /// The largest value of the enumeration.
            pub const MAX: i32 = $max;

            /// `static_cast<...>( aValue )`, refused where `aValue` is not a value of the
            /// enumeration (undefined behaviour).
            pub fn try_new(value: i32) -> $crate::Result<Self> {
                if (Self::MIN..=Self::MAX).contains(&value) {
                    Ok(Self(value))
                } else {
                    Err($crate::Error::Undefined {
                        operation: concat!("static_cast<", stringify!($name), ">"),
                    })
                }
            }

            /// The value as an `int` (the integral promotion).
            pub const fn value(self) -> i32 {
                self.0
            }
        }
    };
}
pub(crate) use unscoped_enum;

/// Declares a scoped enumeration (`enum class`, whose underlying type is `int`): every `int`
/// is a value, so `static_cast` from any `int` is defined. The enumerators are associated
/// constants in declaration order, listed with their names in `NAMED`.
macro_rules! scoped_enum {
    (
        $(#[$meta:meta])*
        $name:ident {
            $( $(#[$vmeta:meta])* $variant:ident = $value:expr ),+ $(,)?
        }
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

            /// `static_cast<int>( aValue )`.
            pub const fn value(self) -> i32 {
                self.0
            }
        }
    };
}
pub(crate) use scoped_enum;

#[cfg(test)]
mod tests;
