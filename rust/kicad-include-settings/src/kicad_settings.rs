// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/settings/kicad_settings.h`: [`KicadSettings`] (`class KICAD_SETTINGS`, the project
//! manager's settings), [`LibOverride`] and [`PCM_DEFAULT_REPOSITORY_URL`].
//!
//! `getLegacyFrameName`, the destructor and the default member initializers are the header's.
//! The constructor and `MigrateFromLegacy` are `common/settings/kicad_settings.cpp`
//! ([`JSON_SETTINGS_CPP_UNIT`]).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use kicad_map_helpers::wx_string::WxString;

use crate::app_settings::{AppSettingsBase, LegacyFrameName};
use crate::foreign::{WxPoint, WxSize};
use crate::json_settings::WxConfigHandle;
use crate::json_settings_internals::NlohmannJson;
use crate::{std_string, unported, Result, StdString, JSON_SETTINGS_CPP_UNIT};

/// `#define PCM_DEFAULT_REPOSITORY_URL "https://repository.kicad.org/repository.json"`.
pub const PCM_DEFAULT_REPOSITORY_URL: &str = "https://repository.kicad.org/repository.json";

/// The legacy frame name `KICAD_SETTINGS::getLegacyFrameName` returns.
pub const LEGACY_FRAME_NAME: &[u8] = b"KicadFrame";

/// `int m_TemplateFilterChoice = 0`: the default member initializer every `KICAD_SETTINGS`
/// constructor applies.
pub const TEMPLATE_FILTER_CHOICE_DEFAULT: i32 = 0;

/// `struct LIB_OVERRIDE`: per-library override flags for libraries in read-only nested tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LibOverride {
    /// `bool disabled = false`.
    pub disabled: bool,
    /// `bool hidden = false`.
    pub hidden: bool,
}

impl Default for LibOverride {
    /// Default (and value) initialisation: both default member initializers.
    fn default() -> Self {
        Self {
            disabled: false,
            hidden: false,
        }
    }
}

/// `class KICAD_SETTINGS : public APP_SETTINGS_BASE`.
#[derive(Debug)]
pub struct KicadSettings<J> {
    /// The `APP_SETTINGS_BASE` base.
    pub base: AppSettingsBase<J>,
    /// `m_LeftWinWidth`.
    pub left_win_width: i32,
    /// `m_ShowHistoryPanel`.
    pub show_history_panel: bool,
    /// `m_ShowGitCommitPanel`.
    pub show_git_commit_panel: bool,
    /// `m_OpenProjects`.
    pub open_projects: Vec<WxString>,
    /// `m_lastDesignBlockLibDir`.
    pub last_design_block_lib_dir: WxString,
    /// `m_PcmRepositories`.
    pub pcm_repositories: Vec<(WxString, WxString)>,
    /// `m_PcmLastDownloadDir`.
    pub pcm_last_download_dir: WxString,
    /// `m_PcmUpdateCheck`: background update check for PCM.
    pub pcm_update_check: bool,
    /// `m_PcmLibAutoAdd`: auto add libs to the global table.
    pub pcm_lib_auto_add: bool,
    /// `m_PcmLibAutoRemove`: auto remove libs.
    pub pcm_lib_auto_remove: bool,
    /// `m_PcmLibPrefix`: generated library nickname prefix.
    pub pcm_lib_prefix: WxString,
    /// `m_PcmLastSelectedRepoId`: last used repository.
    pub pcm_last_selected_repo_id: WxString,
    /// `m_KiCadUpdateCheck`.
    pub kicad_update_check: bool,
    /// `m_lastUpdateCheckTime`.
    pub last_update_check_time: WxString,
    /// `m_lastReceivedUpdate`.
    pub last_received_update: WxString,
    /// `m_TemplateWindowPos`: last position of the template window.
    pub template_window_pos: WxPoint,
    /// `m_TemplateWindowSize`: last size of the template window.
    pub template_window_size: WxSize,
    /// `m_LastUsedTemplate`: last used project template path.
    pub last_used_template: WxString,
    /// `m_RecentTemplates`.
    pub recent_templates: Vec<WxString>,
    /// `m_PinnedTemplates`: template directories kept at the top of the selector list.
    pub pinned_templates: Vec<WxString>,
    /// `int m_TemplateFilterChoice = 0` ([`TEMPLATE_FILTER_CHOICE_DEFAULT`]).
    pub template_filter_choice: i32,
    /// `m_BrowsedTemplatesPath`: most recently browsed external template directory.
    pub browsed_templates_path: WxString,
    /// `m_LibOverrides`: normalized table file path to library nickname to its overrides.
    pub lib_overrides: BTreeMap<WxString, BTreeMap<WxString, LibOverride>>,
}

impl<J: NlohmannJson> LegacyFrameName for KicadSettings<J> {
    /// `std::string getLegacyFrameName() const override { return "KicadFrame"; }`.
    fn get_legacy_frame_name(&self) -> Result<StdString> {
        std_string(LEGACY_FRAME_NAME)
    }
}

impl<J: NlohmannJson> KicadSettings<J> {
    /// `KICAD_SETTINGS()`.
    pub fn new() -> Result<Self> {
        // UNPORTED(common.settings.application.ui.p003): KICAD_SETTINGS::KICAD_SETTINGS
        unported("KICAD_SETTINGS::KICAD_SETTINGS", JSON_SETTINGS_CPP_UNIT)
    }

    /// `virtual ~KICAD_SETTINGS() {}`: the empty body, the members, then
    /// `~APP_SETTINGS_BASE()`.
    pub fn destroy(self) -> Result<()> {
        let Self { base, .. } = self;
        base.destroy()
    }

    /// `virtual bool MigrateFromLegacy( wxConfigBase* aLegacyConfig ) override`.
    pub fn migrate_from_legacy(&mut self, _config: Option<WxConfigHandle>) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): KICAD_SETTINGS::MigrateFromLegacy
        unported("KICAD_SETTINGS::MigrateFromLegacy", JSON_SETTINGS_CPP_UNIT)
    }
}
