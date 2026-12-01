// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/paths.h`: the path macros and `PATHS`, the static helper that centralises KiCad's
//! paths.
//!
//! - `UNIX_STRING_DIR_SEP`, `WIN_STRING_DIR_SEP` and `KICAD_PATH_STR` expand to `wxT( "..." )`
//!   wide literals, kept as their `wchar_t` units. `KICAD_PATH_STR` is `"KiCad"` under
//!   `__WXMAC__` or `__WXMSW__` and `"kicad"` otherwise ([`kicad_path_str`]).
//! - Every static member of `PATHS` is defined in `common/paths.cpp`, owned by
//!   [`COMMON_UI_P030`]. [`PathsApi`] is the interface, with the header's default arguments
//!   (`aRespectRunFromBuildDir = true`, `aPathToFile = false`, `aIncludeVer = true`,
//!   `aUseEnv = true`) as provided methods; [`Paths`] is the production implementation. The
//!   `__WXMAC__` and `_WIN32` members are declared on those platforms only; they are kept and
//!   deferred alike.
//! - The private inline constructor `PATHS() {}` has an empty body and no members to set.

use crate::{unported, Result, COMMON_UI_P030};
use alloc::vec::Vec;
use kicad_map_helpers::{WChar, WxString};

/// `UNIX_STRING_DIR_SEP`: `wxT( "/" )`.
pub const UNIX_STRING_DIR_SEP: &[WChar] = &[0x2F];

/// `WIN_STRING_DIR_SEP`: `wxT( "\\" )`.
pub const WIN_STRING_DIR_SEP: &[WChar] = &[0x5C];

/// `wxT( "KiCad" )`.
const KICAD_PATH_STR_PRETTY: &[WChar] = &[0x4B, 0x69, 0x43, 0x61, 0x64];

/// `wxT( "kicad" )`.
const KICAD_PATH_STR_LOWER: &[WChar] = &[0x6B, 0x69, 0x63, 0x61, 0x64];

/// The wxWidgets port macros `paths.h` reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WxPort {
    /// `defined( __WXMAC__ )`.
    pub wxmac: bool,
    /// `defined( __WXMSW__ )`.
    pub wxmsw: bool,
}

impl WxPort {
    /// The pinned oracle's port: wxGTK on Linux, neither macro defined.
    pub const LINUX_GTK: Self = Self {
        wxmac: false,
        wxmsw: false,
    };
}

/// `KICAD_PATH_STR` for `port`: lowercase or pretty case depending on platform.
pub const fn kicad_path_str(port: WxPort) -> &'static [WChar] {
    if port.wxmac || port.wxmsw {
        KICAD_PATH_STR_PRETTY
    } else {
        KICAD_PATH_STR_LOWER
    }
}

/// An opaque `wxFileName&` (the out parameter of the private `getUserDocumentPath`).
#[derive(Debug, Default)]
pub struct FileNameRef(pub u64);

/// The static members of `PATHS`. The default arguments are provided methods.
pub trait PathsApi {
    /// `static wxString GetUserScriptingPath()`.
    fn get_user_scripting_path(&mut self) -> Result<WxString>;
    /// `static wxString GetUserTemplatesPath()`.
    fn get_user_templates_path(&mut self) -> Result<WxString>;
    /// `static wxString GetUserPluginsPath()`.
    fn get_user_plugins_path(&mut self) -> Result<WxString>;
    /// `static wxString GetDefaultUserProjectsPath()`.
    fn get_default_user_projects_path(&mut self) -> Result<WxString>;
    /// `static wxString GetDefaultUserSymbolsPath()`.
    fn get_default_user_symbols_path(&mut self) -> Result<WxString>;
    /// `static wxString GetDefaultUserFootprintsPath()`.
    fn get_default_user_footprints_path(&mut self) -> Result<WxString>;
    /// `static wxString GetDefaultUserDesignBlocksPath()`.
    fn get_default_user_design_blocks_path(&mut self) -> Result<WxString>;
    /// `static wxString GetDefaultUser3DModelsPath()`.
    fn get_default_user_3d_models_path(&mut self) -> Result<WxString>;
    /// `static wxString GetStockDataPath( bool aRespectRunFromBuildDir )`.
    fn get_stock_data_path(&mut self, respect_run_from_build_dir: bool) -> Result<WxString>;
    /// `GetStockDataPath()`: the default argument `aRespectRunFromBuildDir = true`.
    fn get_stock_data_path_default(&mut self) -> Result<WxString> {
        self.get_stock_data_path(true)
    }
    /// `static wxString GetStockEDALibraryPath()`.
    fn get_stock_eda_library_path(&mut self) -> Result<WxString>;
    /// `static wxString GetDefault3rdPartyPath()`.
    fn get_default_3rd_party_path(&mut self) -> Result<WxString>;
    /// `static wxString GetStockSymbolsPath()`.
    fn get_stock_symbols_path(&mut self) -> Result<WxString>;
    /// `static wxString GetStockFootprintsPath()`.
    fn get_stock_footprints_path(&mut self) -> Result<WxString>;
    /// `static wxString GetStockDesignBlocksPath()`.
    fn get_stock_design_blocks_path(&mut self) -> Result<WxString>;
    /// `static wxString GetStock3dmodelsPath()`.
    fn get_stock_3dmodels_path(&mut self) -> Result<WxString>;
    /// `static wxString GetStockScriptingPath()`.
    fn get_stock_scripting_path(&mut self) -> Result<WxString>;
    /// `static wxString GetStockPluginsPath()`.
    fn get_stock_plugins_path(&mut self) -> Result<WxString>;
    /// `static wxString GetStockPlugins3DPath()`.
    fn get_stock_plugins_3d_path(&mut self) -> Result<WxString>;
    /// `static wxString GetStockDemosPath()`.
    fn get_stock_demos_path(&mut self) -> Result<WxString>;
    /// `static wxString GetStockTemplatesPath()`.
    fn get_stock_templates_path(&mut self) -> Result<WxString>;
    /// `static wxString GetLocaleDataPath()`.
    fn get_locale_data_path(&mut self) -> Result<WxString>;
    /// `static wxString GetUserCachePath()`.
    fn get_user_cache_path(&mut self) -> Result<WxString>;
    /// `static wxString GetDocumentationPath()`.
    fn get_documentation_path(&mut self) -> Result<WxString>;
    /// `static wxString GetLogsPath()`.
    fn get_logs_path(&mut self) -> Result<WxString>;
    /// `static bool EnsurePathExists( const wxString& aPath, bool aPathToFile )`.
    fn ensure_path_exists(&mut self, path: &WxString, path_to_file: bool) -> Result<bool>;
    /// `EnsurePathExists( aPath )`: the default argument `aPathToFile = false`.
    fn ensure_path_exists_default(&mut self, path: &WxString) -> Result<bool> {
        self.ensure_path_exists(path, false)
    }
    /// `static void EnsureUserPathsExist()`.
    fn ensure_user_paths_exist(&mut self) -> Result<()>;
    /// `static wxString GetOSXKicadUserDataDir()` (`__WXMAC__` only).
    fn get_osx_kicad_user_data_dir(&mut self) -> Result<WxString>;
    /// `static wxString GetOSXKicadMachineDataDir()` (`__WXMAC__` only).
    fn get_osx_kicad_machine_data_dir(&mut self) -> Result<WxString>;
    /// `static wxString GetOSXKicadDataDir()` (`__WXMAC__` only).
    fn get_osx_kicad_data_dir(&mut self) -> Result<WxString>;
    /// `static wxString GetWindowsFontConfigDir()` (`_WIN32` only).
    fn get_windows_font_config_dir(&mut self) -> Result<WxString>;
    /// `static wxString GetWindowsBaseSharePath()` (`_WIN32` only).
    fn get_windows_base_share_path(&mut self) -> Result<WxString>;
    /// `static wxString GetUserSettingsPath()`.
    fn get_user_settings_path(&mut self) -> Result<WxString>;
    /// `static wxString CalculateUserSettingsPath( bool aIncludeVer, bool aUseEnv )`.
    fn calculate_user_settings_path(
        &mut self,
        include_ver: bool,
        use_env: bool,
    ) -> Result<WxString>;
    /// `CalculateUserSettingsPath( aIncludeVer )`: the default argument `aUseEnv = true`.
    fn calculate_user_settings_path_default_use_env(
        &mut self,
        include_ver: bool,
    ) -> Result<WxString> {
        self.calculate_user_settings_path(include_ver, true)
    }
    /// `CalculateUserSettingsPath()`: the default arguments `aIncludeVer = true` and
    /// `aUseEnv = true`.
    fn calculate_user_settings_path_default(&mut self) -> Result<WxString> {
        self.calculate_user_settings_path(true, true)
    }
    /// `static const wxString& GetExecutablePath()`, copied.
    fn get_executable_path(&mut self) -> Result<WxString>;
    /// `static wxString ResolveSiblingExecutable( const wxString& aBaseName )`.
    fn resolve_sibling_executable(&mut self, base_name: &WxString) -> Result<WxString>;
    /// `static wxString FindKiCadBuildRoot( const wxString& aExecutablePath )`.
    fn find_kicad_build_root(&mut self, executable_path: &WxString) -> Result<WxString>;
    /// `static const wxString& GetBuildRoot()`, copied.
    fn get_build_root(&mut self) -> Result<WxString>;
    /// `static bool RunningFromBuildDir()`.
    fn running_from_build_dir(&mut self) -> Result<bool>;
    /// `static wxString GetExecutableDir()`.
    fn get_executable_dir(&mut self) -> Result<WxString>;
    /// `static std::vector<wxString> GetToolDirectories( const wxString& aExecutableDir )`.
    fn get_tool_directories(&mut self, executable_dir: &WxString) -> Result<Vec<WxString>>;
    /// `static void getUserDocumentPath( wxFileName& aPath )` (private).
    fn get_user_document_path(&mut self, path: &mut FileNameRef) -> Result<()>;
    /// `static wxString getWindowsKiCadRoot()` (private, `_WIN32` only).
    fn get_windows_kicad_root(&mut self) -> Result<WxString>;
}

/// `class PATHS`: the production bodies, in `common/paths.cpp`.
#[derive(Debug)]
pub struct Paths {
    _private: (),
}

impl Paths {
    /// `PATHS() {}` (private): the empty body. The port exposes it so a host can reach the
    /// static members through [`PathsApi`].
    pub const fn new() -> Self {
        Self { _private: () }
    }
}

impl Default for Paths {
    fn default() -> Self {
        Self::new()
    }
}

fn deferred<T>(symbol: &'static str) -> Result<T> {
    unported(symbol, COMMON_UI_P030)
}

impl PathsApi for Paths {
    fn get_user_scripting_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetUserScriptingPath()
        deferred("PATHS::GetUserScriptingPath()")
    }
    fn get_user_templates_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetUserTemplatesPath()
        deferred("PATHS::GetUserTemplatesPath()")
    }
    fn get_user_plugins_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetUserPluginsPath()
        deferred("PATHS::GetUserPluginsPath()")
    }
    fn get_default_user_projects_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetDefaultUserProjectsPath()
        deferred("PATHS::GetDefaultUserProjectsPath()")
    }
    fn get_default_user_symbols_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetDefaultUserSymbolsPath()
        deferred("PATHS::GetDefaultUserSymbolsPath()")
    }
    fn get_default_user_footprints_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetDefaultUserFootprintsPath()
        deferred("PATHS::GetDefaultUserFootprintsPath()")
    }
    fn get_default_user_design_blocks_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetDefaultUserDesignBlocksPath()
        deferred("PATHS::GetDefaultUserDesignBlocksPath()")
    }
    fn get_default_user_3d_models_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetDefaultUser3DModelsPath()
        deferred("PATHS::GetDefaultUser3DModelsPath()")
    }
    fn get_stock_data_path(&mut self, _respect_run_from_build_dir: bool) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetStockDataPath(bool)
        deferred("PATHS::GetStockDataPath(bool)")
    }
    fn get_stock_eda_library_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetStockEDALibraryPath()
        deferred("PATHS::GetStockEDALibraryPath()")
    }
    fn get_default_3rd_party_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetDefault3rdPartyPath()
        deferred("PATHS::GetDefault3rdPartyPath()")
    }
    fn get_stock_symbols_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetStockSymbolsPath()
        deferred("PATHS::GetStockSymbolsPath()")
    }
    fn get_stock_footprints_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetStockFootprintsPath()
        deferred("PATHS::GetStockFootprintsPath()")
    }
    fn get_stock_design_blocks_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetStockDesignBlocksPath()
        deferred("PATHS::GetStockDesignBlocksPath()")
    }
    fn get_stock_3dmodels_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetStock3dmodelsPath()
        deferred("PATHS::GetStock3dmodelsPath()")
    }
    fn get_stock_scripting_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetStockScriptingPath()
        deferred("PATHS::GetStockScriptingPath()")
    }
    fn get_stock_plugins_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetStockPluginsPath()
        deferred("PATHS::GetStockPluginsPath()")
    }
    fn get_stock_plugins_3d_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetStockPlugins3DPath()
        deferred("PATHS::GetStockPlugins3DPath()")
    }
    fn get_stock_demos_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetStockDemosPath()
        deferred("PATHS::GetStockDemosPath()")
    }
    fn get_stock_templates_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetStockTemplatesPath()
        deferred("PATHS::GetStockTemplatesPath()")
    }
    fn get_locale_data_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetLocaleDataPath()
        deferred("PATHS::GetLocaleDataPath()")
    }
    fn get_user_cache_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetUserCachePath()
        deferred("PATHS::GetUserCachePath()")
    }
    fn get_documentation_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetDocumentationPath()
        deferred("PATHS::GetDocumentationPath()")
    }
    fn get_logs_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetLogsPath()
        deferred("PATHS::GetLogsPath()")
    }
    fn ensure_path_exists(&mut self, _path: &WxString, _path_to_file: bool) -> Result<bool> {
        // UNPORTED(common.application.ui.p030): PATHS::EnsurePathExists(const wxString&, bool)
        deferred("PATHS::EnsurePathExists(const wxString&, bool)")
    }
    fn ensure_user_paths_exist(&mut self) -> Result<()> {
        // UNPORTED(common.application.ui.p030): PATHS::EnsureUserPathsExist()
        deferred("PATHS::EnsureUserPathsExist()")
    }
    fn get_osx_kicad_user_data_dir(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetOSXKicadUserDataDir()
        deferred("PATHS::GetOSXKicadUserDataDir()")
    }
    fn get_osx_kicad_machine_data_dir(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetOSXKicadMachineDataDir()
        deferred("PATHS::GetOSXKicadMachineDataDir()")
    }
    fn get_osx_kicad_data_dir(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetOSXKicadDataDir()
        deferred("PATHS::GetOSXKicadDataDir()")
    }
    fn get_windows_font_config_dir(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetWindowsFontConfigDir()
        deferred("PATHS::GetWindowsFontConfigDir()")
    }
    fn get_windows_base_share_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetWindowsBaseSharePath()
        deferred("PATHS::GetWindowsBaseSharePath()")
    }
    fn get_user_settings_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetUserSettingsPath()
        deferred("PATHS::GetUserSettingsPath()")
    }
    fn calculate_user_settings_path(
        &mut self,
        _include_ver: bool,
        _use_env: bool,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::CalculateUserSettingsPath(bool, bool)
        deferred("PATHS::CalculateUserSettingsPath(bool, bool)")
    }
    fn get_executable_path(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetExecutablePath()
        deferred("PATHS::GetExecutablePath()")
    }
    fn resolve_sibling_executable(&mut self, _base_name: &WxString) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::ResolveSiblingExecutable(const wxString&)
        deferred("PATHS::ResolveSiblingExecutable(const wxString&)")
    }
    fn find_kicad_build_root(&mut self, _executable_path: &WxString) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::FindKiCadBuildRoot(const wxString&)
        deferred("PATHS::FindKiCadBuildRoot(const wxString&)")
    }
    fn get_build_root(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetBuildRoot()
        deferred("PATHS::GetBuildRoot()")
    }
    fn running_from_build_dir(&mut self) -> Result<bool> {
        // UNPORTED(common.application.ui.p030): PATHS::RunningFromBuildDir()
        deferred("PATHS::RunningFromBuildDir()")
    }
    fn get_executable_dir(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::GetExecutableDir()
        deferred("PATHS::GetExecutableDir()")
    }
    fn get_tool_directories(&mut self, _executable_dir: &WxString) -> Result<Vec<WxString>> {
        // UNPORTED(common.application.ui.p030): PATHS::GetToolDirectories(const wxString&)
        deferred("PATHS::GetToolDirectories(const wxString&)")
    }
    fn get_user_document_path(&mut self, _path: &mut FileNameRef) -> Result<()> {
        // UNPORTED(common.application.ui.p030): PATHS::getUserDocumentPath(wxFileName&)
        deferred("PATHS::getUserDocumentPath(wxFileName&)")
    }
    fn get_windows_kicad_root(&mut self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p030): PATHS::getWindowsKiCadRoot()
        deferred("PATHS::getWindowsKiCadRoot()")
    }
}
