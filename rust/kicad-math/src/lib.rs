// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

//! Portable port of KiCad's `kimath` headers and math utility source at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//!
//! Unit `libs.kimath.include.math.application.pure.p001` owns [`matrix3x3`]
//! (`math/matrix3x3.h`: 20 definitions) and [`wide_int`] (`math/wide_int.h`: 4 definitions).
//! [`stream`] models the caller's `std::ostream` state that `operator<<` formats with.
//! [`vector`] is the canonical partial port of `VECTOR2`/`VECTOR3` from
//! `libs.kimath.include.math.application.ui.p002`, owned and audited by that unit; later ports
//! extend those types rather than adding others. `TYPE_SUPPORT.md` records the vector scope.
//!
//! The private `glibc_trig` module reproduces the reference C library's `sin`, `cos` and
//! `sincos` (glibc 2.39, baseline SSE2 variants) bit for bit without the host libm, so
//! `SetRotation` and the general `EDA_ANGLE::Sin`/`Cos` fallbacks in [`eda_angle`] give the
//! same bits natively and in WebAssembly. [`reference_libm`] exposes the raw `sin`, `cos`,
//! `acos`, `atan2`, `pow` and `fma` backends to ports in this and other crates, unchanged.
//!
//! Unit `libs.kimath.include.geometry.application.ui.p001` owns [`eda_angle`]
//! (`geometry/eda_angle.h`), [`geometry_headers`] (`geometry/ellipse.h`, `grid_geometry.h`)
//! and [`poly_ystripes`] (`geometry/poly_ystripes_index.h`). Unit
//! `libs.kimath.src.geometry.eda_angle.application.pure.p001` adds the out-of-line
//! `geometry/eda_angle.cpp` bodies to that type in [`eda_angle_source`].
//!
//! Unit `libs.kimath.src.geometry.arc_chord_params.application.pure.p001` owns
//! [`arc_chord_params`] (`geometry/arc_chord_params.cpp`). Unit
//! `libs.kimath.src.geometry.distribute.application.ui.p001` owns [`distribute`]
//! (`geometry/distribute.cpp`).
//!
//! Unit `libs.kimath.include.math.application.thin.replacement.p001` owns [`vector2wx`]
//! (`math/vector2wx.h`): the six wxPoint/wxSize conversions, on plain value stand-ins for
//! the two wx host boundary types.
//! Unit `libs.kimath.src.geometry.poisson_disk.application.pure.p001` owns [`poisson_disk`]
//! (`geometry/poisson_disk.cpp`), drawing from the Boost.Random port in `kicad-boost-random`.
//! Unit `include.core.application.pure.p001` owns [`mirror`] (`core/mirror.h`), including
//! the `FLIP_DIRECTION` that [`ellipse`] uses.
//! `libs.kimath.src.geometry.arc_construction.application.ui.p001` owns [`arc_construction`]
//! (`geometry/arc_construction.cpp`).
//!
//! Unit `include.application.pure.p001` owns [`base_units`] (`include/base_units.h`, the
//! `EDA_IU_SCALE` scales and `ARC_LOW_DEF`/`ARC_HIGH_DEF`), placed here so [`shape_arc`] reads
//! it without a dependency cycle; `kicad-include-base` re-exports it with that unit's other
//! headers.
//!
//! Unit `libs.kimath.src.geometry.circle.application.ui.p001` owns [`circle`]
//! (`geometry/circle.cpp`), on minimum co-ports of the `CIRCLE` members from `geometry/circle.h`
//! and of `SHAPE::MIN_PRECISION_IU`.
//!
//! Unit `libs.kimath.src.trigo.application.ui.p001` owns [`trigo`] (`trigo.cpp`). Unit
//! `libs.kimath.include.application.ui.p001` owns [`trigo_header`], the inline bodies of
//! `trigo.h` (its `RotatePoint` wrappers, `GetRotated`, the angle conversions and templates).
//!
//! Unit `libs.kimath.src.geometry.ellipse.application.ui.p001` owns [`ellipse`]
//! (`geometry/ellipse.cpp`), the out-of-line bodies of the header-owned
//! [`geometry_headers::Ellipse`].
//!
//! The `MATRIX3x3<double>` arithmetic is evaluated through private per-site code generated
//! from the pinned oracle binary (`generated`) on explicit SSE2 NaN selection (`sse2`); see
//! `port/findings/kimath-matrix-mixed-nan-payloads.md`.

// Lets the generated per-site code name this crate's public types as `kicad_math::...`
// exactly as the generator emits it, so the generated file stays byte-identical.
extern crate self as kicad_math;

pub mod approximation;
pub mod arc_chord_params;
pub mod arc_construction;
pub mod base_units;
pub mod circle;
pub mod convex_hull;
pub mod corner_operations;
pub mod corner_strategy;
pub mod direction45;
pub mod direction45_source;
pub mod distribute;
pub mod eda_angle;
pub mod eda_angle_source;
pub mod ellipse;
mod fp;
pub mod fracture_edge_index_utils;
pub mod geometry_headers;
pub mod geometry_predicates;
pub mod geometry_pure_headers_p002;
pub mod geometry_utils;
pub mod geometry_utils_source;
pub mod grid_geometry;
pub mod half_line;
pub mod half_line_source;
mod hypot;
pub mod intersection;
pub mod line;
pub mod line_source;
pub mod math_util;
pub mod mirror;
pub mod nearest;
pub mod oval;
pub mod oval_source;
pub mod point_types;
pub mod poisson_disk;
pub mod poly_ystripes;
pub mod seg;
pub mod seg_header;
pub mod shape;
pub mod shape_arc;
pub mod shape_arc_source;
pub mod shape_circle;
pub mod shape_compound;
pub mod shape_ellipse;
pub mod shape_file_io;
#[cfg(test)]
mod shape_file_io_tests;
pub mod shape_header_alloc;
pub mod shape_index;
pub mod shape_index_list;
pub mod shape_line_chain;
pub mod shape_line_chain_source;
pub mod shape_line_chain_source_p001;
#[cfg(test)]
mod shape_line_chain_source_p001_tests;
#[cfg(test)]
mod shape_line_chain_source_tests;
#[cfg(test)]
mod shape_line_chain_tests;
pub mod shape_poly_set;
#[cfg(test)]
mod shape_poly_set_tests;
pub mod shape_poly_tri_index;
pub mod shape_rect;
pub mod shape_segment;
pub mod shape_simple;
#[cfg(test)]
mod shape_tests;
pub mod track_width;
pub mod transform_trs;
pub mod trigo;
pub mod trigo_header;
pub mod vertex_set;

// `generated.rs` is emitter output (sha256 d24ff0f2..., from the reviewed graph locks of the
// pinned oracle; port/tools/kimath_nan/README.md). It is bound byte for byte by
// port/tools/kimath_nan/check_generated.py and the emitter's handoff check, so it is never
// edited or reformatted here. The emitter ends the file with one blank line, which rustfmt
// would remove; fixing that belongs in the emitter and a reviewed re-emission, not here.
#[rustfmt::skip]
mod generated;
pub mod box2;
mod glibc_libm;
mod glibc_trig;
pub mod matrix3x3;
pub mod reference_libm;
pub mod sse2;
pub mod stream;
pub mod util;
pub mod vector;
pub mod vector2wx;
pub mod wide_int;

pub use box2::{Box2, Box2D, Box2I, Box2IMinMax, Box2L, BoxPointOperand, OptBox2I};
pub use matrix3x3::{Matrix3x3, Matrix3x3D, MatrixElement, MatrixError};
pub use stream::{FmtFlags, StreamError, StreamInsert, StreamState, MAX_STREAM_FIELD};
pub use vector::{
    Vector2, Vector2D, Vector2I, Vector2L, Vector3, Vector3D, Vector3I, Vector3U, VectorDomainError,
};
pub use wide_int::{KiInt128, KiUint128, WideIntError};

pub mod vector_utils_source;
pub mod vertex_set_source;
