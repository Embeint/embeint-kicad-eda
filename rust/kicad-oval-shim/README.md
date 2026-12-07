<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Oval source helpers

Owns both definitions of `libs/kimath/src/geometry/oval.cpp` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7` (unit
`libs.kimath.src.geometry.oval.application.ui.p001`). Portable bodies live in
`kicad_math::oval_source`, reusing canonical segment, arc, chain, angle, point-type
and oval-flag types. There are no unavailable owned bodies or continuations.

Requests use `{"op":"key_points","a":[x,y],"b":[x,y],"width":int32,"flags":uint32}`
or `{"op":"chain","a":[x,y],"b":[x,y],"width":int32}`. Key-point requests optionally
set `diagnostic_host:true` to record and continue wx overflow logging. Production
calls retain the actual owner deferral. The borrowed segment fixture's allocator
is never called: this does not qualify its Clone/host allocation behavior.

Key-point replies preserve point order, duplicates, exact integer coordinates and
type masks. Chain replies expose every vertex, both per-vertex arc indices, arc
start/mid/end/width, closed flag, width and cached bounding box. The native adapter
calls unchanged functions in the genuine kimath archive. Its checked preflight
only refuses reached undefined arithmetic; it supplies no reply values and pauses
assertion recording. Both drivers link the new adapter archive after accepted
adapters to preserve their weak-template selection.

`ConvertToChain` implements both cap constructions, both real Append calls and
SetClosed. Polygonizing larger caps still reaches the accepted arc port's precise
`geometry_utils` owner deferral (`GetArcToSegmentCount` or
`CircleToEndSegmentDeltaRadius`); no open topic is imported. Small and zero-width
caps exercise successful chain continuations. Undefined inputs are refused,
separately from dependency deferrals and execution failures.

The public generator exercises all low-byte masks, ignored high bits, every
quadrant, cardinal/diagonal/arbitrary orientation, singleton and negative/odd/zero
widths, integer extremes, translations and fixed-seed inputs. Controls check malformed
JSON, duplicate keys, exact integer domains and precise arithmetic refusals, with
an immediate successful request after each. The distinct `oval_parity` wasm
example replays every public/control row against freshly executed native replies
without host imports. No golden or target qualification is claimed before the
hosted GCC13.3/glibc2.39/wx3.2.4 gate and separate review complete.
