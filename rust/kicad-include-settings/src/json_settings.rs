// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2020 Jon Evans <jon@craftyjon.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/settings/json_settings.h`: [`SettingsLoc`], [`TRACE_SETTINGS`] and
//! [`JsonSettings`] (`class JSON_SETTINGS`).
//!
//! Every member defined in the header is ported. The constructors, the destructor and every
//! other member are defined in `common/settings/json_settings.cpp` and return
//! [`crate::Error::Unported`] naming [`JSON_SETTINGS_CPP_UNIT`]; a [`JsonSettings`] built from
//! its public fields is a fixture standing in for the deferred constructor.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use kicad_gal::Color4D;
use kicad_map_helpers::wx_string::{WChar, WxString};

use crate::json_settings_internals::{JsonSettingsInternals, NlohmannJson};
use crate::nested_settings::NestedSettings;
use crate::{int_enum, unported, Result, StdString, JSON_SETTINGS_CPP_UNIT};

int_enum! {
    /// `enum class SETTINGS_LOC`.
    SettingsLoc {
        /// The main config directory (e.g. `~/.config/kicad/`).
        USER = 0,
        /// The settings directory inside a project folder.
        PROJECT = 1,
        /// The color scheme directory (e.g. `~/.config/kicad/colors/`).
        COLORS = 2,
        /// The toolbar directory (e.g. `~/.config/kicad/toolbars/`).
        TOOLBARS = 3,
        /// Not stored in a file, but inside another `JSON_SETTINGS`.
        NESTED = 4,
        /// No directory prepended, full path in filename (used for `PROJECT_FILE`).
        NONE = 5,
    }
}

/// `#define traceSettings wxT( "KICAD_SETTINGS" )`: the wide string literal's units.
pub const TRACE_SETTINGS: &[WChar] = &[
    'K' as WChar,
    'I' as WChar,
    'C' as WChar,
    'A' as WChar,
    'D' as WChar,
    '_' as WChar,
    'S' as WChar,
    'E' as WChar,
    'T' as WChar,
    'T' as WChar,
    'I' as WChar,
    'N' as WChar,
    'G' as WChar,
    'S' as WChar,
];

/// The `"json"` returned by `getFileExt()` (`wxT( "json" )`).
pub const JSON_FILE_EXT: &[WChar] = &['j' as WChar, 's' as WChar, 'o' as WChar, 'n' as WChar];

/// The three arguments the three-argument constructor adds when it delegates:
/// `aCreateIfMissing`, `aCreateIfDefault` and `aWriteFile` are all `true`.
pub const DELEGATED_CREATE_IF_MISSING: bool = true;
/// See [`DELEGATED_CREATE_IF_MISSING`].
pub const DELEGATED_CREATE_IF_DEFAULT: bool = true;
/// See [`DELEGATED_CREATE_IF_MISSING`].
pub const DELEGATED_WRITE_FILE: bool = true;

/// The default `aDirectory` of `LoadFromFile` and `SaveToFile`: `""`.
pub const DEFAULT_DIRECTORY: &[WChar] = &[];

/// The default `aForce` of `SaveToFile`: `false`.
pub const DEFAULT_FORCE: bool = false;

/// A `SETTINGS_MANAGER*` (`None` is `nullptr`); the manager is a host object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SettingsManagerHandle(pub u64);

/// A non-null `const PROJECT*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProjectHandle(pub u64);

/// A non-null `PARAM_BASE*` owned by the settings object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ParamHandle(pub u64);

/// A non-null `NESTED_SETTINGS*` owned by the settings object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NestedSettingsHandle(pub u64);

/// A non-null `JSON_SETTINGS*` another object points to (a nested object's parent).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct JsonSettingsHandle(pub u64);

/// A `wxConfigBase*` holding a legacy configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WxConfigHandle(pub u64);

/// A `std::function<bool()>` migrator, a host callable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MigratorHandle(pub u64);

/// `class JSON_SETTINGS`. The fields are its members in declaration order.
#[derive(Debug)]
pub struct JsonSettings<J> {
    /// `m_filename`: the filename (not including path) of this settings file.
    pub filename: WxString,
    /// `m_legacy_filename`: the filename of the wxConfig legacy file (if different).
    pub legacy_filename: WxString,
    /// `m_location`.
    pub location: SettingsLoc,
    /// `m_params`: the list of parameters (owned by this object).
    pub params: Vec<ParamHandle>,
    /// `m_nested_settings`: nested settings files that live inside this one.
    pub nested_settings: Vec<NestedSettingsHandle>,
    /// `m_createIfMissing`.
    pub create_if_missing: bool,
    /// `m_createIfDefault`.
    pub create_if_default: bool,
    /// `m_writeFile`: whether or not the backing store file should be written.
    pub write_file: bool,
    /// `m_modified`.
    pub modified: bool,
    /// `m_fileSynced`.
    pub file_synced: bool,
    /// `m_lastSaveFailed`.
    pub last_save_failed: bool,
    /// `m_deleteLegacyAfterMigration`.
    pub delete_legacy_after_migration: bool,
    /// `m_writeImplicitly`.
    pub write_implicitly: bool,
    /// `m_resetParamsIfMissing`.
    pub reset_params_if_missing: bool,
    /// `m_schemaVersion`.
    pub schema_version: i32,
    /// `m_isFutureFormat`.
    pub is_future_format: bool,
    /// `m_manager` (may be null).
    pub manager: Option<SettingsManagerHandle>,
    /// `m_migrators`: starting schema version to the ending version and migrator.
    pub migrators: BTreeMap<i32, (i32, MigratorHandle)>,
    /// `m_internals` (`std::unique_ptr<JSON_SETTINGS_INTERNALS>`, may be null).
    pub internals: Option<Box<JsonSettingsInternals<J>>>,
}

impl<J: NlohmannJson> JsonSettings<J> {
    /// `JSON_SETTINGS( const wxString& aFilename, SETTINGS_LOC aLocation, int aSchemaVersion )`:
    /// delegates to the six-argument constructor with `true, true, true`.
    pub fn new(filename: &WxString, location: SettingsLoc, schema_version: i32) -> Result<Self> {
        Self::new_full(
            filename,
            location,
            schema_version,
            DELEGATED_CREATE_IF_MISSING,
            DELEGATED_CREATE_IF_DEFAULT,
            DELEGATED_WRITE_FILE,
        )
    }

    /// `JSON_SETTINGS( const wxString& aFilename, SETTINGS_LOC aLocation, int aSchemaVersion,
    /// bool aCreateIfMissing, bool aCreateIfDefault, bool aWriteFile )`.
    pub fn new_full(
        _filename: &WxString,
        _location: SettingsLoc,
        _schema_version: i32,
        _create_if_missing: bool,
        _create_if_default: bool,
        _write_file: bool,
    ) -> Result<Self> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::JSON_SETTINGS
        unported(
            "JSON_SETTINGS::JSON_SETTINGS(const wxString&, SETTINGS_LOC, int, bool, bool, bool)",
            JSON_SETTINGS_CPP_UNIT,
        )
    }

    /// `virtual ~JSON_SETTINGS()`.
    pub fn destroy(self) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::~JSON_SETTINGS
        unported("JSON_SETTINGS::~JSON_SETTINGS", JSON_SETTINGS_CPP_UNIT)
    }

    /// `wxString GetFilename() const { return m_filename; }` (a copy).
    pub fn get_filename(&self) -> Result<WxString> {
        Ok(self.filename.try_clone()?)
    }

    /// `wxString GetFullFilename() const`.
    pub fn get_full_filename(&self) -> Result<WxString> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::GetFullFilename
        unported("JSON_SETTINGS::GetFullFilename", JSON_SETTINGS_CPP_UNIT)
    }

    /// `void SetFilename( const wxString& aFilename ) { m_filename = aFilename; }`.
    pub fn set_filename(&mut self, filename: &WxString) -> Result<()> {
        self.filename = filename.try_clone()?;
        Ok(())
    }

    /// `void SetLocation( SETTINGS_LOC aLocation ) { m_location = aLocation; }`.
    pub fn set_location(&mut self, location: SettingsLoc) {
        self.location = location;
    }

    /// `SETTINGS_LOC GetLocation() const { return m_location; }`.
    pub fn get_location(&self) -> SettingsLoc {
        self.location
    }

    /// `virtual const PROJECT* GetOwningProject() const { return nullptr; }`. Project-located
    /// subclasses override it in their own units.
    pub fn get_owning_project(&self) -> Option<ProjectHandle> {
        None
    }

    /// `void SetLegacyFilename( const wxString& aFilename ) { m_legacy_filename = aFilename; }`.
    pub fn set_legacy_filename(&mut self, filename: &WxString) -> Result<()> {
        self.legacy_filename = filename.try_clone()?;
        Ok(())
    }

    /// `bool IsReadOnly() const { return !m_writeFile; }`.
    pub fn is_read_only(&self) -> bool {
        !self.write_file
    }

    /// `void SetReadOnly( bool aReadOnly ) { m_writeFile = !aReadOnly; }`.
    pub fn set_read_only(&mut self, read_only: bool) {
        self.write_file = !read_only;
    }

    /// `bool ResetsParamsIfMissing() const { return m_resetParamsIfMissing; }`.
    pub fn resets_params_if_missing(&self) -> bool {
        self.reset_params_if_missing
    }

    /// `nlohmann::json& At( const std::string& aPath )`.
    pub fn at(&mut self, _path: &[u8]) -> Result<&mut J> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::At
        unported("JSON_SETTINGS::At", JSON_SETTINGS_CPP_UNIT)
    }

    /// `bool Contains( const std::string& aPath ) const`.
    pub fn contains(&self, _path: &[u8]) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::Contains
        unported("JSON_SETTINGS::Contains", JSON_SETTINGS_CPP_UNIT)
    }

    /// `JSON_SETTINGS_INTERNALS* Internals()`.
    pub fn internals(&mut self) -> Result<&mut JsonSettingsInternals<J>> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::Internals
        unported("JSON_SETTINGS::Internals", JSON_SETTINGS_CPP_UNIT)
    }

    /// `virtual void Load()`.
    pub fn load(&mut self) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::Load
        unported("JSON_SETTINGS::Load", JSON_SETTINGS_CPP_UNIT)
    }

    /// `virtual bool Store()`.
    pub fn store(&mut self) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::Store
        unported("JSON_SETTINGS::Store", JSON_SETTINGS_CPP_UNIT)
    }

    /// `virtual bool LoadFromFile( const wxString& aDirectory = "" )` ([`DEFAULT_DIRECTORY`]).
    pub fn load_from_file(&mut self, _directory: &WxString) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::LoadFromFile
        unported("JSON_SETTINGS::LoadFromFile", JSON_SETTINGS_CPP_UNIT)
    }

    /// `bool LoadFromBuffer( const std::string& aContents )`.
    pub fn load_from_buffer(&mut self, _contents: &[u8]) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::LoadFromBuffer
        unported("JSON_SETTINGS::LoadFromBuffer", JSON_SETTINGS_CPP_UNIT)
    }

    /// `virtual bool SaveToFile( const wxString& aDirectory = "", bool aForce = false )`
    /// ([`DEFAULT_DIRECTORY`], [`DEFAULT_FORCE`]).
    pub fn save_to_file(&mut self, _directory: &WxString, _force: bool) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::SaveToFile
        unported("JSON_SETTINGS::SaveToFile", JSON_SETTINGS_CPP_UNIT)
    }

    /// `bool IsFileSynced() const { return m_fileSynced; }`.
    pub fn is_file_synced(&self) -> bool {
        self.file_synced
    }

    /// `bool LastSaveFailed() const { return m_lastSaveFailed; }`.
    pub fn last_save_failed(&self) -> bool {
        self.last_save_failed
    }

    /// `bool IsFutureFormat() const { return m_isFutureFormat; }`.
    pub fn is_future_format(&self) -> bool {
        self.is_future_format
    }

    /// `void ResetToDefaults()`.
    pub fn reset_to_defaults(&mut self) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::ResetToDefaults
        unported("JSON_SETTINGS::ResetToDefaults", JSON_SETTINGS_CPP_UNIT)
    }

    /// `std::optional<nlohmann::json> GetJson( const std::string& aPath ) const`.
    pub fn get_json(&self, _path: &[u8]) -> Result<Option<J>> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::GetJson
        unported("JSON_SETTINGS::GetJson", JSON_SETTINGS_CPP_UNIT)
    }

    /// `template<typename ValueType> std::optional<ValueType> Get( const std::string& aPath )
    /// const`: every instantiation is defined or explicitly instantiated in `json_settings.cpp`.
    pub fn get<V>(&self, _path: &[u8]) -> Result<Option<V>> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::Get
        unported("JSON_SETTINGS::Get", JSON_SETTINGS_CPP_UNIT)
    }

    /// `template<typename ValueType> void Set( const std::string& aPath, ValueType aVal )`.
    pub fn set<V>(&mut self, _path: &[u8], _value: V) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::Set
        unported("JSON_SETTINGS::Set", JSON_SETTINGS_CPP_UNIT)
    }

    /// `JSON_SETTINGS::Get<KIGFX::COLOR4D>`, the instantiation `COLOR_MAP_PARAM` calls.
    pub fn get_color(&self, path: &[u8]) -> Result<Option<Color4D>> {
        self.get::<Color4D>(path)
    }

    /// `JSON_SETTINGS::Set<KIGFX::COLOR4D>`, the instantiation `COLOR_MAP_PARAM` calls.
    pub fn set_color(&mut self, path: &[u8], value: Color4D) -> Result<()> {
        self.set::<Color4D>(path, value)
    }

    /// `virtual std::map<std::string, nlohmann::json> GetFileHistories()`.
    pub fn get_file_histories(&mut self) -> Result<BTreeMap<StdString, J>> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::GetFileHistories
        unported("JSON_SETTINGS::GetFileHistories", JSON_SETTINGS_CPP_UNIT)
    }

    /// `bool Migrate()`.
    pub fn migrate(&mut self) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::Migrate
        unported("JSON_SETTINGS::Migrate", JSON_SETTINGS_CPP_UNIT)
    }

    /// `virtual bool MigrateFromLegacy( wxConfigBase* aLegacyConfig )`.
    pub fn migrate_from_legacy(&mut self, _config: Option<WxConfigHandle>) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::MigrateFromLegacy
        unported("JSON_SETTINGS::MigrateFromLegacy", JSON_SETTINGS_CPP_UNIT)
    }

    /// `void AddNestedSettings( NESTED_SETTINGS* aSettings )`.
    pub fn add_nested_settings(&mut self, _settings: &mut NestedSettings<J>) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::AddNestedSettings
        unported("JSON_SETTINGS::AddNestedSettings", JSON_SETTINGS_CPP_UNIT)
    }

    /// `void ReleaseNestedSettings( NESTED_SETTINGS* aSettings )`.
    pub fn release_nested_settings(
        &mut self,
        _settings: Option<NestedSettingsHandle>,
    ) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::ReleaseNestedSettings
        unported(
            "JSON_SETTINGS::ReleaseNestedSettings",
            JSON_SETTINGS_CPP_UNIT,
        )
    }

    /// `void SetManager( SETTINGS_MANAGER* aManager ) { m_manager = aManager; }`.
    pub fn set_manager(&mut self, manager: Option<SettingsManagerHandle>) {
        self.manager = manager;
    }

    /// `static bool SetIfPresent( const nlohmann::json& aObj, const std::string& aPath,
    /// wxString& aTarget )` and its `bool`, `int` and `unsigned int` overloads.
    pub fn set_if_present<T>(_obj: &J, _path: &[u8], _target: &mut T) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::SetIfPresent
        unported("JSON_SETTINGS::SetIfPresent", JSON_SETTINGS_CPP_UNIT)
    }

    /// `const std::string FormatAsString()`.
    pub fn format_as_string(&mut self) -> Result<StdString> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::FormatAsString
        unported("JSON_SETTINGS::FormatAsString", JSON_SETTINGS_CPP_UNIT)
    }

    /// `bool LoadFromRawFile( const wxString& aPath )`.
    pub fn load_from_raw_file(&mut self, _path: &WxString) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::LoadFromRawFile
        unported("JSON_SETTINGS::LoadFromRawFile", JSON_SETTINGS_CPP_UNIT)
    }

    /// `const nlohmann::json& originalJson() const` (protected).
    pub fn original_json(&self) -> Result<&J> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::originalJson
        unported("JSON_SETTINGS::originalJson", JSON_SETTINGS_CPP_UNIT)
    }

    /// `void registerMigration( int aOldSchemaVersion, int aNewSchemaVersion,
    /// std::function<bool(void)> aMigrator )` (protected).
    pub fn register_migration(
        &mut self,
        _old: i32,
        _new: i32,
        _migrator: MigratorHandle,
    ) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::registerMigration
        unported("JSON_SETTINGS::registerMigration", JSON_SETTINGS_CPP_UNIT)
    }

    /// `template<typename ValueType> bool fromLegacy( wxConfigBase* aConfig,
    /// const std::string& aKey, const std::string& aDest )` (protected).
    pub fn from_legacy<V>(
        &mut self,
        _config: Option<WxConfigHandle>,
        _key: &[u8],
        _dest: &[u8],
    ) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::fromLegacy
        unported("JSON_SETTINGS::fromLegacy", JSON_SETTINGS_CPP_UNIT)
    }

    /// `bool fromLegacyString( wxConfigBase* aConfig, const std::string& aKey,
    /// const std::string& aDest )` (protected).
    pub fn from_legacy_string(
        &mut self,
        _config: Option<WxConfigHandle>,
        _key: &[u8],
        _dest: &[u8],
    ) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::fromLegacyString
        unported("JSON_SETTINGS::fromLegacyString", JSON_SETTINGS_CPP_UNIT)
    }

    /// `bool fromLegacyColor( wxConfigBase* aConfig, const std::string& aKey,
    /// const std::string& aDest )` (protected).
    pub fn from_legacy_color(
        &mut self,
        _config: Option<WxConfigHandle>,
        _key: &[u8],
        _dest: &[u8],
    ) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::fromLegacyColor
        unported("JSON_SETTINGS::fromLegacyColor", JSON_SETTINGS_CPP_UNIT)
    }

    /// `bool flushToStore()` (protected).
    pub fn flush_to_store(&mut self) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::flushToStore
        unported("JSON_SETTINGS::flushToStore", JSON_SETTINGS_CPP_UNIT)
    }

    /// `std::string formatFileContents()` (protected).
    pub fn format_file_contents(&mut self) -> Result<StdString> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::formatFileContents
        unported("JSON_SETTINGS::formatFileContents", JSON_SETTINGS_CPP_UNIT)
    }

    /// `virtual wxString getFileExt() const { return wxT( "json" ); }` (protected).
    pub fn get_file_ext(&self) -> Result<WxString> {
        Ok(WxString::from_units(JSON_FILE_EXT)?)
    }

    /// `virtual wxString getLegacyFileExt() const { return wxEmptyString; }` (protected).
    pub fn get_legacy_file_ext(&self) -> Result<WxString> {
        Ok(WxString::new())
    }

    /// `template<typename ResultType> static ResultType fetchOrDefault( const nlohmann::json&
    /// aJson, const std::string& aKey, ResultType aDefault = ResultType() )` (protected).
    pub fn fetch_or_default<R>(_json: &J, _key: &[u8], _default: R) -> Result<R> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS::fetchOrDefault
        unported("JSON_SETTINGS::fetchOrDefault", JSON_SETTINGS_CPP_UNIT)
    }
}
