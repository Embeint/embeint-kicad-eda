// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
pub mod trackball;
pub const UNIT: &str = "3d.viewer.3d_rendering.application.pure.p001";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Bounds,
    Limit,
    Undefined,
}
pub type Result<T> = core::result::Result<T, Error>;

/// COLOR_RGBA's three-byte constructor leaves alpha genuinely undefined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorRgba {
    pub rgb: [u8; 3],
    pub alpha: Option<u8>,
}
impl Default for ColorRgba {
    fn default() -> Self {
        Self::zero()
    }
}
impl ColorRgba {
    pub fn zero() -> Self {
        Self {
            rgb: [0; 3],
            alpha: Some(0),
        }
    }
    pub fn rgb(rgb: [u8; 3]) -> Self {
        Self { rgb, alpha: None }
    }
    pub fn rgba(c: [u8; 4]) -> Self {
        Self {
            rgb: [c[0], c[1], c[2]],
            alpha: Some(c[3]),
        }
    }
    fn component(x: f32) -> Result<u8> {
        let value = x * 255.0;
        // C++ converts to int before clamping; only that conversion's undefined
        // domain is refused, including NaNs and the positive 2^31 endpoint.
        if !value.is_finite() || !(-2147483648.0..2147483648.0).contains(&value) {
            return Err(Error::Undefined);
        }
        Ok((value as i32).clamp(0, 255) as u8)
    }
    pub fn float_rgb(v: kicad_math::vector::Vector3<f32>) -> Result<Self> {
        Ok(Self::rgba([
            Self::component(v.x)?,
            Self::component(v.y)?,
            Self::component(v.z)?,
            255,
        ]))
    }
    pub fn float_rgba(v: [f32; 4]) -> Result<Self> {
        Ok(Self::rgba([
            Self::component(v[0])?,
            Self::component(v[1])?,
            Self::component(v[2])?,
            Self::component(v[3])?,
        ]))
    }
    pub fn bytes(self) -> Result<[u8; 4]> {
        Ok([
            self.rgb[0],
            self.rgb[1],
            self.rgb[2],
            self.alpha.ok_or(Error::Undefined)?,
        ])
    }
    pub fn floats(self) -> Result<[f32; 4]> {
        Ok(self.bytes()?.map(|v| f32::from(v) / 255.0))
    }
    pub fn blend(colors: &[Self]) -> Result<Self> {
        if !(2..=4).contains(&colors.len()) {
            return Err(Error::Bounds);
        }
        let mut sum = [0_u32; 4];
        for c in colors {
            for (s, v) in sum.iter_mut().zip(c.bytes()?) {
                *s += u32::from(v);
            }
        }
        let n = colors.len() as u32;
        Ok(Self::rgba(sum.map(|v| (v / n) as u8)))
    }
}

/// Minimum genuine IMAGE construction coport for the two owned getters. The
/// constructor zeroes exactly the unsigned-32 product used by the C++ owner.
#[derive(Clone, Debug)]
pub struct Image {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}
impl Image {
    pub fn new(width: u32, height: u32) -> Result<Self> {
        let count = width.wrapping_mul(height) as usize;
        if count > 4 * 1024 * 1024 {
            return Err(Error::Limit);
        }
        let mut pixels = Vec::new();
        pixels.try_reserve_exact(count).map_err(|_| Error::Limit)?;
        pixels.resize(count, 0);
        Ok(Self {
            width,
            height,
            pixels,
        })
    }
    pub fn width(&self) -> u32 {
        self.width
    }
    pub fn height(&self) -> u32 {
        self.height
    }
    pub fn buffer(&self) -> &[u8] {
        &self.pixels
    }
}

/// The host owns this state instead of using the native process-global flag.
/// Each scope restores its own previous value on Drop, including non-LIFO
/// destruction. Shared ownership keeps the request-local flag alive for scopes.
#[derive(Debug)]
pub struct OrphanContext {
    active: std::rc::Rc<std::cell::Cell<bool>>,
}
impl Default for OrphanContext {
    fn default() -> Self {
        Self {
            active: std::rc::Rc::new(std::cell::Cell::new(false)),
        }
    }
}
#[derive(Debug)]
pub struct OrphanScope {
    active: std::rc::Rc<std::cell::Cell<bool>>,
    previous: bool,
}
impl Drop for OrphanScope {
    fn drop(&mut self) {
        self.active.set(self.previous);
    }
}
impl OrphanContext {
    pub fn active(&self) -> bool {
        self.active.get()
    }
    pub fn enter(&mut self) -> OrphanScope {
        let previous = self.active.replace(true);
        OrphanScope {
            active: std::rc::Rc::clone(&self.active),
            previous,
        }
    }
    pub fn leave(&mut self, scope: OrphanScope) {
        drop(scope);
    }
}
