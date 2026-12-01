// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2020 Jon Evans <jon@craftyjon.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/settings/color_settings.h`: [`ColorSettings`] (`class COLOR_SETTINGS`), one colour
//! scheme, and [`ColorMapParam`] (`class COLOR_MAP_PARAM`), the parameter that loads and stores one
//! entry of a scheme's colour map.
//!
//! `COLOR_SETTINGS`'s constructors, assignment, colour accessors, migrations and the built-in
//! scheme names are `common/settings/color_settings.cpp` ([`APP_SETTINGS_CPP_UNIT`]).
//! `COLOR_MAP_PARAM` is wholly in the header; its `Load`, `Store` and `MatchesFile` call the
//! `JSON_SETTINGS::Get`/`Set` instantiations of `json_settings.cpp`, so they defer there and the
//! continuation after the call is implemented.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::cell::RefCell;

use kicad_gal::Color4D;
use kicad_map_helpers::wx_string::{WChar, WxString};

use crate::json_settings::{JsonSettings, WxConfigHandle};
use crate::json_settings_internals::NlohmannJson;
use crate::parameters::ParamBase;
use crate::{unported, Error, Result, APP_SETTINGS_CPP_UNIT};

/// The default `aFilename` of the constructor: `wxT( "user" )`.
pub const DEFAULT_FILENAME: &[WChar] = &['u' as WChar, 's' as WChar, 'e' as WChar, 'r' as WChar];

/// The default `aAbsolutePath` of the constructor: `false`.
pub const DEFAULT_ABSOLUTE_PATH: bool = false;

/// The default `aReadOnly` of the `COLOR_MAP_PARAM` constructor: `false`.
pub const DEFAULT_PARAM_READ_ONLY: bool = false;

/// The default `aResetIfMissing` of `COLOR_MAP_PARAM::Load`: `true`.
pub const DEFAULT_RESET_IF_MISSING: bool = true;

/// `std::unordered_map<int, COLOR4D>`: a layer ID to its colour. No body of these headers
/// iterates it, so an ordered map has the same observable behaviour.
pub type ColorMap = BTreeMap<i32, Color4D>;

/// `class COLOR_SETTINGS : public JSON_SETTINGS`.
#[derive(Debug)]
pub struct ColorSettings<J> {
    /// The `JSON_SETTINGS` base.
    pub base: JsonSettings<J>,
    /// `m_displayName`.
    pub display_name: WxString,
    /// `m_overrideSchItemColors`.
    pub override_sch_item_colors: bool,
    /// `m_colors`: every layer colour, keyed by a valid layer ID.
    pub colors: ColorMap,
    /// `m_defaultColors`.
    pub default_colors: ColorMap,
}

impl<J: NlohmannJson> ColorSettings<J> {
    /// `explicit COLOR_SETTINGS( const wxString& aFilename = wxT( "user" ),
    /// bool aAbsolutePath = false )` ([`DEFAULT_FILENAME`], [`DEFAULT_ABSOLUTE_PATH`]).
    pub fn new(_filename: &WxString, _absolute_path: bool) -> Result<Self> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::COLOR_SETTINGS
        unported(
            "COLOR_SETTINGS::COLOR_SETTINGS(const wxString&, bool)",
            APP_SETTINGS_CPP_UNIT,
        )
    }

    /// `COLOR_SETTINGS( const COLOR_SETTINGS& aOther )`.
    pub fn try_clone(&self) -> Result<Self> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::COLOR_SETTINGS
        unported(
            "COLOR_SETTINGS::COLOR_SETTINGS(const COLOR_SETTINGS&)",
            APP_SETTINGS_CPP_UNIT,
        )
    }

    /// `COLOR_SETTINGS& operator=( const COLOR_SETTINGS& aOther )`.
    pub fn assign(&mut self, _other: &Self) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::operator=
        unported("COLOR_SETTINGS::operator=", APP_SETTINGS_CPP_UNIT)
    }

    /// `virtual ~COLOR_SETTINGS() {}`: the empty body, the members, then `~JSON_SETTINGS()`.
    pub fn destroy(self) -> Result<()> {
        let Self { base, .. } = self;
        base.destroy()
    }

    /// `bool MigrateFromLegacy( wxConfigBase* aCfg ) override`.
    pub fn migrate_from_legacy(&mut self, _config: Option<WxConfigHandle>) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::MigrateFromLegacy
        unported("COLOR_SETTINGS::MigrateFromLegacy", APP_SETTINGS_CPP_UNIT)
    }

    /// `COLOR4D GetColor( int aLayer ) const`.
    pub fn get_color(&self, _layer: i32) -> Result<Color4D> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::GetColor
        unported("COLOR_SETTINGS::GetColor", APP_SETTINGS_CPP_UNIT)
    }

    /// `COLOR4D GetDefaultColor( int aLayer )`.
    pub fn get_default_color(&mut self, _layer: i32) -> Result<Color4D> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::GetDefaultColor
        unported("COLOR_SETTINGS::GetDefaultColor", APP_SETTINGS_CPP_UNIT)
    }

    /// `void SetColor( int aLayer, const COLOR4D& aColor )`.
    pub fn set_color(&mut self, _layer: i32, _color: &Color4D) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::SetColor
        unported("COLOR_SETTINGS::SetColor", APP_SETTINGS_CPP_UNIT)
    }

    /// `const wxString& GetName() const { return m_displayName; }`.
    pub fn get_name(&self) -> &WxString {
        &self.display_name
    }

    /// `void SetName( const wxString& aName ) { m_displayName = aName; }`.
    pub fn set_name(&mut self, name: &WxString) -> Result<()> {
        self.display_name = name.try_clone()?;
        Ok(())
    }

    /// `bool GetOverrideSchItemColors() const { return m_overrideSchItemColors; }`.
    pub fn get_override_sch_item_colors(&self) -> bool {
        self.override_sch_item_colors
    }

    /// `void SetOverrideSchItemColors( bool aFlag ) { m_overrideSchItemColors = aFlag; }`.
    pub fn set_override_sch_item_colors(&mut self, flag: bool) {
        self.override_sch_item_colors = flag;
    }

    /// `static std::vector<COLOR_SETTINGS*> CreateBuiltinColorSettings()`.
    pub fn create_builtin_color_settings() -> Result<Vec<Self>> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::CreateBuiltinColorSettings
        unported(
            "COLOR_SETTINGS::CreateBuiltinColorSettings",
            APP_SETTINGS_CPP_UNIT,
        )
    }

    /// `static const wxString COLOR_BUILTIN_DEFAULT` (defined in `color_settings.cpp`).
    pub fn color_builtin_default() -> Result<WxString> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::COLOR_BUILTIN_DEFAULT
        unported(
            "COLOR_SETTINGS::COLOR_BUILTIN_DEFAULT",
            APP_SETTINGS_CPP_UNIT,
        )
    }

    /// `static const wxString COLOR_BUILTIN_CLASSIC` (defined in `color_settings.cpp`).
    pub fn color_builtin_classic() -> Result<WxString> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::COLOR_BUILTIN_CLASSIC
        unported(
            "COLOR_SETTINGS::COLOR_BUILTIN_CLASSIC",
            APP_SETTINGS_CPP_UNIT,
        )
    }

    /// `bool migrateSchema0to1()` (private).
    pub fn migrate_schema_0_to_1(&mut self) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::migrateSchema0to1
        unported("COLOR_SETTINGS::migrateSchema0to1", APP_SETTINGS_CPP_UNIT)
    }

    /// `void initFromOther( const COLOR_SETTINGS& aOther )` (private).
    pub fn init_from_other(&mut self, _other: &Self) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p001): COLOR_SETTINGS::initFromOther
        unported("COLOR_SETTINGS::initFromOther", APP_SETTINGS_CPP_UNIT)
    }
}

/// The undefined dereference of a null `m_map`.
pub const NULL_MAP: &str = "dereference of a null m_map";

/// The undefined member call through a null `JSON_SETTINGS*` (`Store`'s `aSettings->Set`).
pub const NULL_SETTINGS: &str = "member call through a null JSON_SETTINGS*";

/// `class COLOR_MAP_PARAM : public PARAM_BASE`. `m_map` points to a map owned elsewhere (a
/// `COLOR_SETTINGS`' colours); the `const` members `Load` and `Store` write through it, as the
/// shared `RefCell` allows.
#[derive(Debug)]
pub struct ColorMapParam<'m> {
    /// The `PARAM_BASE` base.
    pub base: ParamBase,
    /// `m_key`.
    key: i32,
    /// `m_default`.
    default: Color4D,
    /// `m_map` (may be null).
    map: Option<&'m RefCell<ColorMap>>,
}

impl<'m> ColorMapParam<'m> {
    /// `COLOR_MAP_PARAM( const std::string& aJsonPath, int aMapKey, COLOR4D aDefault,
    /// std::unordered_map<int, COLOR4D>* aMap, bool aReadOnly = false )`
    /// ([`DEFAULT_PARAM_READ_ONLY`]): `PARAM_BASE( aJsonPath, aReadOnly )`, `m_key( aMapKey )`,
    /// `m_default( aDefault )`, `m_map( aMap )`.
    pub fn new(
        json_path: &[u8],
        map_key: i32,
        default: Color4D,
        map: Option<&'m RefCell<ColorMap>>,
        read_only: bool,
    ) -> Result<Self> {
        Ok(Self {
            base: ParamBase::new(json_path, read_only)?,
            key: map_key,
            default,
            map,
        })
    }

    fn map(&self) -> Result<&'m RefCell<ColorMap>> {
        self.map.ok_or(Error::Undefined(NULL_MAP))
    }

    /// `void Load( const JSON_SETTINGS& aSettings, bool aResetIfMissing = true ) const override`
    /// ([`DEFAULT_RESET_IF_MISSING`]):
    ///
    /// ```text
    /// if( m_readOnly ) return;
    /// if( std::optional<COLOR4D> optval = aSettings.Get<COLOR4D>( m_path ) )
    ///     ( *m_map )[ m_key ] = *optval;
    /// else if( aResetIfMissing )
    ///     ( *m_map )[ m_key ] = m_default;
    /// ```
    pub fn load<J: NlohmannJson>(
        &self,
        settings: &JsonSettings<J>,
        reset_if_missing: bool,
    ) -> Result<()> {
        if self.base.read_only {
            return Ok(());
        }
        if let Some(value) = settings.get_color(&self.base.path)? {
            let map = self.map()?;
            map.borrow_mut().insert(self.key, value);
        } else if reset_if_missing {
            let value = self.default.clone();
            let map = self.map()?;
            map.borrow_mut().insert(self.key, value);
        }
        Ok(())
    }

    /// `void Store( JSON_SETTINGS* aSettings ) const override`:
    /// `aSettings->Set<COLOR4D>( m_path, ( *m_map )[ m_key ] );`. The member call's object
    /// expression is evaluated before the arguments; the subscript inserts a default `COLOR4D`
    /// for a missing key, and the by-value argument is a copy of the entry.
    pub fn store<J: NlohmannJson>(&self, settings: Option<&mut JsonSettings<J>>) -> Result<()> {
        let settings = settings.ok_or(Error::Undefined(NULL_SETTINGS))?;
        let map = self.map()?;
        let value = map
            .borrow_mut()
            .entry(self.key)
            .or_insert_with(Color4D::new)
            .clone();
        settings.set_color(&self.base.path, value)
    }

    /// `int GetKey() const { return m_key; }`.
    pub fn get_key(&self) -> i32 {
        self.key
    }

    /// `COLOR4D GetDefault() const { return m_default; }` (a copy, sharing the text).
    pub fn get_default(&self) -> Color4D {
        self.default.clone()
    }

    /// `void SetDefault() override { ( *m_map )[ m_key ] = m_default; }`.
    pub fn set_default(&mut self) -> Result<()> {
        let map = self.map()?;
        map.borrow_mut().insert(self.key, self.default.clone());
        Ok(())
    }

    /// `bool MatchesFile( const JSON_SETTINGS& aSettings ) const override`:
    ///
    /// ```text
    /// if( std::optional<COLOR4D> optval = aSettings.Get<COLOR4D>( m_path ) )
    ///     return m_map->count( m_key ) && ( *optval == m_map->at( m_key ) );
    /// if( !aSettings.ResetsParamsIfMissing() )
    ///     return !m_map->count( m_key );
    /// return !m_map->count( m_key ) || m_map->at( m_key ) == m_default;
    /// ```
    pub fn matches_file<J: NlohmannJson>(&self, settings: &JsonSettings<J>) -> Result<bool> {
        if let Some(value) = settings.get_color(&self.base.path)? {
            let map = self.map()?.borrow();
            return Ok(map
                .get(&self.key)
                .is_some_and(|entry| Color4D::equals(&value, entry)));
        }
        let map = self.map()?.borrow();
        if !settings.resets_params_if_missing() {
            return Ok(!map.contains_key(&self.key));
        }
        Ok(map
            .get(&self.key)
            .is_none_or(|entry| Color4D::equals(entry, &self.default)))
    }
}
