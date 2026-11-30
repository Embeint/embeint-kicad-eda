// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/template_fieldnames.h`: field ids and field name templates (unit [`crate::UNIT`]).
//!
//! Ported from the header: `FIELD_T`, the `MANDATORY_FIELDS`, `GLOBALLABEL_MANDATORY_FIELDS` and
//! `SHEET_MANDATORY_FIELDS` lists, `TRANSLATION`, the three inline `TEMPLATE_FIELDNAME`
//! constructors, `TEMPLATES::SCOPE` and the inline `TEMPLATES` constructor. The free functions
//! and every other member are defined in `common/template_fieldnames.cpp` and return
//! [`crate::ThinError::Unported`] naming [`STROKE_TEMPLATE_CPP_UNIT`].

use alloc::vec::Vec;

use kicad_map_helpers::WxString;

use crate::deferred::TemplateFieldnamesLexer;
use crate::richio::OutputFormatter;
use crate::{clone_text, unported, ThinResult, STROKE_TEMPLATE_CPP_UNIT};

/// `enum class FIELD_T : int`: the set of all field indices assuming an array like sequence
/// that a `SCH_COMPONENT` or `LIB_PART` can hold. Every `int` is a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FieldT(pub i32);

impl FieldT {
    /// `USER`: the field ID hasn't been set yet; field is invalid.
    pub const USER: Self = Self(0);
    /// `REFERENCE`: field Reference of part, i.e. "IC21".
    pub const REFERENCE: Self = Self(1);
    /// `VALUE`: field Value of part, i.e. "3.3K".
    pub const VALUE: Self = Self(2);
    /// `FOOTPRINT`: field Name Module PCB, i.e. "16DIP300".
    pub const FOOTPRINT: Self = Self(3);
    /// `DATASHEET`: name of datasheet.
    pub const DATASHEET: Self = Self(4);
    /// `DESCRIPTION`: field Description of part, i.e. "1/4W 1% Metal Film Resistor".
    pub const DESCRIPTION: Self = Self(5);
    /// `INTERSHEET_REFS`: global label cross-reference page numbers.
    pub const INTERSHEET_REFS: Self = Self(6);
    /// `SHEET_NAME`.
    pub const SHEET_NAME: Self = Self(7);
    /// `SHEET_FILENAME`.
    pub const SHEET_FILENAME: Self = Self(8);
    /// `SHEET_USER`.
    pub const SHEET_USER: Self = Self(9);
    /// `SHEET_REF_SUFFIX`: optional sheet field appended to the references of the sheet's
    /// symbols.
    pub const SHEET_REF_SUFFIX: Self = Self(10);
}

/// `#define MANDATORY_FIELDS { FIELD_T::REFERENCE, FIELD_T::VALUE, FIELD_T::FOOTPRINT,
/// FIELD_T::DATASHEET, FIELD_T::DESCRIPTION }`.
pub const MANDATORY_FIELDS: [FieldT; 5] = [
    FieldT::REFERENCE,
    FieldT::VALUE,
    FieldT::FOOTPRINT,
    FieldT::DATASHEET,
    FieldT::DESCRIPTION,
];

/// `#define GLOBALLABEL_MANDATORY_FIELDS { FIELD_T::INTERSHEET_REFS }`.
pub const GLOBALLABEL_MANDATORY_FIELDS: [FieldT; 1] = [FieldT::INTERSHEET_REFS];

/// `#define SHEET_MANDATORY_FIELDS { FIELD_T::SHEET_NAME, FIELD_T::SHEET_FILENAME }`.
pub const SHEET_MANDATORY_FIELDS: [FieldT; 2] = [FieldT::SHEET_NAME, FieldT::SHEET_FILENAME];

/// `enum TRANSLATION`: translation should be used only to display field names in dialogs.
///
/// An unscoped enumeration without a fixed underlying type: its values are those of the
/// smallest bit-field holding its enumerators, 0 and 1, so these two variants are every value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum Translation {
    /// `UNTRANSLATED`.
    Untranslated = 0,
    /// `TRANSLATED`.
    Translated = 1,
}

/// `wxString GetDefaultFieldName( FIELD_T aFieldId, TRANSLATION aTranslation )`.
pub fn get_default_field_name(field_id: FieldT, translation: Translation) -> ThinResult<WxString> {
    let _ = (field_id, translation);
    // UNPORTED(common.application.ui.p036): GetDefaultFieldName
    unported("GetDefaultFieldName", STROKE_TEMPLATE_CPP_UNIT)
}

/// `wxString GetUserFieldName( int aFieldNdx, TRANSLATION aTranslation )`.
pub fn get_user_field_name(field_ndx: i32, translation: Translation) -> ThinResult<WxString> {
    let _ = (field_ndx, translation);
    // UNPORTED(common.application.ui.p036): GetUserFieldName
    unported("GetUserFieldName", STROKE_TEMPLATE_CPP_UNIT)
}

/// `bool FieldNamesAreDuplicates( const wxString& aLhs, const wxString& aRhs,
/// std::initializer_list<FIELD_T> aMandatoryFields )`.
pub fn field_names_are_duplicates_in(
    lhs: &WxString,
    rhs: &WxString,
    mandatory_fields: &[FieldT],
) -> ThinResult<bool> {
    let _ = (lhs, rhs, mandatory_fields);
    // UNPORTED(common.application.ui.p036): FieldNamesAreDuplicates
    unported(
        "FieldNamesAreDuplicates( const wxString&, const wxString&, std::initializer_list<FIELD_T> )",
        STROKE_TEMPLATE_CPP_UNIT,
    )
}

/// `bool FieldNamesAreDuplicates( const wxString& aLhs, const wxString& aRhs )`.
pub fn field_names_are_duplicates(lhs: &WxString, rhs: &WxString) -> ThinResult<bool> {
    let _ = (lhs, rhs);
    // UNPORTED(common.application.ui.p036): FieldNamesAreDuplicates
    unported(
        "FieldNamesAreDuplicates( const wxString&, const wxString& )",
        STROKE_TEMPLATE_CPP_UNIT,
    )
}

/// `struct TEMPLATE_FIELDNAME`: hold a name of a symbol's field, field value, and default
/// visibility.
#[derive(Debug)]
pub struct TemplateFieldname {
    /// `wxString m_Name`: the field name.
    pub name: WxString,
    /// `bool m_Visible`: field defaults to being visible in schematic.
    pub visible: bool,
    /// `bool m_URL`: if field should have a browse button.
    pub url: bool,
}

impl Default for TemplateFieldname {
    /// `TEMPLATE_FIELDNAME()`.
    fn default() -> Self {
        Self::new()
    }
}

impl TemplateFieldname {
    /// `TEMPLATE_FIELDNAME() : m_Visible( false ), m_URL( false ) {}` (an empty name).
    pub fn new() -> Self {
        Self {
            name: WxString::new(),
            visible: false,
            url: false,
        }
    }

    /// `TEMPLATE_FIELDNAME( const wxString& aName ) : m_Name( aName ), m_Visible( false ),
    /// m_URL( false ) {}`.
    pub fn from_name(name: &WxString) -> ThinResult<Self> {
        Ok(Self {
            name: clone_text(
                name,
                "TEMPLATE_FIELDNAME::TEMPLATE_FIELDNAME( const wxString& )",
            )?,
            visible: false,
            url: false,
        })
    }

    /// `TEMPLATE_FIELDNAME( const TEMPLATE_FIELDNAME& ref ) { m_Name = ref.m_Name;
    /// m_Visible = ref.m_Visible; m_URL = ref.m_URL; }`: the name is default-constructed, then
    /// each member is assigned in order.
    pub fn copy_from(reference: &Self) -> ThinResult<Self> {
        let mut copy = Self {
            name: WxString::new(),
            visible: false,
            url: false,
        };
        copy.name = clone_text(
            &reference.name,
            "TEMPLATE_FIELDNAME::TEMPLATE_FIELDNAME( const TEMPLATE_FIELDNAME& )",
        )?;
        copy.visible = reference.visible;
        copy.url = reference.url;
        Ok(copy)
    }

    /// `void Format( OUTPUTFORMATTER* out ) const`.
    pub fn format(&self, out: &mut dyn OutputFormatter) -> ThinResult<()> {
        let _ = out;
        // UNPORTED(common.application.ui.p036): TEMPLATE_FIELDNAME::Format
        unported("TEMPLATE_FIELDNAME::Format", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `void Parse( TEMPLATE_FIELDNAMES_LEXER* aSpec )`.
    pub fn parse(&mut self, spec: &mut TemplateFieldnamesLexer) -> ThinResult<()> {
        let _ = spec;
        // UNPORTED(common.application.ui.p036): TEMPLATE_FIELDNAME::Parse
        unported("TEMPLATE_FIELDNAME::Parse", STROKE_TEMPLATE_CPP_UNIT)
    }
}

/// `enum class TEMPLATES::SCOPE`. Fixed underlying type `int`, so every `int` is a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Scope(pub i32);

impl Scope {
    /// `PROJECT`.
    pub const PROJECT: Self = Self(0);
    /// `GLOBAL`.
    pub const GLOBAL: Self = Self(1);
}

/// `class TEMPLATES`.
#[derive(Debug)]
pub struct Templates {
    /// `std::vector<TEMPLATE_FIELDNAME> m_globals`.
    globals: Vec<TemplateFieldname>,
    /// `std::vector<TEMPLATE_FIELDNAME> m_project`.
    project: Vec<TemplateFieldname>,
    /// `std::vector<TEMPLATE_FIELDNAME> m_resolved`: combined list; project templates override
    /// global ones.
    resolved: Vec<TemplateFieldname>,
    /// `bool m_resolvedDirty`.
    resolved_dirty: bool,
}

impl Default for Templates {
    /// `TEMPLATES()`.
    fn default() -> Self {
        Self::new()
    }
}

impl Templates {
    /// `TEMPLATES() : m_resolvedDirty( true ) {}` (the three lists empty).
    pub fn new() -> Self {
        Self {
            globals: Vec::new(),
            project: Vec::new(),
            resolved: Vec::new(),
            resolved_dirty: true,
        }
    }

    /// `m_globals`.
    pub fn globals(&self) -> &[TemplateFieldname] {
        &self.globals
    }

    /// `m_project`.
    pub fn project(&self) -> &[TemplateFieldname] {
        &self.project
    }

    /// `m_resolved`.
    pub fn resolved(&self) -> &[TemplateFieldname] {
        &self.resolved
    }

    /// `m_resolvedDirty`.
    pub fn resolved_dirty(&self) -> bool {
        self.resolved_dirty
    }

    /// `void Format( OUTPUTFORMATTER* out, SCOPE aScope ) const`.
    pub fn format(&self, out: &mut dyn OutputFormatter, scope: Scope) -> ThinResult<()> {
        let _ = (out, scope);
        // UNPORTED(common.application.ui.p036): TEMPLATES::Format
        unported("TEMPLATES::Format", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `void AddTemplateFieldName( const TEMPLATE_FIELDNAME& aFieldName, SCOPE aScope )`.
    pub fn add_template_field_name(
        &mut self,
        field_name: &TemplateFieldname,
        scope: Scope,
    ) -> ThinResult<()> {
        let _ = (field_name, scope);
        // UNPORTED(common.application.ui.p036): TEMPLATES::AddTemplateFieldName
        unported("TEMPLATES::AddTemplateFieldName", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `void AddTemplateFieldNames( const wxString& aSerializedFieldNames, SCOPE aScope )`.
    pub fn add_template_field_names(
        &mut self,
        serialized_field_names: &WxString,
        scope: Scope,
    ) -> ThinResult<()> {
        let _ = (serialized_field_names, scope);
        // UNPORTED(common.application.ui.p036): TEMPLATES::AddTemplateFieldNames
        unported("TEMPLATES::AddTemplateFieldNames", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `void DeleteFieldNameTemplates( SCOPE aScope )`.
    pub fn delete_field_name_templates(&mut self, scope: Scope) -> ThinResult<()> {
        let _ = scope;
        // UNPORTED(common.application.ui.p036): TEMPLATES::DeleteFieldNameTemplates
        unported(
            "TEMPLATES::DeleteFieldNameTemplates",
            STROKE_TEMPLATE_CPP_UNIT,
        )
    }

    /// `const std::vector<TEMPLATE_FIELDNAME>& GetResolvedTemplateFieldNames()`.
    pub fn get_resolved_template_field_names(&mut self) -> ThinResult<&[TemplateFieldname]> {
        // UNPORTED(common.application.ui.p036): TEMPLATES::GetResolvedTemplateFieldNames
        unported(
            "TEMPLATES::GetResolvedTemplateFieldNames",
            STROKE_TEMPLATE_CPP_UNIT,
        )
    }

    /// `const std::vector<TEMPLATE_FIELDNAME>& GetTemplateFieldNames( SCOPE aScope )`.
    pub fn get_template_field_names(&mut self, scope: Scope) -> ThinResult<&[TemplateFieldname]> {
        let _ = scope;
        // UNPORTED(common.application.ui.p036): TEMPLATES::GetTemplateFieldNames
        unported("TEMPLATES::GetTemplateFieldNames", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `const TEMPLATE_FIELDNAME* GetFieldName( const wxString& aName )`.
    pub fn get_field_name(&mut self, name: &WxString) -> ThinResult<Option<&TemplateFieldname>> {
        let _ = name;
        // UNPORTED(common.application.ui.p036): TEMPLATES::GetFieldName
        unported("TEMPLATES::GetFieldName", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `void resolveTemplates()` (protected).
    pub fn resolve_templates(&mut self) -> ThinResult<()> {
        // UNPORTED(common.application.ui.p036): TEMPLATES::resolveTemplates
        unported("TEMPLATES::resolveTemplates", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `void parse( TEMPLATE_FIELDNAMES_LEXER* in, SCOPE aScope )` (protected).
    pub fn parse(&mut self, input: &mut TemplateFieldnamesLexer, scope: Scope) -> ThinResult<()> {
        let _ = (input, scope);
        // UNPORTED(common.application.ui.p036): TEMPLATES::parse
        unported("TEMPLATES::parse", STROKE_TEMPLATE_CPP_UNIT)
    }
}
