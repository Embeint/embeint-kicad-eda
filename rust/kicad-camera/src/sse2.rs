// SPDX-License-Identifier: GPL-3.0-or-later
//! Binary32 SSE2 operand selection, including quiet NaN bits and real indefinite.
//! As in kicad-math's binary64 support, arguments name instruction destination/source.
fn select(dst: f32, src: f32, value: f32) -> f32 {
    if dst.is_nan() {
        f32::from_bits(dst.to_bits() | 0x0040_0000)
    } else if src.is_nan() {
        f32::from_bits(src.to_bits() | 0x0040_0000)
    } else if value.is_nan() {
        f32::from_bits(0xffc0_0000)
    } else {
        value
    }
}
pub fn add(dst: f32, src: f32) -> f32 {
    select(dst, src, dst + src)
}
pub fn sub(dst: f32, src: f32) -> f32 {
    select(dst, src, dst - src)
}
pub fn mul(dst: f32, src: f32) -> f32 {
    select(dst, src, dst * src)
}
pub fn div(dst: f32, src: f32) -> f32 {
    select(dst, src, dst / src)
}
