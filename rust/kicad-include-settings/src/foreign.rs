// SPDX-License-Identifier: GPL-3.0-or-later
//! Member types these headers use but other units own.
//!
//! A struct member whose type is declared by a header of another, not yet ported, unit keeps its
//! place in the layout as a slot naming that type and its owner. No body of this unit reads such a
//! member. Initialising one is that type's own code, so [`ForeignSlot::value_init`] returns
//! [`Error::Unported`]; when the owner ports the type, its real definition replaces the slot.
//!
//! Scoped enumerations of other headers whose underlying type is `int` keep their value as the
//! `int` it is ([`ArcDrawModeValue`], [`MouseDragActionValue`]); their enumerators belong to their
//! owners. `wxPoint` and `wxSize` are wxWidgets value types of two `int`s.

use crate::{unported, Result};

#[cfg(doc)]
use crate::Error;

/// A member of another unit's type.
pub trait ForeignSlot: Sized {
    /// The C++ type.
    const UPSTREAM: &'static str;
    /// The unit owning the header that declares it.
    const UNIT: &'static str;

    /// Value or default initialisation of the member: the type's own (implicit or declared)
    /// constructor, which belongs to its owner.
    fn value_init() -> Result<Self> {
        unported(Self::UPSTREAM, Self::UNIT)
    }
}

macro_rules! foreign_slot {
    ($(#[$meta:meta])* $name:ident, $upstream:literal, $unit:literal) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct $name(());

        impl $name {
            /// A placeholder for a fixture standing in for a deferred constructor: the member is
            /// present, and its value is the owning unit's, never read here.
            pub const fn stand_in() -> Self {
                Self(())
            }
        }

        impl ForeignSlot for $name {
            const UPSTREAM: &'static str = $upstream;
            const UNIT: &'static str = $unit;
        }
    };
}

foreign_slot!(
    /// `GRID_SETTINGS` (`include/settings/grid_settings.h`).
    GridSettingsSlot,
    "GRID_SETTINGS::GRID_SETTINGS",
    "include.settings.application.pure.p001"
);

foreign_slot!(
    /// `BOARD_OPACITY_DEFAULTS` (`include/project/board_opacity_defaults.h`).
    BoardOpacityDefaultsSlot,
    "BOARD_OPACITY_DEFAULTS::BOARD_OPACITY_DEFAULTS",
    "include.project.application.pure.p001"
);

foreign_slot!(
    /// `TEMPLATES` (`include/template_fieldnames.h`).
    TemplatesSlot,
    "TEMPLATES::TEMPLATES",
    "include.application.thin.replacement.p004"
);

foreign_slot!(
    /// `PCB_DISPLAY_OPTIONS` (`include/pcb_display_options.h`).
    PcbDisplayOptionsSlot,
    "PCB_DISPLAY_OPTIONS::PCB_DISPLAY_OPTIONS",
    "include.application.pure.p005"
);

foreign_slot!(
    /// `MAGNETIC_SETTINGS` (`include/settings/snap_settings.h`).
    MagneticSettingsSlot,
    "MAGNETIC_SETTINGS::MAGNETIC_SETTINGS",
    "include.settings.application.pure.p001"
);

foreign_slot!(
    /// `COMMON_SETTINGS_INTERNALS` (`include/settings/common_settings_internals.h`), the object
    /// `COMMON_SETTINGS::m_csInternals` owns.
    CommonSettingsInternalsSlot,
    "COMMON_SETTINGS_INTERNALS::COMMON_SETTINGS_INTERNALS",
    "include.settings.application.pure.p001"
);

foreign_slot!(
    /// The `PCB_VIEWERS_SETTINGS_BASE` members (`pcbnew/pcbnew_settings.h`) between
    /// `APP_SETTINGS_BASE` and `CVPCB_SETTINGS`: `m_FootprintViewerZoom`,
    /// `m_FootprintViewerAutoZoomOnSelect`, `m_ViewersDisplay` and `m_MatchProperties`.
    PcbViewersSettingsSlot,
    "PCB_VIEWERS_SETTINGS_BASE::PCB_VIEWERS_SETTINGS_BASE",
    "pcbnew.application.ui.p066"
);

/// The value of a `KIGFX::CROSS_HAIR_MODE`-like scoped enumeration of another header, stored as
/// the `int` it is.
macro_rules! foreign_int_enum {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub i32);

        impl $name {
            /// Value initialisation (`T{}`): zero.
            pub const fn value_init() -> Self {
                Self(0)
            }
        }
    };
}

foreign_int_enum!(
    /// `ARC_DRAW_MODE` (`include/tool/arc_draw_mode.h`, unit
    /// `include.tool.application.pure.p001`).
    ArcDrawModeValue
);

foreign_int_enum!(
    /// `MOUSE_DRAG_ACTION` (`include/mouse_drag_action.h`, unit `include.application.pure.p004`).
    MouseDragActionValue
);

/// wxWidgets' `wxPoint`: `int x, y`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WxPoint {
    /// `x`.
    pub x: i32,
    /// `y`.
    pub y: i32,
}

/// wxWidgets' `wxSize`: `int x, y` (width and height).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WxSize {
    /// `x`.
    pub x: i32,
    /// `y`.
    pub y: i32,
}
