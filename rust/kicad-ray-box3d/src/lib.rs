// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2015-2016 Mario Luzeiro <mrluzeiro@ua.pt>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]
//! The two BBOX_3D ray-slope intersection bodies and bound reference accessors.
//! Raw fixtures initialize every scalar; construction and RAY::Init remain with
//! their original source owners. Ordered bounds and finite values are not assumed.
pub mod branches;
pub const UNIT: &str = "3d.viewer.3d_rendering.raytracing.shapes3d.application.pure.p001";
/// Three-component storage reuses the accepted canonical vector representation.
/// Only scalar field access is used; this does not claim GLM's other operations.
pub type Vec3 = kicad_math::vector::Vector3<f32>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Classification(pub i32);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
    pub inverse: Vec3,
    pub classification: Classification,
    pub ray_id: u32,
    pub negative: [u32; 3],
    pub slopes: [f32; 6],
    pub offsets: [f32; 6],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundingBox {
    min: Vec3,
    max: Vec3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    UndefinedNullOutput,
    InvalidSpecification,
}
#[derive(Clone, Copy, Debug)]
pub enum Axis {
    X,
    Y,
    Z,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum Bound {
    Min,
    Max,
}
#[derive(Clone, Copy, Debug)]
pub enum Slope {
    IByJ,
    JByI,
    KByJ,
    JByK,
    IByK,
    KByI,
}
#[derive(Clone, Copy, Debug)]
pub enum Offset {
    XY,
    XZ,
    YX,
    YZ,
    ZX,
    ZY,
}
/// A valid float output alias into a mutable box or ray. Integer members are not
/// exposed as float slots: writing those through a float pointer is undefined C++.
#[derive(Clone, Copy, Debug)]
pub enum Field {
    Min(Axis),
    Max(Axis),
    Origin(Axis),
    Direction(Axis),
    Inverse(Axis),
    Slope(Slope),
    Offset(Offset),
}
/// Protocol names are descriptive; the enum carries the safe mutable location.
#[rustfmt::skip]
pub const OUTPUT_FIELDS: &[(&str, Field)] = &[
    ("box.min.x",Field::Min(Axis::X)),("box.min.y",Field::Min(Axis::Y)),("box.min.z",Field::Min(Axis::Z)),
    ("box.max.x",Field::Max(Axis::X)),("box.max.y",Field::Max(Axis::Y)),("box.max.z",Field::Max(Axis::Z)),
    ("ray.origin.x",Field::Origin(Axis::X)),("ray.origin.y",Field::Origin(Axis::Y)),("ray.origin.z",Field::Origin(Axis::Z)),
    ("ray.direction.x",Field::Direction(Axis::X)),("ray.direction.y",Field::Direction(Axis::Y)),("ray.direction.z",Field::Direction(Axis::Z)),
    ("ray.inverse.x",Field::Inverse(Axis::X)),("ray.inverse.y",Field::Inverse(Axis::Y)),("ray.inverse.z",Field::Inverse(Axis::Z)),
    ("ray.slopes.ibyj",Field::Slope(Slope::IByJ)),("ray.slopes.jbyi",Field::Slope(Slope::JByI)),
    ("ray.slopes.kbyj",Field::Slope(Slope::KByJ)),("ray.slopes.jbyk",Field::Slope(Slope::JByK)),
    ("ray.slopes.ibyk",Field::Slope(Slope::IByK)),("ray.slopes.kbyi",Field::Slope(Slope::KByI)),
    ("ray.offsets.c_xy",Field::Offset(Offset::XY)),("ray.offsets.c_xz",Field::Offset(Offset::XZ)),
    ("ray.offsets.c_yx",Field::Offset(Offset::YX)),("ray.offsets.c_yz",Field::Offset(Offset::YZ)),
    ("ray.offsets.c_zx",Field::Offset(Offset::ZX)),("ray.offsets.c_zy",Field::Offset(Offset::ZY)),
];
#[derive(Clone, Copy, Debug)]
pub(crate) enum Check {
    Origin {
        axis: Axis,
        bound: Bound,
        greater: bool,
    },
    Linear {
        slope: Slope,
        first: (Bound, Axis),
        second: (Bound, Axis),
        offset: Offset,
        greater: bool,
    },
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Distance {
    pub bound: Bound,
    pub axis: Axis,
}
#[derive(Clone, Copy, Debug)]
pub(crate) struct Case {
    pub classification: i32,
    pub checks: &'static [Check],
    pub distances: &'static [Distance],
}
trait Components {
    fn axis(self, axis: Axis) -> f32;
}
impl Components for Vec3 {
    fn axis(self, axis: Axis) -> f32 {
        match axis {
            Axis::X => self.x,
            Axis::Y => self.y,
            Axis::Z => self.z,
        }
    }
}
impl Ray {
    fn slope(&self, s: Slope) -> f32 {
        let [i, j, k, l, m, n] = self.slopes;
        match s {
            Slope::IByJ => i,
            Slope::JByI => j,
            Slope::KByJ => k,
            Slope::JByK => l,
            Slope::IByK => m,
            Slope::KByI => n,
        }
    }
    fn offset(&self, o: Offset) -> f32 {
        let [i, j, k, l, m, n] = self.offsets;
        match o {
            Offset::XY => i,
            Offset::XZ => j,
            Offset::YX => k,
            Offset::YZ => l,
            Offset::ZX => m,
            Offset::ZY => n,
        }
    }
}
fn greater(a: f32, b: f32, is_greater: bool) -> bool {
    if is_greater {
        a > b
    } else {
        a < b
    }
}
// SSE2 scalar arithmetic keeps the first NaN operand's sign/payload, quieting it;
// otherwise invalid operations produce x86's negative indefinite NaN. Finite
// operations use correctly rounded binary32 arithmetic with no contraction.
fn selected(a: f32, b: f32, result: f32) -> f32 {
    if a.is_nan() {
        f32::from_bits(a.to_bits() | 0x0040_0000)
    } else if b.is_nan() {
        f32::from_bits(b.to_bits() | 0x0040_0000)
    } else if result.is_nan() {
        f32::from_bits(0xffc0_0000)
    } else {
        result
    }
}
fn subtract(a: f32, b: f32) -> f32 {
    selected(a, b, a - b)
}
fn multiply(a: f32, b: f32) -> f32 {
    selected(a, b, a * b)
}
fn write_axis(v: &mut Vec3, axis: Axis, value: f32) {
    match axis {
        Axis::X => v.x = value,
        Axis::Y => v.y = value,
        Axis::Z => v.z = value,
    }
}
impl Field {
    fn read(self, bounds: &BoundingBox, ray: &Ray) -> f32 {
        match self {
            Field::Min(a) => bounds.min.axis(a),
            Field::Max(a) => bounds.max.axis(a),
            Field::Origin(a) => ray.origin.axis(a),
            Field::Direction(a) => ray.direction.axis(a),
            Field::Inverse(a) => ray.inverse.axis(a),
            Field::Slope(s) => ray.slope(s),
            Field::Offset(o) => ray.offset(o),
        }
    }
    fn write(self, bounds: &mut BoundingBox, ray: &mut Ray, value: f32) {
        match self {
            Field::Min(a) => write_axis(&mut bounds.min, a, value),
            Field::Max(a) => write_axis(&mut bounds.max, a, value),
            Field::Origin(a) => write_axis(&mut ray.origin, a, value),
            Field::Direction(a) => write_axis(&mut ray.direction, a, value),
            Field::Inverse(a) => write_axis(&mut ray.inverse, a, value),
            Field::Slope(s) => {
                let [a, b, c, d, e, f] = &mut ray.slopes;
                *match s {
                    Slope::IByJ => a,
                    Slope::JByI => b,
                    Slope::KByJ => c,
                    Slope::JByK => d,
                    Slope::IByK => e,
                    Slope::KByI => f,
                } = value;
            }
            Field::Offset(o) => {
                let [a, b, c, d, e, f] = &mut ray.offsets;
                *match o {
                    Offset::XY => a,
                    Offset::XZ => b,
                    Offset::YX => c,
                    Offset::YZ => d,
                    Offset::ZX => e,
                    Offset::ZY => f,
                } = value;
            }
        }
    }
}
impl BoundingBox {
    /// Explicit initial state, independent of the constructors owned elsewhere.
    pub fn from_fixture(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }
    pub fn min(&self) -> &Vec3 {
        &self.min
    }
    pub fn max(&self) -> &Vec3 {
        &self.max
    }
    fn bound(&self, bound: Bound, axis: Axis) -> f32 {
        match bound {
            Bound::Min => self.min.axis(axis),
            Bound::Max => self.max.axis(axis),
        }
    }
    fn matching_case(&self, ray: &Ray) -> Option<&'static Case> {
        let case = branches::CASES
            .iter()
            .find(|c| c.classification == ray.classification.0)?;
        for check in case.checks {
            let reject = match *check {
                Check::Origin {
                    axis,
                    bound,
                    greater: g,
                } => greater(ray.origin.axis(axis), self.bound(bound, axis), g),
                Check::Linear {
                    slope,
                    first: (b1, a1),
                    second: (b2, a2),
                    offset,
                    greater: g,
                } => {
                    let value = ray.slope(slope) * self.bound(b1, a1) - self.bound(b2, a2)
                        + ray.offset(offset);
                    greater(value, 0.0, g)
                }
            };
            if reject {
                return None;
            }
        }
        Some(case)
    }
    pub fn intersect(&self, ray: &Ray) -> bool {
        self.matching_case(ray).is_some()
    }
    fn distance(&self, ray: &Ray, d: &Distance) -> f32 {
        multiply(
            subtract(self.bound(d.bound, d.axis), ray.origin.axis(d.axis)),
            ray.inverse.axis(d.axis),
        )
    }
    pub fn intersect_distance(&self, ray: &Ray, out: Option<&mut f32>) -> Result<bool, Error> {
        let Some(case) = self.matching_case(ray) else {
            return Ok(false);
        };
        let out = out.ok_or(Error::UndefinedNullOutput)?;
        let (first, rest) = case
            .distances
            .split_first()
            .ok_or(Error::InvalidSpecification)?;
        *out = self.distance(ray, first);
        for d in rest {
            let value = self.distance(ray, d);
            if value > *out {
                *out = value;
            }
        }
        Ok(true)
    }
    /// Defined C++ output aliases can mutate input float fields between distance
    /// expressions. Explicit locations preserve that order without unsafe borrows.
    pub fn intersect_distance_aliased(
        &mut self,
        ray: &mut Ray,
        field: Field,
    ) -> Result<(bool, f32), Error> {
        let Some(case) = self.matching_case(ray) else {
            return Ok((false, field.read(self, ray)));
        };
        let (first, rest) = case
            .distances
            .split_first()
            .ok_or(Error::InvalidSpecification)?;
        let value = self.distance(ray, first);
        field.write(self, ray, value);
        for d in rest {
            let value = self.distance(ray, d);
            if value > field.read(self, ray) {
                field.write(self, ray, value);
            }
        }
        Ok((true, field.read(self, ray)))
    }
}
