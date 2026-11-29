// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad ellipse.h / grid_geometry.h, copyright The KiCad Developers.
//! Header-owned bodies only. Out-of-line operations retain their actual unit owners: the
//! `ELLIPSE` source bodies, including `GetPointAtAngle`, are in [`crate::ellipse`].
use crate::eda_angle::{EdaAngle, GeometryResult};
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
/// `GRID_GEOMETRY::KIND`, an `enum class` over `int`: `CARTESIAN` (0), `POLAR` (1), or any
/// other `int` value it can hold, which the out-of-line bodies reach as their `default:` branch.
///
/// The underlying `int` is the only representation and is private, so each C++ value has
/// exactly one Rust value: [`GridKind::CARTESIAN`], [`GridKind::from_underlying`]`(0)` and
/// [`GridKind::default`] are the same value, and equality compares the underlying `int`, as
/// `==` on the C++ enum does. Callers dispatch by matching the named constants.
///
/// ```compile_fail
/// // The underlying value cannot be set without from_underlying.
/// let _ = kicad_math::geometry_headers::GridKind(0);
/// ```
///
/// ```compile_fail
/// // Nor can a named value be rewritten in place.
/// let mut kind = kicad_math::geometry_headers::GridKind::CARTESIAN;
/// kind.0 = 1;
/// ```
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct GridKind(i32);
impl GridKind {
    /// `GRID_GEOMETRY::KIND::CARTESIAN`, the default.
    pub const CARTESIAN: Self = Self(0);
    /// `GRID_GEOMETRY::KIND::POLAR`.
    pub const POLAR: Self = Self(1);
    /// `static_cast<KIND>( value )`.
    pub const fn from_underlying(value: i32) -> Self {
        Self(value)
    }
    /// `static_cast<int>( kind )`.
    pub const fn underlying(self) -> i32 {
        self.0
    }
}
impl core::fmt::Debug for GridKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match *self {
            Self::CARTESIAN => f.write_str("CARTESIAN"),
            Self::POLAR => f.write_str("POLAR"),
            Self(v) => write!(f, "KIND({v})"),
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
