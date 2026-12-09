// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad's SGI trackball routines. Copyright 1993, 1994 Silicon
// Graphics, Inc.; full permission and warranty notice: ../licenses/SGI.txt.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
use crate::{Error, Result};
use kicad_math::{
    reference_libm as lm,
    sse2::{add, div, mul, sub},
};
pub type Vec3 = kicad_math::vector::Vector3<f64>;
fn sqrt(x: f64) -> f64 {
    if x.is_nan() {
        f64::from_bits(x.to_bits() | 0x0008_0000_0000_0000)
    } else if x < 0.0 {
        f64::from_bits(0xfff8_0000_0000_0000)
    } else {
        libm::sqrt(x)
    }
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    add(add(mul(a[0], b[0]), mul(a[1], b[1])), mul(a[2], b[2]))
}
pub fn project(radius: f64, x: f64, y: f64) -> f64 {
    let d = sqrt(add(mul(x, x), mul(y, y)));
    if d < mul(radius, core::f64::consts::FRAC_1_SQRT_2) {
        sqrt(sub(mul(radius, radius), mul(d, d)))
    } else {
        let t = div(radius, f64::from(core::f32::consts::SQRT_2));
        div(mul(t, t), d)
    }
}
fn axis(a: [f64; 3], angle: f64) -> ([f64; 3], [f64; 4]) {
    let n = div(1.0, sqrt(dot(a, a)));
    let v = [mul(n, a[0]), mul(n, a[1]), mul(a[2], n)];
    let (sn, cs) = lm::sincos(div(angle, 2.0));
    (v, [mul(mul(a[0], n), sn), mul(v[1], sn), mul(sn, v[2]), cs])
}
#[allow(clippy::manual_clamp)] // Preserve the source's two comparisons, including NaNs.
pub fn rotation(x1: f64, y1: f64, x2: f64, y2: f64) -> [f64; 4] {
    if x1 == x2 && y1 == y2 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let radius = f64::from(0.8_f32);
    // Both sphere projections inline with Y squared as the first SSE2 add.
    let projection = |x: f64, y: f64| {
        let d = sqrt(add(mul(y, y), mul(x, x)));
        if d < mul(radius, core::f64::consts::FRAC_1_SQRT_2) {
            sqrt(sub(mul(radius, radius), mul(d, d)))
        } else {
            let t = div(radius, f64::from(core::f32::consts::SQRT_2));
            div(mul(t, t), d)
        }
    };
    let a = [x1, y1, projection(x1, y1)];
    let b = [x2, y2, projection(x2, y2)];
    let delta: [f64; 3] = core::array::from_fn(|i| sub(a[i], b[i]));
    let mut t = div(
        sqrt(add(
            mul(delta[2], delta[2]),
            add(mul(delta[0], delta[0]), mul(delta[1], delta[1])),
        )),
        f64::from(2.0_f32 * 0.8_f32),
    );
    if t > 1.0 {
        t = 1.0;
    }
    if t < -1.0 {
        t = -1.0;
    }
    let c = [
        sub(mul(b[1], a[2]), mul(a[1], b[2])),
        sub(mul(a[0], b[2]), mul(b[0], a[2])),
        sub(mul(a[1], b[0]), mul(a[0], b[1])),
    ];
    axis(c, mul(2.0, lm::asin(t))).1
}
fn narrow(x: f64) -> f32 {
    if x.is_nan() {
        f32::from_bits(
            ((x.to_bits() >> 32) as u32 & 0x8000_0000)
                | (((x.to_bits() & 0x000f_ffff_ffff_ffff) >> 29) as u32)
                | 0x7fc0_0000,
        )
    } else {
        x as f32
    }
}
pub fn matrix(q: [f64; 4]) -> Result<[[f32; 4]; 4]> {
    let [x, y, z, w] = q;
    let values = [
        [
            (sub(1.0, mul(2.0, add(mul(y, y), mul(z, z))))),
            (mul(2.0, sub(mul(y, x), mul(z, w)))),
            (mul(2.0, add(mul(z, x), mul(y, w)))),
            0.0,
        ],
        [
            (mul(2.0, add(mul(y, x), mul(z, w)))),
            (sub(1.0, mul(2.0, add(mul(z, z), mul(x, x))))),
            (mul(2.0, sub(mul(y, z), mul(x, w)))),
            0.0,
        ],
        [
            (mul(2.0, sub(mul(z, x), mul(y, w)))),
            (mul(2.0, add(mul(y, z), mul(x, w)))),
            (sub(1.0, mul(2.0, add(mul(y, y), mul(x, x))))),
            0.0,
        ],
        [0.0, 0.0, 0.0, 1.0],
    ];
    if values
        .iter()
        .flatten()
        .any(|x| x.is_finite() && x.abs() > f64::from(f32::MAX))
    {
        return Err(Error::Undefined);
    }
    Ok(values.map(|row| row.map(narrow)))
}
/// A bounded caller-owned double arena preserves even partially overlapping
/// pointer ranges. Source loops read each component at its original sequence point.
#[derive(Clone, Debug)]
pub struct Memory {
    values: Vec<f64>,
    additions: u8,
}
impl Memory {
    pub fn new(values: Vec<f64>) -> Result<Self> {
        if values.len() > 1024 {
            return Err(Error::Limit);
        }
        Ok(Self {
            values,
            additions: 0,
        })
    }
    pub fn values(&self) -> &[f64] {
        &self.values
    }
    fn range(&self, i: usize, n: usize) -> Result<()> {
        if i.checked_add(n).is_some_and(|e| e <= self.values.len()) {
            Ok(())
        } else {
            Err(Error::Bounds)
        }
    }
    fn read(&self, i: usize) -> Result<f64> {
        self.values.get(i).copied().ok_or(Error::Bounds)
    }
    fn write(&mut self, i: usize, x: f64) -> Result<()> {
        *self.values.get_mut(i).ok_or(Error::Bounds)? = x;
        Ok(())
    }
    fn three(&self, i: usize) -> Result<[f64; 3]> {
        self.range(i, 3)?;
        Ok([self.read(i)?, self.read(i + 1)?, self.read(i + 2)?])
    }
    fn four(&self, i: usize) -> Result<[f64; 4]> {
        self.range(i, 4)?;
        Ok([
            self.read(i)?,
            self.read(i + 1)?,
            self.read(i + 2)?,
            self.read(i + 3)?,
        ])
    }
    pub fn set(&mut self, i: usize, v: Vec3) -> Result<()> {
        self.range(i, 3)?;
        for (j, x) in [v.x, v.y, v.z].into_iter().enumerate() {
            self.write(i + j, x)?;
        }
        Ok(())
    }
    pub fn zero(&mut self, i: usize) -> Result<()> {
        self.set(i, Vec3::new(0.0, 0.0, 0.0))
    }
    pub fn copy(&mut self, a: usize, d: usize) -> Result<()> {
        self.range(a, 3)?;
        self.range(d, 3)?;
        for j in 0..3 {
            let v = self.read(a + j)?;
            self.write(d + j, v)?;
        }
        Ok(())
    }
    pub fn binary(&mut self, a: usize, b: usize, d: usize, subtract: bool) -> Result<()> {
        self.range(a, 3)?;
        self.range(b, 3)?;
        self.range(d, 3)?;
        for j in 0..3 {
            let x = self.read(a + j)?;
            let y = self.read(b + j)?;
            // The adapter's inlined X add uses the second input as destination;
            // its separately evaluated Y/Z adds keep the first input.
            self.write(
                d + j,
                if subtract {
                    sub(x, y)
                } else if j == 0 {
                    add(y, x)
                } else {
                    add(x, y)
                },
            )?;
        }
        Ok(())
    }
    pub fn cross(&mut self, a: usize, b: usize, d: usize) -> Result<()> {
        self.range(d, 3)?;
        let a = self.three(a)?;
        let b = self.three(b)?;
        let v = [
            sub(mul(b[2], a[1]), mul(a[2], b[1])),
            sub(mul(b[0], a[2]), mul(a[0], b[2])),
            sub(mul(b[1], a[0]), mul(a[1], b[0])),
        ];
        self.set(d, Vec3::new(v[0], v[1], v[2]))
    }
    pub fn dot(&self, a: usize, b: usize) -> Result<f64> {
        Ok(dot(self.three(a)?, self.three(b)?))
    }
    pub fn length(&self, a: usize) -> Result<f64> {
        let a = self.three(a)?;
        Ok(sqrt(add(
            add(mul(a[1], a[1]), mul(a[0], a[0])),
            mul(a[2], a[2]),
        )))
    }
    pub fn scale(&mut self, a: usize, f: f64) -> Result<()> {
        self.range(a, 3)?;
        for j in 0..3 {
            let x = self.read(a + j)?;
            self.write(a + j, mul(f, x))?;
        }
        Ok(())
    }
    pub fn normal(&mut self, a: usize) -> Result<()> {
        let f = div(1.0, self.length(a)?);
        self.scale(a, f)
    }
    pub fn axis(&mut self, a: usize, angle: f64, d: usize) -> Result<()> {
        self.range(a, 3)?;
        self.range(d, 4)?;
        let original = self.three(a)?;
        let n = div(1.0, sqrt(dot(original, original)));
        self.set(
            a,
            Vec3::new(
                mul(n, original[0]),
                mul(n, original[1]),
                mul(original[2], n),
            ),
        )?;
        self.copy(a, d)?;
        let y = self.read(d + 1)?;
        let z = self.read(d + 2)?;
        let (sn, cs) = lm::sincos(div(angle, 2.0));
        self.write(d, mul(mul(original[0], n), sn))?;
        self.write(d + 1, mul(y, sn))?;
        self.write(d + 2, mul(sn, z))?;
        self.write(d + 3, cs)
    }
    pub fn trackball(&mut self, d: usize, p: [f64; 4]) -> Result<()> {
        self.range(d, 4)?;
        for (j, x) in rotation(p[0], p[1], p[2], p[3]).into_iter().enumerate() {
            self.write(d + j, x)?;
        }
        Ok(())
    }
    pub fn normalize_quat(&mut self, a: usize) -> Result<()> {
        let q = self.four(a)?;
        let n = add(
            add(add(mul(q[1], q[1]), mul(q[0], q[0])), mul(q[2], q[2])),
            mul(q[3], q[3]),
        );
        for (j, x) in q.into_iter().enumerate() {
            self.write(a + j, div(x, n))?;
        }
        Ok(())
    }
    pub fn add_quats(&mut self, a: usize, b: usize, d: usize) -> Result<()> {
        self.range(d, 4)?;
        let q = self.four(a)?;
        let r = self.four(b)?;
        // GCC's packed X/Y partial sums and scalar Z use distinct destinations.
        let c = [
            sub(mul(q[2], r[1]), mul(q[1], r[2])),
            sub(mul(q[0], r[2]), mul(q[2], r[0])),
            sub(mul(q[1], r[0]), mul(r[1], q[0])),
        ];
        let out = [
            add(add(mul(r[3], q[0]), mul(r[0], q[3])), c[0]),
            add(add(mul(r[3], q[1]), mul(r[1], q[3])), c[1]),
            add(add(mul(r[2], q[3]), mul(q[2], r[3])), c[2]),
            sub(
                mul(q[3], r[3]),
                add(add(mul(r[0], q[0]), mul(q[1], r[1])), mul(r[2], q[2])),
            ),
        ];
        for (j, x) in out.into_iter().enumerate() {
            self.write(d + j, x)?;
        }
        self.additions += 1;
        if self.additions > 97 {
            self.additions = 0;
            let n = add(
                add(
                    mul(out[2], out[2]),
                    add(mul(out[0], out[0]), mul(out[1], out[1])),
                ),
                mul(out[3], out[3]),
            );
            for (j, x) in out.into_iter().enumerate() {
                self.write(d + j, div(x, n))?;
            }
        }
        Ok(())
    }
    pub fn matrix(&self, q: usize) -> Result<[[f32; 4]; 4]> {
        matrix(self.four(q)?)
    }
}
