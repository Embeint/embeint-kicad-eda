// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests for the `common/gal` bodies of unit `common.gal.application.ui.p001` other than
//! `color4d.cpp`: `bitmap_texture.cpp`, `cursors.cpp` and `gal_display_options.cpp`.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use kicad_core::observable::{ArenaId, ObservableArena, ObserverId};
use kicad_core::observable_template::NotifyError;
use kicad_math::math_util::RecordingLog;

use crate::bitmap_texture::WxImage;
use crate::bitmap_texture_source::{
    fit_image_to_texture, image_to_rgba, rgb_to_rgba, WxImageHost, WxImageResizeQuality,
    RGB_TO_RGBA_ACCESS, RGB_TO_RGBA_ALLOCATION, VECTOR_LENGTH_WHAT,
};
use crate::color4d::{GalError, GalResult};
use crate::cursors::{CursorDef, CursorStoreApi, KiCursor, WxCursor, WxStockCursor, XpmId};
use crate::cursors_source::{
    get_stock_cursor, xpm_name, CursorAssert, CursorHost, CursorMaps, CursorStore, DeferredPgm,
    PgmHost, ASSERT_NOT_FOUND_LINE, CURSOR_DEFS, PGM_UNIT, WX_CURSOR_MAX, WX_CURSOR_SIZING,
};
use crate::gal_display_options::{
    CrossHairMode, GalAntialiasingMode, GalDisplayOptions, GridSnapping, GridStyle,
};
use crate::gal_display_options_source::{
    NotifyChangedError, NotifyChangedHost, CHANGE_NOTIFICATION, TRACE_GAL_DISP_OPTS,
};
use crate::headers::{HeaderError, HeaderResult};
use crate::wx_image::{self, Scaled, WxImageData, BOX_OVERFLOW, HOTSPOT_OVERFLOW};

// gal_display_options.cpp ----------------------------------------------------------------------

#[test]
fn constructor_initializes_every_member() {
    let options = GalDisplayOptions::new();
    let m = options.members();
    assert_eq!(m.antialiasing_mode, GalAntialiasingMode::AA_NONE);
    assert_eq!(m.m_grid_style, GridStyle::DOTS);
    assert_eq!(m.m_grid_snapping, GridSnapping::ALWAYS);
    assert_eq!(m.m_grid_line_width.to_bits(), 1.0f64.to_bits());
    assert_eq!(m.m_grid_min_spacing.to_bits(), 10.0f64.to_bits());
    assert!(m.m_grid_show_major);
    assert!(!m.m_axes_enabled);
    assert_eq!(m.m_cross_hair_mode, CrossHairMode::SMALL_CROSS);
    assert!(!m.m_force_display_cursor);
    assert_eq!(m.m_scale_factor.to_bits(), 1.0f64.to_bits());
    assert!(options.observable.base().impl_ref().is_none());
    assert_eq!(
        options.destroy(&mut ObservableArena::new(ArenaId(9))),
        Ok(())
    );
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    None,
    Unsubscribe(u32),
    Throw,
}

struct Host {
    arena: ObservableArena,
    options: Option<GalDisplayOptions>,
    actions: Vec<(u32, Action)>,
    calls: Vec<String>,
}

impl NotifyChangedHost for Host {
    type Error = u32;

    fn wx_log_trace(&mut self, mask: &str, message: &str) -> Result<(), u32> {
        self.calls.push(alloc::format!("trace {mask} {message}"));
        Ok(())
    }

    fn parts(&mut self) -> (&mut ObservableArena, Option<&mut GalDisplayOptions>) {
        (&mut self.arena, self.options.as_mut())
    }

    fn on_gal_display_options_changed(&mut self, observer: ObserverId) -> Result<(), u32> {
        let grid = self.options.as_ref().map(|o| o.m_grid_line_width);
        self.calls
            .push(alloc::format!("observer {} {:?}", observer.0, grid));
        let action = self
            .actions
            .iter()
            .find(|(id, _)| *id == observer.0)
            .map_or(Action::None, |(_, a)| *a);
        match action {
            Action::None => Ok(()),
            Action::Unsubscribe(other) => {
                let (arena, options) = (&mut self.arena, self.options.as_mut());
                if let Some(options) = options {
                    options
                        .observable
                        .unsubscribe(arena, Some(ObserverId(other)))
                        .map_err(|_| 99_u32)?;
                }
                Ok(())
            }
            Action::Throw => Err(observer.0),
        }
    }
}

fn host_with(observers: &[u32], actions: Vec<(u32, Action)>) -> Host {
    let mut arena = ObservableArena::new(ArenaId(4));
    let mut options = GalDisplayOptions::new();
    options.m_grid_line_width = 2.5;
    for id in observers {
        options
            .observable
            .subscribe_unmanaged(&mut arena, Some(ObserverId(*id)))
            .ok();
    }
    Host {
        arena,
        options: Some(options),
        actions,
        calls: Vec::new(),
    }
}

#[test]
fn notify_changed_traces_then_notifies_in_order() {
    let mut host = host_with(&[1, 2, 3], Vec::new());
    assert_eq!(GalDisplayOptions::notify_changed(&mut host), Ok(()));
    assert_eq!(
        host.calls,
        [
            alloc::format!("trace {TRACE_GAL_DISP_OPTS} {CHANGE_NOTIFICATION}"),
            "observer 1 Some(2.5)".into(),
            "observer 2 Some(2.5)".into(),
            "observer 3 Some(2.5)".into(),
        ]
    );
}

#[test]
fn notify_changed_without_observers_only_traces() {
    let mut host = host_with(&[], Vec::new());
    assert_eq!(GalDisplayOptions::notify_changed(&mut host), Ok(()));
    assert_eq!(host.calls.len(), 1);
}

#[test]
fn notify_changed_skips_an_observer_removed_during_the_loop() {
    let mut host = host_with(&[1, 2, 3], vec![(1, Action::Unsubscribe(2))]);
    assert_eq!(GalDisplayOptions::notify_changed(&mut host), Ok(()));
    assert_eq!(host.calls.len(), 3);
    assert_eq!(
        host.calls.get(2).map(String::as_str),
        Some("observer 3 Some(2.5)")
    );
}

#[test]
fn notify_changed_rethrows_an_observer_exception() {
    let mut host = host_with(&[1, 2], vec![(1, Action::Throw)]);
    assert_eq!(
        GalDisplayOptions::notify_changed(&mut host),
        Err(NotifyChangedError::Notify(NotifyError::Observer(1)))
    );
    assert_eq!(host.calls.len(), 2);
}

// bitmap_texture.cpp ---------------------------------------------------------------------------

struct Images {
    width: i32,
    height: i32,
    data: Option<Vec<u8>>,
    alpha: Option<Vec<u8>>,
    mask: Option<[u8; 3]>,
    scaled: Vec<(i32, i32, WxImageResizeQuality)>,
}

impl Images {
    fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            data: None,
            alpha: None,
            mask: None,
            scaled: Vec::new(),
        }
    }
}

impl WxImageHost for Images {
    fn get_width(&self, _: WxImage) -> i32 {
        self.width
    }
    fn get_height(&self, _: WxImage) -> i32 {
        self.height
    }
    fn get_data(&self, _: WxImage) -> Option<&[u8]> {
        self.data.as_deref()
    }
    fn has_alpha(&self, _: WxImage) -> bool {
        self.alpha.is_some()
    }
    fn get_alpha(&self, _: WxImage) -> Option<&[u8]> {
        self.alpha.as_deref()
    }
    fn has_mask(&self, _: WxImage) -> bool {
        self.mask.is_some()
    }
    fn get_mask_red(&self, _: WxImage) -> u8 {
        self.mask.map_or(0, |m| m[0])
    }
    fn get_mask_green(&self, _: WxImage) -> u8 {
        self.mask.map_or(0, |m| m[1])
    }
    fn get_mask_blue(&self, _: WxImage) -> u8 {
        self.mask.map_or(0, |m| m[2])
    }
    fn scale(
        &mut self,
        _: WxImage,
        width: i32,
        height: i32,
        quality: WxImageResizeQuality,
    ) -> GalResult<WxImage> {
        self.scaled.push((width, height, quality));
        Ok(WxImage(100))
    }
}

#[test]
fn fit_image_to_texture_keeps_images_that_fit() {
    for (w, h, max) in [
        (10, 10, 0),
        (10, 10, -5),
        (10, 10, 10),
        (1, 1, 1),
        (4000, 9, 4000),
    ] {
        let mut host = Images::new(w, h);
        assert_eq!(
            fit_image_to_texture(&mut host, WxImage(7), max, &RecordingLog::default()),
            Ok(WxImage(7))
        );
        assert!(host.scaled.is_empty());
    }
}

#[test]
fn fit_image_to_texture_scales_with_high_quality() {
    let mut host = Images::new(8000, 2000);
    assert_eq!(
        fit_image_to_texture(&mut host, WxImage(7), 4000, &RecordingLog::default()),
        Ok(WxImage(100))
    );
    assert_eq!(host.scaled, [(4000, 1000, WxImageResizeQuality::HIGH)]);

    // 1 * 0.4 rounds to 0 and is clamped to 1.
    let mut host = Images::new(1, 10_000);
    assert_eq!(
        fit_image_to_texture(&mut host, WxImage(7), 4000, &RecordingLog::default()),
        Ok(WxImage(100))
    );
    assert_eq!(host.scaled, [(1, 4000, WxImageResizeQuality::HIGH)]);
}

#[test]
fn rgb_to_rgba_expands_pixels() {
    assert_eq!(
        rgb_to_rgba(&[1, 2, 3, 4, 5, 6], None, 2),
        Ok(vec![1, 2, 3, 255, 4, 5, 6, 255])
    );
    assert_eq!(
        rgb_to_rgba(&[1, 2, 3, 4, 5, 6, 7], Some(&[9, 8, 7]), 2),
        Ok(vec![1, 2, 3, 9, 4, 5, 6, 8])
    );
    assert_eq!(rgb_to_rgba(&[], None, 0), Ok(Vec::new()));
}

#[test]
fn rgb_to_rgba_reports_the_vector_failures_before_reading() {
    // 2^61 * 4 = 2^63 > PTRDIFF_MAX: std::length_error.
    assert_eq!(
        rgb_to_rgba(&[], None, 1 << 61),
        Err(GalError::Length {
            what: VECTOR_LENGTH_WHAT
        })
    );
    // 2^62 * 4 wraps to 0: an empty vector, then an out-of-bounds write.
    assert_eq!(
        rgb_to_rgba(&[], None, 1 << 62),
        Err(GalError::Undefined {
            operation: RGB_TO_RGBA_ACCESS
        })
    );
    // 2^60 * 4 = 2^62 bytes cannot be allocated: std::bad_alloc, before any access.
    assert_eq!(rgb_to_rgba(&[], None, 1 << 60), Err(GalError::Alloc));
    assert_eq!(rgb_to_rgba(&[], None, (1 << 54) + 1), Err(GalError::Alloc));
    // Exactly 2^56 bytes is the whole 5-level address space: std::bad_alloc too.
    assert_eq!(rgb_to_rgba(&[], None, 1 << 54), Err(GalError::Alloc));
    // Below 2^56 with short buffers and above 1 MiB: std::bad_alloc or an undefined loop,
    // depending on the reference's memory.
    assert_eq!(
        rgb_to_rgba(&[], None, (1 << 54) - 1),
        Err(GalError::Limit {
            operation: RGB_TO_RGBA_ALLOCATION
        })
    );
    assert_eq!(
        rgb_to_rgba(&[], None, 1 << 40),
        Err(GalError::Limit {
            operation: RGB_TO_RGBA_ALLOCATION
        })
    );
    assert_eq!(
        rgb_to_rgba(&[], None, (1 << 18) + 1),
        Err(GalError::Limit {
            operation: RGB_TO_RGBA_ALLOCATION
        })
    );
    assert_eq!(
        rgb_to_rgba(&[], None, 1 << 18),
        Err(GalError::Undefined {
            operation: RGB_TO_RGBA_ACCESS
        })
    );
    // A null alpha is never read; an empty non-null one is too short.
    assert_eq!(rgb_to_rgba(&[1, 2, 3], None, 1), Ok(vec![1, 2, 3, 255]));
    assert!(matches!(
        rgb_to_rgba(&[1, 2, 3], Some(&[]), 1),
        Err(GalError::Undefined { .. })
    ));
    // Short buffers.
    assert!(matches!(
        rgb_to_rgba(&[1, 2], None, 1),
        Err(GalError::Undefined { .. })
    ));
    assert!(matches!(
        rgb_to_rgba(&[1, 2, 3, 4, 5, 6], Some(&[1]), 2),
        Err(GalError::Undefined { .. })
    ));
}

#[test]
fn image_to_rgba_applies_alpha_or_mask() {
    let mut host = Images::new(2, 1);
    host.data = Some(vec![1, 2, 3, 4, 5, 6]);
    host.mask = Some([4, 5, 6]);
    assert_eq!(
        image_to_rgba(&host, WxImage(1)),
        Ok(vec![1, 2, 3, 255, 4, 5, 6, 0])
    );
    // Alpha wins over the mask.
    host.alpha = Some(vec![10, 20]);
    assert_eq!(
        image_to_rgba(&host, WxImage(1)),
        Ok(vec![1, 2, 3, 10, 4, 5, 6, 20])
    );
    // A null GetData() with pixels is an out-of-bounds read.
    host.data = None;
    assert!(matches!(
        image_to_rgba(&host, WxImage(1)),
        Err(GalError::Undefined { .. })
    ));
}

// wxImage::Scale (wxWidgets 3.2.4) -------------------------------------------------------------

fn image(width: i32, height: i32, rgb: [u8; 3]) -> WxImageData {
    let pixels = usize::try_from(width * height).unwrap_or(0);
    let data = rgb.iter().copied().cycle().take(3 * pixels).collect();
    WxImageData::new(width, height, data, None).unwrap_or_else(|| image(1, 1, rgb))
}

fn scaled(result: GalResult<Scaled>) -> WxImageData {
    assert!(matches!(result, Ok(Scaled::New(_))), "{result:?}");
    match result {
        Ok(Scaled::New(out)) => out,
        _ => image(1, 1, [0; 3]),
    }
}

#[test]
fn scale_matches_the_reviewed_reference_probe() {
    // A uniform 4x2 image fitted to 2 is box-averaged to 2x1 with the same colour.
    let out = scaled(wx_image::scale(
        &image(4, 2, [10, 20, 30]),
        2,
        1,
        WxImageResizeQuality::HIGH,
    ));
    assert_eq!((out.width(), out.height()), (2, 1));
    assert_eq!(out.data(), [10, 20, 30, 10, 20, 30]);
    assert_eq!(out.alpha(), None);
}

#[test]
fn scale_same_size_returns_the_image_and_high_selects_the_resampler() {
    assert_eq!(
        wx_image::scale(&image(3, 3, [1, 2, 3]), 3, 3, WxImageResizeQuality::HIGH),
        Ok(Scaled::Same)
    );
    assert_eq!(
        wx_image::resampler(4, 4, 2, 2, WxImageResizeQuality::HIGH),
        Some(wx_image::Resampler::Box)
    );
    assert_eq!(
        wx_image::resampler(1, 4, 1, 2, WxImageResizeQuality::HIGH),
        Some(wx_image::Resampler::Bicubic)
    );
}

#[test]
fn box_averages_with_alpha_and_truncates() {
    // Two pixels into one: (0 * 0 + 255 * 255) / 255 = 255 for red; alpha (0 + 255) / 2 = 127.
    let mut input = image(2, 2, [0; 3]);
    let data = vec![0, 0, 0, 255, 255, 255, 0, 0, 0, 255, 255, 255];
    let alpha = vec![0, 255, 0, 255];
    input = WxImageData::new(2, 2, data, Some(alpha)).unwrap_or(input);
    input.set_mask_colour(1, 2, 3);
    input.set_hotspot_x(-3);
    let out = scaled(wx_image::scale(&input, 1, 1, WxImageResizeQuality::HIGH));
    assert_eq!(out.data(), [255, 255, 255]);
    assert_eq!(out.alpha(), Some(&[127u8][..]));
    assert_eq!(out.mask(), Some([1, 2, 3]));
    // -3 * 1 / 2 truncates towards zero.
    assert_eq!((out.hotspot_x(), out.hotspot_y()), (Some(-1), None));
}

#[test]
fn bicubic_keeps_a_uniform_colour() {
    let out = scaled(wx_image::scale(
        &image(1, 7, [200, 100, 50]),
        1,
        3,
        WxImageResizeQuality::HIGH,
    ));
    assert_eq!(out.data(), [200, 100, 50, 200, 100, 50, 200, 100, 50]);
}

#[test]
fn scale_refuses_its_undefined_int_overflows() {
    // ResampleBoxPrecalc: 2^21 * (2^20) overflows int.
    let wide = image(1 << 21, 2, [0; 3]);
    assert_eq!(
        wx_image::scale(&wide, 1 << 20, 1, WxImageResizeQuality::HIGH),
        Err(GalError::Undefined {
            operation: BOX_OVERFLOW
        })
    );
    let mut spot = image(4, 4, [0; 3]);
    spot.set_hotspot_y(i32::MAX);
    assert_eq!(
        wx_image::scale(&spot, 2, 2, WxImageResizeQuality::HIGH),
        Err(GalError::Undefined {
            operation: HOTSPOT_OVERFLOW
        })
    );
}

// cursors.cpp ----------------------------------------------------------------------------------

#[test]
fn stock_cursors() {
    for (kind, value) in [
        (KiCursor::ARROW, 1),
        (KiCursor::BULLSEYE, 3),
        (KiCursor::HAND, 6),
        (KiCursor::MOVING, WX_CURSOR_MAX.0),
        (KiCursor::DEFAULT, WX_CURSOR_MAX.0),
        (KiCursor::new(-1), WX_CURSOR_MAX.0),
    ] {
        assert_eq!(get_stock_cursor(kind), WxStockCursor(value), "{kind:?}");
    }
    assert_eq!(WX_CURSOR_SIZING, WxStockCursor(22));
}

#[test]
fn cursor_table_is_the_pinned_one() {
    assert_eq!(CURSOR_DEFS.len(), 24);
    assert_eq!(xpm_name(XpmId(1)), Some("voltage_probe_xpm"));
    assert_eq!(xpm_name(XpmId(48)), Some("cursor_place_black64_xpm"));
    assert_eq!(xpm_name(XpmId(0)), None);
    assert_eq!(xpm_name(XpmId(49)), None);
}

#[derive(Default)]
struct Toolkit {
    calls: Vec<String>,
    next: u64,
    fail_at: Option<usize>,
}

impl Toolkit {
    fn record(&mut self, call: String) -> HeaderResult<()> {
        self.calls.push(call);
        if Some(self.calls.len()) == self.fail_at {
            return Err(HeaderError::Undefined {
                operation: "thrown",
            });
        }
        Ok(())
    }
}

impl CursorHost for Toolkit {
    fn wx_image_from_xpm(&mut self, xpm: XpmId) -> HeaderResult<WxImage> {
        self.record(alloc::format!("image {}", xpm_name(xpm).unwrap_or("?")))?;
        self.next += 1;
        Ok(WxImage(self.next))
    }
    fn wx_image_set_option(
        &mut self,
        image: WxImage,
        name: &'static str,
        value: i32,
    ) -> HeaderResult<()> {
        self.record(alloc::format!("option {} {name} {value}", image.0))
    }
    fn wx_cursor_from_image(&mut self, image: WxImage) -> HeaderResult<WxCursor> {
        self.record(alloc::format!("cursor {}", image.0))?;
        Ok(WxCursor(1000 + image.0))
    }
    fn wx_image_destroy(&mut self, image: WxImage) -> HeaderResult<()> {
        self.record(alloc::format!("destroy {}", image.0))
    }
    fn wx_cursor_from_stock(&mut self, stock: WxStockCursor) -> HeaderResult<WxCursor> {
        self.record(alloc::format!("stock {}", stock.0))?;
        Ok(WxCursor(5000 + u64::from(stock.0.unsigned_abs())))
    }
    fn wx_null_cursor(&mut self) -> WxCursor {
        WxCursor(0)
    }
    fn wx_on_assert(&mut self, at: &CursorAssert) -> HeaderResult<()> {
        self.record(alloc::format!(
            "assert {} {} {} {}",
            at.line,
            at.function,
            at.condition,
            at.message
        ))
    }
}

struct Settings(Option<bool>);
impl PgmHost for Settings {
    fn use_custom_cursors(&mut self) -> HeaderResult<Option<bool>> {
        Ok(self.0)
    }
}

#[test]
fn constructor_builds_both_cursors_in_key_order() {
    let mut host = Toolkit::default();
    let maps = CursorMaps::construct(&mut host);
    assert!(maps.is_ok());
    let maps = maps.unwrap_or_default();
    assert_eq!(maps.m_standard_cursor_map.len(), 24);
    assert_eq!(maps.m_hidpi_cursor_map.len(), 24);
    // 48 cursors, each: image, two options, cursor, destroy.
    assert_eq!(host.calls.len(), 48 * 5);
    // MOVING (3) is the smallest key.
    assert_eq!(
        host.calls.get(..5).unwrap_or_default(),
        [
            "image cursor_select_m_black_xpm",
            "option 1 HotSpotX 1",
            "option 1 HotSpotY 1",
            "cursor 1",
            "destroy 1"
        ]
    );
    assert_eq!(
        maps.m_hidpi_cursor_map.get(&KiCursor::MOVING),
        Some(&WxCursor(1002))
    );
}

#[test]
fn constructor_checks_empty_definitions_and_falls_back_to_standard() {
    let one = [CursorDef {
        m_xpm: XpmId(1),
        m_hotspot: kicad_math::vector2wx::WxPoint::new(3, 4),
    }];
    let mut host = Toolkit::default();
    let table: [(KiCursor, &[CursorDef]); 3] = [
        (KiCursor::HAND, &[]),
        (KiCursor::ADD, &one),
        (KiCursor::ADD, &[]),
    ];
    let maps = CursorMaps::construct_from(&mut host, table);
    assert!(maps.is_ok());
    let maps = maps.unwrap_or_default();
    assert_eq!(
        host.calls.first().map(String::as_str),
        Some("assert 328 CURSOR_STORE !defs.empty() ")
    );
    assert_eq!(
        maps.m_hidpi_cursor_map.get(&KiCursor::ADD),
        maps.m_standard_cursor_map.get(&KiCursor::ADD)
    );
    assert!(!maps.m_standard_cursor_map.contains_key(&KiCursor::HAND));
}

#[test]
fn get_cursor_constructs_the_store_then_defers_at_pgm() {
    let mut store = CursorStore::new(Toolkit::default(), DeferredPgm);
    assert_eq!(
        store.get_cursor(KiCursor::PENCIL, false),
        Err(HeaderError::Unported {
            upstream: "Pgm",
            unit: PGM_UNIT
        })
    );
    assert_eq!(store.host().calls.len(), 240);
    // The store is constructed once.
    assert!(store.get_cursor_default(KiCursor::ARROW).is_err());
    assert_eq!(store.host().calls.len(), 240);
}

#[test]
fn get_cursor_continuation() {
    // Custom cursors off: the stock cursor, or the arrow.
    let mut store = CursorStore::new(Toolkit::default(), Settings(Some(false)));
    assert_eq!(store.get_cursor(KiCursor::PENCIL, true), Ok(WxCursor(5001)));
    assert_eq!(store.get_cursor(KiCursor::HAND, true), Ok(WxCursor(5006)));

    // Custom cursors on (or no settings): stock when the platform shows it, else the store.
    let mut store = CursorStore::new(Toolkit::default(), Settings(None));
    assert_eq!(
        store.get_cursor(KiCursor::BULLSEYE, false),
        Ok(WxCursor(5003))
    );
    let pencil = store.get_cursor(KiCursor::PENCIL, false);
    let pencil_hidpi = store.get_cursor(KiCursor::PENCIL, true);
    let maps = store.store().cloned().unwrap_or_default();
    assert_eq!(
        pencil.ok(),
        maps.m_standard_cursor_map.get(&KiCursor::PENCIL).copied()
    );
    assert_eq!(
        pencil_hidpi.ok(),
        maps.m_hidpi_cursor_map.get(&KiCursor::PENCIL).copied()
    );

    // A kind without a stored cursor asserts and returns wxNullCursor.
    let before = store.host().calls.len();
    assert_eq!(store.get_cursor(KiCursor::PENCIL64, false), Ok(WxCursor(0)));
    assert_eq!(
        store.host().calls.get(before).cloned(),
        Some(alloc::format!(
            "assert {ASSERT_NOT_FOUND_LINE} storeGetCursor false Could not find cursor with ID 8"
        ))
    );
}

#[test]
fn a_failed_construction_is_retried() {
    let mut store = CursorStore::new(
        Toolkit {
            fail_at: Some(3),
            ..Toolkit::default()
        },
        Settings(None),
    );
    assert_eq!(
        store.get_cursor(KiCursor::ADD, false),
        Err(HeaderError::Undefined {
            operation: "thrown"
        })
    );
    // The image of the failed cursor was still destroyed.
    assert_eq!(
        store.host().calls.last().map(String::as_str),
        Some("destroy 1")
    );
    assert!(store.store().is_none());
    assert!(store.get_cursor(KiCursor::ADD, false).is_ok());
    assert!(store.store().is_some());
}
