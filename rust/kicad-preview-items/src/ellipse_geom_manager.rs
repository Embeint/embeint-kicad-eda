// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! ELLIPSE_GEOM_MANAGER's seven header bodies. Geometric construction, GetEllipse and Reset
//! belong to common.preview_items.application.ui.p001.
use crate::multistep_geom_manager::{
    MultistepGeomManager, MultistepGeomManagerExt, MultistepState,
};
use crate::{unported, PreviewResult, ViewError, PREVIEW_SOURCES_P001_UNIT};
use kicad_math::eda_angle::{AngleUnit, EdaAngle};
use kicad_math::Vector2I;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EllipseMembers {
    pub base: MultistepState,
    pub bbox_c1: Vector2I,
    pub bbox_c2: Vector2I,
    pub center: Vector2I,
    pub major_radius: f64,
    pub minor_radius: f64,
    pub rotation: EdaAngle,
    pub start_angle: EdaAngle,
    pub end_angle: EdaAngle,
}

impl Default for EllipseMembers {
    fn default() -> Self {
        Self {
            base: MultistepState::new(),
            bbox_c1: Vector2I::default(),
            bbox_c2: Vector2I::default(),
            center: Vector2I::default(),
            major_radius: 1.0,
            minor_radius: 1.0,
            rotation: EdaAngle::default(),
            start_angle: EdaAngle::default(),
            end_angle: EdaAngle::new(360.0, AngleUnit::Degrees),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EllipseGeomManager {
    members: EllipseMembers,
}

impl EllipseGeomManager {
    pub const SET_BBOX_C1: i32 = 0;
    pub const SET_BBOX_C2: i32 = 1;
    pub const SET_START_ANGLE: i32 = 2;
    pub const SET_END_ANGLE: i32 = 3;
    pub const COMPLETE: i32 = 4;
    pub fn new() -> Self {
        Self::default()
    }
    /// Explicit native-corresponding state fixture, not source transition qualification.
    pub fn from_members(members: EllipseMembers) -> Self {
        Self { members }
    }
    pub fn members(&self) -> &EllipseMembers {
        &self.members
    }
    pub fn get_ellipse_step(&self) -> PreviewResult<i32> {
        let step = self.get_step();
        if !(0..=7).contains(&step) {
            return Err(ViewError::Undefined {
                operation: "ELLIPSE_GEOM_MANAGER::GetStep enum cast",
            });
        }
        Ok(step)
    }
    pub fn get_start_angle(&self) -> EdaAngle {
        self.members.start_angle
    }
    pub fn get_end_angle(&self) -> EdaAngle {
        self.members.end_angle
    }
    pub fn get_bbox_corner1(&self) -> Vector2I {
        self.members.bbox_c1
    }
    pub fn get_bbox_corner2(&self) -> Vector2I {
        self.members.bbox_c2
    }
}

impl MultistepGeomManager for EllipseGeomManager {
    fn multistep(&self) -> &MultistepState {
        &self.members.base
    }
    fn multistep_mut(&mut self) -> &mut MultistepState {
        &mut self.members.base
    }
    fn get_max_step(&self) -> PreviewResult<i32> {
        Ok(Self::COMPLETE)
    }
    fn accept_point(&mut self, _point: Vector2I) -> PreviewResult<bool> {
        // UNPORTED(common.preview_items.application.ui.p001): ELLIPSE_GEOM_MANAGER::acceptPoint
        unported(
            "KIGFX::PREVIEW::ELLIPSE_GEOM_MANAGER::acceptPoint",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }
    fn reset(&mut self) -> PreviewResult<()> {
        // UNPORTED(common.preview_items.application.ui.p001): ELLIPSE_GEOM_MANAGER::Reset
        unported(
            "KIGFX::PREVIEW::ELLIPSE_GEOM_MANAGER::Reset",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }
}
