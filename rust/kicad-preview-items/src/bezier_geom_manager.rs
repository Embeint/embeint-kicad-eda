// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! BEZIER_GEOM_MANAGER's three header bodies. All geometry setters/getters and point
//! acceptance are source-owned by common.preview_items.application.pure.p001.
use crate::multistep_geom_manager::{
    MultistepGeomManager, MultistepGeomManagerExt, MultistepState,
};
use crate::{unported, PreviewResult, ViewError};
use kicad_math::Vector2I;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BezierMembers {
    pub base: MultistepState,
    pub start: Vector2I,
    pub control_c1: Vector2I,
    pub end: Vector2I,
    pub control_c2: Vector2I,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BezierGeomManager {
    members: BezierMembers,
}

impl BezierGeomManager {
    pub const SET_START: i32 = 0;
    pub const SET_CONTROL1: i32 = 1;
    pub const SET_END: i32 = 2;
    pub const SET_CONTROL2: i32 = 3;
    pub const COMPLETE: i32 = 4;
    pub fn new() -> Self {
        Self::default()
    }
    /// Explicit native-corresponding state fixture, not source transition qualification.
    pub fn from_members(members: BezierMembers) -> Self {
        Self { members }
    }
    pub fn members(&self) -> &BezierMembers {
        &self.members
    }
    pub fn get_bezier_step(&self) -> PreviewResult<i32> {
        let step = self.get_step();
        if !(0..=7).contains(&step) {
            return Err(ViewError::Undefined {
                operation: "BEZIER_GEOM_MANAGER::GetStep enum cast",
            });
        }
        Ok(step)
    }
}

impl MultistepGeomManager for BezierGeomManager {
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
        // UNPORTED(common.preview_items.application.pure.p001): BEZIER_GEOM_MANAGER::acceptPoint
        unported(
            "KIGFX::PREVIEW::BEZIER_GEOM_MANAGER::acceptPoint",
            "common.preview_items.application.pure.p001",
        )
    }
}
