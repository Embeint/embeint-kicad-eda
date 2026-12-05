// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! The fourteen inline ARC_GEOM_MANAGER bodies. Construction/queries here are header-owned;
//! point acceptance, reset and mode/seed setters are in common/preview_items/arc_geom_manager.cpp.

use crate::coports::ArcDrawMode;
use crate::multistep_geom_manager::{
    MultistepGeomManager, MultistepGeomManagerExt, MultistepState,
};
use crate::{unported, PreviewResult, ViewError, PREVIEW_SOURCES_P001_UNIT};
use kicad_math::arc_construction::ArcSolution;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::{Vector2D, Vector2I};

/// Full member fixture; defaults are the genuine header's member initializers. Supplying
/// another value is fixture setup, never qualification of an out-of-line setter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcMembers {
    pub base: MultistepState,
    pub clockwise: bool,
    pub origin: Vector2I,
    pub radius: f64,
    pub start_angle: EdaAngle,
    pub end_angle: EdaAngle,
    pub angle_snap: bool,
    pub direction_locked: bool,
    pub mode: ArcDrawMode,
    pub points: [Vector2I; 3],
    pub direction: Vector2D,
    pub has_seed: bool,
    pub seed_is_axis: bool,
    pub axis_flipped: bool,
    pub axis: Vector2D,
    pub major: bool,
    pub solution: ArcSolution,
}

impl Default for ArcMembers {
    fn default() -> Self {
        Self {
            base: MultistepState::new(),
            clockwise: true,
            origin: Vector2I::default(),
            radius: 0.0,
            start_angle: EdaAngle::default(),
            end_angle: EdaAngle::default(),
            angle_snap: false,
            direction_locked: false,
            mode: ArcDrawMode::CENTER_START_END,
            points: [Vector2I::default(); 3],
            direction: Vector2D::default(),
            has_seed: false,
            seed_is_axis: false,
            axis_flipped: false,
            axis: Vector2D::default(),
            major: false,
            solution: ArcSolution::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArcGeomManager {
    members: ArcMembers,
}

impl ArcGeomManager {
    pub const FIRST_POINT: i32 = 0;
    pub const SECOND_POINT: i32 = 1;
    pub const THIRD_POINT: i32 = 2;
    pub const COMPLETE: i32 = 3;

    /// The empty header constructor, including genuine member/base initialization.
    pub fn new() -> Self {
        Self::default()
    }
    pub fn from_members(members: ArcMembers) -> Self {
        Self { members }
    }
    pub fn members(&self) -> &ArcMembers {
        &self.members
    }
    pub fn get_mode(&self) -> ArcDrawMode {
        self.members.mode
    }
    pub fn has_tangent_seed(&self) -> bool {
        self.members.mode == ArcDrawMode::TANGENT && self.members.has_seed
    }
    pub fn has_preview(&self) -> bool {
        !self.is_reset() || self.has_tangent_seed()
    }
    pub fn set_angle_snap(&mut self, snap: bool) {
        self.members.angle_snap = snap;
    }
    pub fn uses_exact_endpoints(&self) -> bool {
        self.members.mode != ArcDrawMode::CENTER_START_END
    }
    pub fn get_solution(&self) -> &ArcSolution {
        &self.members.solution
    }
    pub fn get_point_index(&self) -> PreviewResult<i32> {
        self.get_step()
            .checked_add(i32::from(self.has_tangent_seed()))
            .ok_or(ViewError::Undefined {
                operation: "ARC_GEOM_MANAGER::GetPointIndex overflow",
            })
    }
    pub fn get_point(&self, index: i32) -> PreviewResult<&Vector2I> {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.members.points.get(i))
            .ok_or(ViewError::Undefined {
                operation: "ARC_GEOM_MANAGER::GetPoint array index",
            })
    }
    pub fn get_tangent_direction(&self) -> &Vector2D {
        &self.members.direction
    }
    pub fn uses_direction_click(&self) -> bool {
        self.members.mode == ArcDrawMode::START_DIR_END
            || (self.members.mode == ArcDrawMode::TANGENT && !self.members.has_seed)
    }
    /// ARC_STEPS is unscoped, with representable range 0..=3. Native states outside that
    /// range are refused only when the cast is reached; the COMPLETE shortcut comes first.
    pub fn get_arc_step(&self) -> PreviewResult<i32> {
        if self.is_complete()? {
            return Ok(Self::COMPLETE);
        }
        let step = self.get_step();
        if !(0..=3).contains(&step) {
            return Err(ViewError::Undefined {
                operation: "ARC_GEOM_MANAGER::GetStep enum cast",
            });
        }
        Ok(step)
    }
}

impl MultistepGeomManager for ArcGeomManager {
    fn multistep(&self) -> &MultistepState {
        &self.members.base
    }
    fn multistep_mut(&mut self) -> &mut MultistepState {
        &mut self.members.base
    }
    fn get_max_step(&self) -> PreviewResult<i32> {
        Ok(if self.has_tangent_seed() {
            Self::SECOND_POINT
        } else {
            Self::COMPLETE
        })
    }
    fn reject_regresses(&self) -> PreviewResult<bool> {
        Ok(self.members.mode == ArcDrawMode::CENTER_START_END)
    }
    fn accept_point(&mut self, _point: Vector2I) -> PreviewResult<bool> {
        // UNPORTED(common.preview_items.application.ui.p001): ARC_GEOM_MANAGER::acceptPoint
        unported(
            "KIGFX::PREVIEW::ARC_GEOM_MANAGER::acceptPoint",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }
    fn reset(&mut self) -> PreviewResult<()> {
        // UNPORTED(common.preview_items.application.ui.p001): ARC_GEOM_MANAGER::Reset
        unported(
            "KIGFX::PREVIEW::ARC_GEOM_MANAGER::Reset",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }
}
