// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Every inline body of `preview_items/two_point_geom_manager.h` at the port pin.

use kicad_math::geometry_utils::{get_vector_snapped45_i, get_vector_snapped90_i};
use kicad_math::Vector2I;

use crate::mirror_axis_item::TwoPointGeometry;
use crate::{PreviewResult, ViewError};

/// `LEADER_MODE` has fixed underlying `int`: unnamed values take SetEnd's default branch.
/// The accepted math enum supplies the named values; this wrapper also preserves casts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeaderMode(pub i32);

impl LeaderMode {
    pub const DIRECT: Self = Self(0);
    pub const DEG45: Self = Self(1);
    pub const DEG90: Self = Self(2);
}

impl From<kicad_math::geometry_utils::LeaderMode> for LeaderMode {
    fn from(value: kicad_math::geometry_utils::LeaderMode) -> Self {
        Self(value as i32)
    }
}

/// The genuine two-point manager. Reset clears only the origin-set flag: coordinates and
/// snapping survive, including an end set before the first origin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwoPointGeometryManager {
    origin: Vector2I,
    end: Vector2I,
    angle_snap: LeaderMode,
    origin_set: bool,
}

impl TwoPointGeometryManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_origin(&mut self, origin: Vector2I) {
        self.origin = origin;
        self.origin_set = true;
    }

    pub fn get_origin(&self) -> Vector2I {
        self.origin
    }

    pub fn set_end(&mut self, end: Vector2I) -> PreviewResult<()> {
        let snapped = match self.angle_snap {
            LeaderMode::DEG45 | LeaderMode::DEG90 => {
                let delta = end.try_sub(self.origin)?;
                let delta = if self.angle_snap == LeaderMode::DEG45 {
                    get_vector_snapped45_i(delta, false)
                } else {
                    get_vector_snapped90_i(delta)
                }
                .map_err(|_| ViewError::Undefined {
                    operation: "TWO_POINT_GEOMETRY_MANAGER::SetEnd snapping abs(INT_MIN)",
                })?;
                delta.try_add(self.origin)?
            }
            _ => end,
        };
        self.end = snapped;
        Ok(())
    }

    pub fn get_end(&self) -> Vector2I {
        self.end
    }

    pub fn set_angle_snap(&mut self, snap: LeaderMode) {
        self.angle_snap = snap;
    }

    pub fn get_angle_snap(&self) -> LeaderMode {
        self.angle_snap
    }

    pub fn is_reset(&self) -> bool {
        !self.origin_set
    }

    pub fn reset(&mut self) {
        self.origin_set = false;
    }

    pub fn is_empty(&self) -> bool {
        !self.origin_set || self.origin == self.end
    }
}

impl TwoPointGeometry for TwoPointGeometryManager {
    fn get_origin(&self) -> Vector2I {
        self.get_origin()
    }

    fn get_end(&self) -> Vector2I {
        self.get_end()
    }
}
