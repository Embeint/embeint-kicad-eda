// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/gal/bitmap_texture.h` (unit `include.gal.application.pure.p001`): the bitmap
//! texture budget and the image conversions the GPU canvases use.
//!
//! The three functions are only declared here; their bodies are in
//! `common/gal/bitmap_texture.cpp` (unit `common.gal.application.ui.p001`), ported in
//! [`crate::bitmap_texture_source`]: [`crate::bitmap_texture_source::fit_image_to_texture`],
//! [`crate::bitmap_texture_source::rgb_to_rgba`] and
//! [`crate::bitmap_texture_source::image_to_rgba`].

/// `BITMAP_CACHE_MAX_BYTES`: texture memory the GPU canvases may hold for placed bitmaps
/// before they evict the oldest (`256 * 1024 * 1024`, a `size_t`).
pub const BITMAP_CACHE_MAX_BYTES: u64 = 256 * 1024 * 1024;

/// The identity of a host `wxImage` (its shared image data); images belong to the toolkit host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WxImage(pub u64);
