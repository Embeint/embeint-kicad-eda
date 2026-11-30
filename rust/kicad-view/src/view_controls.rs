// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad include/view/view_controls.h.
// Copyright (C) 2012 Torsten Hueter, torstenhtr <at> gmx.de
// Copyright (C) 2013 CERN
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
// @author Tomasz Wlostowski <tomasz.wlostowski@cern.ch>
// @author Maciej Suminski <maciej.suminski@cern.ch>
//! `KIGFX::VC_SETTINGS` and `KIGFX::VIEW_CONTROLS`: an interface for classes handling user
//! events controlling the view behavior such as zooming, panning, mouse grab, etc.
//!
//! The C++ class is split like `VIEW_ITEM`: [`ViewControlsBase`] holds the protected members,
//! and the object-safe [`ViewControls`] trait holds the virtual functions, the header's inline
//! bodies as provided methods. The non-virtual inline members are on [`ViewControlsBase`]
//! (those that only read the members) or on `dyn ViewControls` (`GetCursorPosition()`, which
//! calls a virtual function), so that no implementation can replace them.
//!
//! `VC_SETTINGS()` calls `Reset()` and `VIEW_CONTROLS::Reset`, `ShowCursor`, `IsCursorShown`
//! and `ApplySettings` are defined in `common/view/view_controls.cpp` (unit
//! `common.view.application.ui.p002`): they return [`ViewError::Unported`], so neither a
//! `VC_SETTINGS` nor a `VIEW_CONTROLS` can be default-constructed through the port yet. The
//! settings are a plain aggregate of public members, which a caller may assign in full.
use crate::view::ViewId;
use crate::ViewError;
use kicad_math::Vector2D;

/// `MOUSE_DRAG_ACTION` (`include/mouse_drag_action.h`, unit `include.application.pure.p004`; a
/// minimum co-port of the enumeration). Encoded as integers in settings files, so the values
/// are fixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum MouseDragAction {
    /// `DRAG_ANY`.
    DragAny = -2,
    /// `DRAG_SELECTED`.
    DragSelected = -1,
    /// `SELECT`.
    Select = 0,
    /// `ZOOM`.
    Zoom = 1,
    /// `PAN`.
    Pan = 2,
    /// `NONE`.
    None = 3,
}

/// `ForceCursorPosition`'s default `aPosition`: `VECTOR2D( 0, 0 )`.
pub const DEFAULT_FORCED_POSITION: Vector2D = Vector2D::new(0.0, 0.0);

/// `VC_SETTINGS`: structure to keep `VIEW_CONTROLS` settings for easy store/restore
/// operations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VcSettings {
    /// Flag determining the cursor visibility.
    pub show_cursor: bool,
    /// Forced cursor position (world coordinates).
    pub forced_position: Vector2D,
    /// Is the forced cursor position enabled.
    pub force_cursor_position: bool,
    /// Should the cursor be locked within the parent window area.
    pub cursor_captured: bool,
    /// Should the cursor snap to grid or move freely.
    pub snapping_enabled: bool,
    /// Flag for grabbing the mouse cursor.
    pub grab_mouse: bool,
    /// Flag for automatic focus switching between Schematic and PCB editors.
    pub focus_follow_sch_pcb: bool,
    /// Flag for turning on autopanning.
    pub auto_pan_enabled: bool,
    /// Flag for turning on autopanning.
    pub auto_pan_setting_enabled: bool,
    /// Distance from cursor to VIEW edge when panning is active.
    pub auto_pan_margin: f32,
    /// How fast is panning when in auto mode.
    pub auto_pan_speed: f32,
    /// How fast does panning accelerate when approaching the window boundary.
    pub auto_pan_acceleration: f32,
    /// If the cursor is allowed to be warped.
    pub warp_cursor: bool,
    /// Enable horizontal panning with the horizontal scroll/trackpad input.
    pub horizontal_pan: bool,
    /// Enable the accelerating zoom controller.
    pub zoom_acceleration: bool,
    /// Zoom speed for the non-accelerating zoom controller.
    pub zoom_speed: i32,
    /// When true, ignore zoom_speed and pick a platform-specific default.
    pub zoom_speed_auto: bool,
    /// What modifier key to enable zoom with the (vertical) scroll wheel.
    pub scroll_modifier_zoom: i32,
    /// What modifier key to enable horizontal pan with the (vertical) scroll wheel.
    pub scroll_modifier_pan_h: i32,
    /// What modifier key to enable vertical with the (vertical) scroll wheel.
    pub scroll_modifier_pan_v: i32,
    /// What modifier key pans the view when the mouse moves with it held.
    pub motion_pan_modifier: i32,
    /// `m_dragLeft`.
    pub drag_left: MouseDragAction,
    /// `m_dragMiddle`.
    pub drag_middle: MouseDragAction,
    /// `m_dragRight`.
    pub drag_right: MouseDragAction,
    /// Is last cursor motion event coming from keyboard arrow cursor motion action.
    pub last_keyboard_cursor_position_valid: bool,
    /// `ACTIONS::CURSOR_UP`, `ACTIONS::CURSOR_DOWN`, etc. (a `long`: 64 bits on LP64 Linux).
    pub last_keyboard_cursor_command: i64,
    /// Position of the above event.
    pub last_keyboard_cursor_position: Vector2D,
    /// Whether to invert the scroll wheel movement for zoom.
    pub scroll_reverse_zoom: bool,
    /// Whether to invert the scroll wheel movement for horizontal pan.
    pub scroll_reverse_pan_h: bool,
}

impl VcSettings {
    /// `VC_SETTINGS()`: `Reset()`.
    pub fn new() -> Result<Self, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VC_SETTINGS::Reset
        Err(ViewError::Unported {
            upstream: "KIGFX::VC_SETTINGS::Reset",
            unit: crate::VIEW_SOURCES_UNIT,
        })
    }

    /// `Reset()`: restore the default settings.
    pub fn reset(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VC_SETTINGS::Reset
        Err(ViewError::Unported {
            upstream: "KIGFX::VC_SETTINGS::Reset",
            unit: crate::VIEW_SOURCES_UNIT,
        })
    }
}

fn p002<T>(upstream: &'static str) -> Result<T, ViewError> {
    Err(ViewError::Unported {
        upstream,
        unit: crate::VIEW_SOURCES_UNIT,
    })
}

/// The protected members of `VIEW_CONTROLS` and its non-virtual inline members that only read
/// them. A subclass embeds it and implements [`ViewControls`].
#[derive(Clone, Debug, PartialEq)]
pub struct ViewControlsBase {
    /// `m_view`: pointer to controlled VIEW (its identity; null is `None`).
    pub view: Option<ViewId>,
    /// `m_cursorWarped`: application warped the cursor, not the user (keyboard).
    pub cursor_warped: bool,
    /// `m_settings`: current `VIEW_CONTROLS` settings.
    pub settings: VcSettings,
}

impl ViewControlsBase {
    /// `VIEW_CONTROLS( VIEW* aView )`: `m_view( aView )`, `m_cursorWarped( false )`, then
    /// `m_settings` default-constructed (`VC_SETTINGS()`, deferred).
    pub fn new(view: Option<ViewId>) -> Result<Self, ViewError> {
        let cursor_warped = false;
        let settings = VcSettings::new()?;
        Ok(Self {
            view,
            cursor_warped,
            settings,
        })
    }

    /// `VIEW_CONTROLS( VIEW* aView )` followed by an assignment of every setting
    /// (`m_settings = aSettings`, as a subclass may make it): `m_view( aView )`,
    /// `m_cursorWarped( false )` and the given settings. The default-constructed settings that
    /// the assignment replaces are not evaluated, so this does not reach the deferred
    /// `VC_SETTINGS()`; the result equals the reference object's state field for field.
    pub fn with_settings(view: Option<ViewId>, settings: VcSettings) -> Self {
        Self {
            view,
            cursor_warped: false,
            settings,
        }
    }

    /// `EnableCursorWarping( bool aEnable )`: enable or disable warping the cursor.
    pub fn enable_cursor_warping(&mut self, enable: bool) {
        self.settings.warp_cursor = enable;
    }

    /// `IsCursorWarpingEnabled() const`: the current setting for cursor warping.
    pub fn is_cursor_warping_enabled(&self) -> bool {
        self.settings.warp_cursor
    }

    /// `GetSettings() const`: the current `VIEW_CONTROLS` settings.
    pub fn get_settings(&self) -> &VcSettings {
        &self.settings
    }

    /// `IsCursorShown() const`: true when cursor is visible.
    pub fn is_cursor_shown(&self) -> Result<bool, ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_CONTROLS::IsCursorShown
        p002("KIGFX::VIEW_CONTROLS::IsCursorShown")
    }
}

/// The virtual functions of `VIEW_CONTROLS`; `~VIEW_CONTROLS()` (virtual, empty) is the
/// implementor's drop. Object safe.
pub trait ViewControls {
    /// The embedded `VIEW_CONTROLS` members.
    fn view_controls(&self) -> &ViewControlsBase;

    /// The embedded `VIEW_CONTROLS` members, mutably.
    fn view_controls_mut(&mut self) -> &mut ViewControlsBase;

    /// `SetGrabMouse( bool aEnabled )`: turn on/off mouse grabbing. When the mouse is grabbed,
    /// it cannot go outside the VIEW.
    fn set_grab_mouse(&mut self, enabled: bool) -> Result<(), ViewError> {
        self.view_controls_mut().settings.grab_mouse = enabled;
        Ok(())
    }

    /// `SetAutoPan( bool aEnabled )`: turn on/off auto panning.
    fn set_auto_pan(&mut self, enabled: bool) -> Result<(), ViewError> {
        self.view_controls_mut().settings.auto_pan_enabled = enabled;
        Ok(())
    }

    /// `EnableAutoPan( bool aEnabled )`: turn on/off auto panning (user setting to disable it
    /// entirely).
    fn enable_auto_pan(&mut self, enabled: bool) -> Result<(), ViewError> {
        self.view_controls_mut().settings.auto_pan_setting_enabled = enabled;
        Ok(())
    }

    /// `SetAutoPanSpeed( float aSpeed )`: set the speed of autopanning.
    fn set_auto_pan_speed(&mut self, speed: f32) -> Result<(), ViewError> {
        self.view_controls_mut().settings.auto_pan_speed = speed;
        Ok(())
    }

    /// `SetAutoPanAcceleration( float aAcceleration )`.
    fn set_auto_pan_acceleration(&mut self, acceleration: f32) -> Result<(), ViewError> {
        self.view_controls_mut().settings.auto_pan_acceleration = acceleration;
        Ok(())
    }

    /// `SetAutoPanMargin( float aMargin )`: set the margin for autopanning (ie. the area when
    /// autopanning becomes active).
    fn set_auto_pan_margin(&mut self, margin: f32) -> Result<(), ViewError> {
        self.view_controls_mut().settings.auto_pan_margin = margin;
        Ok(())
    }

    /// `PinCursorInsideNonAutoscrollArea( bool aWarpMouseCursor )` (pure virtual).
    fn pin_cursor_inside_non_autoscroll_area(
        &mut self,
        warp_mouse_cursor: bool,
    ) -> Result<(), ViewError>;

    /// `GetMousePosition( bool aWorldCoordinates = true ) const` (pure virtual).
    fn get_mouse_position(&self, world_coordinates: bool) -> Result<Vector2D, ViewError>;

    /// `GetRawCursorPosition( bool aSnappingEnabled = true ) const` (pure virtual).
    fn get_raw_cursor_position(&self, snapping_enabled: bool) -> Result<Vector2D, ViewError>;

    /// `GetCursorPosition( bool aEnableSnapping ) const` (pure virtual).
    fn get_cursor_position_snapped(&self, enable_snapping: bool) -> Result<Vector2D, ViewError>;

    /// `ForceCursorPosition( bool aEnabled, const VECTOR2D& aPosition = VECTOR2D( 0, 0 ) )`:
    /// place the cursor immediately at a given point. Mouse movement is ignored.
    fn force_cursor_position(
        &mut self,
        enabled: bool,
        position: Vector2D,
    ) -> Result<(), ViewError> {
        let settings = &mut self.view_controls_mut().settings;
        settings.force_cursor_position = enabled;
        settings.forced_position = position;
        Ok(())
    }

    /// `SetCursorPosition( const VECTOR2D& aPosition, bool aWarpView = true,
    /// bool aTriggeredByArrows = false, long aArrowCommand = 0 )` (pure virtual).
    fn set_cursor_position(
        &mut self,
        position: Vector2D,
        warp_view: bool,
        triggered_by_arrows: bool,
        arrow_command: i64,
    ) -> Result<(), ViewError>;

    /// `SetCrossHairCursorPosition( const VECTOR2D& aPosition, bool aWarpView = true )` (pure
    /// virtual).
    fn set_cross_hair_cursor_position(
        &mut self,
        position: Vector2D,
        warp_view: bool,
    ) -> Result<(), ViewError>;

    /// `ShowCursor( bool aEnabled )` (virtual; `common/view/view_controls.cpp`).
    fn show_cursor(&mut self, enabled: bool) -> Result<(), ViewError> {
        let _ = enabled;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_CONTROLS::ShowCursor
        p002("KIGFX::VIEW_CONTROLS::ShowCursor")
    }

    /// `CaptureCursor( bool aEnabled )`: force the cursor to stay within the drawing panel area.
    fn capture_cursor(&mut self, enabled: bool) -> Result<(), ViewError> {
        self.view_controls_mut().settings.cursor_captured = enabled;
        Ok(())
    }

    /// `WarpMouseCursor( const VECTOR2D& aPosition, bool aWorldCoordinates = false,
    /// bool aWarpView = false )` (pure virtual).
    fn warp_mouse_cursor(
        &mut self,
        position: Vector2D,
        world_coordinates: bool,
        warp_view: bool,
    ) -> Result<(), ViewError>;

    /// `CenterOnCursor()` (pure virtual).
    fn center_on_cursor(&mut self) -> Result<(), ViewError>;

    /// `Reset()` (virtual; `common/view/view_controls.cpp`): restore the default settings.
    fn reset(&mut self) -> Result<(), ViewError> {
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_CONTROLS::Reset
        p002("KIGFX::VIEW_CONTROLS::Reset")
    }

    /// `LoadSettings()`: load new settings from program common settings. Empty by default.
    fn load_settings(&mut self) -> Result<(), ViewError> {
        Ok(())
    }
}

impl dyn ViewControls + '_ {
    /// `GetCursorPosition() const`: `GetCursorPosition( m_settings.m_snappingEnabled )`, the
    /// virtual overload.
    pub fn get_cursor_position(&self) -> Result<Vector2D, ViewError> {
        let snapping = self.view_controls().settings.snapping_enabled;
        self.get_cursor_position_snapped(snapping)
    }

    /// `ApplySettings( const VC_SETTINGS& aSettings )` (`common/view/view_controls.cpp`).
    pub fn apply_settings(&mut self, settings: &VcSettings) -> Result<(), ViewError> {
        let _ = settings;
        // UNPORTED(common.view.application.ui.p002): KIGFX::VIEW_CONTROLS::ApplySettings
        p002("KIGFX::VIEW_CONTROLS::ApplySettings")
    }
}
