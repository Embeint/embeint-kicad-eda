// SPDX-License-Identifier: GPL-3.0-or-later
//! What unit `include.gal.application.pure.p001` shares between its headers: the unit
//! identities, the error type and the scoped enumerations' integer model.
//!
//! `include/gal/gal.h` only defines `GAL_API`, the shared-library export attribute, which has
//! no portable counterpart.

/// This unit: `include/gal/bitmap_texture.h`, `compositor.h`, `cursors.h`, `definitions.h`,
/// `gal.h`, `gal_display_options.h` and `gal_print.h`.
pub const HEADERS_UNIT: &str = "include.gal.application.pure.p001";

/// The unit owning `common/gal/bitmap_texture.cpp`, `cursors.cpp` and
/// `gal_display_options.cpp`.
pub const COMMON_GAL_UNIT: &str = "common.gal.application.ui.p001";

/// The unit owning `common/gal/cairo/cairo_print.cpp`, where `GAL_PRINT::Create` is defined.
pub const CAIRO_PRINT_UNIT: &str = "common.gal.cairo.application.ui.p003";

/// Why a body of these headers did not complete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeaderError {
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
}

/// The result of a body of these headers.
pub type HeaderResult<T> = Result<T, HeaderError>;

pub(crate) fn unported<T>(upstream: &'static str, unit: &'static str) -> HeaderResult<T> {
    Err(HeaderError::Unported { upstream, unit })
}

/// Declares a scoped enumeration (`enum class`) of these headers. Its underlying type is
/// `int` (explicitly or by default), so every `int` is one of its values and the wrapper is a
/// canonical `i32`; the enumerators are associated constants in declaration order, listed with
/// their names in `NAMED`.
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
        }
    };
}
pub(crate) use int_enum;
