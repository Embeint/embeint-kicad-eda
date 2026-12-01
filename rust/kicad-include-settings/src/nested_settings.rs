// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2020 Jon Evans <jon@craftyjon.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/settings/nested_settings.h`: [`NestedSettings`] (`class NESTED_SETTINGS`), a
//! `JSON_SETTINGS` that loads and stores to its parent instead of a file.
//!
//! `GetParent` is the header's only body. The constructor, destructor and the other members are
//! `common/settings/nested_settings.cpp` ([`JSON_SETTINGS_CPP_UNIT`]).

use kicad_map_helpers::wx_string::WxString;

use crate::json_settings::{JsonSettings, JsonSettingsHandle};
use crate::json_settings_internals::NlohmannJson;
use crate::{unported, Result, StdString, JSON_SETTINGS_CPP_UNIT};

/// The default `aLoadFromFile` of the constructor and `SetParent`: `true`.
pub const DEFAULT_LOAD_FROM_FILE: bool = true;

/// `class NESTED_SETTINGS : public JSON_SETTINGS`.
#[derive(Debug)]
pub struct NestedSettings<J> {
    /// The `JSON_SETTINGS` base.
    pub base: JsonSettings<J>,
    /// `m_parent`: the parent object to load and store from (may be null).
    pub parent: Option<JsonSettingsHandle>,
    /// `m_path`: where (in pointer format) to store this document in the parent.
    pub path: StdString,
}

impl<J: NlohmannJson> NestedSettings<J> {
    /// `NESTED_SETTINGS( const std::string& aName, int aSchemaVersion, JSON_SETTINGS* aParent,
    /// const std::string& aPath, bool aLoadFromFile = true )` ([`DEFAULT_LOAD_FROM_FILE`]).
    pub fn new(
        _name: &[u8],
        _schema_version: i32,
        _parent: Option<JsonSettingsHandle>,
        _path: &[u8],
        _load_from_file: bool,
    ) -> Result<Self> {
        // UNPORTED(common.settings.application.ui.p003): NESTED_SETTINGS::NESTED_SETTINGS
        unported("NESTED_SETTINGS::NESTED_SETTINGS", JSON_SETTINGS_CPP_UNIT)
    }

    /// `virtual ~NESTED_SETTINGS()`.
    pub fn destroy(self) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p003): NESTED_SETTINGS::~NESTED_SETTINGS
        unported("NESTED_SETTINGS::~NESTED_SETTINGS", JSON_SETTINGS_CPP_UNIT)
    }

    /// `bool LoadFromFile( const wxString& aDirectory = "" ) override`.
    pub fn load_from_file(&mut self, _directory: &WxString) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): NESTED_SETTINGS::LoadFromFile
        unported("NESTED_SETTINGS::LoadFromFile", JSON_SETTINGS_CPP_UNIT)
    }

    /// `bool SaveToFile( const wxString& aDirectory = "", bool aForce = false ) override`.
    pub fn save_to_file(&mut self, _directory: &WxString, _force: bool) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): NESTED_SETTINGS::SaveToFile
        unported("NESTED_SETTINGS::SaveToFile", JSON_SETTINGS_CPP_UNIT)
    }

    /// `void SetParent( JSON_SETTINGS* aParent, bool aLoadFromFile = true )`.
    pub fn set_parent(
        &mut self,
        _parent: Option<JsonSettingsHandle>,
        _load_from_file: bool,
    ) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p003): NESTED_SETTINGS::SetParent
        unported("NESTED_SETTINGS::SetParent", JSON_SETTINGS_CPP_UNIT)
    }

    /// `JSON_SETTINGS* GetParent() { return m_parent; }`.
    pub fn get_parent(&mut self) -> Option<JsonSettingsHandle> {
        self.parent
    }

    /// `void refreshParentOriginal()` (protected).
    pub fn refresh_parent_original(&mut self) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p003): NESTED_SETTINGS::refreshParentOriginal
        unported(
            "NESTED_SETTINGS::refreshParentOriginal",
            JSON_SETTINGS_CPP_UNIT,
        )
    }

    /// `void dropFromParentOriginal( const std::string& aPath )` (protected).
    pub fn drop_from_parent_original(&mut self, _path: &[u8]) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p003): NESTED_SETTINGS::dropFromParentOriginal
        unported(
            "NESTED_SETTINGS::dropFromParentOriginal",
            JSON_SETTINGS_CPP_UNIT,
        )
    }
}
