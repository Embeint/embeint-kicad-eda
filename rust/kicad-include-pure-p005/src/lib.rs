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
//! - [`navlib_safe_init`] ports `include/navlib_safe_init.h` (`SafeNavlibInit`,
//!   `NavlibDriverCrashed`, both defined in `common/navlib_safe_init.cpp`).
//! - [`newstroke_font`] ports `include/newstroke_font.h` (the `newstroke_font` table and its
//!   size, generated data defined in `common/newstroke_font.cpp`).
//! - [`notifications_manager`] ports `include/notifications_manager.h` (`NOTIFICATION`,
//!   `NOTIFICATIONS_MANAGER` and its default argument).
//! - [`occ_failure_message`] ports `include/occ_failure_message.h` (`OccFailureMessage`, both
//!   OpenCASCADE version branches).
//! - [`origin_transforms`] ports `include/origin_transforms.h` (`ORIGIN_TRANSFORMS`: the
//!   coordinate types, the public and protected transform templates and the virtual members).
//! - [`panel_text_variables`] ports `include/panel_text_variables.h` (`PANEL_TEXT_VARIABLES`).
//! - [`paths`] ports `include/paths.h` (the path macros and `PATHS` with its default arguments).
//! - [`pcb_display_options`] ports `include/pcb_display_options.h` (`PCB_DISPLAY_OPTIONS`).
//! - [`pcb_screen`] ports `include/pcb_screen.h` (`PCB_SCREEN`).
//! - [`policy_keys`] ports `include/policy_keys.h` (the `POLICY_KEY_*` macros and
//!   `POLICY_CURL_SSL_REVOKE`).
//! - [`progress_reporter`] ports `include/progress_reporter.h` (`PROGRESS_REPORTER`).
//! - [`project_pcb`] ports `include/project_pcb.h` (`PROJECT_PCB` and its default argument).
//! - [`property_holder`] ports `include/property_holder.h` (`PROPERTY_HOLDER`,
//!   `PROPERTY_MIXIN`), over the libstdc++ models [`std_any`] (`std::any`, `std::type_info`) and
//!   [`std_hashtable`] (`std::unordered_map<std::string, std::any>`).
//! - [`pth_hole_size`] ports `include/pth_hole_size.h` (the lead and rounding enumerations, the
//!   lead and result structures, `PTH_HOLE_SIZE_STANDARD`).
//! - [`ptree`] ports `include/ptree.h` (`Scan`, `Format`).
//! - [`r_divider_solver`] ports `include/r_divider_solver.h` (the divider enumerations, the
//!   leg and divider structures with their defaulted `operator==`, `FindResistorDividers`).
//! - [`refdes_utils`] ports `include/refdes_utils.h` (the `UTIL` reference designator
//!   functions).
//!
//! Members declared here but defined in another unit's source return [`Error::Unported`]
//! naming that unit (each call site carries `// UNPORTED(<unit>): <symbol>`).

extern crate alloc;

pub mod navlib_safe_init;
pub mod newstroke_font;
pub mod notifications_manager;
pub mod occ_failure_message;
pub mod origin_transforms;
pub mod panel_text_variables;
pub mod paths;
pub mod pcb_display_options;
pub mod pcb_screen;
pub mod policy_keys;
pub mod progress_reporter;
pub mod project_pcb;
pub mod property_holder;
pub mod pth_hole_size;
pub mod ptree;
pub mod r_divider_solver;
pub mod refdes_utils;
pub mod std_any;
pub mod std_hashtable;

/// The unit whose headers this crate ports.
pub const UNIT: &str = "include.application.pure.p005";

/// The unit owning `common/navlib_safe_init.cpp`, `common/notifications_manager.cpp` and
/// `common/origin_transforms.cpp`.
pub const COMMON_UI_P029: &str = "common.application.ui.p029";

/// The unit owning `common/paths.cpp`.
pub const COMMON_UI_P030: &str = "common.application.ui.p030";

/// The unit owning `common/pth_hole_size.cpp` and `common/ptree.cpp`.
pub const COMMON_UI_P031: &str = "common.application.ui.p031";

/// The unit owning `common/refdes_utils.cpp`.
pub const COMMON_UI_P032: &str = "common.application.ui.p032";

/// The unit owning the start of `common/newstroke_font.cpp` (lines 1 to 2000), where the
/// `newstroke_font` table's definition begins.
pub const COMMON_PURE_P002: &str = "common.application.pure.p002";

/// The unit owning the end of `common/newstroke_font.cpp` (lines 64001 to 65745, with
/// `newstroke_font_bufsize`) and `common/r_divider_solver.cpp`.
pub const COMMON_PURE_P034: &str = "common.application.pure.p034";

/// The unit owning `common/dialogs/panel_text_variables.cpp`.
pub const COMMON_DIALOGS_UI_P011: &str = "common.dialogs.application.ui.p011";

/// The unit owning `pcbnew/pcb_screen.cpp`.
pub const PCBNEW_UI_P051: &str = "pcbnew.application.ui.p051";

/// The unit owning `pcbnew/project_pcb.cpp`.
pub const PCBNEW_UI_P068: &str = "pcbnew.application.ui.p068";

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
    /// The operation's C++ evaluation is undefined (a signed overflow, a negation of the most
    /// negative value, an access through a pointer to another type); it is refused instead.
    Undefined {
        /// What would have been evaluated.
        operation: &'static str,
    },
    /// The allocator refused memory: the reference throws `std::bad_alloc`.
    BadAlloc,
    /// A structural invariant of a libstdc++ model did not hold. No input reaches it; it
    /// replaces an indexing panic.
    Invariant,
}

/// The result of a body of these headers.
pub type Result<T> = core::result::Result<T, Error>;

pub(crate) fn unported<T>(upstream: &'static str, unit: &'static str) -> Result<T> {
    Err(Error::Unported { upstream, unit })
}

pub(crate) fn undefined<T>(operation: &'static str) -> Result<T> {
    Err(Error::Undefined { operation })
}

/// Declares a scoped enumeration (`enum class`) with the fixed underlying type `$repr`: every
/// value of `$repr` is a value of the enumeration, named or not ([dcl.enum]/5, /8), so it is a
/// newtype over that integer. The enumerators are associated constants, listed with their
/// names in declaration order in `NAMED`.
macro_rules! scoped_enum {
    (
        $(#[$meta:meta])*
        $name:ident : $repr:ty {
            $( $(#[$vmeta:meta])* $variant:ident = $value:expr ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name($repr);

        #[allow(non_upper_case_globals)]
        impl $name {
            $( $(#[$vmeta])* pub const $variant: Self = Self($value); )+

            /// The enumerators in declaration order, with their names.
            pub const NAMED: &'static [(&'static str, Self)] =
                &[ $( (stringify!($variant), Self::$variant) ),+ ];

            /// `static_cast<...>( aValue )`: every value of the underlying type is a value.
            pub const fn from_value(value: $repr) -> Self {
                Self(value)
            }

            /// `static_cast<underlying type>( aValue )`.
            pub const fn value(self) -> $repr {
                self.0
            }
        }
    };
}
pub(crate) use scoped_enum;

#[cfg(test)]
mod tests;
