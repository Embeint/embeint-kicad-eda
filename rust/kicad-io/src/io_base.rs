// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `IO_BASE` (`include/io/io_base.h:36-272`), the base of every schematic, board and library
//! file plugin, as the object-safe [`IoBase`] trait, with `IO_BASE::IO_FILE_DESC` as
//! [`IoFileDesc`].
//!
//! # Shape
//!
//! A C++ plugin derives from `IO_BASE` (through `SCH_IO` or `PCB_IO`) and overrides some of its
//! virtual functions. A Rust plugin is a type that implements [`IoBase`]:
//!
//! - the protected members (`m_name`, `m_reporter`, `m_progressReporter`) are one
//!   [`IoBaseState`] value the plugin owns and exposes through [`IoBase::io_base`] and
//!   [`IoBase::io_base_mut`], built by [`IoBaseState::new`] (the protected
//!   `IO_BASE( const wxString& )`; the deleted default constructor has no counterpart);
//! - each virtual function is a provided trait method whose body is the header's default, so
//!   a plugin overrides exactly the methods its C++ class overrides. `GetLibraryDesc` is pure
//!   virtual and so a required method;
//! - `GetName` is not virtual in C++: implementors must not override [`IoBase::get_name`];
//! - the virtual destructor is the plugin's `Drop` (the base members need nothing);
//! - every method takes `&self` or `&mut self` and has no type parameter, so `dyn IoBase`
//!   (and later `dyn SchIo`/`dyn PcbIo` with `IoBase` as supertrait) is a plugin object. The
//!   `const` member functions take `&self`; `CancelLoad` and `ResumeLoad` take `&self` too,
//!   because `CancelLoad` is called from another thread while a load runs (a plugin that acts
//!   on it holds an atomic flag).
//!
//! Members whose bodies are out-of-line in `common/io/io_base.cpp` (unit
//! [`IO_BASE_CPP_UNIT`]) are provided methods returning [`IoError::Unported`] naming that unit:
//! `IO_FILE_DESC::FileFilter`, `CanReadLibrary`, `CreateLibrary`, `DeleteLibrary`,
//! `IsLibraryWritable`, `GetLibraryOptions`, `Report` and `AdvanceProgressPhase`. That unit
//! replaces those bodies when it ports; a plugin that overrides one (as most file plugins
//! override `CanReadLibrary` or `CreateLibrary`) does not reach the deferral.
//!
//! # Host objects
//!
//! `REPORTER`, `PROGRESS_REPORTER`, `wxWindow` and `DIALOG_SHIM` are UI or host-side objects a
//! portable crate cannot hold, and the plugin never owns the first three: `IO_BASE` stores
//! non-owning, possibly null pointers. They are therefore plain identity handles
//! ([`ReporterHandle`], [`ProgressReporterHandle`], [`WindowHandle`]) that the host assigns
//! and resolves; `None` is the null pointer. Copying, storing and comparing a handle is all
//! the header bodies do with those pointers, so nothing is lost. The later ports of `Report`
//! and `AdvanceProgressPhase` receive the host callee that resolves them. A configuration
//! dialog is created for the caller, who owns it, so
//! [`IoBase::create_configuration_dialog`] returns an owned `Box<dyn ConfigurationDialog>`.
//!
//! `std::string` is its bytes (`Vec<u8>`). `UTF8` (`libs/core/include/core/utf8.h`, unit
//! `libs.core.include.core.application.ui.p001`) is the accepted [`Utf8`] of
//! `kicad_core::utf8`; the library property maps `std::map<std::string, UTF8>` are
//! [`LibraryProperties`], whose byte-wise key `Ord` is `std::less<std::string>`.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use kicad_map_helpers::wx_string::WxString;

use crate::{IoError, IO_BASE_CPP_UNIT};

/// The bytes of a `std::string`.
pub type StdString = Vec<u8>;

/// `UTF8` (`libs/core/include/core/utf8.h`), ported by unit
/// `libs.core.include.core.application.ui.p001`.
pub use kicad_core::utf8::Utf8;

/// `std::map<std::string, UTF8>`, the plugin property map of `CreateLibrary`,
/// `DeleteLibrary` and `GetLibraryOptions`.
pub type LibraryProperties = BTreeMap<StdString, Utf8>;

/// `IO_FILE_DESC( const wxString&, const std::vector<std::string>&, ... )`.
pub const FILE_DESC_UPSTREAM: &str = "IO_BASE::IO_FILE_DESC::IO_FILE_DESC(const wxString&, \
     const std::vector<std::string>&, const std::vector<std::string>&, bool, bool, bool)";

/// The implicit copy constructor `IO_FILE_DESC( const IO_FILE_DESC& )`.
pub const FILE_DESC_COPY_UPSTREAM: &str =
    "IO_BASE::IO_FILE_DESC::IO_FILE_DESC(const IO_BASE::IO_FILE_DESC&)";

/// The protected constructor `IO_BASE( const wxString& )`.
pub const IO_BASE_UPSTREAM: &str = "IO_BASE::IO_BASE(const wxString&)";

/// `IO_FILE_DESC::FileFilter`, out-of-line in `io_base.cpp`.
pub const FILE_FILTER_UPSTREAM: &str = "IO_BASE::IO_FILE_DESC::FileFilter() const";
/// `IO_BASE::CanReadLibrary`, out-of-line in `io_base.cpp`.
pub const CAN_READ_LIBRARY_UPSTREAM: &str = "IO_BASE::CanReadLibrary(const wxString&) const";
/// `IO_BASE::CreateLibrary`, out-of-line in `io_base.cpp`.
pub const CREATE_LIBRARY_UPSTREAM: &str =
    "IO_BASE::CreateLibrary(const wxString&, const std::map<std::string, UTF8>*)";
/// `IO_BASE::DeleteLibrary`, out-of-line in `io_base.cpp`.
pub const DELETE_LIBRARY_UPSTREAM: &str =
    "IO_BASE::DeleteLibrary(const wxString&, const std::map<std::string, UTF8>*)";
/// `IO_BASE::IsLibraryWritable`, out-of-line in `io_base.cpp`.
pub const IS_LIBRARY_WRITABLE_UPSTREAM: &str = "IO_BASE::IsLibraryWritable(const wxString&)";
/// `IO_BASE::GetLibraryOptions`, out-of-line in `io_base.cpp`.
pub const GET_LIBRARY_OPTIONS_UPSTREAM: &str =
    "IO_BASE::GetLibraryOptions(std::map<std::string, UTF8>*) const";
/// `IO_BASE::Report`, out-of-line in `io_base.cpp`.
pub const REPORT_UPSTREAM: &str = "IO_BASE::Report(const wxString&, SEVERITY) const";
/// `IO_BASE::AdvanceProgressPhase`, out-of-line in `io_base.cpp`.
pub const ADVANCE_PROGRESS_PHASE_UPSTREAM: &str = "IO_BASE::AdvanceProgressPhase()";

/// The deferral of an out-of-line `io_base.cpp` body.
const fn io_base_cpp(upstream: &'static str) -> IoError {
    // UNPORTED(common.io.generated.ui.p001): the named io_base.cpp member.
    IoError::Unported {
        upstream,
        unit: IO_BASE_CPP_UNIT,
    }
}

/// `SEVERITY` (`include/widgets/report_severity.h`), co-ported from unit
/// [`crate::REPORT_SEVERITY_UNIT`] as the minimum `IO_BASE::Report`'s declaration needs.
///
/// An unscoped enumeration without a fixed underlying type whose largest enumerator is 0x80
/// holds exactly the values of an unsigned 8-bit bit-field (C++20 [dcl.enum]/8), so every
/// `u8` is a valid `SEVERITY`, including masks such as `RPT_SEVERITY_ERROR |
/// RPT_SEVERITY_WARNING` converted back with `static_cast`, and no other value is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Severity(pub u8);

impl Severity {
    /// `RPT_SEVERITY_UNDEFINED`.
    pub const UNDEFINED: Self = Self(0x01);
    /// `RPT_SEVERITY_INFO`.
    pub const INFO: Self = Self(0x02);
    /// `RPT_SEVERITY_EXCLUSION`.
    pub const EXCLUSION: Self = Self(0x04);
    /// `RPT_SEVERITY_ACTION`.
    pub const ACTION: Self = Self(0x08);
    /// `RPT_SEVERITY_WARNING`.
    pub const WARNING: Self = Self(0x10);
    /// `RPT_SEVERITY_ERROR`.
    pub const ERROR: Self = Self(0x20);
    /// `RPT_SEVERITY_IGNORE`.
    pub const IGNORE: Self = Self(0x40);
    /// `RPT_SEVERITY_DEBUG`.
    pub const DEBUG: Self = Self(0x80);
}

/// A non-owning `REPORTER*` the plugin stores: the identity of a host reporter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReporterHandle(pub u64);

/// A non-owning `PROGRESS_REPORTER*` the plugin stores: the identity of a host progress
/// reporter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProgressReporterHandle(pub u64);

/// A non-owning `wxWindow*` (a dialog's parent): the identity of a host window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowHandle(pub u64);

/// A configuration dialog (`DIALOG_SHIM`) a plugin creates for its caller, who owns it.
pub trait ConfigurationDialog {}

/// Copy a `std::vector<std::string>`, reporting a refused allocation.
fn copy_strings(strings: &[StdString], upstream: &'static str) -> Result<Vec<StdString>, IoError> {
    let alloc = IoError::Alloc { upstream };
    let mut copy = Vec::new();
    copy.try_reserve_exact(strings.len()).map_err(|_| alloc)?;
    for string in strings {
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(string.len()).map_err(|_| alloc)?;
        bytes.extend_from_slice(string);
        copy.push(bytes);
    }
    Ok(copy)
}

/// The trailing parameters of the `IO_FILE_DESC` constructor, which all have defaults:
/// `aExtsInFolder = {}`, `aIsFile = true`, `aCanRead = true`, `aCanWrite = true`
/// ([`FileDescOptions::DEFAULT`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileDescOptions<'a> {
    /// `aExtsInFolder`.
    pub extensions_in_dir: &'a [StdString],
    /// `aIsFile`.
    pub is_file: bool,
    /// `aCanRead`.
    pub can_read: bool,
    /// `aCanWrite`.
    pub can_write: bool,
}

impl FileDescOptions<'_> {
    /// The header's default arguments.
    pub const DEFAULT: FileDescOptions<'static> = FileDescOptions {
        extensions_in_dir: &[],
        is_file: true,
        can_read: true,
        can_write: true,
    };
}

impl Default for FileDescOptions<'_> {
    fn default() -> Self {
        FileDescOptions::DEFAULT
    }
}

/// `IO_BASE::IO_FILE_DESC`: the file type a plugin reads or writes.
#[derive(Debug, PartialEq, Eq)]
pub struct IoFileDesc {
    /// `m_Description`: the description shown in the file picker dialog.
    pub description: WxString,
    /// `m_FileExtensions`: the filter used for file pickers if `is_file` is true.
    pub file_extensions: Vec<StdString>,
    /// `m_ExtensionsInDir`: for folders, the extensions of the files inside.
    pub extensions_in_dir: Vec<StdString>,
    /// `m_IsFile`: whether the library is a file (or a folder).
    pub is_file: bool,
    /// `m_CanRead`: whether the IO can read this file type.
    pub can_read: bool,
    /// `m_CanWrite`: whether the IO can write this file type.
    pub can_write: bool,
}

impl IoFileDesc {
    /// `IO_FILE_DESC( aDescription, aFileExtensions )`: the trailing parameters take their
    /// defaults ([`FileDescOptions::DEFAULT`]).
    pub fn new(description: &WxString, file_extensions: &[StdString]) -> Result<Self, IoError> {
        Self::with_options(description, file_extensions, FileDescOptions::DEFAULT)
    }

    /// `IO_FILE_DESC( aDescription, aFileExtensions, aExtsInFolder, aIsFile, aCanRead,
    /// aCanWrite )`: copies of the description and both extension lists, and the three flags.
    pub fn with_options(
        description: &WxString,
        file_extensions: &[StdString],
        options: FileDescOptions<'_>,
    ) -> Result<Self, IoError> {
        let alloc = IoError::Alloc {
            upstream: FILE_DESC_UPSTREAM,
        };
        Ok(Self {
            description: description.try_clone().map_err(|_| alloc)?,
            file_extensions: copy_strings(file_extensions, FILE_DESC_UPSTREAM)?,
            extensions_in_dir: copy_strings(options.extensions_in_dir, FILE_DESC_UPSTREAM)?,
            is_file: options.is_file,
            can_read: options.can_read,
            can_write: options.can_write,
        })
    }

    /// `IO_FILE_DESC()`, which delegates to `IO_FILE_DESC( wxEmptyString, {} )`: an empty
    /// description and extension lists, and the default flags (all true). Nothing is
    /// allocated.
    pub const fn empty() -> Self {
        Self {
            description: WxString::new(),
            file_extensions: Vec::new(),
            extensions_in_dir: Vec::new(),
            is_file: FileDescOptions::DEFAULT.is_file,
            can_read: FileDescOptions::DEFAULT.can_read,
            can_write: FileDescOptions::DEFAULT.can_write,
        }
    }

    /// `operator bool() const { return !m_Description.empty(); }`: whether the description
    /// has any unit. The extensions and flags do not count.
    pub fn as_bool(&self) -> bool {
        !self.description.is_empty()
    }

    /// The implicit copy constructor, with a refused allocation reported.
    pub fn try_clone(&self) -> Result<Self, IoError> {
        let alloc = IoError::Alloc {
            upstream: FILE_DESC_COPY_UPSTREAM,
        };
        Ok(Self {
            description: self.description.try_clone().map_err(|_| alloc)?,
            file_extensions: copy_strings(&self.file_extensions, FILE_DESC_COPY_UPSTREAM)?,
            extensions_in_dir: copy_strings(&self.extensions_in_dir, FILE_DESC_COPY_UPSTREAM)?,
            is_file: self.is_file,
            can_read: self.can_read,
            can_write: self.can_write,
        })
    }

    /// `FileFilter() const`: the translated description and the wildcards for file dialogs.
    /// Out-of-line in `io_base.cpp` (unit [`IO_BASE_CPP_UNIT`]).
    pub fn file_filter(&self) -> Result<WxString, IoError> {
        Err(io_base_cpp(FILE_FILTER_UPSTREAM))
    }
}

impl Default for IoFileDesc {
    /// `IO_FILE_DESC()` ([`IoFileDesc::empty`]).
    fn default() -> Self {
        Self::empty()
    }
}

/// The protected members of `IO_BASE`, which every plugin carries.
#[derive(Debug, PartialEq, Eq)]
pub struct IoBaseState {
    /// `m_name`: the name of the IO loader.
    pub name: WxString,
    /// `m_reporter`: the reporter to log errors and warnings to; `None` is `nullptr`.
    pub reporter: Option<ReporterHandle>,
    /// `m_progressReporter`: the progress reporter of the operation; `None` is `nullptr`.
    pub progress_reporter: Option<ProgressReporterHandle>,
}

impl IoBaseState {
    /// The protected `IO_BASE( const wxString& aName )`: a copy of the user-visible name, and
    /// no reporter or progress reporter.
    pub fn new(name: &WxString) -> Result<Self, IoError> {
        Ok(Self {
            name: name.try_clone().map_err(|_| IoError::Alloc {
                upstream: IO_BASE_UPSTREAM,
            })?,
            reporter: None,
            progress_reporter: None,
        })
    }
}

/// `IO_BASE`. Implementors are the file plugins; see the module documentation for the shape.
pub trait IoBase {
    /// The plugin's base members.
    fn io_base(&self) -> &IoBaseState;

    /// The plugin's base members, mutably.
    fn io_base_mut(&mut self) -> &mut IoBaseState;

    /// `const wxString& GetName() const { return m_name; }`: the brief hard-coded name of this
    /// IO interface. Not virtual in C++: implementors must not override it.
    fn get_name(&self) -> &WxString {
        &self.io_base().name
    }

    /// `virtual bool IsPCB_IO() const { return false; }` (a work-around for the lack of
    /// `dynamic_cast` across compile units on Mac).
    fn is_pcb_io(&self) -> bool {
        false
    }

    /// `virtual void SetReporter( REPORTER* aReporter ) { m_reporter = aReporter; }`.
    fn set_reporter(&mut self, reporter: Option<ReporterHandle>) {
        self.io_base_mut().reporter = reporter;
    }

    /// `virtual void SetProgressReporter( PROGRESS_REPORTER* aReporter )
    /// { m_progressReporter = aReporter; }`.
    fn set_progress_reporter(&mut self, reporter: Option<ProgressReporterHandle>) {
        self.io_base_mut().progress_reporter = reporter;
    }

    /// `virtual const IO_FILE_DESC GetLibraryDesc() const = 0`: the descriptor of the library
    /// container this plugin operates on. An `Err` is a refused allocation.
    fn get_library_desc(&self) -> Result<IoFileDesc, IoError>;

    /// `virtual const IO_FILE_DESC GetLibraryFileDesc() const { return GetLibraryDesc(); }`:
    /// the descriptor of the individual library elements, by default the container's,
    /// through the implementor's (possibly overridden) [`IoBase::get_library_desc`].
    fn get_library_file_desc(&self) -> Result<IoFileDesc, IoError> {
        self.get_library_desc()
    }

    /// `virtual bool CanReadLibrary( const wxString& aFileName ) const`: out-of-line in
    /// `io_base.cpp` (unit [`IO_BASE_CPP_UNIT`]).
    fn can_read_library(&self, file_name: &WxString) -> Result<bool, IoError> {
        let _ = file_name;
        Err(io_base_cpp(CAN_READ_LIBRARY_UPSTREAM))
    }

    /// `virtual void CreateLibrary( const wxString& aLibraryPath,
    /// const std::map<std::string, UTF8>* aProperties = nullptr )`: out-of-line in
    /// `io_base.cpp` (unit [`IO_BASE_CPP_UNIT`]). `None` is the default null map.
    fn create_library(
        &mut self,
        library_path: &WxString,
        properties: Option<&LibraryProperties>,
    ) -> Result<(), IoError> {
        let _ = (library_path, properties);
        Err(io_base_cpp(CREATE_LIBRARY_UPSTREAM))
    }

    /// `virtual bool DeleteLibrary( const wxString& aLibraryPath,
    /// const std::map<std::string, UTF8>* aProperties = nullptr )`: out-of-line in
    /// `io_base.cpp` (unit [`IO_BASE_CPP_UNIT`]). `None` is the default null map.
    fn delete_library(
        &mut self,
        library_path: &WxString,
        properties: Option<&LibraryProperties>,
    ) -> Result<bool, IoError> {
        let _ = (library_path, properties);
        Err(io_base_cpp(DELETE_LIBRARY_UPSTREAM))
    }

    /// `virtual void CancelLoad() {}`: asks a library load running on this plugin to end
    /// early. Plugins with no wait worth cutting short keep this default.
    fn cancel_load(&self) {}

    /// `virtual void ResumeLoad() noexcept {}`: clears what [`IoBase::cancel_load`] left
    /// behind, after the cancelled loads have ended.
    fn resume_load(&self) {}

    /// `virtual bool UsesOtherLibraries() const { return false; }`: whether the plugin builds
    /// its content from other libraries, so it goes stale when they reload.
    fn uses_other_libraries(&self) -> bool {
        false
    }

    /// `virtual void LeakCacheAtExit() {}`: have the destructor leave the library cache
    /// unfreed, as the process exits.
    fn leak_cache_at_exit(&mut self) {}

    /// `virtual void StopBackgroundRefresh() {}`: stop and join any thread that reads other
    /// libraries through the library adapter, before the plugin is retired.
    fn stop_background_refresh(&mut self) {}

    /// `virtual bool IsLibraryWritable( const wxString& aLibraryPath )`: out-of-line in
    /// `io_base.cpp` (unit [`IO_BASE_CPP_UNIT`]).
    fn is_library_writable(&mut self, library_path: &WxString) -> Result<bool, IoError> {
        let _ = library_path;
        Err(io_base_cpp(IS_LIBRARY_WRITABLE_UPSTREAM))
    }

    /// `virtual void GetLibraryOptions( std::map<std::string, UTF8>* aListToAppendTo ) const`:
    /// out-of-line in `io_base.cpp` (unit [`IO_BASE_CPP_UNIT`]). `None` is a null map.
    fn get_library_options(
        &self,
        list_to_append_to: Option<&mut LibraryProperties>,
    ) -> Result<(), IoError> {
        let _ = list_to_append_to;
        Err(io_base_cpp(GET_LIBRARY_OPTIONS_UPSTREAM))
    }

    /// `virtual bool SupportsConfigurationDialog() const { return false; }`.
    fn supports_configuration_dialog(&self) -> bool {
        false
    }

    /// `virtual DIALOG_SHIM* CreateConfigurationDialog( wxWindow* aParent,
    /// const wxString& aLibraryPath ) { return nullptr; }`: a new dialog configuring this
    /// plugin, owned by the caller, or `None` (`nullptr`) when the plugin has none.
    fn create_configuration_dialog(
        &mut self,
        parent: Option<WindowHandle>,
        library_path: &WxString,
    ) -> Option<Box<dyn ConfigurationDialog>> {
        let _ = (parent, library_path);
        None
    }

    /// `virtual void Report( const wxString& aText, SEVERITY aSeverity ) const`: out-of-line
    /// in `io_base.cpp` (unit [`IO_BASE_CPP_UNIT`]).
    fn report(&self, text: &WxString, severity: Severity) -> Result<(), IoError> {
        let _ = (text, severity);
        Err(io_base_cpp(REPORT_UPSTREAM))
    }

    /// `Report( aText )`: the declaration's default argument `aSeverity =
    /// RPT_SEVERITY_UNDEFINED`, passed to the implementor's (possibly overridden)
    /// [`IoBase::report`] as a C++ call through `IO_BASE` does. Not virtual: implementors
    /// must not override it.
    fn report_default_severity(&self, text: &WxString) -> Result<(), IoError> {
        self.report(text, Severity::UNDEFINED)
    }

    /// `virtual void AdvanceProgressPhase()`: out-of-line in `io_base.cpp` (unit
    /// [`IO_BASE_CPP_UNIT`]).
    fn advance_progress_phase(&mut self) -> Result<(), IoError> {
        Err(io_base_cpp(ADVANCE_PROGRESS_PHASE_UPSTREAM))
    }
}

#[cfg(test)]
#[path = "io_base_tests.rs"]
mod tests;
