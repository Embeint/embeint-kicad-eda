// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/settings/cvpcb_settings.h`: [`CvpcbSettings`] (`class CVPCB_SETTINGS`), whose base
//! is pcbnew's `PCB_VIEWERS_SETTINGS_BASE`.
//!
//! `getLegacyFrameName` and the destructor are the header's bodies. The constructor and
//! `MigrateFromLegacy` are `common/settings/cvpcb_settings.cpp` ([`COMMON_SETTINGS_CPP_UNIT`]).
//! `PCB_VIEWERS_SETTINGS_BASE`'s own members, constructor and destructor are inline in
//! `pcbnew/pcbnew_settings.h` ([`PCBNEW_SETTINGS_H_UNIT`]).

use kicad_map_helpers::wx_string::WxString;

use crate::app_settings::{AppSettingsBase, LegacyFrameName, WindowSettings};
use crate::foreign::{MagneticSettingsSlot, PcbDisplayOptionsSlot, PcbViewersSettingsSlot};
use crate::json_settings::WxConfigHandle;
use crate::json_settings_internals::NlohmannJson;
use crate::{
    std_string, unported, Result, StdString, COMMON_SETTINGS_CPP_UNIT, PCBNEW_SETTINGS_H_UNIT,
};

/// The legacy frame name `CVPCB_SETTINGS::getLegacyFrameName` returns.
pub const LEGACY_FRAME_NAME: &[u8] = b"CvpcbFrame";

/// `class CVPCB_SETTINGS : public PCB_VIEWERS_SETTINGS_BASE`.
#[derive(Debug)]
pub struct CvpcbSettings<J> {
    /// The `APP_SETTINGS_BASE` part of the `PCB_VIEWERS_SETTINGS_BASE` base.
    pub base: AppSettingsBase<J>,
    /// `PCB_VIEWERS_SETTINGS_BASE`'s own members.
    pub viewers: PcbViewersSettingsSlot,
    /// `m_FootprintViewer`.
    pub footprint_viewer: WindowSettings<J>,
    /// `m_FootprintViewerDisplayOptions`.
    pub footprint_viewer_display_options: PcbDisplayOptionsSlot,
    /// `m_FootprintViewerMagneticSettings`.
    pub footprint_viewer_magnetic_settings: MagneticSettingsSlot,
    /// `m_FilterFlags`.
    pub filter_flags: i32,
    /// `m_FilterString`.
    pub filter_string: WxString,
    /// `m_LibrariesWidth`.
    pub libraries_width: i32,
    /// `m_FootprintsWidth`.
    pub footprints_width: i32,
}

impl<J: NlohmannJson> LegacyFrameName for CvpcbSettings<J> {
    /// `std::string getLegacyFrameName() const override { return "CvpcbFrame"; }`.
    fn get_legacy_frame_name(&self) -> Result<StdString> {
        std_string(LEGACY_FRAME_NAME)
    }
}

impl<J: NlohmannJson> CvpcbSettings<J> {
    /// `CVPCB_SETTINGS()`.
    pub fn new() -> Result<Self> {
        // UNPORTED(common.settings.application.ui.p002): CVPCB_SETTINGS::CVPCB_SETTINGS
        unported("CVPCB_SETTINGS::CVPCB_SETTINGS", COMMON_SETTINGS_CPP_UNIT)
    }

    /// `virtual ~CVPCB_SETTINGS() {}`: the empty body, the members, then the base destructor
    /// `virtual ~PCB_VIEWERS_SETTINGS_BASE() {}` of `pcbnew_settings.h`, whose unit is not
    /// ported (the `APP_SETTINGS_BASE` destructor would follow it).
    pub fn destroy(self) -> Result<()> {
        let Self {
            base,
            footprint_viewer,
            filter_string,
            ..
        } = self;
        drop(filter_string);
        drop(footprint_viewer);
        let _unreached_base = base;
        // UNPORTED(pcbnew.application.ui.p066): PCB_VIEWERS_SETTINGS_BASE::~PCB_VIEWERS_SETTINGS_BASE
        unported(
            "PCB_VIEWERS_SETTINGS_BASE::~PCB_VIEWERS_SETTINGS_BASE",
            PCBNEW_SETTINGS_H_UNIT,
        )
    }

    /// `virtual bool MigrateFromLegacy( wxConfigBase* aLegacyConfig ) override`.
    pub fn migrate_from_legacy(&mut self, _config: Option<WxConfigHandle>) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p002): CVPCB_SETTINGS::MigrateFromLegacy
        unported(
            "CVPCB_SETTINGS::MigrateFromLegacy",
            COMMON_SETTINGS_CPP_UNIT,
        )
    }
}
