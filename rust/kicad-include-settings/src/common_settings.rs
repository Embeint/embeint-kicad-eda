// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2020 Jon Evans <jon@craftyjon.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/settings/common_settings.h`: [`CommonSettings`] (`class COMMON_SETTINGS`), the
//! settings shared by every application, its nested structs and its enums.
//!
//! `CsInternals` and `AutosaveUsesLocalHistory` are the header's bodies. The constructor,
//! destructor, migrations and `InitializeEnvironment` are `common/settings/common_settings.cpp`
//! ([`COMMON_SETTINGS_CPP_UNIT`]). As in [`crate::app_settings`], `value_init()` is `T{}`.

use alloc::boxed::Box;
use alloc::vec::Vec;

use kicad_map_helpers::wx_string::WxString;

use crate::environment::EnvVarMap;
use crate::foreign::{
    BoardOpacityDefaultsSlot, CommonSettingsInternalsSlot, MouseDragActionValue, TemplatesSlot,
};
use crate::json_settings::{JsonSettings, WxConfigHandle};
use crate::json_settings_internals::NlohmannJson;
use crate::{int_enum, unported, Error, Result, COMMON_SETTINGS_CPP_UNIT};

int_enum! {
    /// `enum class ICON_THEME`.
    IconTheme {
        /// `LIGHT`.
        LIGHT = 0,
        /// `DARK`.
        DARK = 1,
        /// `AUTO`.
        AUTO = 2,
    }
}

int_enum! {
    /// `enum class APP_THEME`.
    AppTheme {
        /// `LIGHT`.
        LIGHT = 0,
        /// `DARK`.
        DARK = 1,
        /// `AUTO`.
        AUTO = 2,
    }
}

int_enum! {
    /// `enum class BACKUP_FORMAT`.
    BackupFormat {
        /// Git-based local history (default).
        INCREMENTAL = 0,
        /// Zip archive snapshots; autosave uses recovery files.
        ZIP = 1,
    }
}

int_enum! {
    /// `enum class BACKUP_LOCATION`.
    BackupLocation {
        /// Inside the project directory (default).
        PROJECT_DIR = 0,
        /// Under the KiCad user data directory.
        USER_DIR = 1,
    }
}

int_enum! {
    /// `enum class TOUCHPAD_MODE`.
    TouchpadMode {
        /// `NATIVE_GESTURES`.
        NATIVE_GESTURES = 0,
        /// `SCROLL_GESTURES`.
        SCROLL_GESTURES = 1,
    }
}

/// `struct COMMON_SETTINGS::APPEARANCE`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    /// `show_scrollbars`.
    pub show_scrollbars: bool,
    /// `canvas_scale`.
    pub canvas_scale: f64,
    /// `icon_theme`.
    pub icon_theme: IconTheme,
    /// `app_theme`.
    pub app_theme: AppTheme,
    /// `use_icons_in_menus`.
    pub use_icons_in_menus: bool,
    /// `apply_icon_scale_to_fonts`.
    pub apply_icon_scale_to_fonts: bool,
    /// `hicontrast_dimming_factor`.
    pub hicontrast_dimming_factor: f64,
    /// `text_editor_zoom`.
    pub text_editor_zoom: i32,
    /// `toolbar_icon_size`.
    pub toolbar_icon_size: i32,
    /// `grid_striping`.
    pub grid_striping: bool,
    /// `use_custom_cursors`.
    pub use_custom_cursors: bool,
    /// `zoom_correction_factor`.
    pub zoom_correction_factor: f64,
}

impl Appearance {
    /// `APPEARANCE{}`.
    pub const fn value_init() -> Self {
        Self {
            show_scrollbars: false,
            canvas_scale: 0.0,
            icon_theme: IconTheme::value_init(),
            app_theme: AppTheme::value_init(),
            use_icons_in_menus: false,
            apply_icon_scale_to_fonts: false,
            hicontrast_dimming_factor: 0.0,
            text_editor_zoom: 0,
            toolbar_icon_size: 0,
            grid_striping: false,
            use_custom_cursors: false,
            zoom_correction_factor: 0.0,
        }
    }
}

/// `struct COMMON_SETTINGS::AUTO_BACKUP`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AutoBackup {
    /// `enabled`: automatically back up the project when files are saved.
    pub enabled: bool,
    /// `format`: incremental git history or zip archives.
    pub format: BackupFormat,
    /// `location`: where backups, history and autosave files live.
    pub location: BackupLocation,
    /// `backup_on_autosave`.
    pub backup_on_autosave: bool,
    /// `limit_total_files`: maximum number of backup archives to retain.
    pub limit_total_files: i32,
    /// `limit_daily_files`: maximum files to keep per day, 0 for unlimited.
    pub limit_daily_files: i32,
    /// `min_interval`: minimum time, in seconds, between subsequent backups.
    pub min_interval: i32,
    /// `unsigned long long limit_total_size`: maximum total size of backups, 0 for unlimited.
    pub limit_total_size: u64,
}

impl AutoBackup {
    /// `constexpr static unsigned long long UNLIMITED_SIZE = 0`.
    pub const UNLIMITED_SIZE: u64 = 0;

    /// `AUTO_BACKUP{}`.
    pub const fn value_init() -> Self {
        Self {
            enabled: false,
            format: BackupFormat::value_init(),
            location: BackupLocation::value_init(),
            backup_on_autosave: false,
            limit_total_files: 0,
            limit_daily_files: 0,
            min_interval: 0,
            limit_total_size: 0,
        }
    }
}

/// `struct COMMON_SETTINGS::ENVIRONMENT`.
#[derive(Debug, PartialEq, Eq)]
pub struct Environment {
    /// `vars`.
    pub vars: EnvVarMap,
}

impl Environment {
    /// `ENVIRONMENT{}`.
    pub const fn value_init() -> Self {
        Self {
            vars: EnvVarMap::new(),
        }
    }
}

/// `struct COMMON_SETTINGS::INPUT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input {
    /// `focus_follow_sch_pcb`.
    pub focus_follow_sch_pcb: bool,
    /// `auto_pan`.
    pub auto_pan: bool,
    /// `auto_pan_acceleration`.
    pub auto_pan_acceleration: i32,
    /// `center_on_zoom`.
    pub center_on_zoom: bool,
    /// `immediate_actions`.
    pub immediate_actions: bool,
    /// `warp_mouse_on_move`.
    pub warp_mouse_on_move: bool,
    /// `horizontal_pan`.
    pub horizontal_pan: bool,
    /// `hotkey_feedback`.
    pub hotkey_feedback: bool,
    /// `zoom_acceleration`.
    pub zoom_acceleration: bool,
    /// `zoom_speed`.
    pub zoom_speed: i32,
    /// `zoom_speed_auto`.
    pub zoom_speed_auto: bool,
    /// `touchpad_mode`.
    pub touchpad_mode: TouchpadMode,
    /// `scroll_modifier_zoom`.
    pub scroll_modifier_zoom: i32,
    /// `scroll_modifier_pan_h`.
    pub scroll_modifier_pan_h: i32,
    /// `scroll_modifier_pan_v`.
    pub scroll_modifier_pan_v: i32,
    /// `motion_pan_modifier`.
    pub motion_pan_modifier: i32,
    /// `drag_left`.
    pub drag_left: MouseDragActionValue,
    /// `drag_middle`.
    pub drag_middle: MouseDragActionValue,
    /// `drag_right`.
    pub drag_right: MouseDragActionValue,
    /// `reverse_scroll_zoom`.
    pub reverse_scroll_zoom: bool,
    /// `reverse_scroll_pan_h`.
    pub reverse_scroll_pan_h: bool,
}

impl Input {
    /// `INPUT{}`.
    pub const fn value_init() -> Self {
        Self {
            focus_follow_sch_pcb: false,
            auto_pan: false,
            auto_pan_acceleration: 0,
            center_on_zoom: false,
            immediate_actions: false,
            warp_mouse_on_move: false,
            horizontal_pan: false,
            hotkey_feedback: false,
            zoom_acceleration: false,
            zoom_speed: 0,
            zoom_speed_auto: false,
            touchpad_mode: TouchpadMode::value_init(),
            scroll_modifier_zoom: 0,
            scroll_modifier_pan_h: 0,
            scroll_modifier_pan_v: 0,
            motion_pan_modifier: 0,
            drag_left: MouseDragActionValue::value_init(),
            drag_middle: MouseDragActionValue::value_init(),
            drag_right: MouseDragActionValue::value_init(),
            reverse_scroll_zoom: false,
            reverse_scroll_pan_h: false,
        }
    }
}

/// `struct COMMON_SETTINGS::SPACEMOUSE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpaceMouse {
    /// `rotate_speed`.
    pub rotate_speed: i32,
    /// `pan_speed`.
    pub pan_speed: i32,
    /// `reverse_rotate`.
    pub reverse_rotate: bool,
    /// `reverse_pan_x`.
    pub reverse_pan_x: bool,
    /// `reverse_pan_y`.
    pub reverse_pan_y: bool,
    /// `reverse_zoom`.
    pub reverse_zoom: bool,
}

impl SpaceMouse {
    /// `SPACEMOUSE{}`.
    pub const fn value_init() -> Self {
        Self {
            rotate_speed: 0,
            pan_speed: 0,
            reverse_rotate: false,
            reverse_pan_x: false,
            reverse_pan_y: false,
            reverse_zoom: false,
        }
    }
}

/// `struct COMMON_SETTINGS::GRAPHICS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommonGraphics {
    /// `canvas_type`: an `EDA_DRAW_PANEL_GAL::GAL_TYPE_*` value.
    pub canvas_type: i32,
    /// `aa_mode`.
    pub aa_mode: i32,
}

impl CommonGraphics {
    /// `GRAPHICS{}`.
    pub const fn value_init() -> Self {
        Self {
            canvas_type: 0,
            aa_mode: 0,
        }
    }
}

/// `struct COMMON_SETTINGS::SESSION`.
#[derive(Debug, PartialEq, Eq)]
pub struct Session {
    /// `remember_open_files`.
    pub remember_open_files: bool,
    /// `pinned_symbol_libs`.
    pub pinned_symbol_libs: Vec<WxString>,
    /// `pinned_fp_libs`.
    pub pinned_fp_libs: Vec<WxString>,
    /// `pinned_design_block_libs`.
    pub pinned_design_block_libs: Vec<WxString>,
}

impl Session {
    /// `SESSION{}`.
    pub const fn value_init() -> Self {
        Self {
            remember_open_files: false,
            pinned_symbol_libs: Vec::new(),
            pinned_fp_libs: Vec::new(),
            pinned_design_block_libs: Vec::new(),
        }
    }
}

/// `struct COMMON_SETTINGS::SYSTEM`.
#[derive(Debug, PartialEq, Eq)]
pub struct CommonSystem {
    /// `local_history_debounce`.
    pub local_history_debounce: i32,
    /// `text_editor`.
    pub text_editor: WxString,
    /// `file_explorer`.
    pub file_explorer: WxString,
    /// `file_history_size`.
    pub file_history_size: i32,
    /// `language`.
    pub language: WxString,
    /// `pdf_viewer_name`.
    pub pdf_viewer_name: WxString,
    /// `use_system_pdf_viewer`.
    pub use_system_pdf_viewer: bool,
    /// `working_dir`.
    pub working_dir: WxString,
    /// `clear_3d_cache_interval`.
    pub clear_3d_cache_interval: i32,
}

impl CommonSystem {
    /// `SYSTEM{}`.
    pub const fn value_init() -> Self {
        Self {
            local_history_debounce: 0,
            text_editor: WxString::new(),
            file_explorer: WxString::new(),
            file_history_size: 0,
            language: WxString::new(),
            pdf_viewer_name: WxString::new(),
            use_system_pdf_viewer: false,
            working_dir: WxString::new(),
            clear_3d_cache_interval: 0,
        }
    }
}

/// `struct COMMON_SETTINGS::DO_NOT_SHOW_AGAIN`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DoNotShowAgain {
    /// `zone_fill_warning`.
    pub zone_fill_warning: bool,
    /// `env_var_overwrite_warning`.
    pub env_var_overwrite_warning: bool,
    /// `scaled_3d_models_warning`.
    pub scaled_3d_models_warning: bool,
    /// `data_collection_prompt`.
    pub data_collection_prompt: bool,
    /// `update_check_prompt`.
    pub update_check_prompt: bool,
    /// `migrate_wrl_prompt`.
    pub migrate_wrl_prompt: bool,
}

impl DoNotShowAgain {
    /// `DO_NOT_SHOW_AGAIN{}`.
    pub const fn value_init() -> Self {
        Self {
            zone_fill_warning: false,
            env_var_overwrite_warning: false,
            scaled_3d_models_warning: false,
            data_collection_prompt: false,
            update_check_prompt: false,
            migrate_wrl_prompt: false,
        }
    }
}

/// `struct COMMON_SETTINGS::EMBED_FILE_DEFAULTS`: the sticky "Embed file" choice per picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmbedFileDefaults {
    /// `datasheet`.
    pub datasheet: bool,
    /// `drawing_sheet`.
    pub drawing_sheet: bool,
    /// `model_3d`.
    pub model_3d: bool,
    /// `sim_model`.
    pub sim_model: bool,
}

impl EmbedFileDefaults {
    /// `EMBED_FILE_DEFAULTS{}`.
    pub const fn value_init() -> Self {
        Self {
            datasheet: false,
            drawing_sheet: false,
            model_3d: false,
            sim_model: false,
        }
    }
}

/// `struct COMMON_SETTINGS::RELATIVE_PATH_DEFAULTS`: the sticky "Use relative path" choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RelativePathDefaults {
    /// `drawing_sheet`.
    pub drawing_sheet: bool,
    /// `jobset_destination`.
    pub jobset_destination: bool,
}

impl RelativePathDefaults {
    /// `RELATIVE_PATH_DEFAULTS{}`.
    pub const fn value_init() -> Self {
        Self {
            drawing_sheet: false,
            jobset_destination: false,
        }
    }
}

/// `struct COMMON_SETTINGS::PACKAGE_MANAGER`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackageManager {
    /// `sash_pos`.
    pub sash_pos: i32,
}

impl PackageManager {
    /// `PACKAGE_MANAGER{}`.
    pub const fn value_init() -> Self {
        Self { sash_pos: 0 }
    }
}

/// `struct COMMON_SETTINGS::GIT_REPOSITORY`.
#[derive(Debug, PartialEq, Eq)]
pub struct GitRepository {
    /// `name`.
    pub name: WxString,
    /// `path`.
    pub path: WxString,
    /// `authType`.
    pub auth_type: WxString,
    /// `username`.
    pub username: WxString,
    /// `ssh_path`.
    pub ssh_path: WxString,
    /// `active`.
    pub active: bool,
    /// `checkValid`.
    pub check_valid: bool,
}

impl GitRepository {
    /// `GIT_REPOSITORY{}`.
    pub const fn value_init() -> Self {
        Self {
            name: WxString::new(),
            path: WxString::new(),
            auth_type: WxString::new(),
            username: WxString::new(),
            ssh_path: WxString::new(),
            active: false,
            check_valid: false,
        }
    }
}

/// `struct COMMON_SETTINGS::GIT`.
#[derive(Debug, PartialEq, Eq)]
pub struct Git {
    /// `repositories`.
    pub repositories: Vec<GitRepository>,
    /// `enableGit`.
    pub enable_git: bool,
    /// `updatInterval`.
    pub updat_interval: i32,
    /// `useDefaultAuthor`.
    pub use_default_author: bool,
    /// `authorName`.
    pub author_name: WxString,
    /// `authorEmail`.
    pub author_email: WxString,
    /// `showContributorAvatars`.
    pub show_contributor_avatars: bool,
}

impl Git {
    /// `GIT{}`.
    pub const fn value_init() -> Self {
        Self {
            repositories: Vec::new(),
            enable_git: false,
            updat_interval: 0,
            use_default_author: false,
            author_name: WxString::new(),
            author_email: WxString::new(),
            show_contributor_avatars: false,
        }
    }
}

/// `struct COMMON_SETTINGS::API`.
#[derive(Debug, PartialEq, Eq)]
pub struct Api {
    /// `python_interpreter`.
    pub python_interpreter: WxString,
    /// `enable_server`.
    pub enable_server: bool,
}

impl Api {
    /// `API{}`.
    pub const fn value_init() -> Self {
        Self {
            python_interpreter: WxString::new(),
            enable_server: false,
        }
    }
}

/// `struct COMMON_SETTINGS::LEGACY_3D_SEARCH_PATH` (private).
#[derive(Debug, PartialEq, Eq)]
pub struct Legacy3dSearchPath {
    /// `m_Alias`: alias to the base path.
    pub alias: WxString,
    /// `m_Pathvar`: base path as stored in the config file.
    pub pathvar: WxString,
    /// `m_Pathexp`: expanded base path.
    pub pathexp: WxString,
    /// `m_Description`: description of the aliased path.
    pub description: WxString,
}

/// The undefined dereference of a null `m_csInternals`.
pub const NULL_CS_INTERNALS: &str = "dereference of a null m_csInternals";

/// `class COMMON_SETTINGS : public JSON_SETTINGS`.
#[derive(Debug)]
pub struct CommonSettings<J> {
    /// The `JSON_SETTINGS` base.
    pub base: JsonSettings<J>,
    /// `m_Appearance`.
    pub appearance: Appearance,
    /// `m_Backup`.
    pub backup: AutoBackup,
    /// `m_Env`.
    pub env: Environment,
    /// `m_Input`.
    pub input: Input,
    /// `m_SpaceMouse`.
    pub space_mouse: SpaceMouse,
    /// `m_Graphics`.
    pub graphics: CommonGraphics,
    /// `m_Session`.
    pub session: Session,
    /// `m_System`.
    pub system: CommonSystem,
    /// `m_DoNotShowAgain`.
    pub do_not_show_again: DoNotShowAgain,
    /// `m_EmbedFileDefaults`.
    pub embed_file_defaults: EmbedFileDefaults,
    /// `m_RelativePathDefaults`.
    pub relative_path_defaults: RelativePathDefaults,
    /// `m_BoardOpacityDefaults`.
    pub board_opacity_defaults: BoardOpacityDefaultsSlot,
    /// `m_PackageManager`.
    pub package_manager: PackageManager,
    /// `m_Git`.
    pub git: Git,
    /// `m_Api`.
    pub api: Api,
    /// `m_FieldNameTemplates`: global field name templates shared by all project editors.
    pub field_name_templates: TemplatesSlot,
    /// `m_Extra3DSearchDirs`: extra directories to search for 3D models.
    pub extra_3d_search_dirs: Vec<WxString>,
    /// `m_DeclinedModelPreviewRequirements`.
    pub declined_model_preview_requirements: Vec<WxString>,
    /// `m_csInternals` (`std::unique_ptr<COMMON_SETTINGS_INTERNALS>`, may be null).
    pub cs_internals: Option<Box<CommonSettingsInternalsSlot>>,
}

impl<J: NlohmannJson> CommonSettings<J> {
    /// `COMMON_SETTINGS()`.
    pub fn new() -> Result<Self> {
        // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::COMMON_SETTINGS
        unported("COMMON_SETTINGS::COMMON_SETTINGS", COMMON_SETTINGS_CPP_UNIT)
    }

    /// `virtual ~COMMON_SETTINGS()`.
    pub fn destroy(self) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::~COMMON_SETTINGS
        unported(
            "COMMON_SETTINGS::~COMMON_SETTINGS",
            COMMON_SETTINGS_CPP_UNIT,
        )
    }

    /// `COMMON_SETTINGS_INTERNALS& CsInternals() { return *m_csInternals; }`. A null
    /// `m_csInternals` makes the dereference undefined.
    pub fn cs_internals(&mut self) -> Result<&mut CommonSettingsInternalsSlot> {
        self.cs_internals
            .as_deref_mut()
            .ok_or(Error::Undefined(NULL_CS_INTERNALS))
    }

    /// `const COMMON_SETTINGS_INTERNALS& CsInternals() const { return *m_csInternals; }`.
    pub fn cs_internals_const(&self) -> Result<&CommonSettingsInternalsSlot> {
        self.cs_internals
            .as_deref()
            .ok_or(Error::Undefined(NULL_CS_INTERNALS))
    }

    /// `virtual bool MigrateFromLegacy( wxConfigBase* aLegacyConfig ) override`.
    pub fn migrate_from_legacy(&mut self, _config: Option<WxConfigHandle>) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::MigrateFromLegacy
        unported(
            "COMMON_SETTINGS::MigrateFromLegacy",
            COMMON_SETTINGS_CPP_UNIT,
        )
    }

    /// `void InitializeEnvironment()`.
    pub fn initialize_environment(&mut self) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::InitializeEnvironment
        unported(
            "COMMON_SETTINGS::InitializeEnvironment",
            COMMON_SETTINGS_CPP_UNIT,
        )
    }

    /// `bool AutosaveUsesLocalHistory() const { return m_Backup.enabled
    /// && m_Backup.format == BACKUP_FORMAT::INCREMENTAL; }`.
    pub fn autosave_uses_local_history(&self) -> bool {
        self.backup.enabled && self.backup.format == BackupFormat::INCREMENTAL
    }

    /// `bool migrateSchema<N>to<N+1>()` for `N` from 0 to 6 (private).
    pub fn migrate_schema(&mut self, from: i32) -> Result<bool> {
        let upstream = match from {
            // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::migrateSchema0to1
            0 => "COMMON_SETTINGS::migrateSchema0to1",
            // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::migrateSchema1to2
            1 => "COMMON_SETTINGS::migrateSchema1to2",
            // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::migrateSchema2to3
            2 => "COMMON_SETTINGS::migrateSchema2to3",
            // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::migrateSchema3to4
            3 => "COMMON_SETTINGS::migrateSchema3to4",
            // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::migrateSchema4to5
            4 => "COMMON_SETTINGS::migrateSchema4to5",
            // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::migrateSchema5to6
            5 => "COMMON_SETTINGS::migrateSchema5to6",
            // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::migrateSchema6to7
            _ => "COMMON_SETTINGS::migrateSchema6to7",
        };
        unported(upstream, COMMON_SETTINGS_CPP_UNIT)
    }

    /// `static bool getLegacy3DHollerith( const std::string& aString, size_t& aIndex,
    /// wxString& aResult )` (private).
    pub fn get_legacy_3d_hollerith(
        _string: &[u8],
        _index: &mut usize,
        _result: &mut WxString,
    ) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::getLegacy3DHollerith
        unported(
            "COMMON_SETTINGS::getLegacy3DHollerith",
            COMMON_SETTINGS_CPP_UNIT,
        )
    }

    /// `bool readLegacy3DResolverCfg( const wxString& aPath,
    /// std::vector<LEGACY_3D_SEARCH_PATH>& aSearchPaths )` (private).
    pub fn read_legacy_3d_resolver_cfg(
        &mut self,
        _path: &WxString,
        _search_paths: &mut Vec<Legacy3dSearchPath>,
    ) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p002): COMMON_SETTINGS::readLegacy3DResolverCfg
        unported(
            "COMMON_SETTINGS::readLegacy3DResolverCfg",
            COMMON_SETTINGS_CPP_UNIT,
        )
    }
}
