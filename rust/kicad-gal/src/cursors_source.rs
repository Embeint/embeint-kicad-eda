// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Unit `common.gal.application.ui.p001`, `common/gal/cursors.cpp`: the cursor definitions,
//! `CURSOR_STORE`'s constructor, `storeGetCursor`, `GetCursor` and `GetStockCursor`, as the
//! reference build compiles them (wxWidgets 3.2, so the `wxCHECK_VERSION( 3, 3, 0 )` branches
//! are not compiled, with the non-Windows images).
//!
//! # Host values and calls
//!
//! Images and cursors belong to the toolkit host ([`CursorHost`]): decoding an XPM image,
//! setting its hotspot options, building a cursor from it or from a stock kind, `wxNullCursor`,
//! and `wxOnAssert`. A cursor is identified by its shared data, so a copy (the store returns
//! copies of its entries) keeps its identity. `KIPLATFORM::UI::IsStockCursorOk` is the accepted
//! wxgtk unit's [`is_stock_cursor_ok`].
//!
//! `GetCursor`'s function-local `static CURSOR_STORE store` is process state; here it is held by
//! the [`CursorStore`] value, constructed on its first `GetCursor` as the static is (a
//! constructor that fails leaves it unconstructed, and the next call constructs it again).
//!
//! # Deferral
//!
//! `GetCursor` then reads `Pgm().GetCommonSettings()` (`common/pgm_base.cpp`, unit
//! `common.generated.ui.p002`, not ported) through [`PgmHost`], whose production
//! [`DeferredPgm`] returns the typed deferral. The continuation (the stock cursor fallbacks and
//! the store lookup) is implemented and runs with any other [`PgmHost`]. No body here reads
//! `ADVANCED_CFG`.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;

use kicad_kiplatform_wxgtk::ui::{
    is_stock_cursor_ok, WX_CURSOR_ARROW, WX_CURSOR_BULLSEYE, WX_CURSOR_HAND,
};
use kicad_math::vector2wx::WxPoint;

use crate::bitmap_texture::WxImage;
use crate::cursors::{CursorDef, CursorStoreApi, KiCursor, WxCursor, WxStockCursor, XpmId};
use crate::headers::{HeaderError, HeaderResult};

/// The unit owning `common/pgm_base.cpp` (`Pgm()` and `PGM_BASE::GetCommonSettings`).
pub const PGM_UNIT: &str = "common.generated.ui.p002";

/// `wxCURSOR_SIZING` (wxWidgets 3.2).
pub const WX_CURSOR_SIZING: WxStockCursor = WxStockCursor(22);

/// `wxCURSOR_MAX` in the wxGTK 3.2 build (after `wxCURSOR_DEFAULT` and `wxCURSOR_ARROWWAIT`).
pub const WX_CURSOR_MAX: WxStockCursor = WxStockCursor(29);

/// `wxIMAGE_OPTION_CUR_HOTSPOT_X`.
pub const WX_IMAGE_OPTION_CUR_HOTSPOT_X: &str = "HotSpotX";

/// `wxIMAGE_OPTION_CUR_HOTSPOT_Y`.
pub const WX_IMAGE_OPTION_CUR_HOTSPOT_Y: &str = "HotSpotY";

/// `__LINE__` of `wxCHECK2( !defs.empty(), continue )` in the pinned `cursors.cpp`.
pub const CHECK_DEFS_LINE: u32 = 328;

/// `__LINE__` of `wxASSERT_MSG( false, ... )` in the pinned `storeGetCursor`.
pub const ASSERT_NOT_FOUND_LINE: u32 = 392;

const fn def(xpm: u64, x: i32, y: i32) -> CursorDef {
    CursorDef {
        m_xpm: XpmId(xpm),
        m_hotspot: WxPoint::new(x, y),
    }
}

/// The XPM images of the pinned non-Windows build, in `cursors_defs` order: [`XpmId`] `n` is
/// entry `n - 1`.
pub const XPM_NAMES: [&str; 48] = [
    "voltage_probe_xpm",
    "voltage_probe64_xpm",
    "current_probe_xpm",
    "current_probe64_xpm",
    "cursor_tune_xpm",
    "cursor_tune64_xpm",
    "cursor_pencil_xpm",
    "cursor_pencil64_xpm",
    "cursor_select_m_black_xpm",
    "cursor_select_m_black64_xpm",
    "cursor_warning_black_xpm",
    "cursor_warning_black64_xpm",
    "cursor_eraser_xpm",
    "cursor_eraser64_xpm",
    "cursor_text_xpm",
    "cursor_text64_xpm",
    "cursor_measure_xpm",
    "cursor_measure64_xpm",
    "cursor_add_xpm",
    "cursor_add64_xpm",
    "cursor_subtract_xpm",
    "cursor_subtract64_xpm",
    "cursor_xor_xpm",
    "cursor_xor64_xpm",
    "cursor_zoom_in_xpm",
    "cursor_zoom_in64_xpm",
    "cursor_zoom_out_xpm",
    "cursor_zoom_out64_xpm",
    "cursor_label_net_xpm",
    "cursor_label_net64_xpm",
    "cursor_label_global_xpm",
    "cursor_label_global64_xpm",
    "cursor_component_xpm",
    "cursor_component64_xpm",
    "cursor_select_lasso_xpm",
    "cursor_select_lasso64_xpm",
    "cursor_select_window_xpm",
    "cursor_select_window64_xpm",
    "cursor_line_bus_xpm",
    "cursor_line_bus64_xpm",
    "cursor_line_wire_xpm",
    "cursor_line_wire64_xpm",
    "cursor_line_graphic_xpm",
    "cursor_line_graphic64_xpm",
    "cursor_label_hier_xpm",
    "cursor_label_hier64_xpm",
    "cursor_place_black_xpm",
    "cursor_place_black64_xpm",
];

/// `cursors_defs`, in source order (the non-Windows images): each kind's standard and HiDPI
/// definitions.
pub const CURSOR_DEFS: [(KiCursor, [CursorDef; 2]); 24] = [
    (KiCursor::VOLTAGE_PROBE, [def(1, 1, 31), def(2, 1, 62)]),
    (KiCursor::CURRENT_PROBE, [def(3, 4, 27), def(4, 8, 54)]),
    (KiCursor::TUNE, [def(5, 1, 30), def(6, 2, 60)]),
    (KiCursor::PENCIL, [def(7, 4, 27), def(8, 8, 54)]),
    (KiCursor::MOVING, [def(9, 1, 1), def(10, 2, 2)]),
    (KiCursor::WARNING, [def(11, 1, 1), def(12, 2, 2)]),
    (KiCursor::REMOVE, [def(13, 4, 4), def(14, 8, 8)]),
    (KiCursor::TEXT, [def(15, 7, 7), def(16, 14, 14)]),
    (KiCursor::MEASURE, [def(17, 4, 4), def(18, 8, 8)]),
    (KiCursor::ADD, [def(19, 7, 7), def(20, 14, 14)]),
    (KiCursor::SUBTRACT, [def(21, 7, 7), def(22, 14, 14)]),
    (KiCursor::XOR, [def(23, 7, 7), def(24, 14, 14)]),
    (KiCursor::ZOOM_IN, [def(25, 6, 6), def(26, 12, 12)]),
    (KiCursor::ZOOM_OUT, [def(27, 6, 6), def(28, 12, 12)]),
    (KiCursor::LABEL_NET, [def(29, 7, 7), def(30, 14, 14)]),
    (KiCursor::LABEL_GLOBAL, [def(31, 7, 7), def(32, 14, 14)]),
    (KiCursor::COMPONENT, [def(33, 7, 7), def(34, 14, 14)]),
    (KiCursor::SELECT_LASSO, [def(35, 7, 7), def(36, 14, 14)]),
    (KiCursor::SELECT_WINDOW, [def(37, 7, 10), def(38, 14, 20)]),
    (KiCursor::LINE_BUS, [def(39, 5, 26), def(40, 10, 52)]),
    (KiCursor::LINE_WIRE, [def(41, 5, 26), def(42, 10, 52)]),
    (KiCursor::LINE_GRAPHIC, [def(43, 5, 26), def(44, 10, 52)]),
    (KiCursor::LABEL_HIER, [def(45, 7, 7), def(46, 14, 14)]),
    (KiCursor::PLACE, [def(47, 1, 1), def(48, 2, 2)]),
];

/// The name of the image `xpm` identifies, if it is one of [`XPM_NAMES`].
pub fn xpm_name(xpm: XpmId) -> Option<&'static str> {
    let index = usize::try_from(xpm.0.checked_sub(1)?).ok()?;
    XPM_NAMES.get(index).copied()
}

/// A `wxOnAssert` call these bodies make: `__LINE__` in the pinned `cursors.cpp`,
/// `__WXFUNCTION__` (GCC's unqualified `__FUNCTION__`), `#cond` and the message. `__FILE__` is
/// the reference build's path and is left to the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CursorAssert {
    /// `__LINE__`.
    pub line: u32,
    /// `__WXFUNCTION__`.
    pub function: &'static str,
    /// `#cond`.
    pub condition: &'static str,
    /// The message (empty for a `(const char*) NULL` one).
    pub message: String,
}

/// The toolkit calls `CURSOR_STORE` makes.
pub trait CursorHost {
    /// `wxImage( aDef.m_xpm )`: the decoded XPM image.
    ///
    /// # Errors
    /// The host's failure (the reference's exception).
    fn wx_image_from_xpm(&mut self, xpm: XpmId) -> HeaderResult<WxImage>;

    /// `image.SetOption( aName, aValue )`.
    ///
    /// # Errors
    /// The host's failure.
    fn wx_image_set_option(
        &mut self,
        image: WxImage,
        name: &'static str,
        value: i32,
    ) -> HeaderResult<()>;

    /// `wxCursor( image )`.
    ///
    /// # Errors
    /// The host's failure.
    fn wx_cursor_from_image(&mut self, image: WxImage) -> HeaderResult<WxCursor>;

    /// `~wxImage()` of the constructor's local image.
    ///
    /// # Errors
    /// The host's failure.
    fn wx_image_destroy(&mut self, image: WxImage) -> HeaderResult<()>;

    /// `wxCursor( aStock )` (`WX_CURSOR_TYPE( stock )`).
    ///
    /// # Errors
    /// The host's failure.
    fn wx_cursor_from_stock(&mut self, stock: WxStockCursor) -> HeaderResult<WxCursor>;

    /// `wxNullCursor`.
    fn wx_null_cursor(&mut self) -> WxCursor;

    /// `wxOnAssert( __FILE__, __LINE__, __WXFUNCTION__, #cond, msg )`; `Ok` continues after
    /// the assertion, as the reference does when its handler returns.
    ///
    /// # Errors
    /// The host's failure (a handler that throws, or a production deferral).
    fn wx_on_assert(&mut self, at: &CursorAssert) -> HeaderResult<()>;
}

/// The `Pgm()` service `GetCursor` reads.
pub trait PgmHost {
    /// `Pgm().GetCommonSettings()`, read as `commonSettings->m_Appearance.use_custom_cursors`:
    /// `None` when it returns `nullptr`.
    ///
    /// # Errors
    /// The production [`DeferredPgm`]'s typed deferral, or the host's failure.
    fn use_custom_cursors(&mut self) -> HeaderResult<Option<bool>>;
}

/// The production `Pgm()`: `common/pgm_base.cpp` is not ported, so the call defers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeferredPgm;

impl PgmHost for DeferredPgm {
    fn use_custom_cursors(&mut self) -> HeaderResult<Option<bool>> {
        // UNPORTED(common.generated.ui.p002): Pgm
        Err(HeaderError::Unported {
            upstream: "Pgm",
            unit: PGM_UNIT,
        })
    }
}

/// `CURSOR_STORE`'s data members: `m_standardCursorMap` and `m_hidpiCursorMap`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CursorMaps {
    /// `m_standardCursorMap`.
    pub m_standard_cursor_map: BTreeMap<KiCursor, WxCursor>,
    /// `m_hidpiCursorMap`.
    pub m_hidpi_cursor_map: BTreeMap<KiCursor, WxCursor>,
}

impl CursorMaps {
    /// `CURSOR_STORE()`: a standard and a HiDPI cursor for every kind of `cursors_defs`, in the
    /// map's key order.
    ///
    /// # Errors
    /// What a host call reports; the cursors already built are dropped with the partial store.
    pub fn construct<H: CursorHost + ?Sized>(host: &mut H) -> HeaderResult<Self> {
        Self::construct_from(
            host,
            CURSOR_DEFS
                .iter()
                .map(|(kind, defs)| (*kind, defs.as_slice())),
        )
    }

    /// The constructor's loop over a definition table, given as the initializer list of the
    /// `std::map`: the map iterates by key and keeps the first of equal keys.
    pub fn construct_from<'a, H, I>(host: &mut H, table: I) -> HeaderResult<Self>
    where
        H: CursorHost + ?Sized,
        I: IntoIterator<Item = (KiCursor, &'a [CursorDef])>,
    {
        let mut defs_by_kind: BTreeMap<KiCursor, &[CursorDef]> = BTreeMap::new();

        for (kind, defs) in table {
            defs_by_kind.entry(kind).or_insert(defs);
        }

        let mut maps = Self::default();

        for (cursor_id, defs) in defs_by_kind {
            // wxCHECK2( !defs.empty(), continue );
            let Some(standard) = defs.first() else {
                host.wx_on_assert(&CursorAssert {
                    line: CHECK_DEFS_LINE,
                    function: "CURSOR_STORE",
                    condition: "!defs.empty()",
                    message: String::new(),
                })?;
                continue;
            };

            // Add standard cursor (first definition)
            let cursor = construct_cursor(host, standard)?;
            maps.m_standard_cursor_map.insert(cursor_id, cursor);

            // Add HiDPI cursor (second definition if available, otherwise fallback to standard)
            let hidpi = match defs.get(1) {
                Some(hidpi) => construct_cursor(host, hidpi)?,
                None => cursor,
            };
            maps.m_hidpi_cursor_map.insert(cursor_id, hidpi);
        }

        Ok(maps)
    }

    /// `storeGetCursor( aIdKey, aHiDPI )`: the cursor stored for `id_key`, else an assertion and
    /// `wxNullCursor`.
    ///
    /// # Errors
    /// What the assertion host reports.
    pub fn store_get_cursor<H: CursorHost + ?Sized>(
        &self,
        host: &mut H,
        id_key: KiCursor,
        hidpi: bool,
    ) -> HeaderResult<WxCursor> {
        let store = if hidpi {
            &self.m_hidpi_cursor_map
        } else {
            &self.m_standard_cursor_map
        };

        if let Some(cursor) = store.get(&id_key) {
            return Ok(*cursor);
        }

        host.wx_on_assert(&CursorAssert {
            line: ASSERT_NOT_FOUND_LINE,
            function: "storeGetCursor",
            condition: "false",
            message: format!("Could not find cursor with ID {}", id_key.value()),
        })?;

        Ok(host.wx_null_cursor())
    }
}

/// The constructor's `constructCursor` lambda. Its `wxCHECK( aDef.m_xpm, wxNullCursor )` holds
/// for every definition: [`XpmId`] has no null value, and the pinned table names 48 images.
fn construct_cursor<H: CursorHost + ?Sized>(
    host: &mut H,
    def: &CursorDef,
) -> HeaderResult<WxCursor> {
    let xpm_image = host.wx_image_from_xpm(def.m_xpm)?;

    let cursor = host
        .wx_image_set_option(xpm_image, WX_IMAGE_OPTION_CUR_HOTSPOT_X, def.m_hotspot.x)
        .and_then(|()| {
            host.wx_image_set_option(xpm_image, WX_IMAGE_OPTION_CUR_HOTSPOT_Y, def.m_hotspot.y)
        })
        .and_then(|()| host.wx_cursor_from_image(xpm_image));

    // The local image is destroyed on return, and while an exception unwinds.
    let destroyed = host.wx_image_destroy(xpm_image);
    let cursor = cursor?;
    destroyed?;
    Ok(cursor)
}

/// `CURSOR_STORE::GetStockCursor( aCursorType )`: the stock cursor of the kinds that have one
/// the platform shows correctly, else `wxCURSOR_MAX`.
pub fn get_stock_cursor(cursor_type: KiCursor) -> WxStockCursor {
    let mut stock_cursor = match cursor_type {
        KiCursor::MOVING => WX_CURSOR_SIZING,
        KiCursor::BULLSEYE => WxStockCursor(WX_CURSOR_BULLSEYE),
        KiCursor::HAND => WxStockCursor(WX_CURSOR_HAND),
        KiCursor::ARROW => WxStockCursor(WX_CURSOR_ARROW),
        _ => WX_CURSOR_MAX,
    };

    if !is_stock_cursor_ok(stock_cursor.0) {
        stock_cursor = WX_CURSOR_MAX;
    }

    stock_cursor
}

/// `CURSOR_STORE`'s static members, with the store `GetCursor`'s function-local static holds,
/// its toolkit host and its `Pgm()`.
#[derive(Debug)]
pub struct CursorStore<H, P = DeferredPgm> {
    host: H,
    pgm: P,
    store: Option<CursorMaps>,
}

impl<H: CursorHost, P: PgmHost> CursorStore<H, P> {
    /// A program whose `GetCursor` has not run yet (its static store is unconstructed).
    pub fn new(host: H, pgm: P) -> Self {
        Self {
            host,
            pgm,
            store: None,
        }
    }

    /// The toolkit host.
    pub fn host(&self) -> &H {
        &self.host
    }

    /// The toolkit host, mutably.
    pub fn host_mut(&mut self) -> &mut H {
        &mut self.host
    }

    /// The store, once `GetCursor` has constructed it.
    pub fn store(&self) -> Option<&CursorMaps> {
        self.store.as_ref()
    }

    /// The hosts and the store, when the program ends.
    pub fn into_parts(self) -> (H, P, Option<CursorMaps>) {
        (self.host, self.pgm, self.store)
    }
}

impl<H: CursorHost, P: PgmHost> CursorStoreApi for CursorStore<H, P> {
    /// `CURSOR_STORE::GetCursor( aCursorType, aHiDPI )`.
    fn get_cursor(&mut self, cursor_type: KiCursor, hidpi: bool) -> HeaderResult<WxCursor> {
        // Use a single cursor store instance (static CURSOR_STORE store;)
        let store = match self.store.take() {
            Some(store) => store,
            None => CursorMaps::construct(&mut self.host)?,
        };
        let store = self.store.insert(store);

        let mut use_custom_cursors = true;

        if let Some(setting) = self.pgm.use_custom_cursors()? {
            use_custom_cursors = setting;
        }

        if !use_custom_cursors {
            let mut stock = get_stock_cursor(cursor_type);

            if stock == WX_CURSOR_MAX {
                stock = WxStockCursor(WX_CURSOR_ARROW);
            }

            return self.host.wx_cursor_from_stock(stock);
        }

        let stock = get_stock_cursor(cursor_type);

        if stock != WX_CURSOR_MAX {
            return self.host.wx_cursor_from_stock(stock);
        }

        store.store_get_cursor(&mut self.host, cursor_type, hidpi)
    }

    /// `CURSOR_STORE::GetStockCursor( aCursorType )`.
    fn get_stock_cursor(&mut self, cursor_type: KiCursor) -> HeaderResult<WxStockCursor> {
        Ok(get_stock_cursor(cursor_type))
    }
}
