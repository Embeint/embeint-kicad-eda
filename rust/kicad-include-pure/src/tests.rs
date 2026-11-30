// SPDX-License-Identifier: GPL-3.0-or-later
use alloc::string::String;
use alloc::vec::Vec;

use crate::frame_type::FrameT;
use crate::gr_basic::GrDrawMode;
use crate::hash_eda::HashFlags;
use crate::hashtables::{fnv_1a, iequal_to, ki_hash_combine, KeywordMap};
use crate::id::MainId;
use crate::ki_any::{
    any_cast_copy, any_cast_ptr, hash_bytes, AnyError, AnyType, KiAny, Thrown, TypeInfo,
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
    assert!(any_cast_ptr::<Rec>(Some(&b)).is_some_and(|r| r.small));
    let copy = any_cast_copy::<Rec>(&b)?;
    copy.destroy();
    drop(b);
    assert_eq!(
        *log.borrow(),
        ["move 7", "destroy 7", "copy 7", "destroy 7", "destroy 7"]
    );
    Ok(())
}
