// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/gal/bitmap_texture.h` (unit `include.gal.application.pure.p001`): the bitmap
//! texture budget and the image conversions the GPU canvases use.
//!
//! The three functions are only declared here; their bodies are in
//! `common/gal/bitmap_texture.cpp` (unit `common.gal.application.ui.p001`).

use alloc::vec::Vec;

use crate::headers::{unported, HeaderResult, COMMON_GAL_UNIT};

/// `BITMAP_CACHE_MAX_BYTES`: texture memory the GPU canvases may hold for placed bitmaps
/// before they evict the oldest (`256 * 1024 * 1024`, a `size_t`).
pub const BITMAP_CACHE_MAX_BYTES: u64 = 256 * 1024 * 1024;

/// The identity of a host `wxImage`; images belong to the toolkit host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WxImage(pub u64);

/// `FitImageToTexture( aImage, aMaxTextureSize )`: `aImage` when it fits the largest texture
/// the GPU holds (`0` if unknown), else a scaled copy keeping its aspect ratio.
///
/// # Errors
/// [`crate::HeaderError::Unported`]: defined in `common/gal/bitmap_texture.cpp`.
pub fn fit_image_to_texture(_image: &WxImage, _max_texture_size: i32) -> HeaderResult<WxImage> {
    // UNPORTED(common.gal.application.ui.p001): KIGFX::FitImageToTexture
    unported("KIGFX::FitImageToTexture", COMMON_GAL_UNIT)
}

/// `RgbToRgba( aRgb, aAlpha, aPixelCount )`: expand packed RGB to tightly packed RGBA, with
/// one alpha byte per pixel or opaque pixels when `alpha` is `None` (`nullptr`).
///
/// # Errors
/// [`crate::HeaderError::Unported`]: defined in `common/gal/bitmap_texture.cpp`.
pub fn rgb_to_rgba(
    _rgb: &[u8],
    _alpha: Option<&[u8]>,
    _pixel_count: usize,
) -> HeaderResult<Vec<u8>> {
    // UNPORTED(common.gal.application.ui.p001): KIGFX::RgbToRgba
    unported("KIGFX::RgbToRgba", COMMON_GAL_UNIT)
}

/// `ImageToRgba( aImage )`: the pixels of `aImage` as tightly packed RGBA, transparent where it
/// has alpha or a mask.
///
/// # Errors
/// [`crate::HeaderError::Unported`]: defined in `common/gal/bitmap_texture.cpp`.
pub fn image_to_rgba(_image: &WxImage) -> HeaderResult<Vec<u8>> {
    // UNPORTED(common.gal.application.ui.p001): KIGFX::ImageToRgba
    unported("KIGFX::ImageToRgba", COMMON_GAL_UNIT)
}
