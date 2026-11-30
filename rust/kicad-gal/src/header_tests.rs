// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests for the `include.gal.application.pure.p001` headers.

use alloc::vec::Vec;

use kicad_core::observable::{ArenaId, ObservableArena};
use kicad_math::vector2wx::WxPoint;

use crate::bitmap_texture::{
    fit_image_to_texture, image_to_rgba, rgb_to_rgba, WxImage, BITMAP_CACHE_MAX_BYTES,
};
use crate::compositor::CompositorBase;
use crate::cursors::{CursorDef, CursorStore, CursorStoreApi, KiCursor, WxCursor, XpmId};
use crate::definitions::{RenderTarget, MAX_LAYERS_FOR_VIEW};
use crate::gal_display_options::{
    CrossHairMode, GalAntialiasingMode, GalDisplayOptions, GalDisplayOptionsMembers, GridSnapping,
    GridStyle,
};
use crate::gal_print::create_gal_print;
use crate::headers::{HeaderError, CAIRO_PRINT_UNIT, COMMON_GAL_UNIT};

fn members() -> GalDisplayOptionsMembers {
    GalDisplayOptionsMembers {
        antialiasing_mode: GalAntialiasingMode::AA_FAST,
        m_grid_style: GridStyle::LINES,
        m_grid_snapping: GridSnapping::NEVER,
        m_grid_line_width: 1.5,
        m_grid_min_spacing: 10.0,
        m_grid_show_major: true,
        m_axes_enabled: false,
        m_cross_hair_mode: CrossHairMode::FULLSCREEN_CROSS,
        m_force_display_cursor: true,
        m_scale_factor: 2.0,
    }
}

#[test]
fn constants_and_enumerators() {
    assert_eq!(BITMAP_CACHE_MAX_BYTES, 268_435_456);
    assert_eq!(MAX_LAYERS_FOR_VIEW, 2048);
    let targets: Vec<i32> = RenderTarget::NAMED.iter().map(|(_, t)| t.value()).collect();
    assert_eq!(targets, [0, 1, 2, 3, 4]);
    assert_eq!(KiCursor::NAMED.len(), 55);
    for (index, (_, cursor)) in KiCursor::NAMED.iter().enumerate() {
        assert_eq!(usize::try_from(cursor.value()), Ok(index));
    }
    assert_eq!(KiCursor::PLACE64.value(), 54);
    assert_eq!(CrossHairMode::FULLSCREEN_DIAGONAL.value(), 2);
    assert_eq!(GridStyle::NAMED.len(), 3);
}

#[test]
fn render_target_domain() {
    for v in 0..=7 {
        assert_eq!(RenderTarget::new(v).map(RenderTarget::value), Ok(v));
    }
    for v in [-1, 8, i32::MIN, i32::MAX] {
        assert!(matches!(
            RenderTarget::new(v),
            Err(HeaderError::Undefined { .. })
        ));
    }
    // A scoped enumeration holds every int.
    assert_eq!(KiCursor::new(i32::MIN).value(), i32::MIN);
}

#[test]
fn compositor_constructor() {
    assert_eq!(
        CompositorBase::new(),
        CompositorBase {
            m_width: 0,
            m_height: 0
        }
    );
}

#[test]
fn cursor_mode_and_destruction() {
    let mut arena = ObservableArena::new(ArenaId(1));
    let mut options = GalDisplayOptions::from_members(members());
    assert_eq!(options.get_cursor_mode(), CrossHairMode::FULLSCREEN_CROSS);
    options.set_cursor_mode(CrossHairMode::new(-7));
    assert_eq!(options.get_cursor_mode().value(), -7);
    let mut expected = members();
    expected.m_cross_hair_mode = CrossHairMode::new(-7);
    assert_eq!(options.members(), expected);
    assert_eq!(options.destroy(&mut arena), Ok(()));
}

struct Recorder(Vec<(KiCursor, bool)>);
impl CursorStoreApi for Recorder {
    fn get_cursor(&mut self, cursor_type: KiCursor, hidpi: bool) -> crate::HeaderResult<WxCursor> {
        self.0.push((cursor_type, hidpi));
        Ok(WxCursor(0))
    }
    fn get_stock_cursor(
        &mut self,
        _cursor_type: KiCursor,
    ) -> crate::HeaderResult<crate::cursors::WxStockCursor> {
        Ok(crate::cursors::WxStockCursor(0))
    }
}

#[test]
fn get_cursor_default_argument() {
    let mut recorder = Recorder(Vec::new());
    assert_eq!(recorder.get_cursor_default(KiCursor::HAND), Ok(WxCursor(0)));
    assert_eq!(recorder.0, [(KiCursor::HAND, false)]);
    let def = CursorDef {
        m_xpm: XpmId(3),
        m_hotspot: WxPoint::new(1, 2),
    };
    assert_eq!(def.m_hotspot, WxPoint::new(1, 2));
}

#[test]
fn deferrals_name_their_owners() {
    let common = |upstream| {
        Err::<(), _>(HeaderError::Unported {
            upstream,
            unit: COMMON_GAL_UNIT,
        })
    };
    let image = WxImage(1);
    assert_eq!(
        fit_image_to_texture(&image, 16).map(|_| ()),
        common("KIGFX::FitImageToTexture")
    );
    assert_eq!(
        rgb_to_rgba(&[1, 2, 3], None, 1).map(|_| ()),
        common("KIGFX::RgbToRgba")
    );
    assert_eq!(
        image_to_rgba(&image).map(|_| ()),
        common("KIGFX::ImageToRgba")
    );
    assert_eq!(
        CursorStore.get_cursor(KiCursor::ARROW, true).map(|_| ()),
        common("CURSOR_STORE::GetCursor")
    );
    assert_eq!(
        CursorStore.get_cursor_default(KiCursor::ARROW).map(|_| ()),
        common("CURSOR_STORE::GetCursor")
    );
    assert_eq!(
        CursorStore.get_stock_cursor(KiCursor::ARROW).map(|_| ()),
        common("CURSOR_STORE::GetStockCursor")
    );
    assert_eq!(
        GalDisplayOptions::new().map(|o| {
            let _ = o.destroy(&mut ObservableArena::new(ArenaId(2)));
        }),
        common("KIGFX::GAL_DISPLAY_OPTIONS::GAL_DISPLAY_OPTIONS")
    );
    let mut arena = ObservableArena::new(ArenaId(3));
    let mut options = GalDisplayOptions::from_members(members());
    assert_eq!(
        options.notify_changed(),
        common("KIGFX::GAL_DISPLAY_OPTIONS::NotifyChanged")
    );
    assert!(matches!(
        create_gal_print(&mut options, None),
        Err(HeaderError::Unported {
            upstream: "KIGFX::GAL_PRINT::Create",
            unit: CAIRO_PRINT_UNIT
        })
    ));
    assert_eq!(options.destroy(&mut arena), Ok(()));
}
