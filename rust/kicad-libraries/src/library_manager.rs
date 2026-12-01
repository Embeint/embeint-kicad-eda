// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/libraries/library_manager.h`: the library manager (`LIBRARY_MANAGER`), which owns
//! the global, project and nested library tables, and the interface of the per-editor adapters
//! (`LIBRARY_MANAGER_ADAPTER`) that load each table type's libraries through IO plugins, with the
//! library load status and cache entry types.
//!
//! # Shape
//!
//! - `LOAD_STATUS` is a scoped enumeration, so its underlying type is `int` and every `int` is a
//!   value of it (C++20 [dcl.enum]/5 and /8): [`LoadStatus`] is a newtype over `i32` with the
//!   enumerators as associated constants, like the table enumerations of
//!   [`crate::library_table`].
//! - `LIB_STATUS`, `LIB_SOURCE` and `LIB_DATA` are [`LibStatus`], [`LibSource`] and [`LibData`]
//!   with public fields, as the C++ structs have. Their implicitly defined special members are
//!   explicit: the default constructors are `new`/`Default`, the copy constructors (where not
//!   deleted) `try_clone`, and the move constructor and move assignment of `LIB_DATA` (its copy
//!   is deleted by the `std::unique_ptr` member) [`LibData::move_construct`] and
//!   [`LibData::move_assign`]. A moved-from object keeps the state the pinned libstdc++ leaves:
//!   moved-from `wxString` (a `std::wstring`) and `std::vector` members are empty, a moved-from
//!   `std::unique_ptr` is null, an engaged `std::optional` stays engaged holding the moved-from
//!   value, and pointers, enumerations and numbers keep their value.
//! - `LIB_SOURCE::operator==( const LIB_SOURCE& ) const = default` compares the members in
//!   declaration order (`uri`, `type`, `options`, `disabled`): the derived `PartialEq` of
//!   [`LibSource`], which compares `wxString`s unit by unit as `wxString::operator==` does.
//! - Raw pointers the header only stores, compares with null or passes on are host identity
//!   handles: `const LIBRARY_TABLE_ROW*` is [`LibraryRowHandle`] (the manager that owns the
//!   tables resolves it), `const LIBRARY_MANAGER_ADAPTER*` is [`LibraryManagerAdapterHandle`],
//!   `LIBRARY_MANAGER&` held by an adapter is [`LibraryManagerHandle`], `const PROJECT*` is
//!   [`ProjectHandle`] and `wxWindow*` is [`WindowHandle`]; `None` is the null pointer. A
//!   `LIB_DATA*` argument is `Option<&mut LibData>`.
//! - `LIBRARY_MANAGER_ADAPTER` is the object-safe [`LibraryManagerAdapter`] trait, like
//!   `IO_BASE` in `kicad_io`: the protected members are one [`LibraryManagerAdapterState`] the
//!   adapter owns, the pure virtual functions are required methods, the inline virtual
//!   functions (`CheckLibrary`, `SupportsConfigurationDialog`, `ShowConfigurationDialog`) are
//!   provided methods with the header's bodies, and the out-of-line members are provided methods
//!   returning [`LibraryTableError::Unported`] naming their unit. Implementors must not override
//!   a provided method whose C++ member is not virtual.
//! - `LIBRARY_MANAGER` is [`LibraryManager`]. Its private members are `pub(crate)` fields for
//!   the ports of `library_manager.cpp`; its inline members (`IsProjectScoped`,
//!   `LockGlobalTables`, `GlobalTablesGeneration`) are implemented, every other member defers.
//!
//! # Threads, locks and futures
//!
//! The crate is portable and runs no threads. The `std::mutex`, `std::shared_mutex` and
//! `std::recursive_mutex` members that only serialise threads have no state an inline body can
//! observe and are not represented; the atomics are plain values. The one lock an inline body
//! exposes, `m_globalTablesMutex` through `LockGlobalTables()`, is modelled for the calling
//! thread: [`LibraryManager::lock_global_tables`] returns a guard that owns one level of the
//! recursive mutex, exactly as `std::unique_lock` does when the lock is taken on the thread that
//! may already hold it. Contention with another thread is not modelled (there is none), and no
//! timing-dependent behaviour is claimed. `std::future<void>` work items are host tasks
//! ([`HostTaskHandle`]).
//!
//! # Deferrals
//!
//! `common/libraries/library_manager.cpp` is split between two units: lines 1-2040 belong to
//! [`LIBRARY_MANAGER_CPP_UNIT`] (`common.libraries.application.ui.p002`) and lines 2041-2744 to
//! [`LIBRARY_TABLE_CPP_UNIT`] (`common.libraries.application.ui.p003`). Every member defined
//! there returns [`LibraryTableError::Unported`] naming the unit of its definition's line. The
//! private members that no inline body or derived adapter calls (`LIBRARY_MANAGER::loadTables`,
//! `loadNestedTables`, `loadGlobalTables`, `maintainPcmLibraries`, `applyLibOverrides`,
//! `tableFileName`, `createEmptyTable`, `listRows`, `tableShape`;
//! `LIBRARY_MANAGER_ADAPTER::handles`, `asyncLoadLocked`, `loadQueuedRow`, `queuedRowEntry`,
//! `scopeMutex`) have no counterpart yet; they belong to the same units. The pure virtual
//! functions are implemented by the per-editor adapters: the symbol adapter
//! (`eeschema.libraries.application.ui.p001`), the footprint adapter
//! (`pcbnew.application.ui.p023`) and the design block adapter (`common.application.ui.p005`).

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use core::cell::Cell;
use core::convert::Infallible;

use kicad_io::io_base::{IoBase, ProgressReporterHandle, WindowHandle};
use kicad_map_helpers::wx_string::WxString;

use crate::library_table::{
    LibraryError, LibraryResult, LibraryTable, LibraryTableRow, LibraryTableScope,
    LibraryTableType, ProjectHandle,
};
use crate::{LibraryTableError, LIBRARY_MANAGER_CPP_UNIT, LIBRARY_TABLE_CPP_UNIT};

/// `wxID_CANCEL` of the pinned wxWidgets 3.2 (`wx/defs.h`: `wxID_LOWEST = 4999`, `wxID_OK =
/// 5100`, then `wxID_CANCEL`).
pub const WX_ID_CANCEL: i32 = 5101;

/// The implicit copy constructor of `LIB_STATUS`.
pub const LIB_STATUS_COPY_UPSTREAM: &str = "LIB_STATUS::LIB_STATUS(const LIB_STATUS&)";
/// The implicit copy constructor of `LIB_SOURCE`.
pub const LIB_SOURCE_COPY_UPSTREAM: &str = "LIB_SOURCE::LIB_SOURCE(const LIB_SOURCE&)";
/// The implicit copy constructor of `std::vector<wxString>` in `LIB_DATA` (used by
/// [`LibData::try_clone_fields`]).
pub const LIB_DATA_FIELDS_COPY_UPSTREAM: &str =
    "std::vector<wxString>::vector(const std::vector<wxString>&)";
/// `std::unique_lock<std::recursive_mutex>` taking the lock in `LockGlobalTables()`.
pub const LOCK_GLOBAL_TABLES_UPSTREAM: &str = "LIBRARY_MANAGER::LockGlobalTables() const";

/// The deferral of a `library_manager.cpp` member defined on lines 1-2040.
const fn p002(upstream: &'static str) -> LibraryTableError {
    // UNPORTED(common.libraries.application.ui.p002): the named library_manager.cpp member.
    LibraryTableError::Unported {
        upstream,
        unit: LIBRARY_MANAGER_CPP_UNIT,
    }
}

/// The deferral of a `library_manager.cpp` member defined on lines 2041-2744.
const fn p003(upstream: &'static str) -> LibraryTableError {
    // UNPORTED(common.libraries.application.ui.p003): the named library_manager.cpp member.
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

/// `enum class LOAD_STATUS` (underlying type `int`): the status of a library load managed by a
/// library adapter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LoadStatus(pub i32);

impl LoadStatus {
    /// `LOAD_STATUS::INVALID`.
    pub const INVALID: Self = Self(0);
    /// `LOAD_STATUS::LOADING`.
    pub const LOADING: Self = Self(1);
    /// `LOAD_STATUS::LOADED`.
    pub const LOADED: Self = Self(2);
    /// `LOAD_STATUS::LOAD_ERROR`.
    pub const LOAD_ERROR: Self = Self(3);
}

/// `struct LIB_STATUS`: the overall status of a loaded or loading library.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LibStatus {
    /// `load_status = LOAD_STATUS::INVALID`.
    pub load_status: LoadStatus,
    /// `error = std::nullopt`.
    pub error: Option<LibraryError>,
}

impl LibStatus {
    /// The implicit default constructor: `INVALID`, no error.
    pub const fn new() -> Self {
        Self {
            load_status: LoadStatus::INVALID,
            error: None,
        }
    }

    /// The implicit copy constructor, with a refused allocation reported.
    pub fn try_clone(&self) -> Result<Self, LibraryTableError> {
        let error = match &self.error {
            Some(error) => Some(LibraryError {
                message: copy(&error.message, LIB_STATUS_COPY_UPSTREAM)?,
                details: copy(&error.details, LIB_STATUS_COPY_UPSTREAM)?,
            }),
            None => None,
        };
        Ok(Self {
            load_status: self.load_status,
            error,
        })
    }

    /// The implicit move constructor: the status, and the error moved. An engaged source stays
    /// engaged with empty (moved-from) texts.
    pub fn move_construct(source: &mut Self) -> Self {
        Self {
            load_status: source.load_status,
            error: move_error(&mut source.error),
        }
    }
}

/// The `std::optional<LIBRARY_ERROR>` move constructor: the value moved out, the source left
/// engaged holding empty texts.
fn move_error(source: &mut Option<LibraryError>) -> Option<LibraryError> {
    source.as_mut().map(|error| LibraryError {
        message: core::mem::take(&mut error.message),
        details: core::mem::take(&mut error.details),
    })
}

/// `struct LIB_SOURCE`: the table row fields a library's plugin was created from.
///
/// The derived `PartialEq` is `bool operator==( const LIB_SOURCE& aOther ) const = default`
/// (and the rewritten `operator!=`): the members compared in declaration order.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LibSource {
    /// `uri`.
    pub uri: WxString,
    /// `type`.
    pub type_: WxString,
    /// `options`.
    pub options: WxString,
    /// `disabled = false`.
    pub disabled: bool,
}

impl LibSource {
    /// The implicit default constructor: empty texts, not disabled.
    pub const fn new() -> Self {
        Self {
            uri: WxString::new(),
            type_: WxString::new(),
            options: WxString::new(),
            disabled: false,
        }
    }

    /// The implicit copy constructor, with a refused allocation reported.
    pub fn try_clone(&self) -> Result<Self, LibraryTableError> {
        Ok(Self {
            uri: copy(&self.uri, LIB_SOURCE_COPY_UPSTREAM)?,
            type_: copy(&self.type_, LIB_SOURCE_COPY_UPSTREAM)?,
            options: copy(&self.options, LIB_SOURCE_COPY_UPSTREAM)?,
            disabled: self.disabled,
        })
    }

    /// The implicit move constructor: the texts moved (the source's become empty), the flag
    /// copied.
    pub fn move_construct(source: &mut Self) -> Self {
        Self {
            uri: core::mem::take(&mut source.uri),
            type_: core::mem::take(&mut source.type_),
            options: core::mem::take(&mut source.options),
            disabled: source.disabled,
        }
    }
}

/// A `const LIBRARY_TABLE_ROW*` held by a cache entry or row index: the identity of a row of a
/// table the [`LibraryManager`] owns, which resolves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LibraryRowHandle(pub u64);

/// A `const LIBRARY_MANAGER_ADAPTER*`: the identity of an adapter (`LIB_DATA::global_owner`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LibraryManagerAdapterHandle(pub u64);

/// The `LIBRARY_MANAGER&` an adapter is constructed with: the identity of that manager.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LibraryManagerHandle(pub u64);

/// A `std::future<void>` of a library load task the host runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HostTaskHandle(pub u64);

/// `struct LIB_DATA`: storage for an actual loaded library, including the library content the
/// plugin owns.
pub struct LibData {
    /// `std::unique_ptr<IO_BASE> plugin`. Never destroyed while holding the map's mutex; a
    /// plugin's worker thread may be blocked on it.
    pub plugin: Option<Box<dyn IoBase>>,
    /// `const LIBRARY_TABLE_ROW* row = nullptr`.
    pub row: Option<LibraryRowHandle>,
    /// `status`.
    pub status: LibStatus,
    /// `const LIBRARY_MANAGER_ADAPTER* global_owner = nullptr`: for an entry in the
    /// process-wide `globalLibs()` cache, the adapter that loaded it and so owns the lifetime of
    /// `row`. Its destructor evicts the entry; identity is by adapter, not by the reusable row.
    pub global_owner: Option<LibraryManagerAdapterHandle>,
    /// `uri`: the row's URI as expanded for the content this entry last loaded, against the
    /// project of that time.
    pub uri: WxString,
    /// `loaded_from`: copied when the plugin is created, since a table edit can assign over the
    /// row in place.
    pub loaded_from: LibSource,
    /// `size_t file_stamp = 0`: the size and exact modification time of the library's files when
    /// the plugin was created. `size_t` of the pinned 64-bit build.
    pub file_stamp: u64,
    /// `int modify_hash = -1`.
    pub modify_hash: i32,
    /// `std::vector<wxString> available_fields_cache`.
    pub available_fields_cache: Vec<WxString>,
}

impl core::fmt::Debug for LibData {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("LibData")
            .field("plugin", &self.plugin.as_ref().map(|p| p.get_name()))
            .field("row", &self.row)
            .field("status", &self.status)
            .field("global_owner", &self.global_owner)
            .field("uri", &self.uri)
            .field("loaded_from", &self.loaded_from)
            .field("file_stamp", &self.file_stamp)
            .field("modify_hash", &self.modify_hash)
            .field("available_fields_cache", &self.available_fields_cache)
            .finish()
    }
}

impl Default for LibData {
    /// `LIB_DATA{}` ([`LibData::new`]).
    fn default() -> Self {
        Self::new()
    }
}

impl LibData {
    /// The implicit default constructor (`LIB_DATA{}`): no plugin, no row, an `INVALID` status
    /// without error, no owner, empty URI, a default source, stamp 0, modify hash -1 and no
    /// cached fields. Nothing is allocated.
    pub const fn new() -> Self {
        Self {
            plugin: None,
            row: None,
            status: LibStatus::new(),
            global_owner: None,
            uri: WxString::new(),
            loaded_from: LibSource::new(),
            file_stamp: 0,
            modify_hash: -1,
            available_fields_cache: Vec::new(),
        }
    }

    /// The implicit move constructor, members in declaration order: the plugin taken (the
    /// source's becomes null), the row and owner pointers, status code, stamp and hash copied,
    /// the texts, the source fields and the field cache moved (the source's become empty), and
    /// an engaged error moved (the source's stays engaged with empty texts).
    pub fn move_construct(source: &mut Self) -> Self {
        Self {
            plugin: source.plugin.take(),
            row: source.row,
            status: LibStatus::move_construct(&mut source.status),
            global_owner: source.global_owner,
            uri: core::mem::take(&mut source.uri),
            loaded_from: LibSource::move_construct(&mut source.loaded_from),
            file_stamp: source.file_stamp,
            modify_hash: source.modify_hash,
            available_fields_cache: core::mem::take(&mut source.available_fields_cache),
        }
    }

    /// The implicit move assignment `*this = std::move( aSource )`, members in declaration
    /// order. `plugin`'s `unique_ptr` move assignment destroys this entry's previous plugin
    /// before any later member is assigned. The source is left as [`LibData::move_construct`]
    /// leaves it, except that a disengaged source error disengages this entry's error.
    ///
    /// The plugin's destructor may run arbitrary code; the assignment is otherwise
    /// non-throwing, as each member's move assignment is.
    pub fn move_assign(&mut self, source: &mut Self) {
        // std::unique_ptr::operator=( unique_ptr&& ): reset( source.release() ), so the old
        // plugin dies here.
        let incoming = source.plugin.take();
        drop(core::mem::replace(&mut self.plugin, incoming));
        self.row = source.row;
        self.status.load_status = source.status.load_status;
        // std::optional<LIBRARY_ERROR>::operator=( optional&& ): a disengaged source resets the
        // target; an engaged one move-assigns (or move-constructs) the value and stays engaged.
        self.status.error = move_error(&mut source.status.error);
        self.global_owner = source.global_owner;
        self.uri = core::mem::take(&mut source.uri);
        self.loaded_from.uri = core::mem::take(&mut source.loaded_from.uri);
        self.loaded_from.type_ = core::mem::take(&mut source.loaded_from.type_);
        self.loaded_from.options = core::mem::take(&mut source.loaded_from.options);
        self.loaded_from.disabled = source.loaded_from.disabled;
        self.file_stamp = source.file_stamp;
        self.modify_hash = source.modify_hash;
        self.available_fields_cache = core::mem::take(&mut source.available_fields_cache);
    }

    /// A copy of the field cache (`std::vector<wxString>` copy), with a refused allocation
    /// reported. `LIB_DATA` itself is not copyable.
    pub fn try_clone_fields(&self) -> Result<Vec<WxString>, LibraryTableError> {
        let alloc = LibraryTableError::Alloc {
            upstream: LIB_DATA_FIELDS_COPY_UPSTREAM,
        };
        let mut fields = Vec::new();
        fields
            .try_reserve_exact(self.available_fields_cache.len())
            .map_err(|_| alloc)?;
        for field in &self.available_fields_cache {
            fields.push(copy(field, LIB_DATA_FIELDS_COPY_UPSTREAM)?);
        }
        Ok(fields)
    }
}

/// `using GLOBAL_ENTRY = std::map<wxString, LIB_DATA>::node_type`: an entry extracted from a
/// cache map, key and value.
pub type GlobalEntry = (WxString, LibData);

/// The `const std::function<bool( const wxString& aNickname, const LIB_DATA& aLib )>&` that
/// selects the libraries `stopRefreshThreads` retires.
pub type RetiringPredicate<'a> = &'a dyn Fn(&WxString, &LibData) -> bool;

/// `using LOADING_KEY = std::pair<wxString, LIBRARY_TABLE_SCOPE>`.
pub type LoadingKey = (WxString, LibraryTableScope);

/// `struct LIBRARY_MANAGER_ADAPTER::LOAD_WORK` (private): a library queued by `AsyncLoad()`,
/// with its URI resolved on the calling thread.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LoadWork {
    /// `nickname`.
    pub(crate) nickname: WxString,
    /// `scope`.
    pub(crate) scope: LibraryTableScope,
    /// `uri`.
    pub(crate) uri: WxString,
}

/// The protected and private data members of `LIBRARY_MANAGER_ADAPTER`, which every adapter
/// carries. The mutexes (`m_librariesMutex`, `m_loadingMutex`, `m_loadMutex`) serialise threads
/// only and are not represented; the atomics are plain values.
#[derive(Debug)]
pub struct LibraryManagerAdapterState {
    /// `LIBRARY_MANAGER& m_manager`.
    pub manager: LibraryManagerHandle,
    /// `std::map<wxString, LIB_DATA> m_libraries`: the actual library content, held in an
    /// associated IO plugin.
    pub libraries: BTreeMap<WxString, LibData>,
    /// `std::vector<GLOBAL_ENTRY> m_heldGlobalLibs`: loaded global libraries held between
    /// `GlobalTablesChanged()` and `GlobalTablesReloaded()`.
    pub held_global_libs: Vec<GlobalEntry>,
    /// `std::set<LOADING_KEY> m_loading`: libraries an async worker is enumerating, so a cancel
    /// reaches exactly those plugins.
    pub loading: BTreeSet<LoadingKey>,
    /// `std::atomic_bool m_abort`. Its constructor leaves it uninitialised in C++17 and
    /// value-initialises it (false) since C++20, the pinned language level.
    pub abort: bool,
    /// `std::atomic_bool m_cancelling{ false }`: set with `m_abort` by an abort that cancels.
    pub cancelling: bool,
    /// `std::atomic<unsigned> m_abortGeneration{ 0 }`: counts cancelling aborts.
    pub abort_generation: u32,
    /// `std::vector<std::future<void>> m_futures`.
    pub futures: Vec<HostTaskHandle>,
    /// `bool m_rearmPending = false`: a cancelling abort cut a worker short.
    pub rearm_pending: bool,
    /// `std::atomic<size_t> m_loadCount{ 0 }`.
    pub load_count: u64,
    /// `std::atomic<size_t> m_loadTotal{ 0 }`.
    pub load_total: u64,
}

/// `~LIBRARY_MANAGER_ADAPTER()`: its body (`library_manager.cpp`, unit
/// [`LIBRARY_MANAGER_CPP_UNIT`]) is empty, after which C++ destroys the members in reverse
/// declaration order. A Rust destructor cannot be deferred, so this co-ports that order: the
/// futures, then `m_loading`, then `m_heldGlobalLibs` and only then `m_libraries`, so a plugin
/// held for a global table is destroyed before the project cache's plugins (Rust's own field
/// order would destroy them the other way round). The remaining members have no observable
/// destruction.
impl Drop for LibraryManagerAdapterState {
    fn drop(&mut self) {
        drop(core::mem::take(&mut self.futures));
        drop(core::mem::take(&mut self.loading));
        drop(core::mem::take(&mut self.held_global_libs));
        drop(core::mem::take(&mut self.libraries));
    }
}

impl LibraryManagerAdapterState {
    /// `LIBRARY_MANAGER_ADAPTER( LIBRARY_MANAGER& aManager )`: out-of-line in
    /// `library_manager.cpp` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn new(manager: LibraryManagerHandle) -> Result<Self, LibraryTableError> {
        let _ = manager;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::LIBRARY_MANAGER_ADAPTER(LIBRARY_MANAGER&)",
        ))
    }

    /// A fixture standing in for the deferred constructor: the state its mem-initializer
    /// (`m_manager( aManager )`) and the members' default initializers produce. It is not a
    /// constructor port, and exists only for the comparison harness.
    #[cfg(feature = "fixture")]
    pub fn fixture(manager: LibraryManagerHandle) -> Self {
        Self {
            manager,
            libraries: BTreeMap::new(),
            held_global_libs: Vec::new(),
            loading: BTreeSet::new(),
            abort: false,
            cancelling: false,
            abort_generation: 0,
            futures: Vec::new(),
            rearm_pending: false,
            load_count: 0,
            load_total: 0,
        }
    }
}

/// `class LIBRARY_MANAGER_ADAPTER`: the interface of the type-specific adapters that load IO
/// plugins for one library table type and return its concrete content (symbols, footprints,
/// design blocks). See the module documentation for the shape.
pub trait LibraryManagerAdapter {
    /// The adapter's base members.
    fn adapter(&self) -> &LibraryManagerAdapterState;

    /// The adapter's base members, mutably.
    fn adapter_mut(&mut self) -> &mut LibraryManagerAdapterState;

    /// `virtual LIBRARY_TABLE_TYPE Type() const = 0`: the type of library table this adapter
    /// works with.
    fn type_(&self) -> LibraryTableType;

    /// `virtual std::optional<LIB_STATUS> LoadOne( LIB_DATA* aLib ) = 0`.
    fn load_one(
        &mut self,
        lib: Option<&mut LibData>,
    ) -> Result<Option<LibStatus>, LibraryTableError>;

    /// `virtual std::optional<LIB_STATUS> CheckLibrary( LIB_DATA* aLib )
    /// { return LoadOne( aLib ); }`: validates that a library is loadable, by default by
    /// loading it through the implementor's [`LibraryManagerAdapter::load_one`] with the same
    /// pointer, returning its result.
    fn check_library(
        &mut self,
        lib: Option<&mut LibData>,
    ) -> Result<Option<LibStatus>, LibraryTableError> {
        self.load_one(lib)
    }

    /// `virtual bool SupportsConfigurationDialog( const LIBRARY_TABLE_ROW& aRow ) const
    /// { return false; }`. Configuration works from the row itself, so libraries that failed to
    /// load or are not yet committed to a table can still be configured.
    fn supports_configuration_dialog(&self, row: &LibraryTableRow) -> bool {
        let _ = row;
        false
    }

    /// `virtual int ShowConfigurationDialog( const LIBRARY_TABLE_ROW& aRow,
    /// LIBRARY_TABLE_SCOPE aScope, wxWindow* aParent ) { return wxID_CANCEL; }`: shows the
    /// plugin's configuration dialog for a row; on OK the committed library with the same
    /// nickname, type and URI in `aScope` is reloaded. The default shows nothing and returns
    /// [`WX_ID_CANCEL`].
    fn show_configuration_dialog(
        &mut self,
        row: &LibraryTableRow,
        scope: LibraryTableScope,
        parent: Option<WindowHandle>,
    ) -> i32 {
        let _ = (row, scope, parent);
        WX_ID_CANCEL
    }

    /// `virtual std::map<wxString, LIB_DATA>& globalLibs() = 0` (and its `const` overload): the
    /// process-wide cache of global libraries of this adapter's type, which the host keeps.
    fn global_libs(&self) -> &BTreeMap<WxString, LibData>;

    /// The non-`const` `globalLibs()`.
    fn global_libs_mut(&mut self) -> &mut BTreeMap<WxString, LibData>;

    /// `virtual void enumerateLibrary( LIB_DATA* aLib, const wxString& aUri ) = 0`:
    /// library-specific enumeration, with the URI resolved on the main thread.
    fn enumerate_library(
        &mut self,
        lib: &mut LibData,
        uri: &WxString,
    ) -> Result<(), LibraryTableError>;

    /// `virtual LIBRARY_RESULT<IO_BASE*> createPlugin( const LIBRARY_TABLE_ROW* row ) = 0`:
    /// creates a concrete plugin for the row, owned by the caller.
    fn create_plugin(
        &mut self,
        row: Option<&LibraryTableRow>,
    ) -> Result<LibraryResult<Box<dyn IoBase>>, LibraryTableError>;

    /// `virtual IO_BASE* plugin( const LIB_DATA* aRow ) = 0`.
    fn plugin<'a>(&self, lib: Option<&'a LibData>) -> Option<&'a dyn IoBase>;

    // Virtual members defined in library_manager.cpp. -------------------------------------------

    /// `virtual void ProjectChanged()`: out-of-line (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn project_changed(&mut self) -> Result<(), LibraryTableError> {
        Err(p002("LIBRARY_MANAGER_ADAPTER::ProjectChanged()"))
    }

    /// `virtual bool IsWritable( const wxString& aNickname ) const`: out-of-line (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    fn is_writable(&self, nickname: &WxString) -> Result<bool, LibraryTableError> {
        let _ = nickname;
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::IsWritable(const wxString&) const",
        ))
    }

    /// `virtual std::optional<LIBRARY_ERROR> LibraryError( const wxString& aNickname ) const`:
    /// out-of-line (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    fn library_error(
        &self,
        nickname: &WxString,
    ) -> Result<Option<LibraryError>, LibraryTableError> {
        let _ = nickname;
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::LibraryError(const wxString&) const",
        ))
    }

    // Non-virtual members defined in library_manager.cpp: implementors must not override. -------

    /// `LIBRARY_MANAGER& Manager() const` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn manager(&self) -> Result<LibraryManagerHandle, LibraryTableError> {
        Err(p002("LIBRARY_MANAGER_ADAPTER::Manager() const"))
    }

    /// `LIBRARY_TABLE* GlobalTable() const` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn global_table(&self) -> Result<Option<&LibraryTable>, LibraryTableError> {
        Err(p002("LIBRARY_MANAGER_ADAPTER::GlobalTable() const"))
    }

    /// `std::optional<LIBRARY_TABLE*> ProjectTable() const` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn project_table(&self) -> Result<Option<&LibraryTable>, LibraryTableError> {
        Err(p002("LIBRARY_MANAGER_ADAPTER::ProjectTable() const"))
    }

    /// `std::optional<wxString> FindLibraryByURI( const wxString& aURI ) const` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn find_library_by_uri(&self, uri: &WxString) -> Result<Option<WxString>, LibraryTableError> {
        let _ = uri;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::FindLibraryByURI(const wxString&) const",
        ))
    }

    /// `std::vector<wxString> GetLibraryNames() const` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn get_library_names(&self) -> Result<Vec<WxString>, LibraryTableError> {
        Err(p002("LIBRARY_MANAGER_ADAPTER::GetLibraryNames() const"))
    }

    /// `bool HasLibrary( const wxString& aNickname, bool aCheckEnabled = false ) const` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn has_library(
        &self,
        nickname: &WxString,
        check_enabled: bool,
    ) -> Result<bool, LibraryTableError> {
        let _ = (nickname, check_enabled);
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::HasLibrary(const wxString&, bool) const",
        ))
    }

    /// `HasLibrary( aNickname )`: the default argument `aCheckEnabled = false`.
    fn has_library_default(&self, nickname: &WxString) -> Result<bool, LibraryTableError> {
        self.has_library(nickname, false)
    }

    /// `bool DeleteLibrary( const wxString& aNickname )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn delete_library(&mut self, nickname: &WxString) -> Result<bool, LibraryTableError> {
        let _ = nickname;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::DeleteLibrary(const wxString&)",
        ))
    }

    /// `std::optional<wxString> GetLibraryDescription( const wxString& aNickname ) const` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn get_library_description(
        &self,
        nickname: &WxString,
    ) -> Result<Option<WxString>, LibraryTableError> {
        let _ = nickname;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::GetLibraryDescription(const wxString&) const",
        ))
    }

    /// `std::vector<LIBRARY_TABLE_ROW*> Rows( LIBRARY_TABLE_SCOPE aScope = BOTH,
    /// bool aIncludeInvalid = false ) const` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn rows(
        &self,
        scope: LibraryTableScope,
        include_invalid: bool,
    ) -> Result<Vec<LibraryRowHandle>, LibraryTableError> {
        let _ = (scope, include_invalid);
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::Rows(LIBRARY_TABLE_SCOPE, bool) const",
        ))
    }

    /// `Rows()`: the default arguments `aScope = BOTH`, `aIncludeInvalid = false`.
    fn rows_default(&self) -> Result<Vec<LibraryRowHandle>, LibraryTableError> {
        self.rows(LibraryTableScope::BOTH, false)
    }

    /// `std::optional<LIBRARY_TABLE_ROW*> GetRow( const wxString& aNickname,
    /// LIBRARY_TABLE_SCOPE aScope = BOTH ) const` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn get_row(
        &self,
        nickname: &WxString,
        scope: LibraryTableScope,
    ) -> Result<Option<LibraryRowHandle>, LibraryTableError> {
        let _ = (nickname, scope);
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::GetRow(const wxString&, LIBRARY_TABLE_SCOPE) const",
        ))
    }

    /// `std::optional<LIBRARY_TABLE_ROW*> FindRowByURI( const wxString& aUri,
    /// LIBRARY_TABLE_SCOPE aScope = BOTH ) const` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn find_row_by_uri(
        &self,
        uri: &WxString,
        scope: LibraryTableScope,
    ) -> Result<Option<LibraryRowHandle>, LibraryTableError> {
        let _ = (uri, scope);
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::FindRowByURI(const wxString&, LIBRARY_TABLE_SCOPE) const",
        ))
    }

    /// `void GlobalTablesChanged( std::initializer_list<LIBRARY_TABLE_TYPE> aChangedTables = {} )`
    /// (unit [`LIBRARY_MANAGER_CPP_UNIT`]). An empty slice is the default `{}`.
    fn global_tables_changed(
        &mut self,
        changed: &[LibraryTableType],
    ) -> Result<(), LibraryTableError> {
        let _ = changed;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::GlobalTablesChanged(std::initializer_list<LIBRARY_TABLE_TYPE>)",
        ))
    }

    /// `void GlobalTablesReloaded( std::initializer_list<LIBRARY_TABLE_TYPE> aChangedTables = {} )`
    /// (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn global_tables_reloaded(
        &mut self,
        changed: &[LibraryTableType],
    ) -> Result<(), LibraryTableError> {
        let _ = changed;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::GlobalTablesReloaded(std::initializer_list<LIBRARY_TABLE_TYPE>)",
        ))
    }

    /// `void ProjectTablesChanged( std::initializer_list<LIBRARY_TABLE_TYPE> aChangedTables = {} )`
    /// (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn project_tables_changed(
        &mut self,
        changed: &[LibraryTableType],
    ) -> Result<(), LibraryTableError> {
        let _ = changed;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::ProjectTablesChanged(std::initializer_list<LIBRARY_TABLE_TYPE>)",
        ))
    }

    /// `void ProjectTablesReloaded( std::initializer_list<LIBRARY_TABLE_TYPE> aChangedTables = {} )`
    /// (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn project_tables_reloaded(
        &mut self,
        changed: &[LibraryTableType],
    ) -> Result<(), LibraryTableError> {
        let _ = changed;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::ProjectTablesReloaded(std::initializer_list<LIBRARY_TABLE_TYPE>)",
        ))
    }

    /// `void CheckTableRow( LIBRARY_TABLE_ROW& aRow )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn check_table_row(&mut self, row: &mut LibraryTableRow) -> Result<(), LibraryTableError> {
        let _ = row;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::CheckTableRow(LIBRARY_TABLE_ROW&)",
        ))
    }

    /// `void AsyncLoad()` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    fn async_load(&mut self) -> Result<(), LibraryTableError> {
        Err(p003("LIBRARY_MANAGER_ADAPTER::AsyncLoad()"))
    }

    /// `std::optional<float> AsyncLoadProgress() const` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn async_load_progress(&self) -> Result<Option<f32>, LibraryTableError> {
        Err(p002("LIBRARY_MANAGER_ADAPTER::AsyncLoadProgress() const"))
    }

    /// `void BlockUntilLoaded()` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    fn block_until_loaded(&mut self) -> Result<(), LibraryTableError> {
        Err(p003("LIBRARY_MANAGER_ADAPTER::BlockUntilLoaded()"))
    }

    /// `bool RunPreload( PROGRESS_REPORTER& aReporter, std::atomic_bool& aAbort )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn run_preload(
        &mut self,
        reporter: ProgressReporterHandle,
        abort: &mut bool,
    ) -> Result<bool, LibraryTableError> {
        let _ = (reporter, abort);
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::RunPreload(PROGRESS_REPORTER&, std::atomic_bool&)",
        ))
    }

    /// `void AbortAsyncLoad( bool aCancelPlugins = false )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn abort_async_load(&mut self, cancel_plugins: bool) -> Result<(), LibraryTableError> {
        let _ = cancel_plugins;
        Err(p002("LIBRARY_MANAGER_ADAPTER::AbortAsyncLoad(bool)"))
    }

    /// `void RestartAsyncLoad()` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn restart_async_load(&mut self) -> Result<(), LibraryTableError> {
        Err(p002("LIBRARY_MANAGER_ADAPTER::RestartAsyncLoad()"))
    }

    /// `void LeakCachesAtExit()` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn leak_caches_at_exit(&mut self) -> Result<(), LibraryTableError> {
        Err(p002("LIBRARY_MANAGER_ADAPTER::LeakCachesAtExit()"))
    }

    /// `bool IsLibraryLoaded( const wxString& aNickname )` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    fn is_library_loaded(&mut self, nickname: &WxString) -> Result<bool, LibraryTableError> {
        let _ = nickname;
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::IsLibraryLoaded(const wxString&)",
        ))
    }

    /// `std::optional<LIB_STATUS> GetLibraryStatus( const wxString& aNickname ) const` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    fn get_library_status(
        &self,
        nickname: &WxString,
    ) -> Result<Option<LibStatus>, LibraryTableError> {
        let _ = nickname;
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::GetLibraryStatus(const wxString&) const",
        ))
    }

    /// `size_t LoadedFileStamp( const wxString& aNickname ) const` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    fn loaded_file_stamp(&self, nickname: &WxString) -> Result<u64, LibraryTableError> {
        let _ = nickname;
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::LoadedFileStamp(const wxString&) const",
        ))
    }

    /// `std::vector<std::pair<wxString, LIB_STATUS>> GetLibraryStatuses() const` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    fn get_library_statuses(&self) -> Result<Vec<(WxString, LibStatus)>, LibraryTableError> {
        Err(p003("LIBRARY_MANAGER_ADAPTER::GetLibraryStatuses() const"))
    }

    /// `std::vector<KI_ERROR> GetLibraryLoadErrors() const` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    /// `KI_ERROR` (`include/ki_error.h`, unit `include.application.ui.p008`) has no port yet,
    /// so no value can be produced: the owning unit gives this member its result type.
    fn get_library_load_errors(&self) -> Result<Infallible, LibraryTableError> {
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::GetLibraryLoadErrors() const",
        ))
    }

    /// `void ReloadLibraryEntry( const wxString& aNickname, LIBRARY_TABLE_SCOPE aScope = BOTH )`
    /// (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    fn reload_library_entry(
        &mut self,
        nickname: &WxString,
        scope: LibraryTableScope,
    ) -> Result<(), LibraryTableError> {
        let _ = (nickname, scope);
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::ReloadLibraryEntry(const wxString&, LIBRARY_TABLE_SCOPE)",
        ))
    }

    /// `std::optional<LIB_STATUS> LoadLibraryEntry( const wxString& aNickname )` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    fn load_library_entry(
        &mut self,
        nickname: &WxString,
    ) -> Result<Option<LibStatus>, LibraryTableError> {
        let _ = nickname;
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::LoadLibraryEntry(const wxString&)",
        ))
    }

    /// `bool CreateLibrary( const wxString& aNickname )` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    fn create_library(&mut self, nickname: &WxString) -> Result<bool, LibraryTableError> {
        let _ = nickname;
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::CreateLibrary(const wxString&)",
        ))
    }

    /// Protected `wxString getUri( const LIBRARY_TABLE_ROW* aRow ) const` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    fn get_uri(&self, row: Option<LibraryRowHandle>) -> Result<WxString, LibraryTableError> {
        let _ = row;
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::getUri(const LIBRARY_TABLE_ROW*) const",
        ))
    }

    /// Protected `LIB_STATUS setStatus( LIB_DATA* aLib, const LIB_STATUS& aStatus )` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    fn set_status(
        &mut self,
        lib: Option<&mut LibData>,
        status: &LibStatus,
    ) -> Result<LibStatus, LibraryTableError> {
        let _ = (lib, status);
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::setStatus(LIB_DATA*, const LIB_STATUS&)",
        ))
    }

    /// Protected `std::optional<const LIB_DATA*> fetchIfLoaded( const wxString& ) const` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    fn fetch_if_loaded(&self, nickname: &WxString) -> Result<Option<&LibData>, LibraryTableError> {
        let _ = nickname;
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::fetchIfLoaded(const wxString&) const",
        ))
    }

    /// Protected non-`const` `std::optional<LIB_DATA*> fetchIfLoaded( const wxString& )` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]).
    fn fetch_if_loaded_mut(
        &mut self,
        nickname: &WxString,
    ) -> Result<Option<&mut LibData>, LibraryTableError> {
        let _ = nickname;
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::fetchIfLoaded(const wxString&)",
        ))
    }

    /// Protected `LIBRARY_RESULT<LIB_DATA*> loadIfNeeded( const wxString& aNickname,
    /// const wxString* aUri = nullptr )` (unit [`LIBRARY_TABLE_CPP_UNIT`]).
    fn load_if_needed(
        &mut self,
        nickname: &WxString,
        uri: Option<&WxString>,
    ) -> Result<LibraryResult<&mut LibData>, LibraryTableError> {
        let _ = (nickname, uri);
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::loadIfNeeded(const wxString&, const wxString*)",
        ))
    }

    /// Protected `LIBRARY_RESULT<LIB_DATA*> loadFromScope( const wxString& aNickname,
    /// LIBRARY_TABLE_SCOPE aScope, std::map<wxString, LIB_DATA>& aTarget,
    /// std::shared_mutex& aMutex, const wxString* aUri = nullptr )` (unit
    /// [`LIBRARY_TABLE_CPP_UNIT`]). The target map is named by scope; the mutex is not
    /// represented.
    fn load_from_scope(
        &mut self,
        nickname: &WxString,
        scope: LibraryTableScope,
        uri: Option<&WxString>,
    ) -> Result<LibraryResult<&mut LibData>, LibraryTableError> {
        let _ = (nickname, scope, uri);
        Err(p003(
            "LIBRARY_MANAGER_ADAPTER::loadFromScope(const wxString&, LIBRARY_TABLE_SCOPE, \
             std::map<wxString, LIB_DATA>&, std::shared_mutex&, const wxString*)",
        ))
    }

    /// Protected `std::vector<GLOBAL_ENTRY> extractGlobalEntries( const std::function<bool(
    /// const LIB_DATA& )>& aPredicate )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn extract_global_entries(
        &mut self,
        predicate: &dyn Fn(&LibData) -> bool,
    ) -> Result<Vec<GlobalEntry>, LibraryTableError> {
        let _ = predicate;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::extractGlobalEntries(const std::function<bool(const \
             LIB_DATA&)>&)",
        ))
    }

    /// Protected `void evictOwnedGlobalEntries()` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn evict_owned_global_entries(&mut self) -> Result<(), LibraryTableError> {
        Err(p002("LIBRARY_MANAGER_ADAPTER::evictOwnedGlobalEntries()"))
    }

    /// Protected `void retireAllLibraries()` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn retire_all_libraries(&mut self) -> Result<(), LibraryTableError> {
        Err(p002("LIBRARY_MANAGER_ADAPTER::retireAllLibraries()"))
    }

    /// Protected `void stopRefreshThreads( std::map<wxString, LIB_DATA>& aLibs,
    /// std::shared_mutex& aMutex, const std::function<bool( const wxString&, const LIB_DATA& )>&
    /// aRetiring = {} )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]). The map is named by scope; `None`
    /// is the default empty function.
    fn stop_refresh_threads(
        &mut self,
        scope: LibraryTableScope,
        retiring: Option<RetiringPredicate<'_>>,
    ) -> Result<(), LibraryTableError> {
        let _ = (scope, retiring);
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::stopRefreshThreads(std::map<wxString, LIB_DATA>&, \
             std::shared_mutex&, const std::function<bool(const wxString&, const LIB_DATA&)>&)",
        ))
    }

    /// Protected `void abortLoad( bool aCancelPlugins = false )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn abort_load(&mut self, cancel_plugins: bool) -> Result<(), LibraryTableError> {
        let _ = cancel_plugins;
        Err(p002("LIBRARY_MANAGER_ADAPTER::abortLoad(bool)"))
    }

    /// Protected `void resetProjectCache( bool aCancelPlugins = false )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn reset_project_cache(&mut self, cancel_plugins: bool) -> Result<(), LibraryTableError> {
        let _ = cancel_plugins;
        Err(p002("LIBRARY_MANAGER_ADAPTER::resetProjectCache(bool)"))
    }

    /// Protected static `std::recursive_mutex& pluginMutex( const wxString& aNickname )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]): the port runs no threads, so the owning unit gives this
    /// member its result type.
    fn plugin_mutex(nickname: &WxString) -> Result<Infallible, LibraryTableError>
    where
        Self: Sized,
    {
        let _ = nickname;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::pluginMutex(const wxString&)",
        ))
    }

    /// Protected `std::vector<LOADING_KEY> loadingSnapshot()` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn loading_snapshot(&mut self) -> Result<Vec<LoadingKey>, LibraryTableError> {
        Err(p002("LIBRARY_MANAGER_ADAPTER::loadingSnapshot()"))
    }

    /// Protected `void cancelLoadingPlugins( const std::vector<LOADING_KEY>& aSnapshot )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn cancel_loading_plugins(&mut self, snapshot: &[LoadingKey]) -> Result<(), LibraryTableError> {
        let _ = snapshot;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::cancelLoadingPlugins(const std::vector<LOADING_KEY>&)",
        ))
    }

    /// Protected `void resumeLoadingPlugins( const std::vector<LOADING_KEY>& aCancelled )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn resume_loading_plugins(
        &mut self,
        cancelled: &[LoadingKey],
    ) -> Result<(), LibraryTableError> {
        let _ = cancelled;
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::resumeLoadingPlugins(const std::vector<LOADING_KEY>&)",
        ))
    }

    /// Protected `void withPlugin( const LOADING_KEY& aKey, const std::function<void(
    /// IO_BASE& )>& aAction )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    fn with_plugin(
        &mut self,
        key: &LoadingKey,
        action: &mut dyn FnMut(&mut dyn IoBase),
    ) -> Result<(), LibraryTableError> {
        let _ = (key, action);
        Err(p002(
            "LIBRARY_MANAGER_ADAPTER::withPlugin(const LOADING_KEY&, const \
             std::function<void(IO_BASE&)>&)",
        ))
    }
}

/// `struct LIBRARY_MANAGER::ROW_INDEX` (private): every row of one type and scope by nickname,
/// as `Rows()` resolves them for that table shape. The `std::unordered_map` is only looked up,
/// never iterated, so an ordered map stands in for it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RowIndex {
    /// `size_t shape = 0`.
    pub(crate) shape: u64,
    /// `std::unordered_map<wxString, LIBRARY_TABLE_ROW*> rows`.
    pub(crate) rows: BTreeMap<WxString, LibraryRowHandle>,
}

/// Why `LockGlobalTables()` could not take the lock: `std::unique_lock`'s constructor throws
/// `std::system_error` when the recursive mutex cannot be locked again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlobalTablesLockError {
    /// `std::errc::resource_unavailable_try_again` (`EAGAIN`): the calling thread already holds
    /// the maximum number of recursive locks (glibc counts them in an `unsigned int`).
    ResourceUnavailableTryAgain,
}

/// The `std::unique_lock<std::recursive_mutex>` returned by `LockGlobalTables()`: owns one level
/// of the manager's global tables lock until dropped.
#[derive(Debug)]
pub struct GlobalTablesLock<'a> {
    /// The manager's lock depth (`m_globalTablesMutex`).
    depth: &'a Cell<u32>,
}

impl GlobalTablesLock<'_> {
    /// `bool owns_lock() const noexcept`: a guard from `LockGlobalTables()` always owns its lock
    /// until it is dropped.
    pub fn owns_lock(&self) -> bool {
        true
    }
}

impl Drop for GlobalTablesLock<'_> {
    /// `~unique_lock()`: unlocks one level.
    fn drop(&mut self) {
        self.depth.set(self.depth.get().saturating_sub(1));
    }
}

/// `class LIBRARY_MANAGER`: owns the library tables and the adapter of each table type.
///
/// The destructor (`~LIBRARY_MANAGER`, unit [`LIBRARY_MANAGER_CPP_UNIT`]) swaps the adapters out
/// under `m_adaptersMutex` and destroys them before every other member, because adapters join
/// plugin worker threads that still query the row cache. Rust cannot defer a destructor, so the
/// [`Drop`] implementation carries that order (the remaining members' destruction has no
/// observable effect); it is recorded as a co-port of that unit.
pub struct LibraryManager {
    /// `const PROJECT* const m_project`: an explicit project is borrowed until this manager and
    /// its adapters are destroyed.
    pub(crate) project: Option<ProjectHandle>,
    /// `std::map<LIBRARY_TABLE_TYPE, std::unique_ptr<LIBRARY_TABLE>> m_tables`.
    pub(crate) tables: BTreeMap<LibraryTableType, Box<LibraryTable>>,
    /// `std::map<wxString, std::unique_ptr<LIBRARY_TABLE>> m_childTables`: tables referenced by
    /// global or project tables, by full URI.
    pub(crate) child_tables: BTreeMap<WxString, Box<LibraryTable>>,
    /// `std::map<LIBRARY_TABLE_TYPE, std::unique_ptr<LIBRARY_TABLE>> m_projectTables`.
    pub(crate) project_tables: BTreeMap<LibraryTableType, Box<LibraryTable>>,
    /// `std::map<LIBRARY_TABLE_TYPE, std::unique_ptr<LIBRARY_MANAGER_ADAPTER>> m_adapters`.
    pub(crate) adapters: BTreeMap<LibraryTableType, Box<dyn LibraryManagerAdapter>>,
    /// `mutable std::recursive_mutex m_globalTablesMutex`: the number of levels the calling
    /// thread holds.
    pub(crate) global_tables_lock_depth: Cell<u32>,
    /// `std::atomic<uint64_t> m_globalTablesGeneration = 0`: counts the global table reloads
    /// that have started.
    pub(crate) global_tables_generation: u64,
    /// `std::map<std::pair<LIBRARY_TABLE_TYPE, LIBRARY_TABLE_SCOPE>, ROW_INDEX> m_rowCache`.
    pub(crate) row_cache: BTreeMap<(LibraryTableType, LibraryTableScope), RowIndex>,
}

impl core::fmt::Debug for LibraryManager {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("LibraryManager")
            .field("project", &self.project)
            .field("tables", &self.tables)
            .field("child_tables", &self.child_tables)
            .field("project_tables", &self.project_tables)
            .field("adapters", &self.adapters.keys().collect::<Vec<_>>())
            .field("global_tables_lock_depth", &self.global_tables_lock_depth)
            .field("global_tables_generation", &self.global_tables_generation)
            .field("row_cache", &self.row_cache)
            .finish()
    }
}

impl Drop for LibraryManager {
    /// `~LIBRARY_MANAGER()`: the adapters die first (see the type documentation).
    fn drop(&mut self) {
        drop(core::mem::take(&mut self.adapters));
    }
}

impl LibraryManager {
    /// `explicit LIBRARY_MANAGER( const PROJECT* aProject = nullptr )`: out-of-line in
    /// `library_manager.cpp` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn new(project: Option<ProjectHandle>) -> Result<Self, LibraryTableError> {
        let _ = project;
        Err(p002("LIBRARY_MANAGER::LIBRARY_MANAGER(const PROJECT*)"))
    }

    /// `LIBRARY_MANAGER()`: the default argument `aProject = nullptr`.
    pub fn new_default() -> Result<Self, LibraryTableError> {
        Self::new(None)
    }

    /// A fixture standing in for the deferred constructor: the state its mem-initializer
    /// (`m_project( aProject )`) and the members' default initializers produce. It is not a
    /// constructor port, and exists only for the comparison harness.
    #[cfg(feature = "fixture")]
    pub fn fixture(project: Option<ProjectHandle>) -> Self {
        Self {
            project,
            tables: BTreeMap::new(),
            child_tables: BTreeMap::new(),
            project_tables: BTreeMap::new(),
            adapters: BTreeMap::new(),
            global_tables_lock_depth: Cell::new(0),
            global_tables_generation: 0,
            row_cache: BTreeMap::new(),
        }
    }

    /// `const PROJECT& Project() const` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn project(&self) -> Result<ProjectHandle, LibraryTableError> {
        Err(p002("LIBRARY_MANAGER::Project() const"))
    }

    /// `bool IsProjectScoped() const { return m_project != nullptr; }`.
    pub fn is_project_scoped(&self) -> bool {
        self.project.is_some()
    }

    /// `std::unique_lock<std::recursive_mutex> LockGlobalTables() const
    /// { return std::unique_lock( m_globalTablesMutex ); }`: held by `LoadGlobalTables()` from
    /// cancelling the loads until the new rows are in place. Recursive, so the reloading thread
    /// can take it again; the guard releases its level when dropped.
    pub fn lock_global_tables(&self) -> Result<GlobalTablesLock<'_>, GlobalTablesLockError> {
        let depth = &self.global_tables_lock_depth;
        let next = depth
            .get()
            .checked_add(1)
            .ok_or(GlobalTablesLockError::ResourceUnavailableTryAgain)?;
        depth.set(next);
        Ok(GlobalTablesLock { depth })
    }

    /// `uint64_t GlobalTablesGeneration() const { return m_globalTablesGeneration.load(); }`.
    pub fn global_tables_generation(&self) -> u64 {
        self.global_tables_generation
    }

    /// `static wxString DefaultGlobalTablePath( LIBRARY_TABLE_TYPE aType )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn default_global_table_path(
        type_: LibraryTableType,
    ) -> Result<WxString, LibraryTableError> {
        let _ = type_;
        Err(p002(
            "LIBRARY_MANAGER::DefaultGlobalTablePath(LIBRARY_TABLE_TYPE)",
        ))
    }

    /// `static wxString StockTablePath( LIBRARY_TABLE_TYPE aType )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn stock_table_path(type_: LibraryTableType) -> Result<WxString, LibraryTableError> {
        let _ = type_;
        Err(p002("LIBRARY_MANAGER::StockTablePath(LIBRARY_TABLE_TYPE)"))
    }

    /// `static wxString StockTableTokenizedURI( LIBRARY_TABLE_TYPE aType )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn stock_table_tokenized_uri(
        type_: LibraryTableType,
    ) -> Result<WxString, LibraryTableError> {
        let _ = type_;
        Err(p002(
            "LIBRARY_MANAGER::StockTableTokenizedURI(LIBRARY_TABLE_TYPE)",
        ))
    }

    /// `static wxString StockTableReferenceURI( LIBRARY_TABLE_TYPE aType )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn stock_table_reference_uri(
        type_: LibraryTableType,
    ) -> Result<WxString, LibraryTableError> {
        let _ = type_;
        Err(p002(
            "LIBRARY_MANAGER::StockTableReferenceURI(LIBRARY_TABLE_TYPE)",
        ))
    }

    /// `static bool IsTableValid( const wxString& aPath )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn is_table_valid(path: &WxString) -> Result<bool, LibraryTableError> {
        let _ = path;
        Err(p002("LIBRARY_MANAGER::IsTableValid(const wxString&)"))
    }

    /// `static bool GlobalTablesValid()` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn global_tables_valid() -> Result<bool, LibraryTableError> {
        Err(p002("LIBRARY_MANAGER::GlobalTablesValid()"))
    }

    /// `static std::vector<LIBRARY_TABLE_TYPE> InvalidGlobalTables()` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn invalid_global_tables() -> Result<Vec<LibraryTableType>, LibraryTableError> {
        Err(p002("LIBRARY_MANAGER::InvalidGlobalTables()"))
    }

    /// `static bool CreateGlobalTable( LIBRARY_TABLE_TYPE aType, bool aPopulateDefaultLibraries )`
    /// (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn create_global_table(
        type_: LibraryTableType,
        populate_default_libraries: bool,
    ) -> Result<bool, LibraryTableError> {
        let _ = (type_, populate_default_libraries);
        Err(p002(
            "LIBRARY_MANAGER::CreateGlobalTable(LIBRARY_TABLE_TYPE, bool)",
        ))
    }

    /// `void LoadGlobalTables( std::initializer_list<LIBRARY_TABLE_TYPE> aTablesToLoad = {} )`
    /// (unit [`LIBRARY_MANAGER_CPP_UNIT`]). An empty slice is the default `{}` (every table).
    pub fn load_global_tables(
        &mut self,
        tables: &[LibraryTableType],
    ) -> Result<(), LibraryTableError> {
        let _ = tables;
        Err(p002(
            "LIBRARY_MANAGER::LoadGlobalTables(std::initializer_list<LIBRARY_TABLE_TYPE>)",
        ))
    }

    /// `void LoadProjectTables( std::initializer_list<LIBRARY_TABLE_TYPE> aTablesToLoad = {} )`
    /// (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn load_project_tables(
        &mut self,
        tables: &[LibraryTableType],
    ) -> Result<(), LibraryTableError> {
        let _ = tables;
        Err(p002(
            "LIBRARY_MANAGER::LoadProjectTables(std::initializer_list<LIBRARY_TABLE_TYPE>)",
        ))
    }

    /// `void LoadProjectTables( const wxString& aProjectPath,
    /// std::initializer_list<LIBRARY_TABLE_TYPE> aTablesToLoad = {} )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn load_project_tables_from(
        &mut self,
        project_path: &WxString,
        tables: &[LibraryTableType],
    ) -> Result<(), LibraryTableError> {
        let _ = (project_path, tables);
        Err(p002(
            "LIBRARY_MANAGER::LoadProjectTables(const wxString&, \
             std::initializer_list<LIBRARY_TABLE_TYPE>)",
        ))
    }

    /// `void ReloadTables( LIBRARY_TABLE_SCOPE aScope,
    /// std::initializer_list<LIBRARY_TABLE_TYPE> aTablesToLoad = {} )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn reload_tables(
        &mut self,
        scope: LibraryTableScope,
        tables: &[LibraryTableType],
    ) -> Result<(), LibraryTableError> {
        let _ = (scope, tables);
        Err(p002(
            "LIBRARY_MANAGER::ReloadTables(LIBRARY_TABLE_SCOPE, \
             std::initializer_list<LIBRARY_TABLE_TYPE>)",
        ))
    }

    /// `void ReloadChangedTables( LIBRARY_TABLE_TYPE aType )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn reload_changed_tables(
        &mut self,
        type_: LibraryTableType,
    ) -> Result<(), LibraryTableError> {
        let _ = type_;
        Err(p002(
            "LIBRARY_MANAGER::ReloadChangedTables(LIBRARY_TABLE_TYPE)",
        ))
    }

    /// `void ProjectChanged()` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn project_changed(&mut self) -> Result<(), LibraryTableError> {
        Err(p002("LIBRARY_MANAGER::ProjectChanged()"))
    }

    /// `void AbortAsyncLoads( bool aCancelPlugins = false )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn abort_async_loads(&mut self, cancel_plugins: bool) -> Result<(), LibraryTableError> {
        let _ = cancel_plugins;
        Err(p002("LIBRARY_MANAGER::AbortAsyncLoads(bool)"))
    }

    /// `void AbortAsyncLoads( LIBRARY_TABLE_TYPE aType )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn abort_async_loads_of(
        &mut self,
        type_: LibraryTableType,
    ) -> Result<(), LibraryTableError> {
        let _ = type_;
        Err(p002("LIBRARY_MANAGER::AbortAsyncLoads(LIBRARY_TABLE_TYPE)"))
    }

    /// `void RestartAsyncLoads()` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn restart_async_loads(&mut self) -> Result<(), LibraryTableError> {
        Err(p002("LIBRARY_MANAGER::RestartAsyncLoads()"))
    }

    /// `void LeakCachesAtExit()` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn leak_caches_at_exit(&mut self) -> Result<(), LibraryTableError> {
        Err(p002("LIBRARY_MANAGER::LeakCachesAtExit()"))
    }

    /// `void RegisterAdapter( LIBRARY_TABLE_TYPE aType,
    /// std::unique_ptr<LIBRARY_MANAGER_ADAPTER>&& aAdapter )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]). On the deferral the adapter is handed back unchanged.
    pub fn register_adapter(
        &mut self,
        type_: LibraryTableType,
        adapter: Box<dyn LibraryManagerAdapter>,
    ) -> Result<(), (Box<dyn LibraryManagerAdapter>, LibraryTableError)> {
        let _ = type_;
        Err((
            adapter,
            p002(
                "LIBRARY_MANAGER::RegisterAdapter(LIBRARY_TABLE_TYPE, \
                 std::unique_ptr<LIBRARY_MANAGER_ADAPTER>&&)",
            ),
        ))
    }

    /// `bool RemoveAdapter( LIBRARY_TABLE_TYPE aType, LIBRARY_MANAGER_ADAPTER* aAdapter )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn remove_adapter(
        &mut self,
        type_: LibraryTableType,
        adapter: Option<LibraryManagerAdapterHandle>,
    ) -> Result<bool, LibraryTableError> {
        let _ = (type_, adapter);
        Err(p002(
            "LIBRARY_MANAGER::RemoveAdapter(LIBRARY_TABLE_TYPE, LIBRARY_MANAGER_ADAPTER*)",
        ))
    }

    /// `std::optional<LIBRARY_MANAGER_ADAPTER*> Adapter( LIBRARY_TABLE_TYPE aType ) const` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn adapter(
        &self,
        type_: LibraryTableType,
    ) -> Result<Option<&dyn LibraryManagerAdapter>, LibraryTableError> {
        let _ = type_;
        Err(p002("LIBRARY_MANAGER::Adapter(LIBRARY_TABLE_TYPE) const"))
    }

    /// `std::optional<LIBRARY_TABLE*> Table( LIBRARY_TABLE_TYPE aType, LIBRARY_TABLE_SCOPE aScope )`
    /// (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn table(
        &mut self,
        type_: LibraryTableType,
        scope: LibraryTableScope,
    ) -> Result<Option<&mut LibraryTable>, LibraryTableError> {
        let _ = (type_, scope);
        Err(p002(
            "LIBRARY_MANAGER::Table(LIBRARY_TABLE_TYPE, LIBRARY_TABLE_SCOPE)",
        ))
    }

    /// `std::vector<LIBRARY_TABLE_ROW*> Rows( LIBRARY_TABLE_TYPE aType,
    /// LIBRARY_TABLE_SCOPE aScope = BOTH, bool aIncludeInvalid = false ) const` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn rows(
        &self,
        type_: LibraryTableType,
        scope: LibraryTableScope,
        include_invalid: bool,
    ) -> Result<Vec<LibraryRowHandle>, LibraryTableError> {
        let _ = (type_, scope, include_invalid);
        Err(p002(
            "LIBRARY_MANAGER::Rows(LIBRARY_TABLE_TYPE, LIBRARY_TABLE_SCOPE, bool) const",
        ))
    }

    /// `Rows( aType )`: the default arguments `aScope = BOTH`, `aIncludeInvalid = false`.
    pub fn rows_default(
        &self,
        type_: LibraryTableType,
    ) -> Result<Vec<LibraryRowHandle>, LibraryTableError> {
        self.rows(type_, LibraryTableScope::BOTH, false)
    }

    /// `std::optional<LIBRARY_TABLE_ROW*> GetRow( LIBRARY_TABLE_TYPE aType,
    /// const wxString& aNickname, LIBRARY_TABLE_SCOPE aScope = BOTH )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn get_row(
        &mut self,
        type_: LibraryTableType,
        nickname: &WxString,
        scope: LibraryTableScope,
    ) -> Result<Option<LibraryRowHandle>, LibraryTableError> {
        let _ = (type_, nickname, scope);
        Err(p002(
            "LIBRARY_MANAGER::GetRow(LIBRARY_TABLE_TYPE, const wxString&, LIBRARY_TABLE_SCOPE)",
        ))
    }

    /// `std::optional<LIBRARY_TABLE_ROW*> FindRowByURI( LIBRARY_TABLE_TYPE aType,
    /// const wxString& aUri, LIBRARY_TABLE_SCOPE aScope = BOTH ) const` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn find_row_by_uri(
        &self,
        type_: LibraryTableType,
        uri: &WxString,
        scope: LibraryTableScope,
    ) -> Result<Option<LibraryRowHandle>, LibraryTableError> {
        let _ = (type_, uri, scope);
        Err(p002(
            "LIBRARY_MANAGER::FindRowByURI(LIBRARY_TABLE_TYPE, const wxString&, \
             LIBRARY_TABLE_SCOPE) const",
        ))
    }

    /// `void ReloadLibraryEntry( LIBRARY_TABLE_TYPE aType, const wxString& aNickname,
    /// LIBRARY_TABLE_SCOPE aScope = BOTH )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn reload_library_entry(
        &mut self,
        type_: LibraryTableType,
        nickname: &WxString,
        scope: LibraryTableScope,
    ) -> Result<(), LibraryTableError> {
        let _ = (type_, nickname, scope);
        Err(p002(
            "LIBRARY_MANAGER::ReloadLibraryEntry(LIBRARY_TABLE_TYPE, const wxString&, \
             LIBRARY_TABLE_SCOPE)",
        ))
    }

    /// `std::optional<LIB_STATUS> LoadLibraryEntry( LIBRARY_TABLE_TYPE aType,
    /// const wxString& aNickname )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn load_library_entry(
        &mut self,
        type_: LibraryTableType,
        nickname: &WxString,
    ) -> Result<Option<LibStatus>, LibraryTableError> {
        let _ = (type_, nickname);
        Err(p002(
            "LIBRARY_MANAGER::LoadLibraryEntry(LIBRARY_TABLE_TYPE, const wxString&)",
        ))
    }

    /// `std::optional<wxString> GetFullURI( LIBRARY_TABLE_TYPE aType, const wxString& aNickname,
    /// bool aSubstituted = false )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn get_full_uri(
        &mut self,
        type_: LibraryTableType,
        nickname: &WxString,
        substituted: bool,
    ) -> Result<Option<WxString>, LibraryTableError> {
        let _ = (type_, nickname, substituted);
        Err(p002(
            "LIBRARY_MANAGER::GetFullURI(LIBRARY_TABLE_TYPE, const wxString&, bool)",
        ))
    }

    /// `static wxString GetFullURI( const LIBRARY_TABLE_ROW* aRow, bool aSubstituted = false,
    /// const PROJECT* aProject = nullptr )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn get_full_uri_of_row(
        row: Option<&LibraryTableRow>,
        substituted: bool,
        project: Option<ProjectHandle>,
    ) -> Result<WxString, LibraryTableError> {
        let _ = (row, substituted, project);
        Err(p002(
            "LIBRARY_MANAGER::GetFullURI(const LIBRARY_TABLE_ROW*, bool, const PROJECT*)",
        ))
    }

    /// `static wxString ExpandURI( const wxString& aShortURI, const PROJECT& aProject )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn expand_uri(
        short_uri: &WxString,
        project: ProjectHandle,
    ) -> Result<WxString, LibraryTableError> {
        let _ = (short_uri, project);
        Err(p002(
            "LIBRARY_MANAGER::ExpandURI(const wxString&, const PROJECT&)",
        ))
    }

    /// `static size_t FileStamp( const wxString& aUri )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn file_stamp(uri: &WxString) -> Result<u64, LibraryTableError> {
        let _ = uri;
        Err(p002("LIBRARY_MANAGER::FileStamp(const wxString&)"))
    }

    /// `static bool UrisAreEquivalent( const wxString& aURI1, const wxString& aURI2 )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn uris_are_equivalent(
        uri1: &WxString,
        uri2: &WxString,
    ) -> Result<bool, LibraryTableError> {
        let _ = (uri1, uri2);
        Err(p002(
            "LIBRARY_MANAGER::UrisAreEquivalent(const wxString&, const wxString&)",
        ))
    }

    /// `static bool IsPcmManagedRow( const LIBRARY_TABLE_ROW& aRow )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn is_pcm_managed_row(row: &LibraryTableRow) -> Result<bool, LibraryTableError> {
        let _ = row;
        Err(p002(
            "LIBRARY_MANAGER::IsPcmManagedRow(const LIBRARY_TABLE_ROW&)",
        ))
    }

    /// `void ApplyLibOverrides( LIBRARY_TABLE& aTable )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn apply_lib_overrides(
        &mut self,
        table: &mut LibraryTable,
    ) -> Result<(), LibraryTableError> {
        let _ = table;
        Err(p002("LIBRARY_MANAGER::ApplyLibOverrides(LIBRARY_TABLE&)"))
    }

    /// `void SetLibOverride( const wxString& aTablePath, const wxString& aNickname,
    /// bool aDisabled, bool aHidden )` (unit [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn set_lib_override(
        &mut self,
        table_path: &WxString,
        nickname: &WxString,
        disabled: bool,
        hidden: bool,
    ) -> Result<(), LibraryTableError> {
        let _ = (table_path, nickname, disabled, hidden);
        Err(p002(
            "LIBRARY_MANAGER::SetLibOverride(const wxString&, const wxString&, bool, bool)",
        ))
    }

    /// `void ClearLibOverride( const wxString& aTablePath, const wxString& aNickname )` (unit
    /// [`LIBRARY_MANAGER_CPP_UNIT`]).
    pub fn clear_lib_override(
        &mut self,
        table_path: &WxString,
        nickname: &WxString,
    ) -> Result<(), LibraryTableError> {
        let _ = (table_path, nickname);
        Err(p002(
            "LIBRARY_MANAGER::ClearLibOverride(const wxString&, const wxString&)",
        ))
    }
}

#[cfg(test)]
#[path = "library_manager_tests.rs"]
mod tests;
