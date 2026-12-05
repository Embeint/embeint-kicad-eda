// SPDX-License-Identifier: GPL-3.0-or-later
//! Behavioral checks of mutation failure ordering, stale state, borrowed references and
//! the existing caller continuation. Oracle comparisons provide independent value evidence.
#![allow(clippy::unwrap_used)]
use super::*;
use crate::arc_geom_manager::{ArcGeomManager, ArcMembers};
use crate::coports::ArcDrawMode;
use crate::multistep_geom_manager::{
    MultistepGeomManager, MultistepGeomManagerExt, MultistepState,
};
use crate::two_point_geom_manager::{LeaderMode, TwoPointGeometryManager};
use kicad_math::Vector2;
use kicad_view::view_item::{ViewItem, ViewItemBase};

#[test]
fn named_math_leader_modes_convert_without_changing_raw_values() {
    use kicad_math::geometry_utils::LeaderMode as Named;
    for (named, raw) in [(Named::Direct, 0), (Named::Deg45, 1), (Named::Deg90, 2)] {
        assert_eq!(LeaderMode::from(named), LeaderMode(raw));
    }
    assert_eq!(ArcDrawMode::CENTER_START_END.0, 0);
    assert_eq!(ArcDrawMode::START_END_MID.0, 1);
    assert_eq!(ArcDrawMode::START_END_CENTER.0, 2);
    assert_eq!(ArcDrawMode::TANGENT.0, 3);
    assert_eq!(ArcDrawMode::START_DIR_END.0, 4);
}

#[test]
fn reset_keeps_coordinates_and_snap_for_the_next_origin() {
    let mut m = TwoPointGeometryManager::new();
    m.set_origin(Vector2::new(5, 7));
    m.set_angle_snap(LeaderMode::DEG45);
    m.set_end(Vector2::new(8, 9)).unwrap();
    let prior = m.get_end();
    m.reset();
    assert!(m.is_reset());
    assert!(m.is_empty());
    assert_eq!(m.get_origin(), Vector2::new(5, 7));
    assert_eq!(m.get_end(), prior);
    assert_eq!(m.get_angle_snap(), LeaderMode::DEG45);
    m.set_origin(prior);
    assert!(m.is_empty());
    m.set_end(Vector2::new(prior.x + 20, prior.y + 3)).unwrap();
    assert_eq!(m.get_end(), Vector2::new(prior.x + 20, prior.y));
}

#[test]
fn failed_snap_does_not_commit_an_endpoint() {
    let mut m = TwoPointGeometryManager::new();
    m.set_end(Vector2::new(10, 20)).unwrap();
    m.set_origin(Vector2::new(i32::MAX - 1, 0));
    m.set_angle_snap(LeaderMode::DEG45);
    assert!(m.set_end(Vector2::new(i32::MAX, 2)).is_err());
    assert_eq!(m.get_end(), Vector2::new(10, 20));
    assert!(!m.is_reset());
    m.set_angle_snap(LeaderMode(i32::MIN));
    m.set_end(Vector2::new(i32::MIN, i32::MAX)).unwrap();
    assert_eq!(m.get_end(), Vector2::new(i32::MIN, i32::MAX));
}

#[test]
fn seeded_arc_uses_complete_shortcut_and_borrowed_geometry() {
    let mut m = ArcGeomManager::from_members(ArcMembers {
        base: MultistepState::from_members(false, Vector2::new(8, 9), 1),
        mode: ArcDrawMode::TANGENT,
        has_seed: true,
        ..ArcMembers::default()
    });
    assert_eq!(m.get_max_step(), Ok(1));
    assert_eq!(m.get_arc_step(), Ok(3));
    assert_eq!(m.get_point_index(), Ok(2));
    assert!(m.has_preview());
    assert!(!m.uses_direction_click());
    assert!(std::ptr::eq(m.get_solution(), &m.members().solution));
    assert!(std::ptr::eq(
        m.get_point(0).unwrap(),
        m.members().points.first().unwrap()
    ));
    m.set_angle_snap(true);
    assert_eq!(m.get_last_point(), Vector2::new(8, 9));
    assert!(!m.has_geometry_changed());
    assert!(m.get_point(-1).is_err());
}

#[test]
fn inherited_add_point_preserves_mutation_before_source_deferral() {
    let mut manager = ArcGeomManager::new();
    assert!(matches!(
        manager.add_point(Vector2::new(11, 17), true),
        Err(ViewError::Unported {
            unit: PREVIEW_SOURCES_P001_UNIT,
            ..
        })
    ));
    assert_eq!(manager.get_last_point(), Vector2::new(11, 17));
    assert_eq!(manager.get_step(), 0);
    assert!(!manager.has_geometry_changed());
}

#[test]
fn actual_two_point_manager_reaches_mirror_axis_bbox() {
    let mut m = TwoPointGeometryManager::new();
    m.set_origin(Vector2::new(7, 11));
    m.set_angle_snap(LeaderMode::DEG90);
    m.set_end(Vector2::new(-13, 4)).unwrap();
    let overlay = simple_overlay_item::SimpleOverlayItem::from_members(
        ViewItemBase::new(false, false),
        kicad_gal::Color4D::default(),
        kicad_gal::Color4D::default(),
        1.0,
    );
    let item = mirror_axis_item::MirrorAxisItem::with_overlay(overlay, &m);
    let bbox = item.view_bbox().unwrap();
    assert_eq!(bbox.origin(), Vector2::new(-13, 11));
    assert_eq!(bbox.size(), Vector2::new(20, 0));
    assert!(matches!(
        mirror_axis_item::MirrorAxisItem::new(&m),
        Err(ViewError::Unported {
            unit: PREVIEW_SOURCES_P002_UNIT,
            ..
        })
    ));
}
