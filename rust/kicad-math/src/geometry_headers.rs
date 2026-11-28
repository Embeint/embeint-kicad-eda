// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad ellipse.h / grid_geometry.h, copyright The KiCad Developers.
//! Header-owned bodies only. Out-of-line operations retain their actual unit owners: the
//! `ELLIPSE` source bodies, including `GetPointAtAngle`, are in [`crate::ellipse`].
use crate::eda_angle::{missing, EdaAngle, GeometryResult};
use crate::ellipse::EllipseCoord;
use crate::math_util::{KimathLog, PINNED_LOG};
use crate::{Vector2, Vector2D};

#[derive(Clone, Copy, Debug)]
pub struct Ellipse<T = i32> {
    pub center: Vector2<T>,
    pub major_radius: T,
    pub minor_radius: T,
    pub rotation: EdaAngle,
    pub start_angle: EdaAngle,
    pub end_angle: EdaAngle,
}
impl<T: Default> Default for Ellipse<T> {
    fn default() -> Self {
        Self {
            center: Vector2::new(T::default(), T::default()),
            major_radius: T::default(),
            minor_radius: T::default(),
            rotation: EdaAngle::default(),
            start_angle: EdaAngle::default(),
            end_angle: EdaAngle::default(),
        }
    }
}
impl<T: EllipseCoord> Ellipse<T> {
    /// `GetArcStartPoint()`: `GetPointAtAngle( StartAngle )`.
    pub fn arc_start_point(&self) -> GeometryResult<Vector2<T>> {
        self.arc_start_point_with(&PINNED_LOG)
    }
    /// [`arc_start_point`] with `log` as the wx host of its `KiROUND` overflow logs.
    pub fn arc_start_point_with(&self, log: &dyn KimathLog) -> GeometryResult<Vector2<T>> {
        self.point_at_angle_with(self.start_angle, log)
    }
    /// `GetArcEndPoint()`: `GetPointAtAngle( EndAngle )`.
    pub fn arc_end_point(&self) -> GeometryResult<Vector2<T>> {
        self.arc_end_point_with(&PINNED_LOG)
    }
    /// [`arc_end_point`] with `log` as the wx host of its `KiROUND` overflow logs.
    pub fn arc_end_point_with(&self, log: &dyn KimathLog) -> GeometryResult<Vector2<T>> {
        self.point_at_angle_with(self.end_angle, log)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridKind {
    #[default]
    Cartesian,
    Polar,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct GridGeometry {
    pub kind: GridKind,
    pub origin: Vector2D,
    pub pitch: Vector2D,
    pub orientation: f64,
    pub extent: Vector2D,
    pub priority: u32,
}
impl GridGeometry {
    pub fn takes_precedence_over(&self, other: &Self) -> GeometryResult<bool> {
        if self.priority != other.priority {
            return Ok(self.priority > other.priority);
        }
        Ok(self.area()? < other.area()?)
    }
    fn area(&self) -> GeometryResult<f64> {
        // UNPORTED(libs.kimath.src.geometry.grid_geometry.application.ui.p001): GRID_GEOMETRY::Area
        missing(
            "GRID_GEOMETRY::Area",
            "libs.kimath.src.geometry.grid_geometry.application.ui.p001",
        )
    }
}
