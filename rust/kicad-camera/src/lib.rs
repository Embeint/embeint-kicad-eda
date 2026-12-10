// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
pub mod camera;
pub mod float;
pub mod header;
pub mod matrix;
pub mod sse2;
pub const UNIT: &str = "common.gal.3d.application.ui.p001";
pub const HEADER_UNIT: &str = "include.gal.3d.application.thin.replacement.p001";
pub type Vec3 = kicad_math::vector::Vector3<f32>;
