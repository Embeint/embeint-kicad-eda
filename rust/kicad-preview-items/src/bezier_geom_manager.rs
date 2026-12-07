// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! BEZIER_GEOM_MANAGER's three header bodies and all nine source definitions.
//! Geometry setters/getters and point acceptance are owned by
//! `common.preview_items.application.pure.p001` (bezier_geom_manager.cpp).
use crate::multistep_geom_manager::{
    MultistepGeomManager, MultistepGeomManagerExt, MultistepState,
};
use crate::{PreviewResult, ViewError};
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

    pub fn get_start(&self) -> Vector2I {
        self.members.start
    }
    pub fn get_control_c1(&self) -> Vector2I {
        self.members.control_c1
    }
    pub fn get_end(&self) -> Vector2I {
        self.members.end
    }
    /// The cursor stores the next curve's first control point. The current
    /// curve's second control point is its reflection about the endpoint.
    pub fn get_control_c2(&self) -> PreviewResult<Vector2I> {
        let error = |_| ViewError::Undefined {
            operation: "BEZIER_GEOM_MANAGER::GetControlC2 signed overflow",
        };
        let delta = self
            .members
            .control_c2
            .try_sub(self.members.end)
            .map_err(error)?;
        self.members.end.try_sub(delta).map_err(error)
    }
    fn set_start(&mut self, point: Vector2I) -> bool {
        self.members.start = point;
        // Prevent loops before the control points have been initialized.
        self.members.end = point;
        self.members.control_c1 = point;
        self.members.control_c2 = point;
        true
    }
    fn set_control_c1(&mut self, point: Vector2I) -> bool {
        self.members.control_c1 = point;
        self.members.end = self.members.control_c1;
        self.members.control_c2 = self.members.control_c1;
        true
    }
    fn set_end(&mut self, point: Vector2I) -> bool {
        self.members.end = point;
        self.members.control_c2 = self.members.end;
        self.members.end != self.members.start
    }
    fn set_control_c2(&mut self, point: Vector2I) -> bool {
        self.members.control_c2 = point;
        true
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
    fn accept_point(&mut self, point: Vector2I) -> PreviewResult<bool> {
        Ok(match self.get_step() {
            Self::SET_START => self.set_start(point),
            Self::SET_CONTROL1 => self.set_control_c1(point),
            Self::SET_END => self.set_end(point),
            Self::SET_CONTROL2 => self.set_control_c2(point),
            Self::COMPLETE => false,
            _ => false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kicad_math::Vector2;
    #[test]
    fn rejection_mutates_then_regresses_and_reset_retains_geometry() -> PreviewResult<()> {
        let mut m = BezierGeomManager::new();
        m.add_point(Vector2::new(1, 2), true)?;
        m.add_point(Vector2::new(3, 4), true)?;
        m.add_point(Vector2::new(1, 2), true)?;
        assert_eq!(m.get_step(), 1);
        assert_eq!(m.members.end, Vector2::new(1, 2));
        assert_eq!(m.members.control_c2, m.members.end);
        m.reset()?;
        assert_eq!(m.get_step(), 0);
        assert_eq!(m.get_control_c1(), Vector2::new(3, 4));
        assert!(m.has_geometry_changed());
        Ok(())
    }
    #[test]
    fn reflection_checks_both_subtractions_only_when_queried() -> PreviewResult<()> {
        let mut m = BezierGeomManager::from_members(BezierMembers {
            base: MultistepState::from_members(false, Vector2I::default(), 3),
            end: Vector2::new(i32::MAX, 0),
            ..BezierMembers::default()
        });
        assert!(m.accept_point(Vector2::new(i32::MIN, 0))?);
        assert!(m.get_control_c2().is_err());
        assert!(m.accept_point(Vector2::new(i32::MAX - 1, 0))?);
        assert!(m.get_control_c2().is_err());
        assert!(m.accept_point(Vector2::new(i32::MAX, 0))?);
        assert_eq!(m.get_control_c2()?, Vector2::new(i32::MAX, 0));
        Ok(())
    }
}
