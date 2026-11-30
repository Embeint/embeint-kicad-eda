// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/gal/cursors.h` (unit `include.gal.application.pure.p001`): the cursor kinds and the
//! store that builds their toolkit cursors.
//!
//! Against wxWidgets 3.2 (the reference build), `WX_CURSOR_TYPE` is `wxCursor` and the store
//! keeps standard and HiDPI cursor maps. The store's constructor and members are defined in
//! `common/gal/cursors.cpp` (unit `common.gal.application.ui.p001`); the public static members
//! are the [`CursorStoreApi`] trait, whose production [`CursorStore`] defers to that unit, and
//! `GetCursor`'s default argument is the provided [`CursorStoreApi::get_cursor_default`].

use kicad_math::vector2wx::WxPoint;

use crate::headers::{int_enum, unported, HeaderResult, COMMON_GAL_UNIT};

int_enum! {
    /// `KICURSOR`, the cursor kinds (a scoped enumeration, so its underlying type is `int`).
    KiCursor {
        DEFAULT = 0,
        ARROW = 1,
        ARROW64 = 2,
        MOVING = 3,
        MOVING64 = 4,
        WARNING = 5,
        WARNING64 = 6,
        PENCIL = 7,
        PENCIL64 = 8,
        REMOVE = 9,
        REMOVE64 = 10,
        HAND = 11,
        HAND64 = 12,
        BULLSEYE = 13,
        BULLSEYE64 = 14,
        VOLTAGE_PROBE = 15,
        VOLTAGE_PROBE64 = 16,
        CURRENT_PROBE = 17,
        CURRENT_PROBE64 = 18,
        TUNE = 19,
        TUNE64 = 20,
        TEXT = 21,
        TEXT64 = 22,
        MEASURE = 23,
        MEASURE64 = 24,
        ADD = 25,
        ADD64 = 26,
        SUBTRACT = 27,
        SUBTRACT64 = 28,
        XOR = 29,
        XOR64 = 30,
        ZOOM_IN = 31,
        ZOOM_IN64 = 32,
        ZOOM_OUT = 33,
        ZOOM_OUT64 = 34,
        LABEL_NET = 35,
        LABEL_NET64 = 36,
        LABEL_GLOBAL = 37,
        LABEL_GLOBAL64 = 38,
        COMPONENT = 39,
        COMPONENT64 = 40,
        SELECT_WINDOW = 41,
        SELECT_WINDOW64 = 42,
        SELECT_LASSO = 43,
        SELECT_LASSO64 = 44,
        LINE_BUS = 45,
        LINE_BUS64 = 46,
        LINE_GRAPHIC = 47,
        LINE_GRAPHIC64 = 48,
        LINE_WIRE = 49,
        LINE_WIRE64 = 50,
        LABEL_HIER = 51,
        LABEL_HIER64 = 52,
        PLACE = 53,
        PLACE64 = 54,
    }
}

/// The identity of a host `WX_CURSOR_TYPE` (`wxCursor` with wxWidgets 3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WxCursor(pub u64);

/// A host `wxStockCursor` value (`wxCURSOR_MAX` for a cursor that is not a stock cursor).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WxStockCursor(pub i32);

/// The identity of a host XPM image (`const char**`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct XpmId(pub u64);

/// `CURSOR_STORE::CURSOR_DEF`: the definition of a cursor. The aggregate has no default member
/// initializers, so it is only built from both members.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CursorDef {
    /// `m_xpm`: the cursor image.
    pub m_xpm: XpmId,
    /// `m_hotspot`: the "hotspot" where the cursor "is" in the image.
    pub m_hotspot: WxPoint,
}

/// `GetCursor`'s default `aHiDPI`.
pub const DEFAULT_GET_CURSOR_HIDPI: bool = false;

/// The public static members of `CURSOR_STORE`.
pub trait CursorStoreApi {
    /// `GetCursor( aCursorType, aHiDPI )`: the cursor for that kind, preferring the HiDPI
    /// version when `hidpi` is set.
    ///
    /// # Errors
    /// What the implementation reports.
    fn get_cursor(&mut self, cursor_type: KiCursor, hidpi: bool) -> HeaderResult<WxCursor>;

    /// `GetCursor( aCursorType )`, with the default `aHiDPI = false`.
    ///
    /// # Errors
    /// What [`CursorStoreApi::get_cursor`] reports.
    fn get_cursor_default(&mut self, cursor_type: KiCursor) -> HeaderResult<WxCursor> {
        self.get_cursor(cursor_type, DEFAULT_GET_CURSOR_HIDPI)
    }

    /// `GetStockCursor( aCursorType )`: the stock cursor for that kind, or `wxCURSOR_MAX`.
    ///
    /// # Errors
    /// What the implementation reports.
    fn get_stock_cursor(&mut self, cursor_type: KiCursor) -> HeaderResult<WxStockCursor>;
}

/// The production `CURSOR_STORE`, whose members are defined in `common/gal/cursors.cpp`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CursorStore;

impl CursorStoreApi for CursorStore {
    fn get_cursor(&mut self, _cursor_type: KiCursor, _hidpi: bool) -> HeaderResult<WxCursor> {
        // UNPORTED(common.gal.application.ui.p001): CURSOR_STORE::GetCursor
        unported("CURSOR_STORE::GetCursor", COMMON_GAL_UNIT)
    }

    fn get_stock_cursor(&mut self, _cursor_type: KiCursor) -> HeaderResult<WxStockCursor> {
        // UNPORTED(common.gal.application.ui.p001): CURSOR_STORE::GetStockCursor
        unported("CURSOR_STORE::GetStockCursor", COMMON_GAL_UNIT)
    }
}
