// SPDX-License-Identifier: GPL-3.0-or-later
//! The deterministic `wxImage` code `FitImageToTexture` reaches (unit
//! `common.gal.application.ui.p001`): wxWidgets 3.2.4 `src/common/image.cpp`, `wxImage::Scale`
//! with its `ResampleBox` and `ResampleBicubic` paths, over an image value [`WxImageData`].
//!
//! No KiCad unit owns wxWidgets; like the other deterministic wx code the ports reach
//! (`kicad_kiplatform_unix::wx`), the toolkit behaviour the body observes is ported where the
//! body reaches it. A toolkit host serves its images with this model (the common/gal shim's
//! `WxImageHost`).
//!
//! # What is modelled
//!
//! An image is valid (`IsOk()`), with `width * height * 3` RGB bytes, an optional alpha byte per
//! pixel, an optional mask colour and the two cursor hot-spot options `Scale` reads
//! (`wxIMAGE_OPTION_CUR_HOTSPOT_X/Y`, set with `SetOption( name, int )`, so `GetOptionInt`
//! returns the value). `Scale` keeps the 3.2.4 order: its `wxCHECK_MSG`s, the same-size early
//! return of `*this`, the resampler `wxIMAGE_QUALITY_HIGH` selects (`ResampleBox` when both
//! dimensions shrink, else `ResampleBicubic`), the mask colour and the scaled hot spots.
//!
//! wxWidgets 3.2.9's `image.cpp` differs from 3.2.4 only in `ResampleNearest` (its two start
//! offsets) and an `IsOk()` check added to `wxImage::InitAlpha()`; neither is reached here.
//!
//! # Arithmetic and undefined inputs
//!
//! The `double` operations are those of the source, in its order; none can produce a NaN (every
//! divisor is a positive count, a non-zero alpha sum or a positive dimension), so the IEEE 754
//! results are the reference's on every target. Undefined evaluations are refused before any
//! output is produced:
//!
//! - `ResampleBoxPrecalc` accumulates `oldDim * newDim` in an `int`, which overflows above
//!   `INT_MAX` ([`BOX_OVERFLOW`]);
//! - the hot-spot product `GetOptionInt( ... ) * width` is an `int` ([`HOTSPOT_OVERFLOW`]);
//! - a `double` converted to `unsigned char` must truncate into 0..=255 ([`CHANNEL_CAST`]),
//!   checked at every conversion: `ResampleBicubic`'s spline weights can round below zero, so
//!   its sums are not bounded by the channel values a priori. (When one side keeps its size, as
//!   on `FitImageToTexture`'s path, they are; see the common/gal shim's audit.)
//!
//! `wxCHECK_MSG` failures (an invalid size, a result `Create` refuses) reach `wxOnAssert`, which
//! no unit ports; the qualities `FitImageToTexture` never passes (`NEAREST`, `BILINEAR`) are
//! typed deferrals naming this unit.

use alloc::vec::Vec;

use crate::bitmap_texture_source::WxImageResizeQuality;
use crate::color4d::{GalError, GalResult, COLOR4D_SOURCE_UNIT, WX_ON_ASSERT};

/// `wxIMAGE_OPTION_CUR_HOTSPOT_X`.
pub const WX_IMAGE_OPTION_CUR_HOTSPOT_X: &str = "HotSpotX";

/// `wxIMAGE_OPTION_CUR_HOTSPOT_Y`.
pub const WX_IMAGE_OPTION_CUR_HOTSPOT_Y: &str = "HotSpotY";

/// The `int` overflow of `ResampleBoxPrecalc`'s accumulator.
pub const BOX_OVERFLOW: &str = "wxImage::ResampleBox int overflow";

/// The `int` overflow of `Scale`'s hot-spot product.
pub const HOTSPOT_OVERFLOW: &str = "wxImage::Scale hotspot int overflow";

/// A `double` outside the range of `unsigned char` after truncation.
pub const CHANNEL_CAST: &str = "wxImage resample unsigned char conversion";

/// A valid `wxImage`'s content, as `Scale` reads and builds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WxImageData {
    width: i32,
    height: i32,
    data: Vec<u8>,
    alpha: Option<Vec<u8>>,
    mask: Option<[u8; 3]>,
    hotspot_x: Option<i32>,
    hotspot_y: Option<i32>,
}

/// What `Scale` returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scaled {
    /// `return *this;` (the new size is the image's size): the same shared image.
    Same,
    /// A new image.
    New(WxImageData),
}

impl WxImageData {
    /// A valid image: `None` unless both dimensions are positive, `width * height * 3` fits an
    /// `int` (`wxImage::Create`'s limit), `data` holds three bytes per pixel and `alpha`, when
    /// present, one.
    #[must_use]
    pub fn new(width: i32, height: i32, data: Vec<u8>, alpha: Option<Vec<u8>>) -> Option<Self> {
        let pixels = pixel_count(width, height)?;
        let rgb = pixels.checked_mul(3)?;
        if i32::try_from(rgb).is_err()
            || u64::try_from(data.len()).ok()? != rgb
            || alpha
                .as_ref()
                .is_some_and(|a| u64::try_from(a.len()).ok() != Some(pixels))
        {
            return None;
        }
        Some(Self {
            width,
            height,
            data,
            alpha,
            mask: None,
            hotspot_x: None,
            hotspot_y: None,
        })
    }

    /// `SetMaskColour( r, g, b )`.
    pub fn set_mask_colour(&mut self, red: u8, green: u8, blue: u8) {
        self.mask = Some([red, green, blue]);
    }

    /// `SetOption( wxIMAGE_OPTION_CUR_HOTSPOT_X, value )`.
    pub fn set_hotspot_x(&mut self, value: i32) {
        self.hotspot_x = Some(value);
    }

    /// `SetOption( wxIMAGE_OPTION_CUR_HOTSPOT_Y, value )`.
    pub fn set_hotspot_y(&mut self, value: i32) {
        self.hotspot_y = Some(value);
    }

    /// `GetWidth()`.
    #[must_use]
    pub fn width(&self) -> i32 {
        self.width
    }

    /// `GetHeight()`.
    #[must_use]
    pub fn height(&self) -> i32 {
        self.height
    }

    /// `GetData()`.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// `GetAlpha()` (`None` for `nullptr`; `HasAlpha()` is `alpha().is_some()`).
    #[must_use]
    pub fn alpha(&self) -> Option<&[u8]> {
        self.alpha.as_deref()
    }

    /// The mask colour when `HasMask()`.
    #[must_use]
    pub fn mask(&self) -> Option<[u8; 3]> {
        self.mask
    }

    /// `GetOptionInt( wxIMAGE_OPTION_CUR_HOTSPOT_X )` when `HasOption` is true.
    #[must_use]
    pub fn hotspot_x(&self) -> Option<i32> {
        self.hotspot_x
    }

    /// `GetOptionInt( wxIMAGE_OPTION_CUR_HOTSPOT_Y )` when `HasOption` is true.
    #[must_use]
    pub fn hotspot_y(&self) -> Option<i32> {
        self.hotspot_y
    }

    /// The RGB bytes of pixel `index` (always present: the constructor checked the length).
    fn rgb(&self, index: usize) -> [f64; 3] {
        let at = |k: usize| {
            index
                .checked_mul(3)
                .and_then(|i| i.checked_add(k))
                .and_then(|i| self.data.get(i))
                .map_or(0.0, |&b| f64::from(b))
        };
        [at(0), at(1), at(2)]
    }
}

/// `width * height` for positive dimensions.
fn pixel_count(width: i32, height: i32) -> Option<u64> {
    if width <= 0 || height <= 0 {
        return None;
    }
    u64::try_from(i64::from(width) * i64::from(height)).ok()
}

/// Which resampler `Scale` runs for `quality`; `None` for a same-size request (`*this`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resampler {
    /// `ResampleBox`.
    Box,
    /// `ResampleBicubic`.
    Bicubic,
}

/// The resampler `Scale( width, height, quality )` of a `old_width` x `old_height` image runs:
/// `None` when it returns `*this` (same size) or `quality` is not one this model ports.
#[must_use]
pub fn resampler(
    old_width: i32,
    old_height: i32,
    width: i32,
    height: i32,
    quality: WxImageResizeQuality,
) -> Option<Resampler> {
    if old_width == width && old_height == height {
        return None;
    }
    match quality {
        WxImageResizeQuality::BICUBIC => Some(Resampler::Bicubic),
        WxImageResizeQuality::BOX_AVERAGE => Some(Resampler::Box),
        WxImageResizeQuality::HIGH => Some(if width < old_width && height < old_height {
            Resampler::Box
        } else {
            Resampler::Bicubic
        }),
        _ => None,
    }
}

/// `wxImage::Scale( width, height, quality )` of a valid image.
///
/// # Errors
/// [`GalError::Undefined`] for the undefined evaluations of the module documentation,
/// [`GalError::Unported`] for `wxOnAssert` and the unported qualities, [`GalError::Alloc`] when
/// the new image cannot be allocated.
pub fn scale(
    image: &WxImageData,
    width: i32,
    height: i32,
    quality: WxImageResizeQuality,
) -> GalResult<Scaled> {
    // wxCHECK_MSG( (width > 0) && (height > 0), image, "invalid new image size" ). The old
    // size of a valid image is positive.
    if width <= 0 || height <= 0 {
        // UNPORTED(common.gal.application.ui.p001): wxOnAssert
        return Err(GalError::Unported {
            upstream: WX_ON_ASSERT,
            unit: COLOR4D_SOURCE_UNIT,
        });
    }

    if image.width == width && image.height == height {
        return Ok(Scaled::Same);
    }

    let mut scaled = match quality {
        WxImageResizeQuality::NEAREST => {
            // UNPORTED(common.gal.application.ui.p001): wxImage::ResampleNearest and ShrinkBy,
            // which FitImageToTexture never selects.
            return Err(GalError::Unported {
                upstream: "wxImage::ResampleNearest",
                unit: COLOR4D_SOURCE_UNIT,
            });
        }
        WxImageResizeQuality::BILINEAR => {
            // UNPORTED(common.gal.application.ui.p001): wxImage::ResampleBilinear, which
            // FitImageToTexture never selects.
            return Err(GalError::Unported {
                upstream: "wxImage::ResampleBilinear",
                unit: COLOR4D_SOURCE_UNIT,
            });
        }
        _ => match resampler(image.width, image.height, width, height, quality) {
            Some(Resampler::Box) => resample_box(image, width, height)?,
            Some(Resampler::Bicubic) => resample_bicubic(image, width, height)?,
            // An enumerator value outside wxImageResizeQuality: the switch has no case for it
            // and `image` stays the default (invalid) image.
            None => {
                // UNPORTED(common.gal.application.ui.p001): an invalid wxImage result.
                return Err(GalError::Unported {
                    upstream: "wxImage::Scale",
                    unit: COLOR4D_SOURCE_UNIT,
                });
            }
        },
    };

    if let Some([red, green, blue]) = image.mask {
        scaled.set_mask_colour(red, green, blue);
    }

    // ( GetOptionInt( ... ) * width ) / old_width: an int product, then a long quotient.
    let hotspot = |value: Option<i32>, new: i32, old: i32| -> GalResult<Option<i32>> {
        let Some(value) = value else {
            return Ok(None);
        };
        let product = value.checked_mul(new).ok_or(GalError::Undefined {
            operation: HOTSPOT_OVERFLOW,
        })?;
        // |product / old| <= |product|, so the long quotient fits SetOption's int.
        i32::try_from(i64::from(product) / i64::from(old))
            .map(Some)
            .map_err(|_| GalError::Undefined {
                operation: HOTSPOT_OVERFLOW,
            })
    };
    scaled.hotspot_x = hotspot(image.hotspot_x, width, image.width)?;
    scaled.hotspot_y = hotspot(image.hotspot_y, height, image.height)?;

    Ok(Scaled::New(scaled))
}

/// `wxImage ret_image( width, height, false )` with `GetData()` checked: the buffers of a new
/// image, alpha when the source has it.
fn new_image(width: i32, height: i32, with_alpha: bool) -> GalResult<WxImageData> {
    // Create refuses width * height * 3 > INT_MAX; GetData() then asserts.
    let pixels = pixel_count(width, height)
        .filter(|&p| p.checked_mul(3).is_some_and(|b| i32::try_from(b).is_ok()))
        .ok_or(
            // UNPORTED(common.gal.application.ui.p001): wxOnAssert
            GalError::Unported {
                upstream: WX_ON_ASSERT,
                unit: COLOR4D_SOURCE_UNIT,
            },
        )?;
    let pixels = usize::try_from(pixels).map_err(|_| GalError::Alloc)?;
    let data = reserve(pixels.checked_mul(3).ok_or(GalError::Alloc)?)?;
    let alpha = if with_alpha {
        Some(reserve(pixels)?)
    } else {
        None
    };
    Ok(WxImageData {
        width,
        height,
        data,
        alpha,
        mask: None,
        hotspot_x: None,
        hotspot_y: None,
    })
}

/// An empty vector with room for `n` elements.
fn reserve<T>(n: usize) -> GalResult<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| GalError::Alloc)?;
    Ok(v)
}

/// `(unsigned char)value`: truncation, defined when the truncated value is in 0..=255.
fn uchar(value: f64) -> GalResult<u8> {
    if value > -1.0 && value < 256.0 {
        Ok(value as u8)
    } else {
        Err(GalError::Undefined {
            operation: CHANNEL_CAST,
        })
    }
}

/// One `BoxPrecalc`: the source pixels `start..=end` a destination pixel averages.
#[derive(Clone, Copy)]
struct BoxPrecalc {
    start: i32,
    end: i32,
}

/// `ResampleBoxPrecalc( boxes, oldDim )` with `boxes.size() == newDim`.
fn box_precalc(old_dim: i32, new_dim: i32) -> GalResult<Vec<BoxPrecalc>> {
    // int v accumulates oldDim newDim times, reaching oldDim * newDim.
    if i64::from(old_dim) * i64::from(new_dim) > i64::from(i32::MAX) {
        return Err(GalError::Undefined {
            operation: BOX_OVERFLOW,
        });
    }
    let mut boxes = reserve(usize::try_from(new_dim).map_err(|_| GalError::Alloc)?)?;
    let mut v: i32 = 0;
    for _ in 0..new_dim {
        let start = v / new_dim;
        v += old_dim;
        let end = if v % new_dim != 0 {
            v / new_dim
        } else {
            v / new_dim - 1
        };
        boxes.push(BoxPrecalc { start, end });
    }
    Ok(boxes)
}

/// `wxImage::ResampleBox( width, height )`.
fn resample_box(image: &WxImageData, width: i32, height: i32) -> GalResult<WxImageData> {
    // ret_image is created first; the precalculation (and its overflow) runs before GetData()'s
    // check.
    let created = pixel_count(width, height)
        .is_some_and(|p| p.checked_mul(3).is_some_and(|b| i32::try_from(b).is_ok()));
    let v_precalcs = box_precalc(image.height, height)?;
    let h_precalcs = box_precalc(image.width, width)?;
    if !created {
        // UNPORTED(common.gal.application.ui.p001): wxOnAssert
        return Err(GalError::Unported {
            upstream: WX_ON_ASSERT,
            unit: COLOR4D_SOURCE_UNIT,
        });
    }
    let mut out = new_image(width, height, image.alpha.is_some())?;
    let src_width = i64::from(image.width);

    for v in &v_precalcs {
        for h in &h_precalcs {
            let averaged = f64::from((v.end - v.start + 1).saturating_mul(h.end - h.start + 1));
            let (mut sum_r, mut sum_g, mut sum_b, mut sum_a) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for j in v.start..=v.end {
                for i in h.start..=h.end {
                    let index = usize::try_from(i64::from(j) * src_width + i64::from(i))
                        .map_err(|_| GalError::Alloc)?;
                    let [r, g, b] = image.rgb(index);
                    match &image.alpha {
                        Some(alpha) => {
                            // int products (at most 255 * 255), then added to the double sums.
                            let a = alpha.get(index).map_or(0.0, |&a| f64::from(a));
                            sum_r += r * a;
                            sum_g += g * a;
                            sum_b += b * a;
                            sum_a += a;
                        }
                        None => {
                            sum_r += r;
                            sum_g += g;
                            sum_b += b;
                        }
                    }
                }
            }
            if let Some(alpha) = out.alpha.as_mut() {
                if sum_a != 0.0 {
                    out.data.push(uchar(sum_r / sum_a)?);
                    out.data.push(uchar(sum_g / sum_a)?);
                    out.data.push(uchar(sum_b / sum_a)?);
                } else {
                    out.data.extend_from_slice(&[0, 0, 0]);
                }
                alpha.push(uchar(sum_a / averaged)?);
            } else {
                out.data.push(uchar(sum_r / averaged)?);
                out.data.push(uchar(sum_g / averaged)?);
                out.data.push(uchar(sum_b / averaged)?);
            }
        }
    }
    Ok(out)
}

/// `spline_cube( value )`.
fn spline_cube(value: f64) -> f64 {
    if value <= 0.0 {
        0.0
    } else {
        value * value * value
    }
}

/// `spline_weight( value )`: `(cube(v + 2) - 4 * cube(v + 1) + 6 * cube(v) - 4 * cube(v - 1)) / 6`.
fn spline_weight(value: f64) -> f64 {
    (spline_cube(value + 2.0) - 4.0 * spline_cube(value + 1.0) + 6.0 * spline_cube(value)
        - 4.0 * spline_cube(value - 1.0))
        / 6.0
}

/// One `BicubicPrecalc`.
#[derive(Clone, Copy, Default)]
struct BicubicPrecalc {
    weight: [f64; 4],
    offset: [i32; 4],
}

/// `DoCalc( precalc, srcpixd, oldDim )` for `0 <= srcpixd <= oldDim - 1`.
fn bicubic_calc(srcpixd: f64, old_dim: i32) -> BicubicPrecalc {
    // static_cast<int>( srcpixd ): srcpixd is in [0, oldDim - 1].
    let dd = srcpixd - srcpixd.trunc();
    let mut precalc = BicubicPrecalc::default();
    for (slot, k) in (-1i32..=2).enumerate() {
        let at = srcpixd + f64::from(k);
        let offset = if at < 0.0 {
            0
        } else if at >= f64::from(old_dim) {
            old_dim - 1
        } else {
            // 0 <= at < oldDim: the truncation is an int in 0..oldDim.
            at as i32
        };
        if let Some(o) = precalc.offset.get_mut(slot) {
            *o = offset;
        }
        if let Some(w) = precalc.weight.get_mut(slot) {
            *w = spline_weight(f64::from(k) - dd);
        }
    }
    precalc
}

/// `ResampleBicubicPrecalc( aWeight, oldDim )` with `aWeight.size() == newDim`.
fn bicubic_precalc(old_dim: i32, new_dim: i32) -> GalResult<Vec<BicubicPrecalc>> {
    let mut out = reserve(usize::try_from(new_dim).map_err(|_| GalError::Alloc)?)?;
    if new_dim > 1 {
        let scale_factor = f64::from(old_dim - 1) / f64::from(new_dim - 1);
        for dst in 0..new_dim {
            out.push(bicubic_calc(f64::from(dst) * scale_factor, old_dim));
        }
    } else {
        out.push(bicubic_calc(f64::from(old_dim - 1) / 2.0, old_dim));
    }
    Ok(out)
}

/// `wxImage::ResampleBicubic( width, height )`.
fn resample_bicubic(image: &WxImageData, width: i32, height: i32) -> GalResult<WxImageData> {
    // ret_image.Create(), then GetData()'s check, then the precalculation.
    let mut out = new_image(width, height, image.alpha.is_some())?;
    let v_precalcs = bicubic_precalc(image.height, height)?;
    let h_precalcs = bicubic_precalc(image.width, width)?;
    let src_width = i64::from(image.width);

    for v in &v_precalcs {
        for h in &h_precalcs {
            let (mut sum_r, mut sum_g, mut sum_b, mut sum_a) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for (&y_offset, &v_weight) in v.offset.iter().zip(&v.weight) {
                for (&x_offset, &h_weight) in h.offset.iter().zip(&h.weight) {
                    let index =
                        usize::try_from(i64::from(y_offset) * src_width + i64::from(x_offset))
                            .map_err(|_| GalError::Alloc)?;
                    let pixel_weight = v_weight * h_weight;
                    let [r, g, b] = image.rgb(index);
                    match &image.alpha {
                        Some(alpha) => {
                            let a = alpha.get(index).map_or(0.0, |&a| f64::from(a));
                            sum_r += r * pixel_weight * a;
                            sum_g += g * pixel_weight * a;
                            sum_b += b * pixel_weight * a;
                            sum_a += a * pixel_weight;
                        }
                        None => {
                            sum_r += r * pixel_weight;
                            sum_g += g * pixel_weight;
                            sum_b += b * pixel_weight;
                        }
                    }
                }
            }
            if let Some(alpha) = out.alpha.as_mut() {
                if sum_a != 0.0 {
                    out.data.push(uchar(sum_r / sum_a + 0.5)?);
                    out.data.push(uchar(sum_g / sum_a + 0.5)?);
                    out.data.push(uchar(sum_b / sum_a + 0.5)?);
                } else {
                    out.data.extend_from_slice(&[0, 0, 0]);
                }
                alpha.push(uchar(sum_a)?);
            } else {
                out.data.push(uchar(sum_r + 0.5)?);
                out.data.push(uchar(sum_g + 0.5)?);
                out.data.push(uchar(sum_b + 0.5)?);
            }
        }
    }
    Ok(out)
}
