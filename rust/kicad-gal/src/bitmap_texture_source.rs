// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Unit `common.gal.application.ui.p001`, `common/gal/bitmap_texture.cpp`: `FitImageToTexture`,
//! `RgbToRgba` and `ImageToRgba`.
//!
//! # Host values and calls
//!
//! A `wxImage` belongs to the toolkit host: [`WxImage`] identifies an image's shared data (the
//! `wxObjectRefData` a copy shares), so `return aImage;` returns the same identity. The
//! accessors these bodies read (`GetWidth`, `GetHeight`, `GetData`, `HasAlpha`, `GetAlpha`,
//! `HasMask`, `GetMask*`) and `wxImage::Scale` are [`WxImageHost`] calls; what the toolkit does
//! for an invalid image (its own assertions and fallback values) is the host's. A host serves
//! `Scale` with [`crate::wx_image`], the wxWidgets 3.2.4 code it runs. `KiROUND`'s overflow report
//! goes to the accepted `KimathLog` host.
//!
//! # Arithmetic and undefined inputs
//!
//! `size_t` is the reference's 64-bit type, so counts are `u64` on every target and
//! `aPixelCount * 4` wraps as it does there. `std::vector`'s size constructor throws
//! `std::length_error` above `max_size()` (`PTRDIFF_MAX` bytes), reported as
//! [`GalError::Length`], and `std::bad_alloc` when the allocation fails ([`GalError::Alloc`]);
//! both happen before the loop reads anything. An allocation of [`ALLOCATION_BOUND`] bytes or
//! more fails in every reference process (it is at least the whole user address space of x86-64
//! with 5-level paging, part of which the process already maps), so it is `Alloc` on every
//! target.
//!
//! Below that bound the vector is allocated before any access, so a request whose loop would
//! access outside the vector or the caller's buffers (a wrapped size, a buffer shorter than the
//! pixel count, or a null `GetData()` with pixels) is undefined only when the allocation
//! succeeds; when it fails, the reference throws `std::bad_alloc` first. Up to
//! [`RESOURCE_BOUND`] bytes the allocation is taken to succeed (the reference processes have far
//! more free memory), and the request is refused as [`GalError::Undefined`]. Between the two
//! bounds the outcome depends on the reference's address space and memory, so the request is
//! refused as [`GalError::Limit`] ([`RGB_TO_RGBA_ALLOCATION`]), and nothing is allocated. A
//! `nullptr` `aAlpha` (`None`) is never read; a non-null one (`Some`, even empty) must hold a
//! byte per pixel. A defined call allocates at most four bytes per pixel the caller's buffer
//! holds.
//!
//! `FitImageToTexture`'s `double` operations cannot produce a NaN (the guard leaves a positive
//! limit and a dimension above it, so a quotient by zero is the other operand of `std::min`),
//! so every operation has one possible result and needs no operand order.

use alloc::vec::Vec;

use kicad_math::math_util::KimathLog;

use crate::bitmap_texture::WxImage;
use crate::color4d::{GalError, GalResult};
use crate::color4d_source::ki_round;

/// `wxIMAGE_ALPHA_OPAQUE`.
pub const WX_IMAGE_ALPHA_OPAQUE: u8 = 0xff;

/// `wxIMAGE_ALPHA_TRANSPARENT`.
pub const WX_IMAGE_ALPHA_TRANSPARENT: u8 = 0;

/// `PTRDIFF_MAX`, libstdc++'s `std::vector<uint8_t>::max_size()` on the reference.
pub const VECTOR_MAX_SIZE: u64 = i64::MAX as u64;

/// The size from which the reference's allocation always fails: 2^56 bytes, the user address
/// space of x86-64 with 5-level paging (which the process's own mappings already use part of).
pub const ALLOCATION_BOUND: u64 = 1 << 56;

/// The largest allocation taken to succeed in the reference process (1 MiB): an undefined loop
/// is refused as undefined up to this size, and as [`RGB_TO_RGBA_ALLOCATION`] above it.
pub const RESOURCE_BOUND: u64 = 1 << 20;

/// The refused resource-dependent allocation of `RgbToRgba` (`std::bad_alloc` or an undefined
/// loop, depending on the reference's memory).
pub const RGB_TO_RGBA_ALLOCATION: &str = "RgbToRgba allocation";

/// `what()` of the `std::length_error` libstdc++ 13 throws from the size constructor.
pub const VECTOR_LENGTH_WHAT: &str = "cannot create std::vector larger than max_size()";

/// The refused out-of-bounds access of `RgbToRgba`'s loop.
pub const RGB_TO_RGBA_ACCESS: &str = "RgbToRgba access outside its buffers";

/// `wxImageResizeQuality` (an unscoped enumeration; wxWidgets 3.2 values).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WxImageResizeQuality(pub i32);

impl WxImageResizeQuality {
    /// `wxIMAGE_QUALITY_NEAREST`.
    pub const NEAREST: Self = Self(0);
    /// `wxIMAGE_QUALITY_BILINEAR`.
    pub const BILINEAR: Self = Self(1);
    /// `wxIMAGE_QUALITY_BICUBIC`.
    pub const BICUBIC: Self = Self(2);
    /// `wxIMAGE_QUALITY_BOX_AVERAGE`.
    pub const BOX_AVERAGE: Self = Self(3);
    /// `wxIMAGE_QUALITY_HIGH`.
    pub const HIGH: Self = Self(4);
}

/// The `wxImage` members these bodies call.
pub trait WxImageHost {
    /// `GetWidth()`.
    fn get_width(&self, image: WxImage) -> i32;
    /// `GetHeight()`.
    fn get_height(&self, image: WxImage) -> i32;
    /// `GetData()`: the packed RGB buffer, `None` for `nullptr`.
    fn get_data(&self, image: WxImage) -> Option<&[u8]>;
    /// `HasAlpha()`.
    fn has_alpha(&self, image: WxImage) -> bool;
    /// `GetAlpha()`: one byte per pixel, `None` for `nullptr`.
    fn get_alpha(&self, image: WxImage) -> Option<&[u8]>;
    /// `HasMask()`.
    fn has_mask(&self, image: WxImage) -> bool;
    /// `GetMaskRed()`.
    fn get_mask_red(&self, image: WxImage) -> u8;
    /// `GetMaskGreen()`.
    fn get_mask_green(&self, image: WxImage) -> u8;
    /// `GetMaskBlue()`.
    fn get_mask_blue(&self, image: WxImage) -> u8;
    /// `Scale( aWidth, aHeight, aQuality )`: a new image.
    ///
    /// # Errors
    /// The host's failure (the reference's exception).
    fn scale(
        &mut self,
        image: WxImage,
        width: i32,
        height: i32,
        quality: WxImageResizeQuality,
    ) -> GalResult<WxImage>;
}

/// `FitImageToTexture( aImage, aMaxTextureSize )`: `aImage` when it fits the largest texture
/// the GPU holds (no limit when `aMaxTextureSize <= 0`), else a copy scaled with
/// `wxIMAGE_QUALITY_HIGH` to fit, keeping its aspect ratio.
///
/// # Errors
/// What `KiROUND`'s overflow host or [`WxImageHost::scale`] reports.
pub fn fit_image_to_texture<H: WxImageHost + ?Sized>(
    host: &mut H,
    image: WxImage,
    max_texture_size: i32,
    log: &dyn KimathLog,
) -> GalResult<WxImage> {
    let width = host.get_width(image);
    let height = host.get_height(image);

    if max_texture_size <= 0 || (width <= max_texture_size && height <= max_texture_size) {
        return Ok(image);
    }

    let limit = f64::from(max_texture_size);
    let scale = kicad_math::util::min(limit / f64::from(width), limit / f64::from(height));

    let new_width = std_clamp(
        ki_round(f64::from(width) * scale, log)?,
        1,
        max_texture_size,
    );
    let new_height = std_clamp(
        ki_round(f64::from(height) * scale, log)?,
        1,
        max_texture_size,
    );

    host.scale(image, new_width, new_height, WxImageResizeQuality::HIGH)
}

/// `std::clamp( v, lo, hi )` for `lo <= hi` (here `1 <= aMaxTextureSize`, which the guard
/// ensures): `v < lo ? lo : hi < v ? hi : v`.
fn std_clamp(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo {
        lo
    } else if hi < v {
        hi
    } else {
        v
    }
}

/// `RgbToRgba( aRgb, aAlpha, aPixelCount )`: expand packed RGB to tightly packed RGBA, with
/// the alpha bytes of `alpha`, or opaque pixels when it is `None` (`nullptr`).
///
/// # Errors
/// [`GalError::Length`] and [`GalError::Alloc`] for the vector the reference allocates first;
/// [`GalError::Undefined`] when the loop would access outside the vector, `rgb` or `alpha`, and
/// [`GalError::Limit`] when that depends on whether the reference's allocation succeeds (see the
/// module documentation for the order).
pub fn rgb_to_rgba(rgb: &[u8], alpha: Option<&[u8]>, pixel_count: u64) -> GalResult<Vec<u8>> {
    // std::vector<uint8_t> rgba( aPixelCount * 4 ): the size_t product wraps.
    let size = pixel_count.wrapping_mul(4);

    if size > VECTOR_MAX_SIZE {
        return Err(GalError::Length {
            what: VECTOR_LENGTH_WHAT,
        });
    }

    if size >= ALLOCATION_BOUND {
        return Err(GalError::Alloc);
    }

    // The loop writes rgba[0 .. 4 * aPixelCount) and reads aRgb[0 .. 3 * aPixelCount) and
    // aAlpha[0 .. aPixelCount).
    let in_bounds = |needed: Option<u64>, available: usize| {
        needed.is_some_and(|needed| u64::try_from(available).is_ok_and(|have| needed <= have))
    };
    let fits = pixel_count.checked_mul(4) == Some(size)
        && in_bounds(pixel_count.checked_mul(3), rgb.len())
        && alpha.is_none_or(|alpha| in_bounds(Some(pixel_count), alpha.len()));

    if !fits {
        return Err(if size > RESOURCE_BOUND {
            GalError::Limit {
                operation: RGB_TO_RGBA_ALLOCATION,
            }
        } else {
            GalError::Undefined {
                operation: RGB_TO_RGBA_ACCESS,
            }
        });
    }

    let mut rgba = allocate(size)?;

    // The bounds above make the count fit usize and both buffers long enough.
    let count = usize::try_from(pixel_count).map_err(|_| GalError::Undefined {
        operation: RGB_TO_RGBA_ACCESS,
    })?;

    for (ii, px) in rgb.chunks_exact(3).take(count).enumerate() {
        rgba.extend_from_slice(px);
        let a = match alpha {
            Some(alpha) => alpha.get(ii).copied().ok_or(GalError::Undefined {
                operation: RGB_TO_RGBA_ACCESS,
            })?,
            None => WX_IMAGE_ALPHA_OPAQUE,
        };
        rgba.push(a);
    }

    Ok(rgba)
}

/// The storage of a `std::vector<uint8_t>( aSize )` whose size the caller has checked:
/// `std::bad_alloc` when it cannot be allocated. The bytes are written by the caller (the
/// reference value-initializes them and then overwrites every one).
fn allocate(size: u64) -> GalResult<Vec<u8>> {
    let bytes = usize::try_from(size).map_err(|_| GalError::Alloc)?;
    let mut storage = Vec::new();
    storage
        .try_reserve_exact(bytes)
        .map_err(|_| GalError::Alloc)?;
    Ok(storage)
}

/// `ImageToRgba( aImage )`: the pixels of `aImage` as tightly packed RGBA. Pixels take the
/// image's alpha when it has one; otherwise pixels of the mask colour are transparent when it
/// has a mask, and every pixel is opaque when it has neither.
///
/// # Errors
/// What [`rgb_to_rgba`] reports for the image's buffers.
pub fn image_to_rgba<H: WxImageHost + ?Sized>(host: &H, image: WxImage) -> GalResult<Vec<u8>> {
    // static_cast<size_t>( GetWidth() ) * GetHeight(): both converted to size_t, wrapping.
    let pixel_count = size_t(host.get_width(image)).wrapping_mul(size_t(host.get_height(image)));

    let alpha = if host.has_alpha(image) {
        Some(host.get_alpha(image).unwrap_or(&[]))
    } else {
        None
    };
    let mut rgba = rgb_to_rgba(host.get_data(image).unwrap_or(&[]), alpha, pixel_count)?;

    if !host.has_alpha(image) && host.has_mask(image) {
        let mask_red = host.get_mask_red(image);
        let mask_green = host.get_mask_green(image);
        let mask_blue = host.get_mask_blue(image);

        // rgb_to_rgba returned exactly 4 * pixelCount bytes.
        for px in rgba.chunks_exact_mut(4) {
            if let [red, green, blue, alpha] = px {
                if *red == mask_red && *green == mask_green && *blue == mask_blue {
                    *alpha = WX_IMAGE_ALPHA_TRANSPARENT;
                }
            }
        }
    }

    Ok(rgba)
}

/// `static_cast<size_t>( int )`: the value modulo 2^64.
fn size_t(value: i32) -> u64 {
    i64::from(value) as u64
}
