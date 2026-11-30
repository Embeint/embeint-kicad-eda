// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/libraries/library_table.h`: the symbol, footprint and design block library tables
//! (`LIBRARY_TABLE`), their rows (`LIBRARY_TABLE_ROW`) and the library error and result types.
//!
//! # Shape
//!
//! - `LIBRARY_TABLE_TYPE` and `LIBRARY_TABLE_SCOPE` are scoped enumerations with the fixed
//!   underlying type `int`, so every `int` is a valid value (C++20 [dcl.enum]/8), including
//!   values outside the enumerators that a `static_cast` can produce. They are therefore
//!   newtypes over `i32` ([`LibraryTableType`], [`LibraryTableScope`]) with the enumerators as
//!   associated constants; their derived order is the enumerations' built-in comparison.
//! - `LIBRARY_ERROR` is [`LibraryError`]; `LIBRARY_TABLE_OK`, which adds only a constructor, is
//!   [`LibraryTableOk`]. `LIBRARY_RESULT<T>` (`tl::expected<T, LIBRARY_ERROR>`) is
//!   [`LibraryResult`]. A member that returns a `LIBRARY_RESULT` returns
//!   `Result<LibraryResult<T>, LibraryTableError>`: the outer error is the port's (a refused
//!   allocation or an unported body), the inner one the reference's.
//! - `LIBRARY_TABLE_ROW` is [`LibraryTableRow`] and `LIBRARY_TABLE` is [`LibraryTable`]. The
//!   private members are `pub(crate)` fields: `LIBRARY_TABLE` is a friend of the row, and the
//!   out-of-line bodies of `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]) will be ported
//!   into this crate and set them directly, as the C++ does. Other crates use the accessors.
//! - A setter taking `const wxString&` copies its argument, which can throw `std::bad_alloc`;
//!   it returns [`LibraryTableError::Alloc`] instead and leaves the object unchanged (the
//!   `std::wstring` copy assignment has the strong guarantee). Accessors returning
//!   `const wxString&` return `&WxString`.
//! - Default arguments are separate methods: `SetDisabled()` is
//!   [`LibraryTableRow::set_disabled_default`], `SetHidden()`
//!   [`LibraryTableRow::set_hidden_default`], `SetOk()` [`LibraryTableRow::set_ok_default`],
//!   `Save()` [`LibraryTable::save_default`], `HasRowWithURI( aUri, aProject )`
//!   [`LibraryTable::has_row_with_uri_default`] and the first constructor without
//!   `aExpectedType` [`LibraryTable::open_any_type`].
//! - The rows are a `VecDeque` (`std::deque`). The C++ keeps a deque so that pointers to rows
//!   stay valid across `push_back`, `pop_back` and erasure at the end, because other code
//!   (`LIB_DATA::row`, `LIBRARY_MANAGER::m_rowCache`) caches raw row pointers. Rust code that
//!   needs such a lasting reference holds the row's index instead. That is equivalent only for
//!   operations at the back (`push_back`, `pop_back`, erasure at the end), which keep both the
//!   C++ pointers and the other rows' indices. Operations at the front (`push_front`,
//!   `pop_front`, erasure at the beginning) keep the C++ pointers to the remaining rows valid but
//!   shift every index; an erasure in the middle invalidates the C++ pointers and renumbers the
//!   rows after it. A later unit that mutates the front must re-map cached indices.
//! - `const wxFileName&` (the file constructor) is the file name's full path as a
//!   [`WxString`]: the port has no `wxFileName`, and the body resolves the file through the
//!   host. `OUTPUTFORMATTER*` and `const PROJECT&` are host objects the header only passes on,
//!   so they are identity handles ([`OutputFormatterHandle`], [`ProjectHandle`]); `None` is a
//!   null formatter pointer.
//! - The implicitly declared copy constructors are `try_clone`, and the implicit destructors
//!   (`~LIBRARY_TABLE() = default` included) are `Drop`. Neither class has a derived
//!   `PartialEq`: `operator==` is out-of-line and compares only some members, so it is
//!   [`LibraryTableRow::equals`] and [`LibraryTable::equals`].
//!
//! Every member whose body is in `library_table.cpp` returns [`LibraryTableError::Unported`]
//! naming [`LIBRARY_TABLE_CPP_UNIT`]: both `LIBRARY_TABLE` constructors, both `operator==`,
//! `LIBRARY_TABLE_ROW::TABLE_TYPE_NAME` and `GetOptionsMap`, and `MakeRow`, `InsertRow`,
//! `DiskChanged`, `IsReadOnly`, `Format`, `HasRow`, `HasRowWithURI`, both `Row`, `Save`,
//! `ParseOptions` and `FormatOptions`. The private `initFromIR`, `addRowFromIR` and
//! `diskStamp` have no counterpart yet; they belong to the same unit.

use alloc::collections::VecDeque;

use kicad_io::io_base::{LibraryProperties, Utf8};
use kicad_map_helpers::wx_string::WxString;

use crate::{LibraryTableError, LIBRARY_TABLE_CPP_UNIT};

/// `wxT( "Table_OK" )`, the message of `LIBRARY_TABLE_OK`.
pub const TABLE_OK_MESSAGE: [i32; 8] = [0x54, 0x61, 0x62, 0x6C, 0x65, 0x5F, 0x4F, 0x4B];

/// `LIBRARY_ERROR( const wxString& )`.
pub const ERROR_UPSTREAM: &str = "LIBRARY_ERROR::LIBRARY_ERROR(const wxString&)";
/// `LIBRARY_ERROR( const wxString&, const wxString& )`.
pub const ERROR_DETAILS_UPSTREAM: &str =
    "LIBRARY_ERROR::LIBRARY_ERROR(const wxString&, const wxString&)";
/// The implicit copy constructor of `LIBRARY_ERROR`.
pub const ERROR_COPY_UPSTREAM: &str = "LIBRARY_ERROR::LIBRARY_ERROR(const LIBRARY_ERROR&)";
/// `LIBRARY_TABLE_OK()`.
pub const TABLE_OK_UPSTREAM: &str = "LIBRARY_TABLE_OK::LIBRARY_TABLE_OK()";
/// The implicit copy constructor of `LIBRARY_TABLE_ROW`.
pub const ROW_COPY_UPSTREAM: &str =
    "LIBRARY_TABLE_ROW::LIBRARY_TABLE_ROW(const LIBRARY_TABLE_ROW&)";
/// The implicit copy constructor of `LIBRARY_TABLE`.
pub const TABLE_COPY_UPSTREAM: &str = "LIBRARY_TABLE::LIBRARY_TABLE(const LIBRARY_TABLE&)";
/// `LIBRARY_TABLE_ROW::SetNickname`.
pub const SET_NICKNAME_UPSTREAM: &str = "LIBRARY_TABLE_ROW::SetNickname(const wxString&)";
/// `LIBRARY_TABLE_ROW::SetURI`.
pub const SET_URI_UPSTREAM: &str = "LIBRARY_TABLE_ROW::SetURI(const wxString&)";
/// `LIBRARY_TABLE_ROW::SetType`.
pub const SET_TYPE_UPSTREAM: &str = "LIBRARY_TABLE_ROW::SetType(const wxString&)";
/// `LIBRARY_TABLE_ROW::SetOptions`.
pub const SET_OPTIONS_UPSTREAM: &str = "LIBRARY_TABLE_ROW::SetOptions(const wxString&)";
/// `LIBRARY_TABLE_ROW::SetDescription`.
pub const SET_DESCRIPTION_UPSTREAM: &str = "LIBRARY_TABLE_ROW::SetDescription(const wxString&)";
/// `LIBRARY_TABLE_ROW::SetErrorDescription`.
pub const SET_ERROR_DESCRIPTION_UPSTREAM: &str =
    "LIBRARY_TABLE_ROW::SetErrorDescription(const wxString&)";
/// `LIBRARY_TABLE::SetPath`.
pub const SET_PATH_UPSTREAM: &str = "LIBRARY_TABLE::SetPath(const wxString&)";

/// `LIBRARY_TABLE_ROW::TABLE_TYPE_NAME`, defined in `library_table.cpp`.
pub const TABLE_TYPE_NAME_UPSTREAM: &str = "LIBRARY_TABLE_ROW::TABLE_TYPE_NAME";
/// `LIBRARY_TABLE_ROW::operator==`.
pub const ROW_EQUALS_UPSTREAM: &str =
    "LIBRARY_TABLE_ROW::operator==(const LIBRARY_TABLE_ROW&) const";
/// `LIBRARY_TABLE_ROW::GetOptionsMap`.
pub const GET_OPTIONS_MAP_UPSTREAM: &str = "LIBRARY_TABLE_ROW::GetOptionsMap() const";
/// The file constructor of `LIBRARY_TABLE`.
pub const OPEN_UPSTREAM: &str = "LIBRARY_TABLE::LIBRARY_TABLE(const wxFileName&, \
     LIBRARY_TABLE_SCOPE, LIBRARY_TABLE_TYPE)";
/// The buffer constructor of `LIBRARY_TABLE`.
pub const FROM_BUFFER_UPSTREAM: &str =
    "LIBRARY_TABLE::LIBRARY_TABLE(bool, const wxString&, LIBRARY_TABLE_SCOPE)";
/// `LIBRARY_TABLE::operator==`.
pub const TABLE_EQUALS_UPSTREAM: &str = "LIBRARY_TABLE::operator==(const LIBRARY_TABLE&) const";
/// `LIBRARY_TABLE::MakeRow`.
pub const MAKE_ROW_UPSTREAM: &str = "LIBRARY_TABLE::MakeRow() const";
/// `LIBRARY_TABLE::InsertRow`.
pub const INSERT_ROW_UPSTREAM: &str = "LIBRARY_TABLE::InsertRow()";
/// `LIBRARY_TABLE::DiskChanged`.
pub const DISK_CHANGED_UPSTREAM: &str = "LIBRARY_TABLE::DiskChanged() const";
/// `LIBRARY_TABLE::IsReadOnly`.
pub const IS_READ_ONLY_UPSTREAM: &str = "LIBRARY_TABLE::IsReadOnly() const";
/// `LIBRARY_TABLE::Format`.
pub const FORMAT_UPSTREAM: &str = "LIBRARY_TABLE::Format(OUTPUTFORMATTER*) const";
/// `LIBRARY_TABLE::HasRow`.
pub const HAS_ROW_UPSTREAM: &str = "LIBRARY_TABLE::HasRow(const wxString&) const";
/// `LIBRARY_TABLE::HasRowWithURI`.
pub const HAS_ROW_WITH_URI_UPSTREAM: &str =
    "LIBRARY_TABLE::HasRowWithURI(const wxString&, const PROJECT&, bool) const";
/// The non-const `LIBRARY_TABLE::Row`.
pub const ROW_UPSTREAM: &str = "LIBRARY_TABLE::Row(const wxString&)";
/// The const `LIBRARY_TABLE::Row`.
pub const ROW_CONST_UPSTREAM: &str = "LIBRARY_TABLE::Row(const wxString&) const";
/// `LIBRARY_TABLE::Save`.
pub const SAVE_UPSTREAM: &str = "LIBRARY_TABLE::Save(bool)";
/// `LIBRARY_TABLE::ParseOptions`.
pub const PARSE_OPTIONS_UPSTREAM: &str = "LIBRARY_TABLE::ParseOptions(const std::string&)";
/// `LIBRARY_TABLE::FormatOptions`.
pub const FORMAT_OPTIONS_UPSTREAM: &str =
    "LIBRARY_TABLE::FormatOptions(const std::map<std::string, UTF8>*)";

/// The deferral of an out-of-line `library_table.cpp` body.
const fn library_table_cpp(upstream: &'static str) -> LibraryTableError {
    // UNPORTED(common.libraries.application.ui.p003): the named library_table.cpp member.
    LibraryTableError::Unported {
        upstream,
        unit: LIBRARY_TABLE_CPP_UNIT,
    }
}

/// A copy of `text`, reporting a refused allocation as `upstream`.
fn copy(text: &WxString, upstream: &'static str) -> Result<WxString, LibraryTableError> {
    text.try_clone()
        .map_err(|_| LibraryTableError::Alloc { upstream })
}

/// `enum class LIBRARY_TABLE_TYPE` (underlying type `int`): what a table contains.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LibraryTableType(pub i32);

impl LibraryTableType {
    /// `LIBRARY_TABLE_TYPE::UNINITIALIZED`.
    pub const UNINITIALIZED: Self = Self(0);
    /// `LIBRARY_TABLE_TYPE::SYMBOL`.
    pub const SYMBOL: Self = Self(1);
    /// `LIBRARY_TABLE_TYPE::FOOTPRINT`.
    pub const FOOTPRINT: Self = Self(2);
    /// `LIBRARY_TABLE_TYPE::DESIGN_BLOCK`.
    pub const DESIGN_BLOCK: Self = Self(3);
}

/// `enum class LIBRARY_TABLE_SCOPE` (underlying type `int`): where a table or row comes from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LibraryTableScope(pub i32);

impl LibraryTableScope {
    /// `LIBRARY_TABLE_SCOPE::UNINITIALIZED`.
    pub const UNINITIALIZED: Self = Self(0);
    /// `LIBRARY_TABLE_SCOPE::GLOBAL`.
    pub const GLOBAL: Self = Self(1);
    /// `LIBRARY_TABLE_SCOPE::PROJECT`.
    pub const PROJECT: Self = Self(2);
    /// `LIBRARY_TABLE_SCOPE::BOTH`.
    pub const BOTH: Self = Self(3);
}

/// A non-owning `OUTPUTFORMATTER*` passed to `Format`: the identity of a host formatter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutputFormatterHandle(pub u64);

/// A `const PROJECT&` passed to `HasRowWithURI`: the identity of the host's loaded project.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProjectHandle(pub u64);

/// `struct LIBRARY_ERROR`: a library operation's error message and optional details.
#[derive(Debug, PartialEq, Eq)]
pub struct LibraryError {
    /// `message`.
    pub message: WxString,
    /// `details`, empty unless given.
    pub details: WxString,
}

impl LibraryError {
    /// `LIBRARY_ERROR( const wxString& aMessage )`: a copy of the message, empty details.
    pub fn new(message: &WxString) -> Result<Self, LibraryTableError> {
        Ok(Self {
            message: copy(message, ERROR_UPSTREAM)?,
            details: WxString::new(),
        })
    }

    /// `LIBRARY_ERROR( const wxString& aMessage, const wxString& aExtraDetails )`: copies of
    /// both, the message first.
    pub fn with_details(message: &WxString, details: &WxString) -> Result<Self, LibraryTableError> {
        Ok(Self {
            message: copy(message, ERROR_DETAILS_UPSTREAM)?,
            details: copy(details, ERROR_DETAILS_UPSTREAM)?,
        })
    }

    /// The implicit copy constructor, with a refused allocation reported.
    pub fn try_clone(&self) -> Result<Self, LibraryTableError> {
        Ok(Self {
            message: copy(&self.message, ERROR_COPY_UPSTREAM)?,
            details: copy(&self.details, ERROR_COPY_UPSTREAM)?,
        })
    }
}

/// `struct LIBRARY_TABLE_OK : public LIBRARY_ERROR`: the error value whose message is
/// `"Table_OK"`. It adds no member; [`LibraryTableOk::into_error`] is the slicing conversion to
/// the base that every use of it as a `LIBRARY_ERROR` performs.
#[derive(Debug, PartialEq, Eq)]
pub struct LibraryTableOk(pub LibraryError);

impl LibraryTableOk {
    /// `LIBRARY_TABLE_OK() : LIBRARY_ERROR( wxT( "Table_OK" ) )`: message `"Table_OK"`, empty
    /// details.
    pub fn new() -> Result<Self, LibraryTableError> {
        let alloc = LibraryTableError::Alloc {
            upstream: TABLE_OK_UPSTREAM,
        };
        let message = WxString::from_units(&TABLE_OK_MESSAGE).map_err(|_| alloc)?;
        Ok(Self(LibraryError {
            message,
            details: WxString::new(),
        }))
    }

    /// The `LIBRARY_ERROR` base subobject.
    pub fn as_error(&self) -> &LibraryError {
        &self.0
    }

    /// The `LIBRARY_ERROR` base subobject, by value.
    pub fn into_error(self) -> LibraryError {
        self.0
    }
}

/// `template<typename ResultType> using LIBRARY_RESULT = tl::expected<ResultType,
/// LIBRARY_ERROR>`.
pub type LibraryResult<T> = Result<T, LibraryError>;

/// `class LIBRARY_TABLE_ROW`: one library of a table.
#[derive(Debug)]
pub struct LibraryTableRow {
    /// `m_nickname`.
    pub(crate) nickname: WxString,
    /// `m_uri`.
    pub(crate) uri: WxString,
    /// `m_type`.
    pub(crate) type_: WxString,
    /// `m_options`.
    pub(crate) options: WxString,
    /// `m_description`.
    pub(crate) description: WxString,
    /// `m_disabled`.
    pub(crate) disabled: bool,
    /// `m_hidden`.
    pub(crate) hidden: bool,
    /// `m_ok`.
    pub(crate) ok: bool,
    /// `m_errorDescription`.
    pub(crate) error_description: WxString,
    /// `m_scope`.
    pub(crate) scope: LibraryTableScope,
}

impl LibraryTableRow {
    /// `LIBRARY_TABLE_ROW() = default`: the default member initializers. Empty strings, not
    /// disabled, not hidden, not ok, scope `UNINITIALIZED`. Nothing is allocated.
    pub const fn new() -> Self {
        Self {
            nickname: WxString::new(),
            uri: WxString::new(),
            type_: WxString::new(),
            options: WxString::new(),
            description: WxString::new(),
            disabled: false,
            hidden: false,
            ok: false,
            error_description: WxString::new(),
            scope: LibraryTableScope::UNINITIALIZED,
        }
    }

    /// The implicit copy constructor: every member, in declaration order, with a refused
    /// allocation reported.
    pub fn try_clone(&self) -> Result<Self, LibraryTableError> {
        Ok(Self {
            nickname: copy(&self.nickname, ROW_COPY_UPSTREAM)?,
            uri: copy(&self.uri, ROW_COPY_UPSTREAM)?,
            type_: copy(&self.type_, ROW_COPY_UPSTREAM)?,
            options: copy(&self.options, ROW_COPY_UPSTREAM)?,
            description: copy(&self.description, ROW_COPY_UPSTREAM)?,
            disabled: self.disabled,
            hidden: self.hidden,
            ok: self.ok,
            error_description: copy(&self.error_description, ROW_COPY_UPSTREAM)?,
            scope: self.scope,
        })
    }

    /// `static const wxString TABLE_TYPE_NAME`, defined (`wxT( "Table" )`) in
    /// `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn table_type_name() -> Result<WxString, LibraryTableError> {
        Err(library_table_cpp(TABLE_TYPE_NAME_UPSTREAM))
    }

    /// `bool operator==( const LIBRARY_TABLE_ROW& aOther ) const`: out-of-line in
    /// `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn equals(&self, other: &Self) -> Result<bool, LibraryTableError> {
        let _ = other;
        Err(library_table_cpp(ROW_EQUALS_UPSTREAM))
    }

    /// `void SetNickname( const wxString& aNickname ) { m_nickname = aNickname; }`.
    pub fn set_nickname(&mut self, nickname: &WxString) -> Result<(), LibraryTableError> {
        self.nickname = copy(nickname, SET_NICKNAME_UPSTREAM)?;
        Ok(())
    }

    /// `const wxString& Nickname() const { return m_nickname; }`.
    pub fn nickname(&self) -> &WxString {
        &self.nickname
    }

    /// `void SetURI( const wxString& aUri ) { m_uri = aUri; }`.
    pub fn set_uri(&mut self, uri: &WxString) -> Result<(), LibraryTableError> {
        self.uri = copy(uri, SET_URI_UPSTREAM)?;
        Ok(())
    }

    /// `const wxString& URI() const { return m_uri; }`.
    pub fn uri(&self) -> &WxString {
        &self.uri
    }

    /// `void SetType( const wxString& aType ) { m_type = aType; }`.
    pub fn set_type(&mut self, type_: &WxString) -> Result<(), LibraryTableError> {
        self.type_ = copy(type_, SET_TYPE_UPSTREAM)?;
        Ok(())
    }

    /// `const wxString& Type() const { return m_type; }`.
    pub fn type_(&self) -> &WxString {
        &self.type_
    }

    /// `void SetOptions( const wxString& aOptions ) { m_options = aOptions; }`.
    pub fn set_options(&mut self, options: &WxString) -> Result<(), LibraryTableError> {
        self.options = copy(options, SET_OPTIONS_UPSTREAM)?;
        Ok(())
    }

    /// `const wxString& Options() const { return m_options; }`.
    pub fn options(&self) -> &WxString {
        &self.options
    }

    /// `void SetDescription( const wxString& aDescription ) { m_description = aDescription; }`.
    pub fn set_description(&mut self, description: &WxString) -> Result<(), LibraryTableError> {
        self.description = copy(description, SET_DESCRIPTION_UPSTREAM)?;
        Ok(())
    }

    /// `const wxString& Description() const { return m_description; }`.
    pub fn description(&self) -> &WxString {
        &self.description
    }

    /// `void SetScope( LIBRARY_TABLE_SCOPE aScope ) { m_scope = aScope; }`.
    pub fn set_scope(&mut self, scope: LibraryTableScope) {
        self.scope = scope;
    }

    /// `LIBRARY_TABLE_SCOPE Scope() const { return m_scope; }`.
    pub fn scope(&self) -> LibraryTableScope {
        self.scope
    }

    /// `void SetDisabled( bool aDisabled = true ) { m_disabled = aDisabled; }`.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
    }

    /// `SetDisabled()`: the default argument `aDisabled = true`.
    pub fn set_disabled_default(&mut self) {
        self.set_disabled(true);
    }

    /// `bool Disabled() const { return m_disabled; }`.
    pub fn disabled(&self) -> bool {
        self.disabled
    }

    /// `void SetHidden( bool aHidden = true ) { m_hidden = aHidden; }`.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.hidden = hidden;
    }

    /// `SetHidden()`: the default argument `aHidden = true`.
    pub fn set_hidden_default(&mut self) {
        self.set_hidden(true);
    }

    /// `bool Hidden() const { return m_hidden; }`.
    pub fn hidden(&self) -> bool {
        self.hidden
    }

    /// `std::map<std::string, UTF8> GetOptionsMap() const`: out-of-line in
    /// `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn get_options_map(&self) -> Result<LibraryProperties, LibraryTableError> {
        Err(library_table_cpp(GET_OPTIONS_MAP_UPSTREAM))
    }

    /// `void SetOk( bool aOk = true ) { m_ok = aOk; }`.
    pub fn set_ok(&mut self, ok: bool) {
        self.ok = ok;
    }

    /// `SetOk()`: the default argument `aOk = true`.
    pub fn set_ok_default(&mut self) {
        self.set_ok(true);
    }

    /// `bool IsOk() const { return m_ok; }`.
    pub fn is_ok(&self) -> bool {
        self.ok
    }

    /// `void SetErrorDescription( const wxString& aDescription )
    /// { m_errorDescription = aDescription; }`.
    pub fn set_error_description(
        &mut self,
        description: &WxString,
    ) -> Result<(), LibraryTableError> {
        self.error_description = copy(description, SET_ERROR_DESCRIPTION_UPSTREAM)?;
        Ok(())
    }

    /// `const wxString& ErrorDescription() const { return m_errorDescription; }`.
    pub fn error_description(&self) -> &WxString {
        &self.error_description
    }
}

impl Default for LibraryTableRow {
    /// `LIBRARY_TABLE_ROW()` ([`LibraryTableRow::new`]).
    fn default() -> Self {
        Self::new()
    }
}

/// `class LIBRARY_TABLE`: a symbol, footprint or design block library table.
#[derive(Debug)]
pub struct LibraryTable {
    /// `m_path`: the full path to the file this table was parsed from, if any.
    pub(crate) path: WxString,
    /// `m_loadedStamp`: a hash of the file content when it was loaded or last saved, so a write
    /// can tell it would clobber a newer file. Set only by the out-of-line bodies.
    pub(crate) loaded_stamp: Option<WxString>,
    /// `m_scope`.
    pub(crate) scope: LibraryTableScope,
    /// `m_type`: what type of content this table contains.
    pub(crate) type_: LibraryTableType,
    /// `m_version`: the format version, if present in the parsed file.
    pub(crate) version: Option<i32>,
    /// `m_ok`.
    pub(crate) ok: bool,
    /// `m_errorDescription`.
    pub(crate) error_description: WxString,
    /// `m_rows`.
    pub(crate) rows: VecDeque<LibraryTableRow>,
}

impl LibraryTable {
    /// The state both constructors start from: the default member initializers (empty path,
    /// no stamp, type `UNINITIALIZED`, no version, not ok, no error, no rows) with the
    /// mem-initializer `m_scope( aScope )` that both constructors have. This is not a C++
    /// constructor; the ports of the two constructors (unit [`LIBRARY_TABLE_CPP_UNIT`]) begin
    /// with it, and nothing else may create a table.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) const fn initialised(scope: LibraryTableScope) -> Self {
        Self {
            path: WxString::new(),
            loaded_stamp: None,
            scope,
            type_: LibraryTableType::UNINITIALIZED,
            version: None,
            ok: false,
            error_description: WxString::new(),
            rows: VecDeque::new(),
        }
    }

    /// `LIBRARY_TABLE( const wxFileName& aPath, LIBRARY_TABLE_SCOPE aScope,
    /// LIBRARY_TABLE_TYPE aExpectedType )`: parses the table file. `path` is the file name's
    /// full path. Out-of-line in `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn open(
        path: &WxString,
        scope: LibraryTableScope,
        expected_type: LibraryTableType,
    ) -> Result<Self, LibraryTableError> {
        let _ = (path, scope, expected_type);
        Err(library_table_cpp(OPEN_UPSTREAM))
    }

    /// `LIBRARY_TABLE( aPath, aScope )`: the default argument `aExpectedType =
    /// LIBRARY_TABLE_TYPE::UNINITIALIZED`.
    pub fn open_any_type(
        path: &WxString,
        scope: LibraryTableScope,
    ) -> Result<Self, LibraryTableError> {
        Self::open(path, scope, LibraryTableType::UNINITIALIZED)
    }

    /// `LIBRARY_TABLE( bool aFromClipboard, const wxString& aBuffer, LIBRARY_TABLE_SCOPE aScope )`:
    /// parses table text. `aFromClipboard` is unused. Out-of-line in `library_table.cpp` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn from_buffer(
        from_clipboard: bool,
        buffer: &WxString,
        scope: LibraryTableScope,
    ) -> Result<Self, LibraryTableError> {
        let _ = (from_clipboard, buffer, scope);
        Err(library_table_cpp(FROM_BUFFER_UPSTREAM))
    }

    /// The implicit copy constructor: every member, in declaration order, with a refused
    /// allocation reported.
    pub fn try_clone(&self) -> Result<Self, LibraryTableError> {
        let alloc = LibraryTableError::Alloc {
            upstream: TABLE_COPY_UPSTREAM,
        };
        let path = copy(&self.path, TABLE_COPY_UPSTREAM)?;
        let loaded_stamp = match &self.loaded_stamp {
            Some(stamp) => Some(copy(stamp, TABLE_COPY_UPSTREAM)?),
            None => None,
        };
        let error_description = copy(&self.error_description, TABLE_COPY_UPSTREAM)?;
        let mut rows = VecDeque::new();
        rows.try_reserve_exact(self.rows.len()).map_err(|_| alloc)?;
        for row in &self.rows {
            rows.push_back(row.try_clone().map_err(|_| alloc)?);
        }
        Ok(Self {
            path,
            loaded_stamp,
            scope: self.scope,
            type_: self.type_,
            version: self.version,
            ok: self.ok,
            error_description,
            rows,
        })
    }

    /// `bool operator==( const LIBRARY_TABLE& aOther ) const`: out-of-line in
    /// `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn equals(&self, other: &Self) -> Result<bool, LibraryTableError> {
        let _ = other;
        Err(library_table_cpp(TABLE_EQUALS_UPSTREAM))
    }

    /// `LIBRARY_TABLE_ROW MakeRow() const`: a new row suitable for this table, not inserted.
    /// Out-of-line in `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn make_row(&self) -> Result<LibraryTableRow, LibraryTableError> {
        Err(library_table_cpp(MAKE_ROW_UPSTREAM))
    }

    /// `LIBRARY_TABLE_ROW& InsertRow()`: a new row appended to the table. Out-of-line in
    /// `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn insert_row(&mut self) -> Result<&mut LibraryTableRow, LibraryTableError> {
        Err(library_table_cpp(INSERT_ROW_UPSTREAM))
    }

    /// `const wxString& Path() const { return m_path; }`.
    pub fn path(&self) -> &WxString {
        &self.path
    }

    /// `void SetPath( const wxString& aPath ) { m_path = aPath; m_loadedStamp.reset(); }`: the
    /// path, then no stamp. A refused copy happens before either, so it changes nothing.
    pub fn set_path(&mut self, path: &WxString) -> Result<(), LibraryTableError> {
        self.path = copy(path, SET_PATH_UPSTREAM)?;
        self.loaded_stamp = None;
        Ok(())
    }

    /// `bool DiskChanged() const`: out-of-line in `library_table.cpp` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn disk_changed(&self) -> Result<bool, LibraryTableError> {
        Err(library_table_cpp(DISK_CHANGED_UPSTREAM))
    }

    /// `LIBRARY_TABLE_TYPE Type() const { return m_type; }`.
    pub fn type_(&self) -> LibraryTableType {
        self.type_
    }

    /// `void SetType( const LIBRARY_TABLE_TYPE aType ) { m_type = aType; }`.
    pub fn set_type(&mut self, type_: LibraryTableType) {
        self.type_ = type_;
    }

    /// `void SetScope( LIBRARY_TABLE_SCOPE aScope ) { m_scope = aScope; }`.
    pub fn set_scope(&mut self, scope: LibraryTableScope) {
        self.scope = scope;
    }

    /// `LIBRARY_TABLE_SCOPE Scope() const { return m_scope; }`.
    pub fn scope(&self) -> LibraryTableScope {
        self.scope
    }

    /// `std::optional<int> Version() const { return m_version; }`.
    pub fn version(&self) -> Option<i32> {
        self.version
    }

    /// `void SetVersion( const std::optional<int>& aVersion ) { m_version = aVersion; }`.
    pub fn set_version(&mut self, version: Option<i32>) {
        self.version = version;
    }

    /// `bool IsOk() const { return m_ok; }`.
    pub fn is_ok(&self) -> bool {
        self.ok
    }

    /// `const wxString& ErrorDescription() const { return m_errorDescription; }`.
    pub fn error_description(&self) -> &WxString {
        &self.error_description
    }

    /// `void SetOk() { m_ok = true; }`: marks valid a table built for a file that does not
    /// exist yet.
    pub fn set_ok(&mut self) {
        self.ok = true;
    }

    /// `bool IsReadOnly() const`: out-of-line in `library_table.cpp` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn is_read_only(&self) -> Result<bool, LibraryTableError> {
        Err(library_table_cpp(IS_READ_ONLY_UPSTREAM))
    }

    /// `const std::deque<LIBRARY_TABLE_ROW>& Rows() const { return m_rows; }`.
    pub fn rows(&self) -> &VecDeque<LibraryTableRow> {
        &self.rows
    }

    /// `std::deque<LIBRARY_TABLE_ROW>& Rows() { return m_rows; }`.
    pub fn rows_mut(&mut self) -> &mut VecDeque<LibraryTableRow> {
        &mut self.rows
    }

    /// `void Format( OUTPUTFORMATTER* aOutput ) const`: out-of-line in `library_table.cpp`
    /// (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn format(&self, output: Option<OutputFormatterHandle>) -> Result<(), LibraryTableError> {
        let _ = output;
        Err(library_table_cpp(FORMAT_UPSTREAM))
    }

    /// `bool HasRow( const wxString& aNickname ) const`: out-of-line in `library_table.cpp`
    /// (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn has_row(&self, nickname: &WxString) -> Result<bool, LibraryTableError> {
        let _ = nickname;
        Err(library_table_cpp(HAS_ROW_UPSTREAM))
    }

    /// `bool HasRowWithURI( const wxString& aUri, const PROJECT& aProject,
    /// bool aSubstituted = false ) const`: out-of-line in `library_table.cpp` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn has_row_with_uri(
        &self,
        uri: &WxString,
        project: ProjectHandle,
        substituted: bool,
    ) -> Result<bool, LibraryTableError> {
        let _ = (uri, project, substituted);
        Err(library_table_cpp(HAS_ROW_WITH_URI_UPSTREAM))
    }

    /// `HasRowWithURI( aUri, aProject )`: the default argument `aSubstituted = false`.
    pub fn has_row_with_uri_default(
        &self,
        uri: &WxString,
        project: ProjectHandle,
    ) -> Result<bool, LibraryTableError> {
        self.has_row_with_uri(uri, project, false)
    }

    /// `std::optional<LIBRARY_TABLE_ROW*> Row( const wxString& aNickname )`: out-of-line in
    /// `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn row(
        &mut self,
        nickname: &WxString,
    ) -> Result<Option<&mut LibraryTableRow>, LibraryTableError> {
        let _ = nickname;
        Err(library_table_cpp(ROW_UPSTREAM))
    }

    /// `std::optional<const LIBRARY_TABLE_ROW*> Row( const wxString& aNickname ) const`:
    /// out-of-line in `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn row_const(
        &self,
        nickname: &WxString,
    ) -> Result<Option<&LibraryTableRow>, LibraryTableError> {
        let _ = nickname;
        Err(library_table_cpp(ROW_CONST_UPSTREAM))
    }

    /// `LIBRARY_RESULT<void> Save( bool aOverwriteChanged = false )`: out-of-line in
    /// `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn save(
        &mut self,
        overwrite_changed: bool,
    ) -> Result<LibraryResult<()>, LibraryTableError> {
        let _ = overwrite_changed;
        Err(library_table_cpp(SAVE_UPSTREAM))
    }

    /// `Save()`: the default argument `aOverwriteChanged = false`.
    pub fn save_default(&mut self) -> Result<LibraryResult<()>, LibraryTableError> {
        self.save(false)
    }

    /// `static std::map<std::string, UTF8> ParseOptions( const std::string& aOptionsList )`:
    /// out-of-line in `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn parse_options(options_list: &[u8]) -> Result<LibraryProperties, LibraryTableError> {
        let _ = options_list;
        Err(library_table_cpp(PARSE_OPTIONS_UPSTREAM))
    }

    /// `static UTF8 FormatOptions( const std::map<std::string, UTF8>* aProperties )`: `None` is
    /// a null map. Out-of-line in `library_table.cpp` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    pub fn format_options(
        properties: Option<&LibraryProperties>,
    ) -> Result<Utf8, LibraryTableError> {
        let _ = properties;
        Err(library_table_cpp(FORMAT_OPTIONS_UPSTREAM))
    }
}

#[cfg(test)]
#[path = "library_table_tests.rs"]
mod tests;
