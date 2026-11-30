// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use alloc::rc::Rc;
use alloc::string::String;
use core::cell::RefCell;
use kicad_io::io_base::{IoBaseState, IoFileDesc};
use kicad_io::IoError;

fn text(units: &[i32]) -> WxString {
    WxString::from_units(units).unwrap_or_default()
}

/// A plugin that logs its name when destroyed.
struct Plugin {
    base: IoBaseState,
    log: Rc<RefCell<Vec<String>>>,
    tag: &'static str,
}

impl Plugin {
    fn boxed(tag: &'static str, log: &Rc<RefCell<Vec<String>>>) -> Option<Box<dyn IoBase>> {
        let base = IoBaseState::new(&text(&[0x50])).ok()?;
        Some(Box::new(Self {
            base,
            log: Rc::clone(log),
            tag,
        }))
    }
}

impl Drop for Plugin {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.tag.into());
    }
}

impl IoBase for Plugin {
    fn io_base(&self) -> &IoBaseState {
        &self.base
    }
    fn io_base_mut(&mut self) -> &mut IoBaseState {
        &mut self.base
    }
    fn get_library_desc(&self) -> Result<IoFileDesc, IoError> {
        Ok(IoFileDesc::default())
    }
}

#[test]
fn load_status_values() {
    assert_eq!(LoadStatus::default(), LoadStatus::INVALID);
    assert_eq!(
        [
            LoadStatus::INVALID.0,
            LoadStatus::LOADING.0,
            LoadStatus::LOADED.0,
            LoadStatus::LOAD_ERROR.0
        ],
        [0, 1, 2, 3]
    );
}

#[test]
fn status_copy_and_move() -> Result<(), LibraryTableError> {
    let mut status = LibStatus::new();
    assert_eq!(status, LibStatus::default());
    status.load_status = LoadStatus::LOAD_ERROR;
    status.error = Some(LibraryError::with_details(&text(&[0x61]), &text(&[0x62]))?);
    assert_eq!(status.try_clone()?, status);
    let moved = LibStatus::move_construct(&mut status);
    assert_eq!(
        moved.error.as_ref().map(|e| e.message.units()),
        Some(&[0x61][..])
    );
    assert_eq!(status.load_status, LoadStatus::LOAD_ERROR);
    let left = status
        .error
        .as_ref()
        .map(|e| (e.message.is_empty(), e.details.is_empty()));
    assert_eq!(left, Some((true, true)));
    Ok(())
}

#[test]
fn source_equality_is_memberwise() -> Result<(), LibraryTableError> {
    let mut a = LibSource::new();
    let b = LibSource::default();
    assert!(a == b);
    a.disabled = true;
    assert!(a != b);
    a.disabled = false;
    a.options = text(&[0]);
    assert!(a != b);
    assert_eq!(a.try_clone()?, a);
    let moved = LibSource::move_construct(&mut a);
    assert_eq!(moved.options.units(), &[0]);
    assert!(a.options.is_empty());
    Ok(())
}

#[test]
fn lib_data_defaults_and_moves() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut a = LibData::new();
    assert!(a.plugin.is_none() && a.row.is_none() && a.global_owner.is_none());
    assert_eq!((a.file_stamp, a.modify_hash), (0, -1));
    a.plugin = Plugin::boxed("a", &log);
    a.row = Some(LibraryRowHandle(2));
    a.uri = text(&[0x75]);
    a.file_stamp = u64::MAX;
    a.modify_hash = 7;
    a.available_fields_cache.push(text(&[0x66]));
    let mut b = LibData::move_construct(&mut a);
    assert!(a.plugin.is_none() && b.plugin.is_some());
    assert_eq!(a.row, Some(LibraryRowHandle(2)));
    assert!(a.uri.is_empty() && a.available_fields_cache.is_empty());
    assert_eq!((a.file_stamp, a.modify_hash), (u64::MAX, 7));
    let mut c = LibData::new();
    c.plugin = Plugin::boxed("c", &log);
    c.move_assign(&mut b);
    assert_eq!(log.borrow().as_slice(), &[String::from("c")]);
    assert!(b.plugin.is_none());
    c.move_assign(&mut LibData::new());
    assert_eq!(
        log.borrow().as_slice(),
        &[String::from("c"), String::from("a")]
    );
    assert!(c.plugin.is_none() && c.row.is_none());
    assert_eq!(c.modify_hash, -1);
}

#[test]
fn move_assign_disengages_error() -> Result<(), LibraryTableError> {
    let mut target = LibData::new();
    target.status.error = Some(LibraryError::new(&text(&[0x65]))?);
    target.move_assign(&mut LibData::new());
    assert!(target.status.error.is_none());
    Ok(())
}

#[test]
fn deferred_constructors_name_their_unit() {
    let unit = |e: LibraryTableError| match e {
        LibraryTableError::Unported { unit, .. } => unit,
        LibraryTableError::Alloc { upstream } => upstream,
    };
    assert_eq!(
        LibraryManager::new_default().map(|_| ()).map_err(unit),
        Err(LIBRARY_MANAGER_CPP_UNIT)
    );
    assert_eq!(
        LibraryManagerAdapterState::new(LibraryManagerHandle(1))
            .map(|_| ())
            .map_err(unit),
        Err(LIBRARY_MANAGER_CPP_UNIT)
    );
    assert_eq!(
        LibraryManager::file_stamp(&WxString::new()).map_err(unit),
        Err(LIBRARY_MANAGER_CPP_UNIT)
    );
}

#[cfg(feature = "fixture")]
mod fixture {
    use super::*;

    struct Adapter {
        state: LibraryManagerAdapterState,
        globals: BTreeMap<WxString, LibData>,
        calls: Vec<Option<i32>>,
    }

    impl LibraryManagerAdapter for Adapter {
        fn adapter(&self) -> &LibraryManagerAdapterState {
            &self.state
        }
        fn adapter_mut(&mut self) -> &mut LibraryManagerAdapterState {
            &mut self.state
        }
        fn type_(&self) -> LibraryTableType {
            LibraryTableType::SYMBOL
        }
        fn load_one(
            &mut self,
            lib: Option<&mut LibData>,
        ) -> Result<Option<LibStatus>, LibraryTableError> {
            self.calls.push(lib.map(|l| l.modify_hash));
            Ok(Some(LibStatus {
                load_status: LoadStatus::LOADED,
                error: None,
            }))
        }
        fn global_libs(&self) -> &BTreeMap<WxString, LibData> {
            &self.globals
        }
        fn global_libs_mut(&mut self) -> &mut BTreeMap<WxString, LibData> {
            &mut self.globals
        }
        fn enumerate_library(
            &mut self,
            _lib: &mut LibData,
            _uri: &WxString,
        ) -> Result<(), LibraryTableError> {
            Ok(())
        }
        fn create_plugin(
            &mut self,
            _row: Option<&LibraryTableRow>,
        ) -> Result<LibraryResult<Box<dyn IoBase>>, LibraryTableError> {
            Err(p002("test"))
        }
        fn plugin<'a>(&self, lib: Option<&'a LibData>) -> Option<&'a dyn IoBase> {
            lib.and_then(|l| l.plugin.as_deref())
        }
    }

    #[test]
    fn manager_inline_members() {
        let manager = LibraryManager::fixture(Some(ProjectHandle(9)));
        assert!(manager.is_project_scoped());
        assert!(!LibraryManager::fixture(None).is_project_scoped());
        assert_eq!(manager.global_tables_generation(), 0);
        let outer = manager.lock_global_tables();
        let inner = manager.lock_global_tables();
        assert!(matches!(&inner, Ok(lock) if lock.owns_lock()));
        assert_eq!(manager.global_tables_lock_depth.get(), 2);
        drop(inner);
        drop(outer);
        assert_eq!(manager.global_tables_lock_depth.get(), 0);
        manager.global_tables_lock_depth.set(u32::MAX);
        assert!(matches!(
            manager.lock_global_tables(),
            Err(GlobalTablesLockError::ResourceUnavailableTryAgain)
        ));
    }

    #[test]
    fn adapter_inline_members() -> Result<(), LibraryTableError> {
        let mut adapter = Adapter {
            state: LibraryManagerAdapterState::fixture(LibraryManagerHandle(1)),
            globals: BTreeMap::new(),
            calls: Vec::new(),
        };
        let row = LibraryTableRow::new();
        assert!(!adapter.supports_configuration_dialog(&row));
        assert_eq!(
            adapter.show_configuration_dialog(&row, LibraryTableScope(-5), None),
            WX_ID_CANCEL
        );
        let mut lib = LibData::new();
        lib.modify_hash = 4;
        let status = adapter.check_library(Some(&mut lib))?;
        assert_eq!(status.map(|s| s.load_status), Some(LoadStatus::LOADED));
        adapter.check_library(None)?;
        assert_eq!(adapter.calls, [Some(4), None]);
        assert!(adapter.project_changed().is_err());
        Ok(())
    }
}

/// `~LIBRARY_MANAGER_ADAPTER()` destroys its members in reverse declaration order, so a plugin
/// held for a global table goes before the project cache's.
#[cfg(feature = "fixture")]
#[test]
fn adapter_state_destroys_held_globals_before_libraries() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut state = LibraryManagerAdapterState::fixture(LibraryManagerHandle(1));
    let mut project = LibData::new();
    project.plugin = Plugin::boxed("project", &log);
    state.libraries.insert(text(&[0x70]), project);
    let mut held = LibData::new();
    held.plugin = Plugin::boxed("held-global", &log);
    state.held_global_libs.push((text(&[0x67]), held));
    drop(state);
    assert_eq!(
        log.borrow().as_slice(),
        &[String::from("held-global"), String::from("project")]
    );
}
