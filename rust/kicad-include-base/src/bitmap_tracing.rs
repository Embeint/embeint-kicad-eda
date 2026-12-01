// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/bitmap_tracing.h`: declarations only. Every function is defined in
//! `common/bitmap_tracing.cpp` (unit [`BITMAP_BUILD_VERSION_UNIT`]) and is deferred; none has a
//! default argument. `wxImage` is a host image identity, `REPORTER` a host value.

use crate::host::ImageId;
use crate::{unported, Result, BITMAP_BUILD_VERSION_UNIT};
use kicad_math::shape_poly_set::ShapePolySet;
use kicad_math::vector2wx::WxSize;

/// `wxImage ConvertImageToBilevel( const wxImage& aImage, double aThreshold, bool aInvert )`.
pub fn convert_image_to_bilevel(
    _image: ImageId,
    _threshold: f64,
    _invert: bool,
) -> Result<ImageId> {
    // UNPORTED(common.application.ui.p002): ConvertImageToBilevel
    unported("ConvertImageToBilevel", BITMAP_BUILD_VERSION_UNIT)
}

/// `wxImage MakeBilevelPreview( const wxImage& aImage, double aThreshold, bool aInvert, const
/// wxSize& aRoom )`.
pub fn make_bilevel_preview(
    _image: ImageId,
    _threshold: f64,
    _invert: bool,
    _room: &WxSize,
) -> Result<ImageId> {
    // UNPORTED(common.application.ui.p002): MakeBilevelPreview
    unported("MakeBilevelPreview", BITMAP_BUILD_VERSION_UNIT)
}

/// `SHAPE_POLY_SET TraceBilevelImage( const wxImage& aBilevelImage, double aScaleX, double
/// aScaleY, REPORTER& aReporter )`.
pub fn trace_bilevel_image<R: ?Sized>(
    _bilevel_image: ImageId,
    _scale_x: f64,
    _scale_y: f64,
    _reporter: &R,
) -> Result<ShapePolySet> {
    // UNPORTED(common.application.ui.p002): TraceBilevelImage
    unported("TraceBilevelImage", BITMAP_BUILD_VERSION_UNIT)
}
