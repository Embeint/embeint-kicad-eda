// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/gal/gal_display_options.h` (unit `include.gal.application.pure.p001`): the grid,
//! antialiasing, snapping and crosshair options a GAL canvas draws with, and their observers.
//!
//! The constructor and `NotifyChanged` are defined in `common/gal/gal_display_options.cpp`
//! (unit `common.gal.application.ui.p001`) and defer there. The inline `SetCursorMode` and
//! `GetCursorMode` and the empty virtual destructors are implemented here; the
//! `UTIL::OBSERVABLE<GAL_DISPLAY_OPTIONS_OBSERVER>` base is the accepted
//! [`kicad_core::observable_template::Observable`].

use kicad_core::observable::{ObservableArena, ObservableError};
use kicad_core::observable_template::Observable;

use crate::headers::{int_enum, unported, HeaderResult, COMMON_GAL_UNIT};

int_enum! {
    /// `KIGFX::GRID_STYLE`: the grid style.
    GridStyle {
        /// `DOTS`: use dots for the grid.
        DOTS = 0,
        /// `LINES`: use lines for the grid.
        LINES = 1,
        /// `SMALL_CROSS`: use small cross instead of dots for the grid.
        SMALL_CROSS = 2,
    }
}

int_enum! {
    /// `KIGFX::GAL_ANTIALIASING_MODE`.
    GalAntialiasingMode {
        AA_NONE = 0,
        AA_FAST = 1,
        AA_HIGHQUALITY = 2,
    }
}

int_enum! {
    /// `KIGFX::GRID_SNAPPING`.
    GridSnapping {
        ALWAYS = 0,
        WITH_GRID = 1,
        NEVER = 2,
    }
}

int_enum! {
    /// `KIGFX::CROSS_HAIR_MODE` (underlying type `int`, declared explicitly).
    CrossHairMode {
        SMALL_CROSS = 0,
        FULLSCREEN_CROSS = 1,
        FULLSCREEN_DIAGONAL = 2,
    }
}

/// `KIGFX::GAL_DISPLAY_OPTIONS_OBSERVER`. Its protected virtual destructor is empty:
/// observer lifetimes are not handled through the base.
pub trait GalDisplayOptionsObserver {
    /// `OnGalDisplayOptionsChanged( const GAL_DISPLAY_OPTIONS& )`.
    fn on_gal_display_options_changed(&mut self, options: &GalDisplayOptions);
}

/// `KIGFX::GAL_DISPLAY_OPTIONS`.
///
/// Its only constructor is defined in `common/gal/gal_display_options.cpp`, so
/// [`GalDisplayOptions::new`] defers; [`GalDisplayOptions::from_members`] builds an object
/// with every member given explicitly (a fixture, not the reference constructor).
#[must_use = "GalDisplayOptions holds an Observable; destroy it with GalDisplayOptions::destroy"]
pub struct GalDisplayOptions {
    /// The `UTIL::OBSERVABLE<GAL_DISPLAY_OPTIONS_OBSERVER>` base.
    pub observable: Observable<dyn GalDisplayOptionsObserver>,
    /// `antialiasing_mode`.
    pub antialiasing_mode: GalAntialiasingMode,
    /// `m_gridStyle`: the grid style to draw the grid in.
    pub m_grid_style: GridStyle,
    /// `m_gridSnapping`: snapping options for the grid.
    pub m_grid_snapping: GridSnapping,
    /// `m_gridLineWidth`: thickness to render grid lines/dots.
    pub m_grid_line_width: f64,
    /// `m_gridMinSpacing`: minimum pixel distance between displayed grid lines.
    pub m_grid_min_spacing: f64,
    /// `m_gridShowMajor`: whether or not to show major grid lines.
    pub m_grid_show_major: bool,
    /// `m_axesEnabled`: whether or not to draw the coordinate system axes.
    pub m_axes_enabled: bool,
    /// `m_crossHairMode`: crosshair drawing mode.
    pub m_cross_hair_mode: CrossHairMode,
    /// `m_forceDisplayCursor`: force cursor display.
    pub m_force_display_cursor: bool,
    /// `m_scaleFactor`: the pixel scale factor (>1 for hi-DPI scaled displays).
    pub m_scale_factor: f64,
}

/// Every data member of [`GalDisplayOptions`] besides its observable base, in declaration
/// order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GalDisplayOptionsMembers {
    /// `antialiasing_mode`.
    pub antialiasing_mode: GalAntialiasingMode,
    /// `m_gridStyle`.
    pub m_grid_style: GridStyle,
    /// `m_gridSnapping`.
    pub m_grid_snapping: GridSnapping,
    /// `m_gridLineWidth`.
    pub m_grid_line_width: f64,
    /// `m_gridMinSpacing`.
    pub m_grid_min_spacing: f64,
    /// `m_gridShowMajor`.
    pub m_grid_show_major: bool,
    /// `m_axesEnabled`.
    pub m_axes_enabled: bool,
    /// `m_crossHairMode`.
    pub m_cross_hair_mode: CrossHairMode,
    /// `m_forceDisplayCursor`.
    pub m_force_display_cursor: bool,
    /// `m_scaleFactor`.
    pub m_scale_factor: f64,
}

impl core::fmt::Debug for GalDisplayOptions {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("GalDisplayOptions")
            .field("observable", self.observable.base())
            .field("members", &self.members())
            .finish()
    }
}

impl GalDisplayOptions {
    /// `GAL_DISPLAY_OPTIONS()`.
    ///
    /// # Errors
    /// [`crate::HeaderError::Unported`]: defined in `common/gal/gal_display_options.cpp`.
    pub fn new() -> HeaderResult<Self> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::GAL_DISPLAY_OPTIONS::GAL_DISPLAY_OPTIONS
        unported(
            "KIGFX::GAL_DISPLAY_OPTIONS::GAL_DISPLAY_OPTIONS",
            COMMON_GAL_UNIT,
        )
    }

    /// An object with an empty (null) observer list and every member given explicitly.
    pub fn from_members(members: GalDisplayOptionsMembers) -> Self {
        Self {
            observable: Observable::new(),
            antialiasing_mode: members.antialiasing_mode,
            m_grid_style: members.m_grid_style,
            m_grid_snapping: members.m_grid_snapping,
            m_grid_line_width: members.m_grid_line_width,
            m_grid_min_spacing: members.m_grid_min_spacing,
            m_grid_show_major: members.m_grid_show_major,
            m_axes_enabled: members.m_axes_enabled,
            m_cross_hair_mode: members.m_cross_hair_mode,
            m_force_display_cursor: members.m_force_display_cursor,
            m_scale_factor: members.m_scale_factor,
        }
    }

    /// The data members besides the observable base.
    pub fn members(&self) -> GalDisplayOptionsMembers {
        GalDisplayOptionsMembers {
            antialiasing_mode: self.antialiasing_mode,
            m_grid_style: self.m_grid_style,
            m_grid_snapping: self.m_grid_snapping,
            m_grid_line_width: self.m_grid_line_width,
            m_grid_min_spacing: self.m_grid_min_spacing,
            m_grid_show_major: self.m_grid_show_major,
            m_axes_enabled: self.m_axes_enabled,
            m_cross_hair_mode: self.m_cross_hair_mode,
            m_force_display_cursor: self.m_force_display_cursor,
            m_scale_factor: self.m_scale_factor,
        }
    }

    /// `SetCursorMode( aMode )`: `m_crossHairMode = aMode`.
    pub fn set_cursor_mode(&mut self, mode: CrossHairMode) {
        self.m_cross_hair_mode = mode;
    }

    /// `GetCursorMode() const`: `m_crossHairMode`.
    pub fn get_cursor_mode(&self) -> CrossHairMode {
        self.m_cross_hair_mode
    }

    /// `NotifyChanged()`.
    ///
    /// # Errors
    /// [`crate::HeaderError::Unported`]: defined in `common/gal/gal_display_options.cpp`.
    pub fn notify_changed(&mut self) -> HeaderResult<()> {
        // UNPORTED(common.gal.application.ui.p001): KIGFX::GAL_DISPLAY_OPTIONS::NotifyChanged
        unported("KIGFX::GAL_DISPLAY_OPTIONS::NotifyChanged", COMMON_GAL_UNIT)
    }

    /// `~GAL_DISPLAY_OPTIONS()`: the empty body, then the observable base's destructor, which
    /// releases the base's share of its observer list in `arena`.
    ///
    /// # Errors
    /// What [`ObservableArena::drop_observable`] reports (a foreign or stale list handle).
    pub fn destroy(self, arena: &mut ObservableArena) -> Result<(), ObservableError> {
        arena.drop_observable(self.observable.into_base())
    }
}
