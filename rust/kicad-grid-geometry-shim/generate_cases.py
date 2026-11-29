#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the grid_geometry.cpp source unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/grid-geometry-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined Snap evaluation or a malformed input). No result is written anywhere.

Only Snap has undefined operations: static_cast<int> of a NaN or of a value whose truncation
leaves the int range, -INT_MIN, and a std::clamp whose upper bound is below its lower bound. The
split evaluates no host libm function, so the output is identical on every host. IEEE binary64
quotients and differences (which Python evaluates exactly as the oracle does) give the pitch,
extent and index values; std::round is replayed with fractions. The point in the grid's frame,
GetRotated( aPoint - origin, -orientation ), is exact for an orientation whose angle in degrees
is exactly 0, 90, 180 or 270 (RotatePoint's shortcuts) or not finite (EDA_ANGLE::Normalize folds
it to 0). For any other orientation the rotation's
sin/cos are not evaluated: the request is admitted only where the norm of aPoint - origin bounds
every index safely inside the int range; std::hypot and std::atan2 are likewise bounded (hypot
within 2^-50 relative, atan2 in its quadrant). A request the bounds cannot decide is dropped.
Any NaN or infinity in the rotated point makes an index cast undefined.

Contains and Area are defined for every input. A KIND other than CARTESIAN (0) or POLAR (1)
reaches wxFAIL_MSG in all three; those requests are public cases, which the production Rust
wxOnAssert defers and a returning assertion host continues.

--check verifies the committed files equal the generator output.
"""
import argparse
from fractions import Fraction
import json
import math
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.grid_geometry.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/grid-geometry-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined grid operation'}
SEED = 20261129
D2R = math.pi / 180.0          # EDA_ANGLE::DEGREES_TO_RADIANS, M_PI / 180.0 in binary64
PI = math.pi
NAN = float('nan')
INF = math.inf


def bits(v):
    return struct.pack('>d', v).hex()


def raw(h):
    return struct.unpack('>d', bytes.fromhex(h))[0]


class Undecided(Exception):
    """The split would need a libm value."""


def cast_ok(v):
    """static_cast<int>( v ) is defined."""
    return -2147483649.0 < v < 2147483648.0


def cround(v):
    """std::round of a finite double: half away from zero, exactly."""
    f = Fraction(v)
    q = math.floor(abs(f) + Fraction(1, 2))
    return q if f >= 0 else -q


def local_point(grid, p):
    """GetRotated( aPoint - origin, EDA_ANGLE( -orientation, RADIANS_T ) ): ('exact', x, y),
    ('nonfinite',) or ('bound', |aPoint - origin|^2 as a Fraction)."""
    sx = p[0] - grid['origin'][0]
    sy = p[1] - grid['origin'][1]
    deg = -grid['orientation'] / D2R
    if not math.isfinite(deg):
        # EDA_ANGLE::Normalize folds a non-finite angle to 0 (foldToTwoPeriods): no rotation.
        deg = 0.0
    if not math.isfinite(sx) or not math.isfinite(sy):
        # A rotation of a NaN or infinite component leaves a NaN or infinite component (away from
        # the shortcuts sin and cos are nonzero; a shortcut only moves it), and an index cast of
        # it is undefined.
        return ('nonfinite',)
    if deg in (0.0, 90.0, 180.0, 270.0, -90.0, -180.0, -270.0):
        d = deg + 360.0 if deg < 0 else deg
        if d == 0 or d == 360.0:
            return ('exact', sx, sy)
        if d == 90.0:
            return ('exact', sy, -sx)
        if d == 180.0:
            return ('exact', -sx, -sy)
        return ('exact', -sy, sx)
    norm2 = Fraction(sx) ** 2 + Fraction(sy) ** 2
    if norm2 > Fraction(10) ** 600:
        raise Undecided
    return ('bound', norm2)


LIMIT = Fraction(2**31 - 2)


def index_ok(value_bound2, pitch):
    """|round( v / pitch )| < 2^31 - 1 for every |v| <= sqrt( value_bound2 ), with margin."""
    if math.isnan(pitch):
        return False
    if math.isinf(pitch):
        return True
    # (sqrt( b ) / pitch) * (1 + 2^-40) < LIMIT
    return value_bound2 * (1 + Fraction(1, 2**39)) < (LIMIT * Fraction(pitch)) ** 2


def classify_snap(grid, p):
    kind = grid['kind']
    if kind not in (0, 1):
        return True
    dx, dy = grid['pitch']
    if dx <= 0.0 or dy <= 0.0:
        return True
    loc = local_point(grid, p)
    ex, ey = grid['extent']
    if kind == 0:
        nx, ny = ex / dx, ey / dy
        if not (cast_ok(nx) and cast_ok(ny)) or int(nx) < 0 or int(ny) < 0:
            return False
        if loc[0] == 'nonfinite':
            return False
        if loc[0] == 'exact':
            return all(math.isfinite(q) and cast_ok(cround(q))
                       for q in (loc[1] / dx, loc[2] / dy))
        if index_ok(loc[1], dx) and index_ok(loc[1], dy):
            return True
        raise Undecided
    # POLAR: maxRIdx, the radius index, maxPIdx, the angle index.
    if not cast_ok(ex / dx) or int(ex / dx) < 0:
        return False
    if loc[0] == 'nonfinite' or math.isnan(dx) or math.isnan(dy):
        return False
    if loc[0] == 'exact':
        x, y = loc[1], loc[2]
        norm2 = Fraction(x) ** 2 + Fraction(y) ** 2
        # phi in [0, 2 pi] after the shift; its quadrant bounds it from below.
        if y == 0 and (x > 0 or (x == 0 and math.copysign(1, x) > 0)):
            phi_lo = phi_hi = Fraction(0)
        elif y > 0 and x <= 0:
            phi_lo, phi_hi = Fraction(3, 2), Fraction(32, 10)
        else:
            phi_lo, phi_hi = Fraction(0), Fraction(7)
    else:
        norm2 = loc[1]
        phi_lo, phi_hi = Fraction(0), Fraction(7)
    if not index_ok(norm2, dx):
        if math.isfinite(dx) and norm2 * (1 - Fraction(1, 2**39)) > \
                (Fraction(2**31 + 2) * Fraction(dx)) ** 2:
            return False
        raise Undecided
    if not cast_ok(ey / dy) or int(ey / dy) < 0:
        return False
    if math.isinf(dy):
        return True
    if phi_hi * (1 + Fraction(1, 2**39)) < LIMIT * Fraction(dy):
        return True
    if phi_lo * (1 - Fraction(1, 2**39)) > Fraction(2**31 + 2) * Fraction(dy):
        return False
    raise Undecided


def grid(kind, origin, pitch, orientation, extent):
    return {'kind': kind, 'origin': list(origin), 'pitch': list(pitch),
            'orientation': orientation, 'extent': list(extent)}


def encode(g):
    return {'kind': g['kind'], 'origin': [bits(v) for v in g['origin']],
            'pitch': [bits(v) for v in g['pitch']], 'orientation': bits(g['orientation']),
            'extent': [bits(v) for v in g['extent']]}


# Orientations whose angle in degrees is exactly a RotatePoint shortcut, and others.
def exact_orientations():
    result = [0.0, -0.0]
    for target in (90.0, 180.0, 270.0):
        for o in (target * D2R, -(target * D2R)):
            if abs(-o / D2R) == target:
                result.append(o)
    return result


GENERAL_ORIENTATIONS = [0.3, -2.0, 1e-10, 100.0, PI / 4, -PI / 6, 1.0]
NAN_A = raw('7ff80000000000aa')
NAN_B = raw('fff80000000000bb')
SNAN = raw('7ff4000000000001')


def build():
    rng = random.Random(SEED)
    snaps, others = [], []

    def snap(name, g, p):
        snaps.append((f'snap-{name}', g, p))

    def other(name, inp):
        others.append((name, inp))

    exact = exact_orientations()
    # Cartesian lattices: rounding ties, clamps, negative extents, degenerate and odd pitches.
    lattices = [((10.0, 5.0), (30.0, 10.0)), ((1.0, 1.0), (2.5, 2.5)), ((0.5, 0.25), (1.0, 1.0)),
                ((3.0, 7.0), (-0.5, 10.0)), ((3.0, 7.0), (-3.0, 10.0)), ((1.0, 1.0), (0.0, 0.0)),
                ((0.0, 5.0), (30.0, 10.0)), ((-1.0, 5.0), (30.0, 10.0)), ((-0.0, 1.0), (1.0, 1.0)),
                ((NAN, 1.0), (1.0, 1.0)), ((INF, 1.0), (1.0, 1.0)), ((1.0, INF), (INF, 1.0)),
                ((1e-300, 1.0), (1.0, 1.0)), ((1.0, 1.0), (2147483647.0, 1.0)),
                ((1.0, 1.0), (2147483648.0, 1.0)), ((1.0, 1.0), (NAN, 1.0)),
                ((2.0, 2.0), (4294967294.0, 1.0)), ((1e9, 1e9), (5e9, 5e9))]
    points = [(14.0, 7.6), (-15.0, 2.5), (1000.0, -1000.0), (0.5, -0.5), (-0.5, 0.5), (1.5, 2.5),
              (0.0, -0.0), (-0.0, 0.0), (0.25, 0.75), (2147483647.0, 0.0),
              (-2147483648.5, 0.0), (1e10, 1e10), (NAN, 0.0), (0.0, SNAN), (INF, 1.0)]
    for i, (pitch, extent) in enumerate(lattices):
        for j, p in enumerate(points):
            for k, o in enumerate([0.0, exact[2], exact[-1]]):
                for origin in [(0.0, 0.0), (1.0, -2.0)]:
                    snap(f'cart-{i}-{j}-{k}-{int(origin[0])}', grid(0, origin, pitch, o, extent), p)
    # Polar wedges: spokes, radius rounding, the clamp to the last spoke, axes and signed zeros.
    wedges = [((1.0, PI / 2), (3.0, 3.0)), ((1.0, PI / 2), (3.0, 2 * PI)), ((0.5, 0.1), (10.0, PI)),
              ((2.0, 1.0), (-1.0, 3.0)), ((2.0, 1.0), (-3.0, 3.0)), ((2.0, 1.0), (3.0, -0.5)),
              ((2.0, 1.0), (3.0, -2.0)), ((0.0, 1.0), (3.0, 3.0)), ((1.0, -1.0), (3.0, 3.0)),
              ((INF, 1.0), (3.0, 3.0)), ((1.0, INF), (3.0, 3.0)), ((INF, INF), (3.0, 3.0)),
              ((NAN, 1.0), (3.0, 3.0)), ((1.0, NAN), (3.0, 3.0)), ((1.0, 1e-12), (3.0, 1.0)),
              ((1e-300, 1.0), (1.0, 1.0)), ((1.0, 1.0), (3e9, 1.0)), ((1.0, 1e-9), (3.0, 1e-3))]
    ppoints = [(0.1, 2.2), (2.0, -0.1), (-1.0, 1.0), (-1.0, -1.0), (0.0, 0.0), (-0.0, 0.0),
               (0.0, -0.0), (-0.0, -0.0), (3.0, 0.0), (-3.0, 0.0), (0.0, -3.0), (1.25, 0.0),
               (100.0, 100.0), (1e10, 1.0), (NAN, 1.0), (1.0, INF)]
    for i, (pitch, extent) in enumerate(wedges):
        for j, p in enumerate(ppoints):
            for k, o in enumerate([0.0, exact[2], exact[4] if len(exact) > 4 else exact[-1]]):
                for origin in [(0.0, 0.0), (-1.0, 0.5)]:
                    snap(f'polar-{i}-{j}-{k}-{int(origin[0])}', grid(1, origin, pitch, o, extent), p)
    # Every exact and some general orientations, and non-finite ones, on both kinds.
    for k, o in enumerate(exact + GENERAL_ORIENTATIONS + [NAN, INF, -INF]):
        for kind in (0, 1):
            for j, p in enumerate([(3.3, -1.7), (-0.4, 2.6), (12.0, 12.0)]):
                g = grid(kind, (0.5, -0.25), (1.0, 0.5 if kind == 0 else PI / 8),
                         o, (5.0, 4.0 if kind == 0 else 2 * PI))
                snap(f'orient-{k}-{kind}-{j}', g, p)
            g = grid(kind, (0.0, 0.0), (-1.0, 1.0), o, (5.0, 5.0))
            snap(f'orient-flat-{k}-{kind}', g, (NAN, 1.0))
    # NaN origins and points, with and without the pitch early return.
    for kind in (0, 1):
        for j, (origin, p, pitch) in enumerate([((NAN_A, 0.0), (1.0, 1.0), (1.0, 1.0)),
                                                ((NAN_A, 0.0), (1.0, 1.0), (0.0, 1.0)),
                                                ((0.0, 0.0), (NAN_B, NAN_A), (1.0, 1.0)),
                                                ((0.0, 0.0), (NAN_B, NAN_A), (1.0, -1.0)),
                                                ((INF, 0.0), (INF, 0.0), (1.0, 1.0))]):
            snap(f'nan-{kind}-{j}', grid(kind, origin, pitch, 0.0, (5.0, 5.0)), p)
    # Random grids at several magnitudes, general orientations included.
    for scale in (1.0, 1e3, 1e6):
        for k in range(150):
            kind = rng.choice((0, 1))
            pitch = (rng.uniform(0.01, 2.0) * scale, rng.uniform(0.01, 2.0) * scale
                     if kind == 0 else rng.uniform(0.01, 1.6))
            extent = (rng.uniform(-0.5, 20.0) * scale, rng.uniform(-0.5, 20.0) * scale
                      if kind == 0 else rng.uniform(-0.5, 7.0))
            o = rng.choice(exact + GENERAL_ORIENTATIONS + [rng.uniform(-10.0, 10.0)])
            origin = (rng.uniform(-5.0, 5.0) * scale, rng.uniform(-5.0, 5.0) * scale)
            p = (rng.uniform(-30.0, 30.0) * scale, rng.uniform(-30.0, 30.0) * scale)
            snap(f'random-{int(scale)}-{k}', grid(kind, origin, pitch, o, extent), p)
    # Unnamed kinds reach wxFAIL_MSG in every body.
    unnamed = [2, 3, -1, 7, INT_MAX, INT_MIN]
    for k in unnamed:
        g = grid(k, (1.0, 2.0), (1.0, 1.0), 0.3, (3.0, 3.0))
        snap(f'unnamed-{k}', g, (2.5, NAN_A))
        snap(f'unnamed-flat-{k}', grid(k, (1.0, 2.0), (-1.0, 1.0), 0.3, (3.0, 3.0)), (2.5, 1.0))
        other(f'contains-unnamed-{k}', {'op': 'contains', 'grid': encode(g),
                                        'point': [bits(1.0), bits(2.0)], 'tolerance': bits(1.0)})
        other(f'contains_default-unnamed-{k}', {'op': 'contains_default', 'grid': encode(g),
                                                'point': [bits(1.0), bits(2.0)]})
        other(f'area-unnamed-{k}', {'op': 'area', 'grid': encode(g)})

    # Contains: boundaries, tolerances, wedge angles, phiMax signs, NaNs.
    tolerances = [0.0, -0.0, 0.5, -0.5, 1e-12, INF, -INF, NAN]
    cgrids = [grid(0, (0.0, 0.0), (1.0, 1.0), 0.0, (2.0, 3.0)),
              grid(0, (1.0, 1.0), (1.0, 1.0), exact[2], (2.0, 3.0)),
              grid(0, (0.0, 0.0), (1.0, 1.0), 0.5, (2.0, 3.0)),
              grid(0, (0.0, 0.0), (1.0, 1.0), 0.0, (-2.0, 3.0)),
              grid(1, (0.0, 0.0), (1.0, 1.0), 0.0, (5.0, PI)),
              grid(1, (0.0, 0.0), (1.0, 1.0), 0.0, (5.0, -PI / 2)),
              grid(1, (0.0, 0.0), (1.0, 1.0), 0.0, (5.0, 2 * PI)),
              grid(1, (1.0, -1.0), (1.0, 1.0), 1.0, (5.0, 3 * PI / 2)),
              grid(1, (0.0, 0.0), (1.0, 1.0), 0.0, (NAN, PI)),
              grid(1, (0.0, 0.0), (1.0, 1.0), NAN, (5.0, PI))]
    cpoints = [(2.0, -3.0), (2.5, 0.0), (-2.0, 3.0), (0.0, 4.0), (0.0, -4.0), (0.0, 6.0),
               (5.0, 0.0), (5.0, -0.0), (-5.0, 0.0), (0.0, -0.0), (-0.0, -0.0), (3.0, -1e-300),
               (NAN, 1.0), (INF, 0.0), (-3.0, -3.0)]
    for i, g in enumerate(cgrids):
        for j, p in enumerate(cpoints):
            other(f'contains_default-{i}-{j}', {'op': 'contains_default', 'grid': encode(g),
                                                'point': [bits(v) for v in p]})
            for k, t in enumerate(tolerances):
                other(f'contains-{i}-{j}-{k}', {'op': 'contains', 'grid': encode(g),
                                                'point': [bits(v) for v in p], 'tolerance': bits(t)})
    # Area: signs, infinities times zero, NaN payloads on each side.
    avalues = [2.0, -2.0, 0.0, -0.0, 0.5, 1e300, INF, -INF, NAN_A, NAN_B, SNAN, PI]
    for kind in (0, 1):
        for i, x in enumerate(avalues):
            for j, y in enumerate(avalues):
                g = grid(kind, (0.0, 0.0), (1.0, 1.0), 0.0, (x, y))
                other(f'area-{kind}-{i}-{j}', {'op': 'area', 'grid': encode(g)})

    cases, controls = [], []
    dropped = 0
    for name, g, p in snaps:
        inp = {'op': 'snap', 'grid': encode(g), 'point': [bits(v) for v in p]}
        request = {'unit': UNIT, 'case': name, 'input': inp}
        try:
            defined = classify_snap(g, p)
        except Undecided:
            dropped += 1
            continue
        if defined:
            cases.append(request)
        else:
            controls.append({'request': request, 'error': UNDEFINED})
    for name, inp in others:
        cases.append({'unit': UNIT, 'case': name, 'input': inp})

    def malformed(name, inp, message):
        controls.append({'request': {'unit': UNIT, 'case': f'malformed-{name}', 'input': inp},
                         'error': {'kind': 'invalid_input', 'message': message}})

    good = encode(grid(0, (0.0, 0.0), (1.0, 1.0), 0.0, (1.0, 1.0)))
    one = bits(1.0)
    malformed('op', {'op': 'project', 'grid': good}, 'unknown operation')
    malformed('no-op', {'grid': good}, 'expected string: op')
    malformed('extra', {'op': 'area', 'grid': good, 'x': 1}, 'unexpected or missing field')
    malformed('contains-tolerance', {'op': 'contains', 'grid': good, 'point': [one, one]},
              'unexpected or missing field')
    malformed('default-tolerance', {'op': 'contains_default', 'grid': good, 'point': [one, one],
                                    'tolerance': one}, 'unexpected or missing field')
    malformed('grid-field', {'op': 'area', 'grid': {**good, 'priority': 0}},
              'unexpected or missing field')
    malformed('kind-range', {'op': 'area', 'grid': {**good, 'kind': 2**31}},
              'integer out of range')
    malformed('kind-float', {'op': 'area', 'grid': {**good, 'kind': 1.5}}, 'integer out of range')
    malformed('hex', {'op': 'area', 'grid': {**good, 'orientation': 'ABCDEF0123456789'}},
              'invalid hex')
    malformed('hex-type', {'op': 'snap', 'grid': good, 'point': [1, 2]}, 'expected hex')
    malformed('point', {'op': 'snap', 'grid': good, 'point': [one]}, 'expected point')
    malformed('grid-type', {'op': 'area', 'grid': [1]}, 'expected object')
    return cases, controls, dropped


def render(rows):
    return ''.join(json.dumps(r, separators=(', ', ': ')) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, controls, dropped = build()
    names = [c['case'] for c in cases] + [c['request']['case'] for c in controls]
    assert len(set(names)) == len(names), 'duplicate case'
    outputs = {CASES: render(cases), CONTROLS: render(controls)}
    if args.check:
        for path, text in outputs.items():
            assert path.read_bytes() == text.encode(), f'{path} differs from the generator'
        print(f'{len(cases)} cases and {len(controls)} controls match ({dropped} dropped)')
        return
    for path, text in outputs.items():
        path.write_bytes(text.encode())
    print(f'wrote {len(cases)} cases and {len(controls)} controls ({dropped} undecided dropped)')


if __name__ == '__main__':
    main()
