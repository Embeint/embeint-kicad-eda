// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests of the item bodies the oracle cannot construct, and of the manager.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::rc::Rc;

use kicad_gal::Color4D;
use kicad_math::seg_header::Seg;
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::{Vector2, Vector2I};
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::ViewError;

use crate::angle_item::AngleItem;
use crate::assistants::{assistant_layers, ArcAssistant, GeomShape, TwoPointAssistant};
use crate::construction_geom::{ConstructionGeom, ConstructionGeomMembers};
use crate::coports::{EdaUnits, SelectionMode, LAYER_GP_OVERLAY, LAYER_SELECT_OVERLAY, PT_NONE};
use crate::mirror_axis_item::{MirrorAxisItem, TwoPointGeometry};
use crate::multistep_geom_manager::{
    MultistepGeomManager, MultistepGeomManagerExt, MultistepState,
};
use crate::ruler_item::RulerItem;
use crate::selection_area::{SelectionArea, SelectionAreaMembers, SELECTION_LAYER};
use crate::simple_overlay_item::SimpleOverlayItem;
use crate::snap_indicator::SnapIndicator;
use crate::{PREVIEW_SOURCES_P001_UNIT, PREVIEW_SOURCES_P002_UNIT};

fn p(x: i32, y: i32) -> Vector2I {
    Vector2::new(x, y)
}

fn overlay() -> SimpleOverlayItem {
    SimpleOverlayItem::from_members(
        ViewItemBase::new(false, false),
        Color4D::default(),
        Color4D::default(),
        0.0,
    )
}

fn class(item: &dyn ViewItem) -> String {
    item.get_class()
        .unwrap()
        .units()
        .iter()
        .map(|&u| char::from_u32(u as u32).unwrap())
        .collect()
}

struct Mgr {
    state: MultistepState,
    max: i32,
    accept: bool,
}

impl MultistepGeomManager for Mgr {
    fn multistep(&self) -> &MultistepState {
        &self.state
    }
    fn multistep_mut(&mut self) -> &mut MultistepState {
        &mut self.state
    }
    fn accept_point(&mut self, _pt: Vector2I) -> crate::PreviewResult<bool> {
        Ok(self.accept)
    }
    fn get_max_step(&self) -> crate::PreviewResult<i32> {
        Ok(self.max)
    }
}

#[test]
fn manager_advances_clamps_and_regresses() {
    let mut m = Mgr {
        state: MultistepState::new(),
        max: 2,
        accept: true,
    };
    assert!(m.is_reset() && !m.has_geometry_changed());
    for _ in 0..3 {
        m.add_point(p(1, 2), true).unwrap();
    }
    assert_eq!(m.get_step(), 2);
    assert!(m.is_complete().unwrap());
    m.remove_last_point().unwrap();
    assert_eq!((m.get_step(), m.get_last_point()), (1, p(1, 2)));
    m.accept = false;
    m.add_point(p(3, 4), false).unwrap();
    assert_eq!(m.get_step(), 1);
    m.add_point(p(3, 4), true).unwrap();
    assert_eq!(m.get_step(), 0);
    m.clear_geometry_changed();
    m.reset().unwrap();
    assert_eq!(m.get_last_point(), p(0, 0));
    assert!(m.has_geometry_changed());
}

#[test]
fn manager_refuses_a_negative_clamp_bound_only_when_reached() {
    let mut m = Mgr {
        state: MultistepState::new(),
        max: -1,
        accept: true,
    };
    m.add_point(p(5, 5), false).unwrap();
    assert!(!m.is_complete().unwrap());
    assert!(matches!(
        m.add_point(p(5, 5), true),
        Err(ViewError::Undefined { .. })
    ));
}

#[test]
fn constants_and_layers() {
    assert_eq!(SELECTION_LAYER, 286);
    assert_eq!(
        assistant_layers().unwrap(),
        [LAYER_SELECT_OVERLAY, LAYER_GP_OVERLAY]
    );
    assert_eq!(GeomShape(5).name(), Some("CURVE"));
    assert_eq!(GeomShape(-7).name(), None);
}

#[test]
fn item_setters_and_class_names() {
    let mut area = SelectionArea::from_members(SelectionAreaMembers {
        overlay: overlay(),
        additive: false,
        subtractive: false,
        exclusive_or: false,
        mode: SelectionMode::INSIDE_RECTANGLE,
        origin: p(0, 0),
        end: p(0, 0),
        shape_poly: ShapeLineChain::new(),
    });
    area.set_origin(p(1, 2));
    area.set_end(p(-3, 4));
    area.set_additive(true);
    area.set_exclusive_or(true);
    area.set_mode(SelectionMode(42));
    assert_eq!((area.get_origin(), area.get_end()), (p(1, 2), p(-3, 4)));
    assert_eq!(area.modifiers(), (true, false, true));
    assert_eq!(area.get_mode(), SelectionMode(42));
    assert_eq!(class(&area), "SELECTION_AREA");
    assert_eq!(
        area.view_bbox().err(),
        Some(ViewError::Unported {
            upstream: "KIGFX::PREVIEW::SELECTION_AREA::ViewBBox",
            unit: PREVIEW_SOURCES_P002_UNIT
        })
    );

    let (mgr, scale) = ((), ());
    let mut ruler = RulerItem::from_members(
        ViewItemBase::new(false, false),
        &mgr,
        &scale,
        EdaUnits::MM,
        false,
        true,
    );
    assert_eq!(ruler.shows(), (true, false));
    assert!(ruler.color().is_none());
    ruler.set_color(Color4D::default());
    ruler.update_dir(true, false);
    ruler.switch_units(EdaUnits::MILS);
    assert!(ruler.color().is_some());
    assert_eq!(
        (ruler.flips(), ruler.user_units()),
        ((true, false), EdaUnits::MILS)
    );
    assert_eq!(class(&ruler), "RULER_ITEM");

    let mut arc = ArcAssistant::from_members(
        ViewItemBase::new(false, false),
        &mgr,
        &scale,
        EdaUnits::INCH,
        true,
    );
    arc.set_units(EdaUnits(99));
    assert_eq!(arc.units(), EdaUnits(99));
    assert_eq!(
        arc.view_get_layers().unwrap(),
        [LAYER_SELECT_OVERLAY, LAYER_GP_OVERLAY]
    );
    assert_eq!(class(&arc), "ARC_ASSISTANT");
    let two = TwoPointAssistant::from_members(
        ViewItemBase::new(false, false),
        &mgr,
        EdaUnits::MM,
        GeomShape::CIRCLE,
        &scale,
    );
    assert_eq!(class(&two), "TWO_POINT_ASSISTANT");

    let mut snap = SnapIndicator::from_members(ViewItemBase::new(false, false));
    assert_eq!(snap.get_snap_types(), PT_NONE);
    snap.set_snap_types(-1);
    assert_eq!(snap.get_snap_types(), -1);

    let mut geom = ConstructionGeom::from_members(ConstructionGeomMembers {
        view_item: ViewItemBase::new(false, false),
        color: Color4D::default(),
        persistent_color: Color4D::default(),
        drawables: Vec::new(),
        snap_guides: Vec::new(),
        dimension_brackets: Vec::new(),
        snap_line: None,
    });
    assert!(!geom.has_dimension_brackets());
    geom.set_snap_line(&Seg::new(p(1, 1), p(2, 2)));
    assert!(geom.snap_line().is_some());
    geom.clear_snap_line();
    assert!(geom.snap_line().is_none());
    assert_eq!(
        geom.view_get_layers(),
        Err(ViewError::Unported {
            upstream: "KIGFX::CONSTRUCTION_GEOM::ViewGetLayers",
            unit: PREVIEW_SOURCES_P001_UNIT
        })
    );

    let points = Rc::new(7_u8);
    let mut angle = AngleItem::from_members(overlay(), Rc::downgrade(&points));
    assert_eq!(class(&angle), "SIMPLE_OVERLAY_ITEM");
    angle.set_edit_points(None);
    assert!(angle.edit_points().upgrade().is_none());
    angle.set_edit_points(Some(&points));
    assert_eq!(angle.edit_points().upgrade().as_deref(), Some(&7));
}

struct TwoPoint(Vector2I, Vector2I);

impl TwoPointGeometry for TwoPoint {
    fn get_origin(&self) -> Vector2I {
        self.0
    }
    fn get_end(&self) -> Vector2I {
        self.1
    }
}

#[test]
fn mirror_axis_bbox_normalises_and_refuses_overflow() {
    let mgr = TwoPoint(p(10, 20), p(4, 30));
    let item = MirrorAxisItem::with_overlay(overlay(), &mgr);
    let bbox = item.view_bbox().unwrap();
    assert_eq!(
        (bbox.origin(), bbox.size()),
        (p(4, 20), Vector2::new(6_i64, 10))
    );
    assert_eq!(class(&item), "MIRROR_AXIS_ITEM");
    let far = TwoPoint(p(i32::MIN, 0), p(i32::MAX, 0));
    assert!(MirrorAxisItem::with_overlay(overlay(), &far)
        .view_bbox()
        .is_err());
    assert!(matches!(
        MirrorAxisItem::new(&mgr),
        Err(ViewError::Unported { .. })
    ));
}
