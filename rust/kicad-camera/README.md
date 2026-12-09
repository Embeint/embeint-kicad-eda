<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Camera source

Canonical portable state and all 41 definitions recorded for pinned
`common/gal/3d/camera.cpp`. Vectors reuse `kicad_math::vector::Vector3<f32>`;
column-major matrices retain the scalar evaluation order of GLM 0.9.9.8 in the
GCC 13.3 SSE2 camera translation unit. This module implements that camera value
profile, including exact nonfinite words, rather than an independent general GLM API.

`VirtualCalls` supplies the original virtual reset, target reset, target capture
and interpolation hooks. Constructor reset dispatches to the base. The unrelated
abstract drag/pan operations and concrete trackball remain with their owners.
`OutputSlot` represents legal ray-output aliases to external vectors, camera
members and existing pixel samples. The origin write precedes the direction
calculation and can change its inputs.

Focal length is `None` until the original perspective branch initializes it;
orthographic rebuilds and reset retain any previous value. Matrix setters retain
the original stale derived state. Base interpolation remains unclamped and
ignores the interpolation mode, as the source does.

Target sine/cosine/sincos/tangent use the actual glibc 2.39 scalar algorithms.
Square root reuses the already locked GPL-compatible `libm = 0.2.16`. The
glibc sources are used under LGPL 2.1 section 3's GPL conversion; their FSF and
Sun notices and the full licence are retained. GLM's Expat grant is retained in
`licenses/GLM-COPYRIGHT`.

The core checks sample indices, allocation and numeric nonprogress and returns
typed errors. The JSON harness separately bounds positive dimensions to 512,
programs to 64 operations and normalization to one million repeated steps.
These are explicit harness/resource limits, not claims of C++ undefined behavior.
See `port/findings/camera-source.md` for coverage, protocol and qualification.
