// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/pcb_display_options.h`: `PCB_DISPLAY_OPTIONS` and its inline constructor.
//!
//! The three display mode enumerations it stores are declared in
//! `include/project/board_project_settings.h`, owned by `include.project.application.ui.p001`.
//! They are minimum co-ports here (owner unchanged, recorded in that unit's notes):
//! [`HighContrastMode`], [`ZoneDisplayMode`] and [`NetColorMode`], each an `enum class` with the
//! fixed underlying type `int`.

use crate::scoped_enum;

scoped_enum! {
    /// `enum class HIGH_CONTRAST_MODE` (minimum co-port; owner
    /// `include.project.application.ui.p001`): how inactive layers are displayed.
    HighContrastMode: i32 {
        /// `NORMAL = 0`: inactive layers are shown normally.
        NORMAL = 0,
        /// `DIMMED`: inactive layers are dimmed.
        DIMMED = 1,
        /// `HIDDEN`: inactive layers are hidden.
        HIDDEN = 2,
    }
}

scoped_enum! {
    /// `enum class ZONE_DISPLAY_MODE` (minimum co-port; owner
    /// `include.project.application.ui.p001`): how zones are displayed.
    ZoneDisplayMode: i32 {
        /// `SHOW_FILLED`.
        SHOW_FILLED = 0,
        /// `SHOW_ZONE_OUTLINE`.
        SHOW_ZONE_OUTLINE = 1,
        /// `SHOW_FRACTURE_BORDERS` (debug mode).
        SHOW_FRACTURE_BORDERS = 2,
        /// `SHOW_TRIANGULATION` (debug mode).
        SHOW_TRIANGULATION = 3,
    }
}

scoped_enum! {
    /// `enum class NET_COLOR_MODE` (minimum co-port; owner
    /// `include.project.application.ui.p001`): how net and netclass colors are used.
    NetColorMode: i32 {
        /// `OFF`: net (and netclass) colors are not shown.
        OFF = 0,
        /// `RATSNEST`: net/netclass colors are shown on ratsnest lines only.
        RATSNEST = 1,
        /// `ALL`: net/netclass colors are shown on all net copper.
        ALL = 2,
    }
}

/// `class PCB_DISPLAY_OPTIONS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PcbDisplayOptions {
    /// `m_ZoneDisplayMode`: stored in the project.
    pub zone_display_mode: ZoneDisplayMode,
    /// `m_ContrastModeDisplay`: how inactive layers are displayed, stored in the project.
    pub contrast_mode_display: HighContrastMode,
    /// `m_NetColorMode`: how to use color overrides on specific nets and netclasses.
    pub net_color_mode: NetColorMode,
    /// `m_TrackOpacity`: opacity override for all tracks.
    pub track_opacity: f64,
    /// `m_ViaOpacity`: opacity override for all types of via.
    pub via_opacity: f64,
    /// `m_PadOpacity`: opacity override for SMD pads and PTHs.
    pub pad_opacity: f64,
    /// `m_ZoneOpacity`: opacity override for filled zone areas.
    pub zone_opacity: f64,
    /// `m_ImageOpacity`: opacity override for user images.
    pub image_opacity: f64,
    /// `m_FilledShapeOpacity`: opacity override for graphic shapes.
    pub filled_shape_opacity: f64,
    /// `m_OutsideGroupOpacity`: opacity override for items outside the entered group.
    pub outside_group_opacity: f64,
    /// `m_FlipBoardView`: true if the board is flipped to show the mirrored view.
    pub flip_board_view: bool,
}

impl PcbDisplayOptions {
    /// `PCB_DISPLAY_OPTIONS()`: the default member initializer (`m_FlipBoardView = false`), then
    /// the body's assignments.
    pub const fn new() -> Self {
        Self {
            zone_display_mode: ZoneDisplayMode::SHOW_FILLED,
            contrast_mode_display: HighContrastMode::NORMAL,
            net_color_mode: NetColorMode::RATSNEST,
            track_opacity: 1.0,
            via_opacity: 1.0,
            pad_opacity: 1.0,
            zone_opacity: 1.0,
            image_opacity: 1.0,
            filled_shape_opacity: 1.0,
            outside_group_opacity: 1.0,
            flip_board_view: false,
        }
    }
}

impl Default for PcbDisplayOptions {
    fn default() -> Self {
        Self::new()
    }
}
