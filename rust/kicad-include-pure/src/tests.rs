// SPDX-License-Identifier: GPL-3.0-or-later
use alloc::string::String;
use alloc::vec::Vec;

use crate::frame_type::FrameT;
use crate::gr_basic::GrDrawMode;
use crate::hash_eda::HashFlags;
use crate::hashtables::{fnv_1a, iequal_to, ki_hash_combine, KeywordMap};
use crate::id::MainId;
use crate::ki_any::{
    any_cast_copy, any_cast_move, any_cast_mut, any_cast_ptr, any_cast_ptr_mut, any_cast_ref,
    hash_bytes, AnyError, AnyType, BadAnyCast, KiAny, Module, Thrown, TypeInfo, UndefinedAccess,
};
use crate::Error;

#[test]
fn enumerator_values_follow_the_headers() {
    assert_eq!(FrameT::KIWAY_PLAYER_COUNT.value(), 23);
    assert_eq!(FrameT::KICAD_MAIN_FRAME_T, FrameT::KIWAY_PLAYER_COUNT);
    assert_eq!(FrameT::PANEL_SYM_DISP_OPTIONS, FrameT::FRAME_T_COUNT);
    assert_eq!(FrameT::DIALOG_PCB_LIBRARY_TABLE.value(), 77);
    assert_eq!(MainId::ID_AUTO_SAVE_TIMER.value(), 5999);
    assert_eq!(MainId::ID_POPUP_GRID_END, MainId::ID_POPUP_ZOOM_LEVEL_END);
    assert_eq!(
        MainId::ID_EDA_SOCKET_EVENT_SERV,
        MainId::ID_POPUP_GRID_START
    );
    assert_eq!(MainId::ID_END_LIST.value(), 10558);
    assert_eq!(HashFlags::HASH_ALL.value(), 0xf9);
    assert!(matches!(FrameT::try_new(128), Err(Error::Undefined { .. })));
    assert!(FrameT::try_new(127).is_ok());
}

#[test]
fn draw_mode_operators_go_through_int() {
    assert_eq!(GrDrawMode::GR_HIGHLIGHT.not().value(), 0x7fff_ffff);
    assert_eq!(
        GrDrawMode::GR_OR.or(GrDrawMode::GR_HIGHLIGHT).value(),
        0x8100_0000
    );
    assert_eq!(
        GrDrawMode::new(0xffff_ffff).and(GrDrawMode::GR_COPY),
        GrDrawMode::GR_COPY
    );
}

#[test]
fn hashtables_functors() {
    assert_eq!(fnv_1a(b""), 2_166_136_261);
    assert_eq!(fnv_1a(b"a\0b"), fnv_1a(b"a"));
    assert!(iequal_to(b"abc\0x", b"abc"));
    assert!(!iequal_to(b"abc", b"ABC"));
    assert_eq!(ki_hash_combine(0, 0), 0x9e37_79b9);
    let mut map = KeywordMap::new();
    assert_eq!(map.emplace(b"k", 1), (true, 1));
    assert_eq!(map.emplace(b"k\0z", 2), (false, 1));
    assert_eq!(map.find(b"k"), Some(1));
    assert_eq!(map.size(), 1);
}

#[test]
fn type_hash_matches_libstdcxx() {
    // _Hash_bytes over the empty string with seed 0 reduces to the final mixes of 0.
    assert_eq!(hash_bytes(b"", 0), 0);
    assert_eq!(TypeInfo::new("*N1a1bE").name(), "N1a1bE");
}

/// A recording contained type whose events go to a shared log.
struct Rec {
    value: i32,
    log: alloc::rc::Rc<core::cell::RefCell<Vec<String>>>,
    small: bool,
}

impl Rec {
    fn push(&self, event: &str) {
        self.log
            .borrow_mut()
            .push(alloc::format!("{event} {}", self.value));
    }
}

impl AnyType for Rec {
    const TYPE: TypeInfo = TypeInfo::new("3Rec");
    const SIZE: usize = 8;
    const ALIGN: usize = 4;
    const NOTHROW_MOVE: bool = true;
    fn copy(&self) -> Result<Self, Thrown> {
        self.push("copy");
        Ok(Self {
            value: self.value,
            log: self.log.clone(),
            small: self.small,
        })
    }
    fn take(&mut self) -> Result<Self, Thrown> {
        self.push("move");
        Ok(Self {
            value: self.value,
            log: self.log.clone(),
            small: self.small,
        })
    }
    fn destroy(self) {
        self.push("destroy");
    }
}

#[test]
fn internal_storage_moves_and_destroys_on_transfer() -> Result<(), AnyError> {
    let log = alloc::rc::Rc::new(core::cell::RefCell::new(Vec::new()));
    let mut a = KiAny::in_place(|| {
        Ok(Rec {
            value: 7,
            log: log.clone(),
            small: true,
        })
    })?;
    let b = KiAny::move_from(&mut a)?;
    assert!(!a.has_value());
    assert_eq!(b.type_info().name(), "3Rec");
    assert!(any_cast_ptr::<Rec>(Some(&b)).is_ok_and(|r| r.is_some_and(|r| r.small)));
    let copy = any_cast_copy::<Rec>(&b)?;
    copy.destroy();
    drop(b);
    assert_eq!(
        *log.borrow(),
        ["move 7", "destroy 7", "copy 7", "destroy 7", "destroy 7"]
    );
    Ok(())
}

/// `int` (internal storage), as two modules both describe it.
#[derive(Debug, PartialEq)]
struct Int(i32);

impl AnyType for Int {
    const TYPE: TypeInfo = TypeInfo::new("i");
    const SIZE: usize = 4;
    const ALIGN: usize = 4;
    const NOTHROW_MOVE: bool = true;
    fn copy(&self) -> Result<Self, Thrown> {
        Ok(Self(self.0))
    }
    fn take(&mut self) -> Result<Self, Thrown> {
        Ok(Self(self.0))
    }
    fn destroy(self) {}
}

/// `double` (internal storage).
struct Double;

impl AnyType for Double {
    const TYPE: TypeInfo = TypeInfo::new("d");
    const SIZE: usize = 8;
    const ALIGN: usize = 8;
    const NOTHROW_MOVE: bool = true;
    fn copy(&self) -> Result<Self, Thrown> {
        Ok(Self)
    }
    fn take(&mut self) -> Result<Self, Thrown> {
        Ok(Self)
    }
    fn destroy(self) {}
}

/// `std::vector<int>` (external storage); a moved-from vector is empty.
#[derive(Debug, PartialEq)]
struct Vector(Vec<i32>);

impl AnyType for Vector {
    const TYPE: TypeInfo = TypeInfo::new("St6vectorIiSaIiEE");
    const SIZE: usize = 24;
    const ALIGN: usize = 8;
    const NOTHROW_MOVE: bool = true;
    fn copy(&self) -> Result<Self, Thrown> {
        Ok(Self(self.0.clone()))
    }
    fn take(&mut self) -> Result<Self, Thrown> {
        Ok(Self(core::mem::take(&mut self.0)))
    }
    fn destroy(self) {}
}

/// A distinct C++ type whose `type_info` name equals `int`'s: an internal-linkage type has a
/// leading `*` that `name()` drops, so its hash is `int`'s.
struct Imposter(u8);

impl AnyType for Imposter {
    const TYPE: TypeInfo = TypeInfo::new("*i");
    const SIZE: usize = 1;
    const ALIGN: usize = 1;
    const NOTHROW_MOVE: bool = true;
    fn copy(&self) -> Result<Self, Thrown> {
        Ok(Self(self.0))
    }
    fn take(&mut self) -> Result<Self, Thrown> {
        Ok(Self(self.0))
    }
    fn destroy(self) {}
}

#[test]
fn another_modules_manager_casts_by_hash() -> Result<(), AnyError> {
    let library = Module::new(1);
    let local = KiAny::in_place(|| Ok(Int(1)))?;
    let mut produced = library.in_place(|| Ok(Int(42)))?;
    // Two managers for the same C++ type, with equal type hashes.
    assert_ne!(produced.manager(), local.manager());
    assert_eq!(
        produced.type_info().hash_code(),
        local.type_info().hash_code()
    );
    // The main module's casts accept the object by its hash and return it.
    assert_eq!(any_cast_ptr::<Int>(Some(&produced)), Ok(Some(&Int(42))));
    assert_eq!(any_cast_ref::<Int>(&produced)?, &Int(42));
    any_cast_mut::<Int>(&mut produced)?.0 = 43;
    assert_eq!(any_cast_copy::<Int>(&produced)?, Int(43));
    assert_eq!(
        any_cast_ptr_mut::<Int>(Some(&mut produced)),
        Ok(Some(&mut Int(43)))
    );
    // Copies and transfers keep the producing module's manager.
    let copy = KiAny::copy_from(&produced)?;
    assert_eq!(copy.manager(), produced.manager());
    let mut moved = KiAny::move_from(&mut produced)?;
    assert_eq!(moved.manager(), copy.manager());
    // Emplace in the main module installs the main module's manager.
    moved.emplace(|| Ok(Int(5)))?;
    assert_eq!(moved.manager(), local.manager());
    // External storage: the vector is moved out of the produced object.
    let mut vector = library.make_any(|| Ok(Vector(alloc::vec![7, 7, 7])))?;
    assert_eq!(
        any_cast_move::<Vector>(&mut vector)?,
        Vector(alloc::vec![7, 7, 7])
    );
    assert_eq!(any_cast_ref::<Vector>(&vector)?, &Vector(Vec::new()));
    Ok(())
}

#[test]
fn another_modules_manager_with_another_hash_does_not_cast() -> Result<(), AnyError> {
    let library = Module::new(1);
    let mut produced = library.in_place(|| Ok(Double))?;
    assert_eq!(any_cast_ptr::<Int>(Some(&produced)), Ok(None));
    assert_eq!(any_cast_ptr_mut::<Int>(Some(&mut produced)), Ok(None));
    assert_eq!(
        any_cast_ref::<Int>(&produced),
        Err(AnyError::BadAnyCast(BadAnyCast))
    );
    assert_eq!(
        any_cast_copy::<Int>(&produced),
        Err(AnyError::BadAnyCast(BadAnyCast))
    );
    // The producing module's own casts accept by manager.
    assert!(library.any_cast_ptr::<Double>(Some(&produced))?.is_some());
    Ok(())
}

#[test]
fn equal_hashes_of_distinct_types_refuse_the_access() -> Result<(), AnyError> {
    let imposter = KiAny::in_place(|| Ok(Imposter(9)))?;
    assert_eq!(imposter.type_info().hash_code(), Int::TYPE.hash_code());
    assert_eq!(any_cast_ptr::<Int>(Some(&imposter)), Err(UndefinedAccess));
    assert_eq!(
        any_cast_ref::<Int>(&imposter),
        Err(AnyError::Undefined(UndefinedAccess))
    );
    assert!(any_cast_ptr::<Imposter>(Some(&imposter)).is_ok_and(|p| p.is_some_and(|p| p.0 == 9)));
    Ok(())
}
