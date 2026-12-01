// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/settings/environment.h`: [`EnvVarItem`] (`class ENV_VAR_ITEM`), one environment
//! variable definition, and [`EnvVarMap`] (`ENV_VAR_MAP`). Every body is in the header and ported.

use alloc::collections::BTreeMap;

use kicad_map_helpers::wx_string::WxString;

use crate::Result;

/// The default `aIsDefinedExternally` of [`EnvVarItem::new`]: `false`.
pub const DEFAULT_IS_DEFINED_EXTERNALLY: bool = false;

/// The default argument of [`EnvVarItem::set_defined_externally`] and
/// [`EnvVarItem::set_defined_in_settings`]: `true`.
pub const DEFAULT_SET_DEFINED: bool = true;

/// `class ENV_VAR_ITEM`. The fields are its private members in declaration order.
#[derive(Debug, PartialEq, Eq)]
pub struct EnvVarItem {
    /// `m_key`: the environment variable string key.
    key: WxString,
    /// `m_value`: the environment variable string value.
    value: WxString,
    /// `m_defaultValue`: the default value, for built-in variables that are always defined.
    default_value: WxString,
    /// `m_settingsValue`: the value that was originally loaded from JSON.
    settings_value: WxString,
    /// `m_isBuiltin`: true for KiCad built-in variables that are always defined.
    is_builtin: bool,
    /// `m_isDefinedExternally`: defined externally to the process.
    is_defined_externally: bool,
    /// `m_isDefinedInSettings`: defined in the settings file.
    is_defined_in_settings: bool,
}

impl EnvVarItem {
    /// `ENV_VAR_ITEM( const wxString& aValue = wxEmptyString, bool aIsDefinedExternally = false )`
    /// ([`DEFAULT_IS_DEFINED_EXTERNALLY`]): `m_value( aValue )`, `m_isBuiltin( true )`,
    /// `m_isDefinedExternally( aIsDefinedExternally )`, `m_isDefinedInSettings( false )`; the key,
    /// default and settings value are empty.
    pub fn new(value: &WxString, is_defined_externally: bool) -> Result<Self> {
        Ok(Self {
            key: WxString::new(),
            value: value.try_clone()?,
            default_value: WxString::new(),
            settings_value: WxString::new(),
            is_builtin: true,
            is_defined_externally,
            is_defined_in_settings: false,
        })
    }

    /// `ENV_VAR_ITEM( const wxString& aKey, const wxString& aValue,
    /// const wxString& aDefaultValue = wxEmptyString )`: `m_key( aKey )`, `m_value( aValue )`,
    /// `m_defaultValue( aDefaultValue )`, `m_isBuiltin( true )`, both definition flags `false`.
    pub fn with_key(key: &WxString, value: &WxString, default_value: &WxString) -> Result<Self> {
        Ok(Self {
            key: key.try_clone()?,
            value: value.try_clone()?,
            default_value: default_value.try_clone()?,
            settings_value: WxString::new(),
            is_builtin: true,
            is_defined_externally: false,
            is_defined_in_settings: false,
        })
    }

    /// The implicit copy constructor.
    pub fn try_clone(&self) -> Result<Self> {
        Ok(Self {
            key: self.key.try_clone()?,
            value: self.value.try_clone()?,
            default_value: self.default_value.try_clone()?,
            settings_value: self.settings_value.try_clone()?,
            is_builtin: self.is_builtin,
            is_defined_externally: self.is_defined_externally,
            is_defined_in_settings: self.is_defined_in_settings,
        })
    }

    /// `~ENV_VAR_ITEM() throw() {}`: an empty body; the members are released.
    pub fn destroy(self) {}

    /// `bool GetDefinedExternally() const { return m_isDefinedExternally; }`.
    pub fn get_defined_externally(&self) -> bool {
        self.is_defined_externally
    }

    /// `void SetDefinedExternally( bool aIsDefinedExternally = true )`
    /// ([`DEFAULT_SET_DEFINED`]).
    pub fn set_defined_externally(&mut self, is_defined_externally: bool) {
        self.is_defined_externally = is_defined_externally;
    }

    /// `bool GetDefinedInSettings() const { return m_isDefinedInSettings; }`.
    pub fn get_defined_in_settings(&self) -> bool {
        self.is_defined_in_settings
    }

    /// `void SetDefinedInSettings( bool aDefined = true )` ([`DEFAULT_SET_DEFINED`]).
    pub fn set_defined_in_settings(&mut self, defined: bool) {
        self.is_defined_in_settings = defined;
    }

    /// `wxString GetKey() const { return m_key; }` (a copy).
    pub fn get_key(&self) -> Result<WxString> {
        Ok(self.key.try_clone()?)
    }

    /// `const wxString& GetValue() const { return m_value; }`.
    pub fn get_value(&self) -> &WxString {
        &self.value
    }

    /// `void SetValue( const wxString& aValue ) { m_value = aValue; }`.
    pub fn set_value(&mut self, value: &WxString) -> Result<()> {
        self.value = value.try_clone()?;
        Ok(())
    }

    /// `wxString GetDefault() const { return m_defaultValue; }` (a copy).
    pub fn get_default(&self) -> Result<WxString> {
        Ok(self.default_value.try_clone()?)
    }

    /// `wxString GetSettingsValue() const { return m_settingsValue; }` (a copy).
    pub fn get_settings_value(&self) -> Result<WxString> {
        Ok(self.settings_value.try_clone()?)
    }

    /// `void SetSettingsValue( const wxString& aValue ) { m_settingsValue = aValue; }`.
    pub fn set_settings_value(&mut self, value: &WxString) -> Result<()> {
        self.settings_value = value.try_clone()?;
        Ok(())
    }

    /// `bool GetBuiltin() const { return m_isBuiltin; }`.
    pub fn get_builtin(&self) -> bool {
        self.is_builtin
    }

    /// `bool IsDefault() const { return m_isBuiltin && m_value == m_defaultValue; }`. wxString's
    /// `operator==` compares every `wchar_t` unit and the lengths.
    pub fn is_default(&self) -> bool {
        self.is_builtin && self.value == self.default_value
    }
}

/// `typedef std::map<wxString, ENV_VAR_ITEM> ENV_VAR_MAP`, ordered by wxString's `operator<`
/// (`std::wstring` comparison of signed `wchar_t` units, as `WxString`'s `Ord`).
pub type EnvVarMap = BTreeMap<WxString, EnvVarItem>;
