// SPDX-License-Identifier: GPL-3.0-or-later
//! The static `DPI_SCALING` members defined in `common/dpi_scaling.cpp`.
//!
//! The class's pure virtual interface (`GetScaleFactor`, `GetContentScaleFactor`,
//! `GetCanvasIsAutoScaled`, `SetDpiConfig`) is declared in `include/dpi_scaling.h` and
//! implemented by `DPI_SCALING_COMMON`; neither has a body in this source.

/// `double DPI_SCALING::GetMaxScaleFactor()`: `return 6.0;`.
///
/// "displays with higher than 4.0 DPI are not really going to be useful for KiCad
/// (even an 8k display would be effectively only ~1080p at 4x)".
#[must_use]
pub const fn get_max_scale_factor() -> f64 {
    6.0
}

/// `double DPI_SCALING::GetMinScaleFactor()`: `return 1.0;`.
///
/// "scales under 1.0 don't make sense from a HiDPI perspective".
#[must_use]
pub const fn get_min_scale_factor() -> f64 {
    1.0
}

/// `double DPI_SCALING::GetDefaultScaleFactor()`: `return 1.0;` ("no scaling => 1.0").
#[must_use]
pub const fn get_default_scale_factor() -> f64 {
    1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_have_the_reference_bits() {
        assert_eq!(get_max_scale_factor().to_bits(), 0x4018_0000_0000_0000);
        assert_eq!(get_min_scale_factor().to_bits(), 0x3ff0_0000_0000_0000);
        assert_eq!(get_default_scale_factor().to_bits(), 0x3ff0_0000_0000_0000);
    }
}
