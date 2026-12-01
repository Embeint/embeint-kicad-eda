// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/common.h`: `RESOLUTION_CONTEXT` and the text-variable, path and file helpers,
//! defined in `common/common.cpp` (unit [`CLIPBOARD_COMMON_UNIT`]) and, for
//! `SearchHelpFileFullPath`, `common/searchhelpfilefullpath.cpp` (unit [`SEARCH_HELP_UNIT`]).
//!
//! The header's bodies are the enumeration and the default arguments (`aReporter = nullptr`,
//! `aAllowEscapes = true`, `aDepth = 0`, `aTextResolver = nullptr`), the provided methods of
//! [`CommonApi`]; [`Deferred`] defers the full declarations. Pointers the functions only pass on
//! are host identities ([`crate::host`]).

use crate::host::{FileNameId, ProjectId, ReporterId, ResolverId};
use crate::{unported, unscoped_enum, Result, CLIPBOARD_COMMON_UNIT, SEARCH_HELP_UNIT};
use alloc::string::String;
use alloc::vec::Vec;
use kicad_map_helpers::wx_string::WxString;

unscoped_enum! {
    /// `RESOLUTION_CONTEXT` (unscoped, no fixed underlying type: values `0..=7`).
    ResolutionContext (0, 7) {
        FOR_CANVAS = 0,
        FOR_GUI = 1,
        FOR_NETNAME = 2,
        FOR_ERC_DRC = 3,
        /// Importantly, keeps the escape on literal variable references (such as `\${foo}`).
        INTERNAL = 4,
        RESOLVED = 5,
        RAW_VALUE = 6,
        /// A backslash is a path separator here, so no escapes are recognized.
        FOR_URI = 7,
    }
}

/// `TEXT_VAR_REF_KEY` (`include/text_var_dependency.h`, unit `include.application.ui.p013`),
/// not ported yet: an uninhabited placeholder, so no body here can produce one.
#[derive(Debug)]
pub enum TextVarRefKey {}

/// The default argument `aReporter = nullptr` of `EnsureFileDirectoryExists`.
pub const ENSURE_DIRECTORY_DEFAULT_REPORTER: Option<ReporterId> = None;
/// The default argument `aAllowEscapes = true` of `ExpandEnvVarSubstitutions`.
pub const EXPAND_ENV_DEFAULT_ALLOW_ESCAPES: bool = true;
/// The default argument `aDepth = 0` of `ExpandTextVars( ..., const std::function*, ... )`.
pub const EXPAND_TEXT_VARS_DEFAULT_DEPTH: i32 = 0;
/// The default argument `aTextResolver = nullptr` of `ExpandPathVariables` and
/// `ResolveProjectPath`.
pub const PATH_DEFAULT_TEXT_RESOLVER: Option<ResolverId> = None;

/// The functions `common.h` declares.
pub trait CommonApi {
    /// `wxString SearchHelpFileFullPath( const wxString& aBaseName )`.
    fn search_help_file_full_path(&self, base_name: &WxString) -> Result<WxString>;
    /// `bool EnsureFileDirectoryExists( wxFileName* aTargetFullFileName, const wxString&
    /// aBaseFilename, REPORTER* aReporter )`.
    fn ensure_file_directory_exists_with(
        &self,
        target_full_file_name: Option<FileNameId>,
        base_filename: &WxString,
        reporter: Option<ReporterId>,
    ) -> Result<bool>;
    /// `wxString EnsureFileExtension( const wxString& aFilename, const wxString& aExtension )`.
    fn ensure_file_extension(&self, filename: &WxString, extension: &WxString) -> Result<WxString>;
    /// `wxString JoinExtensions( const std::vector<std::string>& aExts )`.
    fn join_extensions(&self, exts: &[String]) -> Result<WxString>;
    /// `const wxString ExpandEnvVarSubstitutions( const wxString& aString, const PROJECT*
    /// aProject, bool aAllowEscapes )`.
    fn expand_env_var_substitutions_with(
        &self,
        string: &WxString,
        project: Option<ProjectId>,
        allow_escapes: bool,
    ) -> Result<WxString>;
    /// `void FinalizeTextVarExpansion( wxString& aText, RESOLUTION_CONTEXT aContext )`.
    fn finalize_text_var_expansion(
        &self,
        text: &mut WxString,
        context: ResolutionContext,
    ) -> Result<()>;
    /// `wxString ExpandTextVars( const wxString& aSource, const std::function<bool( wxString*
    /// )>* aResolver, RESOLUTION_CONTEXT aContext, int aDepth )`.
    fn expand_text_vars_resolver_with(
        &self,
        source: &WxString,
        resolver: Option<ResolverId>,
        context: ResolutionContext,
        depth: i32,
    ) -> Result<WxString>;
    /// `wxString ExpandTextVars( const wxString& aSource, const PROJECT* aProject,
    /// RESOLUTION_CONTEXT aContext )`.
    fn expand_text_vars_project(
        &self,
        source: &WxString,
        project: Option<ProjectId>,
        context: ResolutionContext,
    ) -> Result<WxString>;
    /// `wxString NormalizeFilePathForTextVars( const wxString& aPath )`.
    fn normalize_file_path_for_text_vars(&self, path: &WxString) -> Result<WxString>;
    /// `std::vector<TEXT_VAR_REF_KEY> ExtractTextVarReferences( const wxString& aSource )`.
    fn extract_text_var_references(&self, source: &WxString) -> Result<Vec<TextVarRefKey>>;
    /// `wxString ResolveTextVars( const wxString& aSource, const std::function<bool( wxString*
    /// )>* aResolver, int& aDepth )`.
    fn resolve_text_vars(
        &self,
        source: &WxString,
        resolver: Option<ResolverId>,
        depth: &mut i32,
    ) -> Result<WxString>;
    /// `wxString GetGeneratedFieldDisplayName( const wxString& aSource )`.
    fn get_generated_field_display_name(&self, source: &WxString) -> Result<WxString>;
    /// `bool IsGeneratedField( const wxString& aFieldName )`.
    fn is_generated_field(&self, field_name: &WxString) -> Result<bool>;
    /// `bool IsGeneratedValue( const wxString& aValue )`.
    fn is_generated_value(&self, value: &WxString) -> Result<bool>;
    /// `wxString DescribeRef( const wxString& aRef )`.
    fn describe_ref(&self, reference: &WxString) -> Result<WxString>;
    /// `const wxString ResolveUriByEnvVars( const wxString& aUri, const PROJECT* aProject )`.
    fn resolve_uri_by_env_vars(
        &self,
        uri: &WxString,
        project: Option<ProjectId>,
    ) -> Result<WxString>;
    /// `wxString ExpandPathVariables( const wxString& aPath, const PROJECT* aProject, const
    /// std::function<bool( wxString* )>* aTextResolver )`.
    fn expand_path_variables_with(
        &self,
        path: &WxString,
        project: Option<ProjectId>,
        text_resolver: Option<ResolverId>,
    ) -> Result<WxString>;
    /// `wxString ResolveProjectPath( const wxString& aPath, const PROJECT* aProject, const
    /// std::function<bool( wxString* )>* aTextResolver )`.
    fn resolve_project_path_with(
        &self,
        path: &WxString,
        project: Option<ProjectId>,
        text_resolver: Option<ResolverId>,
    ) -> Result<WxString>;
    /// `bool WarnUserIfOperatingSystemUnsupported()`.
    fn warn_user_if_operating_system_unsupported(&self) -> Result<bool>;

    /// `EnsureFileDirectoryExists( aTargetFullFileName, aBaseFilename )`: `aReporter =
    /// nullptr`.
    fn ensure_file_directory_exists(
        &self,
        target_full_file_name: Option<FileNameId>,
        base_filename: &WxString,
    ) -> Result<bool> {
        self.ensure_file_directory_exists_with(
            target_full_file_name,
            base_filename,
            ENSURE_DIRECTORY_DEFAULT_REPORTER,
        )
    }

    /// `ExpandEnvVarSubstitutions( aString, aProject )`: `aAllowEscapes = true`.
    fn expand_env_var_substitutions(
        &self,
        string: &WxString,
        project: Option<ProjectId>,
    ) -> Result<WxString> {
        self.expand_env_var_substitutions_with(string, project, EXPAND_ENV_DEFAULT_ALLOW_ESCAPES)
    }

    /// `ExpandTextVars( aSource, aResolver, aContext )`: `aDepth = 0`.
    fn expand_text_vars_resolver(
        &self,
        source: &WxString,
        resolver: Option<ResolverId>,
        context: ResolutionContext,
    ) -> Result<WxString> {
        self.expand_text_vars_resolver_with(
            source,
            resolver,
            context,
            EXPAND_TEXT_VARS_DEFAULT_DEPTH,
        )
    }

    /// `ExpandPathVariables( aPath, aProject )`: `aTextResolver = nullptr`.
    fn expand_path_variables(
        &self,
        path: &WxString,
        project: Option<ProjectId>,
    ) -> Result<WxString> {
        self.expand_path_variables_with(path, project, PATH_DEFAULT_TEXT_RESOLVER)
    }

    /// `ResolveProjectPath( aPath, aProject )`: `aTextResolver = nullptr`.
    fn resolve_project_path(
        &self,
        path: &WxString,
        project: Option<ProjectId>,
    ) -> Result<WxString> {
        self.resolve_project_path_with(path, project, PATH_DEFAULT_TEXT_RESOLVER)
    }
}

/// The production functions: every body is in another unit's source, deferred.
#[derive(Clone, Copy, Debug, Default)]
pub struct Deferred;

impl CommonApi for Deferred {
    fn search_help_file_full_path(&self, _base_name: &WxString) -> Result<WxString> {
        // UNPORTED(common.application.ui.p034): SearchHelpFileFullPath
        unported("SearchHelpFileFullPath", SEARCH_HELP_UNIT)
    }
    fn ensure_file_directory_exists_with(
        &self,
        _target_full_file_name: Option<FileNameId>,
        _base_filename: &WxString,
        _reporter: Option<ReporterId>,
    ) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): EnsureFileDirectoryExists
        unported("EnsureFileDirectoryExists", CLIPBOARD_COMMON_UNIT)
    }
    fn ensure_file_extension(
        &self,
        _filename: &WxString,
        _extension: &WxString,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): EnsureFileExtension
        unported("EnsureFileExtension", CLIPBOARD_COMMON_UNIT)
    }
    fn join_extensions(&self, _exts: &[String]) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): JoinExtensions
        unported("JoinExtensions", CLIPBOARD_COMMON_UNIT)
    }
    fn expand_env_var_substitutions_with(
        &self,
        _string: &WxString,
        _project: Option<ProjectId>,
        _allow_escapes: bool,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): ExpandEnvVarSubstitutions
        unported("ExpandEnvVarSubstitutions", CLIPBOARD_COMMON_UNIT)
    }
    fn finalize_text_var_expansion(
        &self,
        _text: &mut WxString,
        _context: ResolutionContext,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p003): FinalizeTextVarExpansion
        unported("FinalizeTextVarExpansion", CLIPBOARD_COMMON_UNIT)
    }
    fn expand_text_vars_resolver_with(
        &self,
        _source: &WxString,
        _resolver: Option<ResolverId>,
        _context: ResolutionContext,
        _depth: i32,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): ExpandTextVars
        unported(
            "ExpandTextVars(const wxString&, const std::function<bool(wxString*)>*, RESOLUTION_CONTEXT, int)",
            CLIPBOARD_COMMON_UNIT,
        )
    }
    fn expand_text_vars_project(
        &self,
        _source: &WxString,
        _project: Option<ProjectId>,
        _context: ResolutionContext,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): ExpandTextVars
        unported(
            "ExpandTextVars(const wxString&, const PROJECT*, RESOLUTION_CONTEXT)",
            CLIPBOARD_COMMON_UNIT,
        )
    }
    fn normalize_file_path_for_text_vars(&self, _path: &WxString) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): NormalizeFilePathForTextVars
        unported("NormalizeFilePathForTextVars", CLIPBOARD_COMMON_UNIT)
    }
    fn extract_text_var_references(&self, _source: &WxString) -> Result<Vec<TextVarRefKey>> {
        // UNPORTED(common.application.ui.p003): ExtractTextVarReferences
        unported("ExtractTextVarReferences", CLIPBOARD_COMMON_UNIT)
    }
    fn resolve_text_vars(
        &self,
        _source: &WxString,
        _resolver: Option<ResolverId>,
        _depth: &mut i32,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): ResolveTextVars
        unported("ResolveTextVars", CLIPBOARD_COMMON_UNIT)
    }
    fn get_generated_field_display_name(&self, _source: &WxString) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): GetGeneratedFieldDisplayName
        unported("GetGeneratedFieldDisplayName", CLIPBOARD_COMMON_UNIT)
    }
    fn is_generated_field(&self, _field_name: &WxString) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): IsGeneratedField
        unported("IsGeneratedField", CLIPBOARD_COMMON_UNIT)
    }
    fn is_generated_value(&self, _value: &WxString) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): IsGeneratedValue
        unported("IsGeneratedValue", CLIPBOARD_COMMON_UNIT)
    }
    fn describe_ref(&self, _reference: &WxString) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): DescribeRef
        unported("DescribeRef", CLIPBOARD_COMMON_UNIT)
    }
    fn resolve_uri_by_env_vars(
        &self,
        _uri: &WxString,
        _project: Option<ProjectId>,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): ResolveUriByEnvVars
        unported("ResolveUriByEnvVars", CLIPBOARD_COMMON_UNIT)
    }
    fn expand_path_variables_with(
        &self,
        _path: &WxString,
        _project: Option<ProjectId>,
        _text_resolver: Option<ResolverId>,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): ExpandPathVariables
        unported("ExpandPathVariables", CLIPBOARD_COMMON_UNIT)
    }
    fn resolve_project_path_with(
        &self,
        _path: &WxString,
        _project: Option<ProjectId>,
        _text_resolver: Option<ResolverId>,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): ResolveProjectPath
        unported("ResolveProjectPath", CLIPBOARD_COMMON_UNIT)
    }
    fn warn_user_if_operating_system_unsupported(&self) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): WarnUserIfOperatingSystemUnsupported
        unported(
            "WarnUserIfOperatingSystemUnsupported",
            CLIPBOARD_COMMON_UNIT,
        )
    }
}
