// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/build_version.h`: declarations only, defined in `common/build_version.cpp` (unit
//! [`BITMAP_BUILD_VERSION_UNIT`]). The header's bodies are `GetVersionInfoData`'s default
//! arguments (`aHtml = false`, `aBrief = false`), the provided methods of [`BuildVersionApi`];
//! its required methods are the full declarations, which [`Deferred`] defers.

use crate::{unported, Result, BITMAP_BUILD_VERSION_UNIT};
use kicad_map_helpers::wx_string::WxString;

/// The default argument `aHtml = false` of `GetVersionInfoData`.
pub const VERSION_INFO_DEFAULT_HTML: bool = false;
/// The default argument `aBrief = false` of `GetVersionInfoData`.
pub const VERSION_INFO_DEFAULT_BRIEF: bool = false;

/// The functions `build_version.h` declares.
pub trait BuildVersionApi {
    /// `wxString GetBuildVersion()`.
    fn get_build_version(&self) -> Result<WxString>;
    /// `wxString GetBaseVersion()`.
    fn get_base_version(&self) -> Result<WxString>;
    /// `wxString GetPlatformGetBitnessName()`.
    fn get_platform_get_bitness_name(&self) -> Result<WxString>;
    /// `wxString GetSemanticVersion()`.
    fn get_semantic_version(&self) -> Result<WxString>;
    /// `wxString GetMajorMinorVersion()`.
    fn get_major_minor_version(&self) -> Result<WxString>;
    /// `wxString GetMajorMinorPatchVersion()`.
    fn get_major_minor_patch_version(&self) -> Result<WxString>;
    /// `wxString GetBuildDate()`.
    fn get_build_date(&self) -> Result<WxString>;
    /// `wxString GetCommitHash()`.
    fn get_commit_hash(&self) -> Result<WxString>;
    /// `const std::tuple<int, int, int>& GetMajorMinorPatchTuple()`.
    fn get_major_minor_patch_tuple(&self) -> Result<(i32, i32, i32)>;
    /// `bool IsNightlyVersion()`.
    fn is_nightly_version(&self) -> Result<bool>;
    /// `void SetOpenGLInfo( const char* aRenderer, const char* aVendor, const char* aVersion )`.
    fn set_open_gl_info(&self, renderer: &str, vendor: &str, version: &str) -> Result<()>;
    /// `void SetOpenGLBackendInfo( wxString aBackend )`.
    fn set_open_gl_backend_info(&self, backend: WxString) -> Result<()>;
    /// `wxString GetVersionInfoData( const wxString& aTitle, bool aHtml, bool aBrief )`.
    fn get_version_info_data_with(
        &self,
        title: &WxString,
        html: bool,
        brief: bool,
    ) -> Result<WxString>;

    /// `GetVersionInfoData( aTitle )`: `aHtml = false`, `aBrief = false`.
    fn get_version_info_data(&self, title: &WxString) -> Result<WxString> {
        self.get_version_info_data_with(
            title,
            VERSION_INFO_DEFAULT_HTML,
            VERSION_INFO_DEFAULT_BRIEF,
        )
    }

    /// `GetVersionInfoData( aTitle, aHtml )`: `aBrief = false`.
    fn get_version_info_data_html(&self, title: &WxString, html: bool) -> Result<WxString> {
        self.get_version_info_data_with(title, html, VERSION_INFO_DEFAULT_BRIEF)
    }
}

/// The production functions: every body is in `common/build_version.cpp`, deferred.
#[derive(Clone, Copy, Debug, Default)]
pub struct Deferred;

impl BuildVersionApi for Deferred {
    fn get_build_version(&self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p002): GetBuildVersion
        unported("GetBuildVersion", BITMAP_BUILD_VERSION_UNIT)
    }
    fn get_base_version(&self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p002): GetBaseVersion
        unported("GetBaseVersion", BITMAP_BUILD_VERSION_UNIT)
    }
    fn get_platform_get_bitness_name(&self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p002): GetPlatformGetBitnessName
        unported("GetPlatformGetBitnessName", BITMAP_BUILD_VERSION_UNIT)
    }
    fn get_semantic_version(&self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p002): GetSemanticVersion
        unported("GetSemanticVersion", BITMAP_BUILD_VERSION_UNIT)
    }
    fn get_major_minor_version(&self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p002): GetMajorMinorVersion
        unported("GetMajorMinorVersion", BITMAP_BUILD_VERSION_UNIT)
    }
    fn get_major_minor_patch_version(&self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p002): GetMajorMinorPatchVersion
        unported("GetMajorMinorPatchVersion", BITMAP_BUILD_VERSION_UNIT)
    }
    fn get_build_date(&self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p002): GetBuildDate
        unported("GetBuildDate", BITMAP_BUILD_VERSION_UNIT)
    }
    fn get_commit_hash(&self) -> Result<WxString> {
        // UNPORTED(common.application.ui.p002): GetCommitHash
        unported("GetCommitHash", BITMAP_BUILD_VERSION_UNIT)
    }
    fn get_major_minor_patch_tuple(&self) -> Result<(i32, i32, i32)> {
        // UNPORTED(common.application.ui.p002): GetMajorMinorPatchTuple
        unported("GetMajorMinorPatchTuple", BITMAP_BUILD_VERSION_UNIT)
    }
    fn is_nightly_version(&self) -> Result<bool> {
        // UNPORTED(common.application.ui.p002): IsNightlyVersion
        unported("IsNightlyVersion", BITMAP_BUILD_VERSION_UNIT)
    }
    fn set_open_gl_info(&self, _renderer: &str, _vendor: &str, _version: &str) -> Result<()> {
        // UNPORTED(common.application.ui.p002): SetOpenGLInfo
        unported("SetOpenGLInfo", BITMAP_BUILD_VERSION_UNIT)
    }
    fn set_open_gl_backend_info(&self, _backend: WxString) -> Result<()> {
        // UNPORTED(common.application.ui.p002): SetOpenGLBackendInfo
        unported("SetOpenGLBackendInfo", BITMAP_BUILD_VERSION_UNIT)
    }
    fn get_version_info_data_with(
        &self,
        _title: &WxString,
        _html: bool,
        _brief: bool,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p002): GetVersionInfoData
        unported("GetVersionInfoData", BITMAP_BUILD_VERSION_UNIT)
    }
}
