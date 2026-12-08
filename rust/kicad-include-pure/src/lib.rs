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
//! - [`frame_type`] ports `include/frame_type.h` (`FRAME_T`).
//! - [`gal_display_options_common`] ports `include/gal_display_options_common.h`
//!   (`GAL_DISPLAY_OPTIONS_IMPL`, whose every member is defined in
//!   `common/gal_display_options_common.cpp`).
//! - [`gr_basic`] ports `include/gr_basic.h` (`GR_DRAWMODE` and its operators, `GRLineStypeType`, the
//!   `GR*` drawing functions with their default arguments).
//! - [`hash_eda`] ports `include/hash_eda.h` (`HASH_FLAGS`, `hash_fp_item`).
//! - [`hashtables`] ports `include/hashtables.h` (`KiHashCombine`, `iequal_to`, `fnv_1a`,
//!   `KEYWORD_MAP`).
//! - [`hotkeys_basic`] ports `include/hotkeys_basic.h` (hotkey names, pseudo key codes,
//!   `HOTKEY_ACTION_TYPE`, the hotkey functions with their default arguments).
//! - [`i18n_utility`] ports `include/i18n_utility.h` (`_HKI`).
//! - [`id`] ports `include/id.h` (`main_id` and the ID room macros).
//! - [`import_export`] ports `include/import_export.h` (the visibility macros).
//! - [`increment`] ports `include/increment.h` (`STRING_INCREMENTER`'s members and inline setters).
//! - [`item_realignment`] ports `include/item_realignment.h` (`ITEM_REALIGNER_BASE::TRANSFORM`, the
//!   realigner interface).
//! - [`json_common`] ports `include/json_common.h` (the libc++ `std::char_traits<wxUniChar>`
//!   specialisation, `ALLOW_EXCEPTIONS`, `IGNORE_COMMENTS`, `JSON_COMMON_EXPORT_STUB`).
//! - [`json_conversions`] ports `include/json_conversions.h` (the `wxString` JSON conversions).
//! - [`json_schema_validator`] ports `include/json_schema_validator.h` (`JSON_SCHEMA_VALIDATOR`).
//! - [`ki_any`] ports `include/ki_any.h` (`ki::any`, `ki::any_cast`, `ki::make_any`,
//!   `ki::bad_any_cast`).
//!
//! Members declared here but defined in another unit's source return [`Error::Unported`]
//! naming that unit (each call site carries `// UNPORTED(<unit>): <symbol>`).

extern crate alloc;

pub mod git_editor_snapshot;

pub mod frame_type;
pub mod gal_display_options_common;
pub mod gr_basic;
pub mod hash_eda;
pub mod hashtables;
pub mod hotkeys_basic;
pub mod i18n_utility;
pub mod id;
pub mod import_export;
pub mod increment;
pub mod item_realignment;
pub mod json_common;
pub mod json_conversions;
pub mod json_schema_validator;
pub mod ki_any;

/// The unit whose headers this crate ports.
pub const UNIT: &str = "include.application.pure.p003";

/// The unit owning `common/gal_display_options_common.cpp` (`GAL_DISPLAY_OPTIONS_IMPL`).
pub const GAL_DISPLAY_OPTIONS_COMMON_UNIT: &str = "common.application.ui.p020";

/// The unit owning `common/gr_basic.cpp` (the `GR*` drawing functions and `g_XorMode`).
pub const GR_BASIC_UNIT: &str = "common.application.ui.p021";

/// The unit owning `common/hash_eda.cpp`, `common/hotkeys_basic.cpp` and
/// `common/increment.cpp`.
pub const HASH_HOTKEYS_INCREMENT_UNIT: &str = "common.application.ui.p023";

/// The unit owning `common/item_realignment.cpp`, `common/json_conversions.cpp` and
/// `common/json_schema_validator.cpp`.
pub const REALIGNMENT_JSON_UNIT: &str = "common.application.ui.p024";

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
    /// The operation's C++ evaluation is undefined (an enumeration value outside its range);
    /// it is refused instead.
    Undefined {
        /// What would have been evaluated.
        operation: &'static str,
    },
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

#[cfg(test)]
mod tests;
