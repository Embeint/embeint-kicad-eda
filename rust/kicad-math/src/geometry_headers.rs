// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad ellipse.h / grid_geometry.h, copyright The KiCad Developers.
//! Header-owned bodies only. Out-of-line operations retain their actual unit owners: the
//! `ELLIPSE` source bodies, including `GetPointAtAngle`, are in [`crate::ellipse`].
use crate::eda_angle::{EdaAngle, GeometryResult};
use crate::ellipse::EllipseCoord;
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
        self.point_at_angle(self.start_angle)
    }
    /// `GetArcEndPoint()`: `GetPointAtAngle( EndAngle )`.
    pub fn arc_end_point(&self) -> GeometryResult<Vector2<T>> {
        self.point_at_angle(self.end_angle)
    }
}
/// `GRID_GEOMETRY::KIND`, an `enum class` over `int`: `CARTESIAN` (0), `POLAR` (1), or any
/// other `int` value it can hold, which the out-of-line bodies reach as their `default:` branch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridKind {
    #[default]
    Cartesian,
    Polar,
    /// An underlying value other than 0 and 1 (see [`GridKind::from_underlying`]).
    Unnamed(i32),
}
impl GridKind {
    /// `static_cast<KIND>( value )`.
    pub const fn from_underlying(value: i32) -> Self {
        match value {
            0 => Self::Cartesian,
            1 => Self::Polar,
            v => Self::Unnamed(v),
        }
    }
    /// `static_cast<int>( kind )`.
    pub const fn underlying(self) -> i32 {
        match self {
            Self::Cartesian => 0,
            Self::Polar => 1,
            Self::Unnamed(v) => v,
        }
    }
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
}
