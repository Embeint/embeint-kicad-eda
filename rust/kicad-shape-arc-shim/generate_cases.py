#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the shape_arc.cpp unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/shape-arc-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined pinned evaluation or a malformed input). No result is written anywhere.

Every request builds one SHAPE_ARC and applies a short script of calls (the protocol of
port/oracle/shims/kimath_src_shape_arc.cpp). The split between cases and controls uses exact
arithmetic only: Python integers and fractions. No host libm function and no float arithmetic is
evaluated, so the output is identical on every host. A request whose definedness these bounds
cannot decide is dropped, never guessed.

Families:

- Small arcs. An arc whose three points are known exactly (three-point, copy and default
  constructors, Move, both Mirrors of exact points, rotations by multiples of 90 degrees, the
  centre/angle constructor with an angle that is a multiple of 180 degrees or not finite, and the
  assertion path of the two-segment constructor) is classified by the accepted geometry pure
  p001 generator's exact replay of the three-point constructor (arc_constructor, center_box).
  When its points lie within 2^22 and its centre within 2^25.5, every int and int64_t operation
  of every call with operands within 2^22 stays below 2^60 and every KiROUND below 2^29, so the
  call is defined (the argument is in AUDIT.md).
- Well-conditioned arcs. Arcs whose points come from a rotation are not known exactly. They are
  generated only where the three points are pairwise at least 2^10 apart, with every triangle
  sine at least 1/16, and within 3 * 2^20 of the origin: rounding moves each point by less than
  one unit, so the centre stays within 2^25.5 and the radius within 2^26, and the small-arc
  argument applies. Sources: the centre/angle constructor (radius 2^10 to 2^19, sweep 20 to 340
  degrees), the tangent-to-two-segments constructor (lines 10 to 170 degrees apart, radius 2^10
  to 2^14), ConstructFromStartEndAngle and ConstructFromStartEndCenter with the same margins,
  and Rotate / Mirror( SEG ) of a well-conditioned arc.
- Limit arcs (the int limits, near-collinear and collinear arcs whose centre is clamped near
  the int limits). Their construction, IsEffectiveLine, IsCCW and Move / Mirror / quadrant
  rotations are replayed exactly; the calls without int arithmetic on the centre are defined;
  Collide on an arc whose radius is surely beyond INT_MAX / 2 (the segment fallbacks) and the
  early returns of Intersect / IntersectLine are replayed exactly.
- Malformed inputs, with the adapter's messages.

--check verifies the committed files equal the generator output.
"""
import argparse
from fractions import Fraction
import importlib.util
import json
from math import isqrt
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.shape_arc.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/shape-arc-controls.jsonl'
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined shape_arc operation'}
SEED = 20261129

# The accepted geometry pure p001 generator: exact replays of the three-point constructor.
_spec = importlib.util.spec_from_file_location(
    'geometry_pure_p001_cases', ROOT / 'rust/kicad-geometry-pure-shim/generate_cases.py')
GP = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(GP)
Undefined, Unknown = GP.Undefined, GP.Unknown
INT_MIN, INT_MAX = GP.INT_MIN, GP.INT_MAX
I64_MIN, I64_MAX = GP.I64_MIN, GP.I64_MAX
I, L, sub_i = GP.I, GP.L, GP.sub_i

P_SMALL = 2**22                 # points of a small arc
C_BOUND = 47453132               # centre bound 2^25.5 (floor)
W_BOUND = 3 * 2**20              # point bound of a well-conditioned arc
HALF = Fraction(INT_MAX, 2)      # (double) INT_MAX / 2.0, exact


def bits(v):
    return struct.pack('>d', v).hex()


def deg(v):
    """The bits of an exactly representable angle: an int, a Fraction with a power-of-two
    denominator or a float literal; the conversion is exact."""
    f = float(Fraction(v))
    assert Fraction(f) == Fraction(v), v
    return bits(f)


NAN = '7ff8000000000000'
INF = '7ff0000000000000'
NINF = 'fff0000000000000'


def tdiv(a, b):
    """C++ integer division (truncation toward zero)."""
    q = abs(a) // abs(b)
    return q if (a >= 0) == (b > 0) else -q


def kiround_half(v):
    """KiROUND( v / 2.0 ) for an int v: halves round away from zero."""
    return tdiv(v + (1 if v > 0 else -1 if v < 0 else 0), 2) if v % 2 else v // 2


def mag(p):
    return max(abs(p[0]), abs(p[1]))


class Corpus:
    def __init__(self):
        self.cases = []
        self.controls = []
        self.names = set()

    def request(self, name, inp):
        assert name not in self.names, name
        self.names.add(name)
        return {'unit': UNIT, 'case': name, 'input': inp}

    def add(self, name, inp, verdict):
        """verdict: 'case', 'undefined' or None (dropped)."""
        if verdict == 'case':
            self.cases.append(self.request(name, inp))
        elif verdict == 'undefined':
            self.controls.append({'error': UNDEFINED, 'request': self.request(f'control-{name}', inp)})

    def refuse(self, name, inp, message):
        self.controls.append({'error': {'kind': 'invalid_input', 'message': message},
                              'request': self.request(f'control-{name}', inp)})


# ---------------------------------------------------------------------------------------------
# The arc model.

class Arc:
    """kind 'exact' (points known), 'well' (a well-conditioned arc whose points are within
    bound) or 'limit' (points known, not small). anchor: an approximate (centre, radius) for
    choosing meaningful query points."""

    def __init__(self, kind, pts=None, bound=0, box=None, anchor=None, width=0):
        self.kind, self.pts, self.bound, self.box, self.anchor, self.width = kind, pts, bound, box, anchor, width

    def small(self):
        return self.kind == 'well' or (self.kind == 'exact')

    def copy(self):
        return Arc(self.kind, self.pts, self.bound, self.box, self.anchor, self.width)


def construct_exact(s, m, e, width):
    """The three-point constructor on exact points; raises Undefined or Unknown."""
    GP.arc_constructor(s, m, e)
    box = GP.center_box(s, m, e)
    pts = (tuple(s), tuple(m), tuple(e))
    small = max(mag(p) for p in pts) <= P_SMALL and all(
        -C_BOUND <= lo and hi <= C_BOUND for lo, hi in box)
    cx = Fraction(box[0][0] + box[0][1], 2)
    cy = Fraction(box[1][0] + box[1][1], 2)
    r = isqrt(int((s[0] - cx) ** 2 + (s[1] - cy) ** 2))
    return Arc('exact' if small else 'limit', pts, max(mag(p) for p in pts), box,
               ((int(cx), int(cy)), r), width)


def well_conditioned(s, m, e, bound=2**20):
    """Pairwise at least 2^10 apart, every triangle sine at least 1/16, within bound."""
    if max(mag(p) for p in (s, m, e)) > bound:
        return False
    for v, a, b in ((s, m, e), (m, e, s), (e, s, m)):
        u = (a[0] - v[0], a[1] - v[1])
        w = (b[0] - v[0], b[1] - v[1])
        uu, ww = u[0] ** 2 + u[1] ** 2, w[0] ** 2 + w[1] ** 2
        if uu < 2**20:
            return False
        cross = u[0] * w[1] - u[1] * w[0]
        if cross * cross * 256 < uu * ww:
            return False
    return True


def rotate90(p, c, k):
    """RotatePoint( p, c, k * 90 degrees ) for an angle whose normalised value is exactly
    0, 90, 180 or 270: ox, oy, the fast path's negations, the sums; each checked."""
    ox, oy = I(p[0] - c[0]), I(p[1] - c[1])
    k %= 4
    if k == 1:
        x, y = oy, I(-ox)
    elif k == 2:
        x, y = I(-ox), I(-oy)
    elif k == 3:
        x, y = I(-oy), ox
    else:
        x, y = ox, oy
    return (I(x + c[0]), I(y + c[1]))


def rescale64(n, v, d):
    """util.cpp rescale<int64_t> (__int128): the product, +- d / 2 (truncated), the truncated
    quotient, converted to int64_t modulo 2^64."""
    product = n * v
    half = tdiv(d, 2)
    adjusted = product - half if (product < 0) != (d < 0) else product + half
    q = tdiv(adjusted, d)
    return (q + 2**63) % 2**64 - 2**63


def nearest_point(seg, p):
    """SEG::NearestPoint( p ), every int64_t operation checked; returns the point."""
    a, b = seg
    d = (b[0] - a[0], b[1] - a[1])
    l2 = L(L(d[0] * d[0]) + L(d[1] * d[1]))
    if l2 == 0:
        return a
    pa = (p[0] - a[0], p[1] - a[1])
    t = L(L(d[0] * pa[0]) + L(d[1] * pa[1]))
    if t < 0:
        return a
    if t > l2:
        return b
    x = L(a[0] + rescale64(t, d[0], l2))
    y = L(a[1] + rescale64(t, d[1], l2))
    # The VECTOR2<int64_t> -> VECTOR2I conversion clamps.
    return (max(INT_MIN, min(INT_MAX, x)), max(INT_MIN, min(INT_MAX, y)))


def squared_distance_guard(seg, p):
    """SEG::SquaredDistance( p )'s int64_t operations (SEG::Distance)."""
    a, b = seg
    ab = (b[0] - a[0], b[1] - a[1])
    ap = (p[0] - a[0], p[1] - a[1])
    e = L(L(ap[0] * ab[0]) + L(ap[1] * ab[1]))
    if e <= 0:
        return
    f = min(ab[0] ** 2 + ab[1] ** 2, I64_MAX)
    if e >= f:
        bp = (p[0] - b[0], p[1] - b[1])
        L(L(bp[0] * bp[0]) + L(bp[1] * bp[1]))


def inflate_axis(pos, size, delta):
    """BOX2I::inflateAxis on exact int64_t values (KiCheckedCast never logs here)."""
    if size >= 0:
        if size < -2 * delta:
            return pos + tdiv(size, 2), 0
        lo = max(INT_MIN, min(INT_MAX, pos - delta))
        hi = max(INT_MIN, min(INT_MAX, pos + size + delta))
        return lo, hi - lo
    if size > 2 * delta:
        return pos - tdiv(size, 2), 0
    hi = max(INT_MIN, min(INT_MAX, pos + delta))
    lo = max(INT_MIN, min(INT_MAX, pos + size - delta))
    return hi, lo - hi


def large_bbox_contains(arc, clearance, p):
    """BBox( clearance ).Contains( p ) of an arc with no quadrant points (radius >= INT_MAX/2)."""
    xs = [q[0] for q in arc.pts]
    ys = [q[1] for q in arc.pts]
    box = [[min(xs), max(xs) - min(xs)], [min(ys), max(ys) - min(ys)]]
    for delta in ([kiround_half(arc.width) + 1] if arc.width else []) + ([clearance] if clearance else []):
        box = [list(inflate_axis(pos, size, delta)) for pos, size in box]
    for (pos, size), v in zip(box, p):
        rel = v - pos
        if size < 0:
            size, rel = -size, rel - size
        if not 0 <= rel <= size:
            return False
    return True


def radius_bounds(arc):
    """Integer bounds on m_radius (and on VECTOR2D( center - m_start ).EuclideanNorm(), which
    differs from it only by rounding), from the centre box."""
    s = arc.pts[0]
    (xl, xh), (yl, yh) = arc.box

    def sq(v, lo, hi):
        a, b = v - hi, v - lo
        return (0 if a <= 0 <= b else min(a * a, b * b)), max(a * a, b * b)

    sx, sy = sq(s[0], xl, xh), sq(s[1], yl, yh)
    return max(0, isqrt(sx[0] + sy[0]) - 2), isqrt(sx[1] + sy[1]) + 3


def surely_huge(arc):
    return arc.kind == 'limit' and radius_bounds(arc)[0] > INT_MAX // 2 + 2


# ---------------------------------------------------------------------------------------------
# Call classification. Each returns 'case', 'undefined' or None, and updates the model.

def classify_central(arc):
    s, m, e = arc.pts
    if s != e and not GP.effective_line(s, m, e):
        GP.is_ccw(s, m, e)


def central_is_zero(arc):
    s, m, e = arc.pts
    return s != e and GP.effective_line(s, m, e)


def collide_point_large(arc, p, clearance, actual, location):
    """Collide( p ) on a limit arc whose radius surely exceeds INT_MAX / 2."""
    I(clearance + tdiv(arc.width, 2))
    min_dist = clearance + tdiv(arc.width, 2)
    if not large_bbox_contains(arc, min_dist, p):
        return
    s, m, e = arc.pts
    seg1, seg2 = (s, m), (m, e)
    squared_distance_guard(seg1, p)
    squared_distance_guard(seg2, p)
    if actual:
        # dist - m_width / 2: dist is SEG::Distance's int, below 2^30 when an end point of each
        # segment is closer than 2^30 (no modular wrap); m_width >= 0 keeps the difference in int.
        if arc.width < 0:
            raise Unknown
        for a, b in (seg1, seg2):
            if min((p[0] - q[0]) ** 2 + (p[1] - q[1]) ** 2 for q in (a, b)) >= 2**60:
                raise Unknown
    if location:
        # Which segment is chosen depends on the distances; both must be safe.
        results = []
        for seg in (seg1, seg2):
            try:
                nearest_point(seg, p)
                results.append(True)
            except Undefined:
                results.append(False)
        if not all(results):
            raise Unknown


def collide_seg_large(arc, seg, clearance, actual, location):
    """Collide( seg ) on a limit arc whose radius surely exceeds INT_MAX / 2: centre - start in
    int, the seven nearest points, then Collide( p ) of every candidate (all must be safe, since
    the loop's early return depends on the genuine values)."""
    s, m, e = arc.pts
    (xl, xh), (yl, yh) = arc.box
    for lo, hi, v in ((xl, xh, s[0]), (yl, yh, s[1])):
        if hi - v < INT_MIN or lo - v > INT_MAX:
            raise Undefined
        if lo - v < INT_MIN or hi - v > INT_MAX:
            raise Unknown
    a, b = seg
    candidates = [nearest_point(seg, s), nearest_point(seg, m), nearest_point(seg, e),
                  nearest_point((s, m), a), nearest_point((s, m), b),
                  nearest_point((m, e), a), nearest_point((m, e), b), a, b]
    for c in candidates:
        try:
            collide_point_large(arc, c, clearance, actual, location)
        except Undefined:
            raise Unknown


def apply(arc, call, rng_state=None):
    """Classify one call on the model; returns the new model (or None to drop the request).
    Raises Undefined when the call is undefined."""
    name = call['call']
    if arc.kind in ('exact', 'well') and not small_operands(call):
        # Collide's first operation is minDist = aClearance + m_width / 2.
        if name == 'collide_point':
            I(call.get('clearance', 0) + tdiv(arc.width, 2))
        raise Unknown
    if arc.kind in ('exact', 'well'):
        # Small arcs: every call with operands within 2^22 is defined (see the docstring).
        if name == 'move':
            v = call['vector']
            if arc.kind == 'exact':
                pts = tuple((I(p[0] + v[0]), I(p[1] + v[1])) for p in arc.pts)
                return construct_exact(*pts, arc.width) if True else None
            out = arc.copy()
            out.bound += mag(v)
            return out if out.bound <= W_BOUND else None
        if name == 'mirror':
            return mirror_model(arc, call)
        if name == 'rotate':
            return rotate_model(arc, call)
        if name == 'mirror_seg':
            if arc.kind == 'exact' and not well_conditioned(*arc.pts):
                return None
            a, b = call['seg']
            bound = 3 * arc.bound + 4 * max(mag(a), mag(b)) + 2
            if bound > W_BOUND:
                return None
            out = arc.copy()
            out.kind, out.pts, out.bound = 'well', None, bound
            return out
        if name == 'reverse':
            out = arc.copy()
            if arc.pts:
                out.pts = (arc.pts[2], arc.pts[1], arc.pts[0])
            return out
        if name in ('construct_start_end_angle', 'construct_start_end_center'):
            # Generated only with well-conditioned margins (gen_construct).
            out = Arc('well', None, call.pop('_bound'), None, call.pop('_anchor'), arc.width)
            return out
        return arc
    # Limit arcs: exact replays only.
    s, m, e = arc.pts
    if name in ('center', 'radius', 'start_angle', 'end_angle', 'bbox', 'clone', 'stream'):
        return arc
    if name == 'reverse':
        out = arc.copy()
        out.pts = (e, m, s)
        return out
    if name == 'reversed':
        GP.arc_constructor(e, m, s)
        return arc
    if name == 'is_effective_line':
        GP.effective_line(s, m, e)
        return arc
    if name == 'central_angle':
        classify_central(arc)
        return arc
    if name == 'length':
        classify_central(arc)
        if central_is_zero(arc):
            sub_i(s, e)
        return arc
    if name in ('intersect_line', 'intersect_circle', 'intersect_arc'):
        if name == 'intersect_line' and call['seg'][0] == call['seg'][1]:
            return arc
        if surely_huge(arc):
            return arc
        raise Unknown
    if name == 'move':
        v = call['vector']
        pts = tuple((I(p[0] + v[0]), I(p[1] + v[1])) for p in arc.pts)
        return construct_exact(*pts, arc.width)
    if name == 'mirror':
        return mirror_model(arc, call)
    if name == 'rotate':
        return rotate_model(arc, call)
    if name == 'collide_point' and surely_huge(arc):
        collide_point_large(arc, tuple(call['point']), call.get('clearance', 0), 'actual' in call,
                            'location' in call)
        return arc
    if name == 'collide_seg' and surely_huge(arc):
        collide_seg_large(arc, (tuple(call['seg'][0]), tuple(call['seg'][1])), call.get('clearance', 0),
                          'actual' in call, 'location' in call)
        return arc
    raise Unknown


def small_operands(call):
    """Every integer operand of the call (points, segments, prefill, radii, clearances, vectors)
    is within 2^22; nested arcs are generated small, and aDistSq is only written."""
    def ok(v):
        if isinstance(v, bool) or isinstance(v, str):
            return True
        if isinstance(v, int):
            return abs(v) <= P_SMALL
        if isinstance(v, list):
            return all(ok(x) for x in v)
        return True
    return all(ok(v) for k, v in call.items() if k not in ('dist', 'arc', '_bound', '_anchor', '_quarter'))


def mirror_model(arc, call):
    v = call['vector']
    lr = call['direction'] == 'left_right'
    if arc.kind == 'well':
        out = arc.copy()
        out.bound = arc.bound + 2 * mag(v)
        return out if out.bound <= W_BOUND else None
    pts = []
    for p in arc.pts:
        if lr:
            pts.append((I(I(-p[0]) + I(2 * v[0])), p[1]))
        else:
            pts.append((p[0], I(I(-p[1]) + I(2 * v[1]))))
    return construct_exact(*pts, arc.width)


QUARTER = {0: 0, 90: 1, 180: 2, 270: 3, -90: 3, 360: 0, 450: 1, -180: 2, -270: 1, 540: 2}


def rotate_model(arc, call):
    c = tuple(call.get('center', (0, 0)))
    k = call.pop('_quarter', None)
    if k is not None and arc.pts:
        s, m, e = arc.pts
        # Rotate: start, end, then mid; update_values on the rotated points.
        s2 = rotate90(s, c, k)
        e2 = rotate90(e, c, k)
        m2 = rotate90(m, c, k)
        return construct_exact(s2, m2, e2, arc.width)
    if arc.kind == 'exact' and not well_conditioned(*arc.pts):
        return None
    bound = (arc.bound + mag(c)) * 1415 // 1000 + mag(c) + 2
    if bound > W_BOUND:
        return None
    out = arc.copy()
    out.kind, out.pts, out.bound = 'well', None, bound
    return out


# ---------------------------------------------------------------------------------------------
# Generation.

def rand_small_point(rng, arc):
    """A query point near the arc, within 2^22."""
    (cx, cy), r = arc.anchor if arc.anchor else ((0, 0), 1000)
    choice = rng.random()
    if choice < 0.3 and arc.pts:
        p = rng.choice(arc.pts)
        q = (p[0] + rng.randint(-5, 5), p[1] + rng.randint(-5, 5))
    elif choice < 0.7:
        # On or near the circle, through an integer direction.
        dx, dy = rng.randint(-1000, 1000), rng.randint(-1000, 1000)
        n = isqrt(dx * dx + dy * dy) or 1
        k = r + rng.choice([0, 0, 1, -1, 3, -3, rng.randint(-r // 2 - 1, r // 2 + 1)])
        q = (cx + dx * k // n, cy + dy * k // n)
    elif choice < 0.8:
        q = (cx + rng.randint(-2, 2), cy + rng.randint(-2, 2))
    else:
        q = (cx + rng.randint(-3 * r - 10, 3 * r + 10), cy + rng.randint(-3 * r - 10, 3 * r + 10))
    return [max(-P_SMALL, min(P_SMALL, q[0])), max(-P_SMALL, min(P_SMALL, q[1]))]


def rand_small_seg(rng, arc):
    a = rand_small_point(rng, arc)
    if rng.random() < 0.08:
        return [a, list(a)]
    return [a, rand_small_point(rng, arc)]


def small_three_point(rng, scale):
    def pt():
        return [rng.randint(-scale, scale), rng.randint(-scale, scale)]
    kind = rng.random()
    if kind < 0.6:
        s, m, e = pt(), pt(), pt()
    elif kind < 0.7:
        s = pt()
        m, e = pt(), list(s)
    elif kind < 0.8:
        # Nearly collinear: mid a little off the chord.
        s, e = pt(), pt()
        m = [(s[0] + e[0]) // 2 + rng.randint(-2, 2), (s[1] + e[1]) // 2 + rng.randint(-2, 2)]
    elif kind < 0.85:
        s = pt()
        m, e = list(s), pt()
    elif kind < 0.9:
        # A circle with Pythagorean points: exact centre.
        a, b, h = rng.choice([(3, 4, 5), (5, 12, 13), (8, 15, 17), (7, 24, 25), (20, 21, 29)])
        k = rng.randint(1, max(1, scale // 40))
        c = pt()
        dirs = [(a, b), (-b, a), (-a, -b), (b, -a), (b, a), (-a, b), (-b, -a), (a, -b), (h, 0), (0, h), (-h, 0), (0, -h)]
        rng.shuffle(dirs)
        s, m, e = ([c[0] + k * d[0], c[1] + k * d[1]] for d in dirs[:3])
    else:
        s = pt()
        m = [s[0] + rng.randint(-3, 3), s[1] + rng.randint(-3, 3)]
        e = [s[0] + rng.randint(-3, 3), s[1] + rng.randint(-3, 3)]
    return s, m, e


def tp(s, m, e, w=0):
    return {'ctor': 'three_point', 'start': list(s), 'mid': list(m), 'end': list(e), 'width': w}


def rand_width(rng, small=True):
    return rng.choice([0, 0, 0, 1, 2, 10, 1000, rng.randint(0, 2**16), -3, rng.randint(-2**12, 0)])


def pyth_vectors(rng, rmin, rmax):
    """Two integer vectors of the same length within [rmin, rmax]."""
    a, b, h = rng.choice([(3, 4, 5), (5, 12, 13), (8, 15, 17), (7, 24, 25), (20, 21, 29), (12, 35, 37), (9, 40, 41)])
    k = rng.randint(max(1, rmin // h + 1), max(2, rmax // h))
    dirs = [(a, b), (-b, a), (-a, -b), (b, -a), (b, a), (-a, b), (-b, -a), (a, -b), (h, 0), (0, h), (-h, 0), (0, -h)]
    u, v = rng.sample(dirs, 2)
    return (k * u[0], k * u[1]), (k * v[0], k * v[1]), k * h


def cos_le(u, v, limit):
    """cos( angle( u, v ) ) <= limit for a limit in (0, 1), exactly."""
    dot = u[0] * v[0] + u[1] * v[1]
    nn = (u[0] ** 2 + u[1] ** 2) * (v[0] ** 2 + v[1] ** 2)
    return dot <= 0 or dot * dot <= limit * limit * nn


def gen_well_ctor(rng):
    """A well-conditioned arc spec and its model, or None."""
    choice = rng.random()
    if choice < 0.4:
        # Centre/angle: radius 2^10..2^19, |sweep| 20..340 (or +360).
        c = (rng.randint(-2**18, 2**18), rng.randint(-2**18, 2**18))
        r = rng.randint(2**10, 2**19)
        dx, dy = rng.randint(-1000, 1000), rng.randint(-1000, 1000)
        n = isqrt(dx * dx + dy * dy)
        if n < 100:
            return None
        start = (c[0] + dx * r // n, c[1] + dy * r // n)
        sweep = rng.choice([rng.randint(20, 340), -rng.randint(20, 340), rng.randint(380, 700)])
        frac = rng.choice([0, Fraction(1, 2), Fraction(1, 4), Fraction(1, 8), Fraction(3, 4)])
        angle = deg(sweep + frac)
        spec = {'ctor': 'center_angle', 'center': list(c), 'start': list(start), 'angle': angle,
                'width': rand_width(rng)}
        return spec, Arc('well', None, mag(c) + r + 2, None, (c, r), spec['width'])
    if choice < 0.75:
        # Tangent to two segments 10..170 degrees apart, radius 2^10..2^14.
        p = (rng.randint(-2**17, 2**17), rng.randint(-2**17, 2**17))
        u = (rng.randint(-2**16, 2**16), rng.randint(-2**16, 2**16))
        v = (rng.randint(-2**16, 2**16), rng.randint(-2**16, 2**16))
        if u[0] ** 2 + u[1] ** 2 < 2**24 or v[0] ** 2 + v[1] ** 2 < 2**24:
            return None
        # cos <= cos 10 and >= cos 170, with margin: |cos| <= 0.98.
        dot = u[0] * v[0] + u[1] * v[1]
        nn = (u[0] ** 2 + u[1] ** 2) * (v[0] ** 2 + v[1] ** 2)
        if dot * dot * 10000 > 9604 * nn:
            return None
        # Segment A from far along u to p + u/2, segment B from p + v/2 to far along v; their
        # lines meet exactly at p (an int point).
        seg_a = [[p[0] + 2 * u[0], p[1] + 2 * u[1]], [p[0] + u[0] // 2, p[1] + u[1] // 2]]
        seg_b = [[p[0] + v[0] // 2, p[1] + v[1] // 2], [p[0] + 2 * v[0], p[1] + 2 * v[1]]]
        # The lines must still meet exactly at p (the halved points stay on them only when
        # u and v are even).
        if u[0] % 2 or u[1] % 2 or v[0] % 2 or v[1] % 2:
            return None
        r = rng.randint(2**10, 2**14)
        spec = {'ctor': 'segments', 'seg_a': seg_a, 'seg_b': seg_b, 'radius': r, 'width': rand_width(rng)}
        return spec, Arc('well', None, 2**20, None, (p, r), spec['width'])
    # A copy of a well-conditioned three-point arc.
    s, m, e = small_three_point(rng, 2**19)
    if not well_conditioned(s, m, e):
        return None
    try:
        arc = construct_exact(s, m, e, rand_width(rng))
    except (Undefined, Unknown):
        return None
    if arc.kind != 'exact':
        return None
    return tp(s, m, e, arc.width), arc


def gen_construct(rng, arc):
    """A ConstructFromStartEndAngle / ConstructFromStartEndCenter call with margins."""
    if rng.random() < 0.5:
        s = (rng.randint(-2**19, 2**19), rng.randint(-2**19, 2**19))
        d = (rng.randint(-2**17, 2**17), rng.randint(-2**17, 2**17))
        if d[0] ** 2 + d[1] ** 2 < 2**22:
            return None
        e = (s[0] + d[0], s[1] + d[1])
        if mag(e) > 2**19:
            return None
        sweep = rng.choice([rng.randint(20, 340), -rng.randint(20, 340)])
        width = rng.choice(['0000000000000000', deg(3), deg(2.5), deg(-1.5), deg(12345.75)])
        chord = isqrt(d[0] ** 2 + d[1] ** 2) + 1
        return {'call': 'construct_start_end_angle', 'start': list(s), 'end': list(e),
                'angle': deg(sweep), 'width': width,
                '_bound': mag(s) + 6 * chord + 2, '_anchor': (s, 3 * chord)}
    u, v, r = pyth_vectors(rng, 2**10, 2**18)
    if not cos_le(u, v, Fraction(93, 100)):
        return None
    c = (rng.randint(-2**19, 2**19), rng.randint(-2**19, 2**19))
    s, e = (c[0] + u[0], c[1] + u[1]), (c[0] + v[0], c[1] + v[1])
    return {'call': 'construct_start_end_center', 'start': list(s), 'end': list(e), 'center': list(c),
            'clockwise': rng.random() < 0.5, 'width': rng.choice(['0000000000000000', deg(7), NAN, INF]),
            '_bound': mag(c) + r + 2, '_anchor': (c, r)}


SMALL_CALLS = ['central_angle', 'start_angle', 'end_angle', 'length', 'radius', 'center',
               'is_effective_line', 'bbox', 'collide_point', 'collide_seg', 'intersect_line',
               'intersect_circle', 'intersect_arc', 'nearest_point', 'nearest_points_circle',
               'nearest_points_seg', 'nearest_points_arc', 'slice_contains_point', 'stream',
               'clone', 'reversed', 'convert_to_polyline', 'move', 'rotate', 'mirror', 'mirror_seg',
               'reverse', 'construct']


def rand_angle(rng):
    r = rng.random()
    if r < 0.3:
        k = rng.choice(list(QUARTER))
        return deg(k), QUARTER[k]
    if r < 0.4:
        return rng.choice([NAN, INF, NINF, deg(720), deg(-360)]), 0
    return deg(rng.choice([rng.randint(-720, 720) + rng.choice([0, Fraction(1, 2), Fraction(1, 4)]), 45, 30, 135,
                           -45])), None


def other_small_arc(rng, scale):
    for _ in range(20):
        s, m, e = small_three_point(rng, scale)
        try:
            arc = construct_exact(s, m, e, rand_width(rng))
        except (Undefined, Unknown):
            continue
        if arc.kind == 'exact':
            return tp(s, m, e, arc.width)
    return {'ctor': 'default'}


def gen_small_call(rng, arc, scale):
    name = rng.choice(SMALL_CALLS)
    q = lambda: rand_small_point(rng, arc)
    if name in ('central_angle', 'start_angle', 'end_angle', 'length', 'radius', 'center',
                'is_effective_line', 'stream', 'clone', 'reversed', 'reverse'):
        return {'call': name}
    if name == 'bbox':
        c = {'call': 'bbox'}
        if rng.random() < 0.7:
            c['clearance'] = rng.choice([0, 1, -1, 5, 100, -100, rng.randint(-2**20, 2**20)])
        return c
    if name in ('collide_point', 'collide_seg'):
        c = {'call': name}
        if name == 'collide_point':
            c['point'] = q()
        else:
            c['seg'] = rand_small_seg(rng, arc)
        if rng.random() < 0.8:
            c['clearance'] = rng.choice([0, 1, 2, 10, 100, -5, rng.randint(0, 2**16), rng.randint(-2**10, 2**20)])
        if rng.random() < 0.6:
            c['actual'] = rng.choice([0, 7, -1])
        if rng.random() < 0.6:
            c['location'] = [rng.randint(-9, 9), rng.randint(-9, 9)]
        return c
    if name in ('intersect_line', 'intersect_circle', 'intersect_arc'):
        c = {'call': name, 'prefill': [q() for _ in range(rng.choice([0, 0, 1, 2]))]}
        if name == 'intersect_line':
            c['seg'] = rand_small_seg(rng, arc)
        elif name == 'intersect_circle':
            c['center'] = q()
            c['radius'] = rng.choice([0, 1, rng.randint(1, 2**20), arc.anchor[1] if arc.anchor else 5,
                                      -rng.randint(1, 100)])
        else:
            c['arc'] = other_small_arc(rng, scale)
        return c
    if name == 'nearest_point' or name == 'slice_contains_point':
        return {'call': name, 'point': q()}
    if name.startswith('nearest_points'):
        c = {'call': name, 'a': q(), 'b': q(), 'dist': rng.choice([0, 5, -1, I64_MAX])}
        if name == 'nearest_points_circle':
            c['center'] = q()
            c['radius'] = rng.choice([0, 1, rng.randint(1, 2**20), -rng.randint(1, 50)])
        elif name == 'nearest_points_seg':
            c['seg'] = rand_small_seg(rng, arc)
        else:
            c['arc'] = other_small_arc(rng, scale)
        return c
    if name == 'convert_to_polyline':
        c = {'call': name}
        r = arc.anchor[1] if arc.anchor else 1000
        if rng.random() < 0.85:
            c['max_error'] = rng.choice([max(1, r // 64), max(1, r // 16), 2 * r + 4, 4 * r + 10,
                                         rng.randint(1, 2**21), 0, -5])
            if c['max_error'] < max(1, r // 64):
                c['max_error'] = max(1, r // 64)
        if rng.random() < 0.6:
            c['actual'] = rng.choice([0, 3])
        return c
    if name == 'move':
        return {'call': 'move', 'vector': [rng.randint(-2**18, 2**18), rng.randint(-2**18, 2**18)]}
    if name == 'rotate':
        a, k = rand_angle(rng)
        c = {'call': 'rotate', 'angle': a}
        if rng.random() < 0.7:
            c['center'] = [rng.randint(-2**18, 2**18), rng.randint(-2**18, 2**18)]
        if k is not None:
            c['_quarter'] = k
        return c
    if name == 'mirror':
        return {'call': 'mirror', 'vector': [rng.randint(-2**18, 2**18), rng.randint(-2**18, 2**18)],
                'direction': rng.choice(['left_right', 'top_bottom'])}
    if name == 'mirror_seg':
        a = [rng.randint(-2**16, 2**16), rng.randint(-2**16, 2**16)]
        b = list(a) if rng.random() < 0.1 else [rng.randint(-2**16, 2**16), rng.randint(-2**16, 2**16)]
        return {'call': 'mirror_seg', 'seg': [a, b]}
    return gen_construct(rng, arc)


def run_script(c, name, spec, arc, calls):
    """Classify the calls in order on the model and add the request."""
    verdict = 'case'
    model = arc
    try:
        for call in calls:
            model = apply(model, call)
            if model is None:
                return False
    except Unknown:
        return False
    except Undefined:
        verdict = 'undefined'
    for call in calls:
        call.pop('_quarter', None)
        call.pop('_bound', None)
        call.pop('_anchor', None)
    c.add(name, {'arc': spec, 'calls': calls}, verdict)
    return True


def gen_small(c, rng):
    n = 0
    attempts = 0
    while n < 2600 and attempts < 40000:
        attempts += 1
        scale = rng.choice([20, 1000, 2**16, 2**20, 2**22])
        r = rng.random()
        if r < 0.45:
            s, m, e = small_three_point(rng, scale)
            spec = tp(s, m, e, rand_width(rng))
            try:
                arc = construct_exact(s, m, e, spec['width'])
            except Unknown:
                continue
            except Undefined:
                continue
            if arc.kind != 'exact':
                continue
        elif r < 0.5:
            spec, arc = {'ctor': 'default'}, Arc('exact', ((0, 0), (0, 0), (0, 0)), 0,
                                               [(0, 0), (0, 0)], ((0, 0), 0), 0)
        elif r < 0.58:
            # Centre/angle with an angle exactly computable (k * 180) or not finite.
            ctr = [rng.randint(-2**20, 2**20), rng.randint(-2**20, 2**20)]
            st = [ctr[0] + rng.randint(-2**20, 2**20), ctr[1] + rng.randint(-2**20, 2**20)]
            k = rng.choice([180, -180, 360, -360, 540, 720, 0])
            a = rng.choice([deg(k), deg(k), NAN, INF, NINF])
            w = rand_width(rng)
            spec = {'ctor': 'center_angle', 'center': ctr, 'start': st, 'angle': a, 'width': w}
            if a in (NAN, INF, NINF):
                k = 0
            # mid: rotate by -k/2, end by -k (normalised exact quarter turns).
            try:
                mid = rotate90(st, ctr, (-k // 90 // 2) % 4) if k % 180 == 0 else None
                end = rotate90(st, ctr, (-k // 90) % 4)
                arc = construct_exact(st, mid, end, w)
            except (Undefined, Unknown):
                continue
            if arc.kind != 'exact':
                continue
        elif r < 0.62:
            # The assertion path: a zero-length or parallel pair of segments.
            a = (rng.randint(-2**20, 2**20), rng.randint(-2**20, 2**20))
            b = (a[0] + rng.randint(-2**18, 2**18), a[1] + rng.randint(-2**18, 2**18))
            if rng.random() < 0.3:
                seg_a, seg_b = (a, a), (b, (b[0] + 5, b[1]))
            else:
                off = (rng.randint(1, 1000), rng.randint(-1000, 1000))
                if (b[0] - a[0]) * off[1] - (b[1] - a[1]) * off[0] == 0:
                    continue
                seg_a, seg_b = (a, b), ((a[0] + off[0], a[1] + off[1]), (b[0] + off[0], b[1] + off[1]))
            ctr = (a[0] + kiround_half(seg_a[1][0] - a[0]), a[1] + kiround_half(seg_a[1][1] - a[1]))
            try:
                mid = rotate90(a, ctr, 1)
                arc = construct_exact(a, mid, seg_a[1], 0)
            except (Undefined, Unknown):
                continue
            if arc.kind != 'exact':
                continue
            spec = {'ctor': 'segments', 'seg_a': [list(seg_a[0]), list(seg_a[1])],
                    'seg_b': [list(seg_b[0]), list(seg_b[1])], 'radius': rng.randint(-10, 2**16),
                    'width': 0}
        else:
            got = gen_well_ctor(rng)
            if not got:
                continue
            spec, arc = got
        if rng.random() < 0.1:
            spec = {'ctor': 'copy', 'source': spec}
        elif rng.random() < 0.1:
            w = rand_width(rng)
            spec = {'ctor': 'copy_width', 'source': spec, 'width': w}
            arc = arc.copy()
            arc.width = w
        calls = []
        for _ in range(rng.choice([1, 1, 2, 3, 4])):
            call = gen_small_call(rng, arc, scale)
            if call is None:
                break
            calls.append(call)
        if run_script(c, f'small-{n}', spec, arc, calls):
            n += 1


# Limit arcs: the int limits, collinear and near-collinear arcs.
LIMIT_POINTS = [INT_MIN, INT_MIN + 1, INT_MIN + 100, INT_MIN + 101, -2**30, -1, 0, 1, 2**30,
                INT_MAX - 101, INT_MAX - 100, INT_MAX - 1, INT_MAX]


def gen_limit_arc(rng):
    r = rng.random()
    if r < 0.25:
        spec = rng.choice(GP.ARC_LIMIT_SPECS)
        return spec['start'], spec['mid'], spec['end'], spec['width']
    if r < 0.5:
        spec = GP.rand_large_arc(rng)
        return spec['start'], spec['mid'], spec['end'], spec['width']
    if r < 0.8:
        # Collinear or nearly collinear, often axis-aligned: the centre is clamped near the
        # int limits and the radius exceeds INT_MAX / 2.
        y = rng.choice([0, 0, 1, -1, 100, 101, 200, -200, rng.randint(-2**20, 2**20)])
        x0 = rng.randint(-2**20, 2**20)
        dx = rng.randint(2, 2**20)
        off = rng.choice([0, 0, 0, 1, -1])
        s, m, e = [x0, y], [x0 + dx // 2, y + off], [x0 + dx, y]
        if rng.random() < 0.3:
            s, m, e = [y, x0], [y + off, x0 + dx // 2], [y, x0 + dx]
        return s, m, e, rng.choice([0, 0, 2, 1000])
    c = [rng.choice(LIMIT_POINTS), rng.choice(LIMIT_POINTS)]
    return c, [max(INT_MIN, min(INT_MAX, c[0] + rng.randint(-50, 50))), c[1]], \
        [c[0], max(INT_MIN, min(INT_MAX, c[1] + rng.randint(-50, 50)))], rng.choice([0, INT_MAX, INT_MIN, 7])


LIMIT_CALLS = ['center', 'radius', 'start_angle', 'end_angle', 'bbox', 'clone', 'stream', 'reverse',
               'reversed', 'is_effective_line', 'central_angle', 'length', 'intersect_line',
               'intersect_circle', 'intersect_arc', 'move', 'mirror', 'rotate', 'collide_point',
               'collide_seg']


def gen_limit_call(rng, arc):
    name = rng.choice(LIMIT_CALLS)
    big = lambda: [rng.choice(LIMIT_POINTS + [rng.randint(-2**20, 2**20)]),
                   rng.choice(LIMIT_POINTS + [rng.randint(-2**20, 2**20)])]
    near = lambda: [p + rng.randint(-1000, 1000) for p in rng.choice(arc.pts)]
    if name in ('center', 'radius', 'start_angle', 'end_angle', 'clone', 'stream', 'reverse',
                'reversed', 'is_effective_line', 'central_angle', 'length'):
        return {'call': name}
    if name == 'bbox':
        return {'call': 'bbox', 'clearance': rng.choice([0, 1, -1, INT_MAX, INT_MIN, rng.randint(INT_MIN, INT_MAX)])}
    if name == 'intersect_line':
        a = near() if rng.random() < 0.5 else big()
        a = [max(INT_MIN, min(INT_MAX, v)) for v in a]
        b = list(a) if rng.random() < 0.4 else [max(INT_MIN, min(INT_MAX, v)) for v in near()]
        return {'call': name, 'seg': [a, b], 'prefill': []}
    if name == 'intersect_circle':
        return {'call': name, 'center': [max(INT_MIN, min(INT_MAX, v)) for v in near()], 'radius': 100,
                'prefill': [[1, 2]]}
    if name == 'intersect_arc':
        return {'call': name, 'arc': tp((0, 0), (5, 5), (10, 0)), 'prefill': []}
    if name == 'move':
        return {'call': 'move', 'vector': rng.choice([[1, 0], [0, -1], [INT_MAX, 0], [0, INT_MIN],
                                                       [rng.randint(-2**30, 2**30), rng.randint(-2**30, 2**30)]])}
    if name == 'mirror':
        return {'call': 'mirror', 'vector': big(), 'direction': rng.choice(['left_right', 'top_bottom'])}
    if name == 'rotate':
        k = rng.choice(list(QUARTER))
        return {'call': 'rotate', 'angle': deg(k), 'center': big(), '_quarter': QUARTER[k]}
    clamp = lambda p: [max(INT_MIN, min(INT_MAX, v)) for v in p]
    c = {'call': name}
    if name == 'collide_point':
        c['point'] = clamp(near())
    else:
        c['seg'] = [clamp(near()), clamp(near())]
    c['clearance'] = rng.choice([0, 1, 10, 1000, INT_MAX, INT_MAX - 1, rng.randint(0, 2**20)])
    if rng.random() < 0.6:
        c['actual'] = 9
    if rng.random() < 0.6:
        c['location'] = [0, 0]
    return c


def gen_limits(c, rng):
    n = 0
    attempts = 0
    while n < 1500 and attempts < 60000:
        attempts += 1
        s, m, e, w = gen_limit_arc(rng)
        spec = tp(s, m, e, w)
        try:
            arc = construct_exact(s, m, e, w)
        except Unknown:
            continue
        except Undefined:
            c.add(f'limit-{n}', {'arc': spec, 'calls': []}, 'undefined')
            n += 1
            continue
        if arc.kind != 'limit' and rng.random() < 0.8:
            continue
        if arc.kind != 'limit':
            arc.kind = 'limit'
        calls = [gen_limit_call(rng, arc) for _ in range(rng.choice([1, 1, 2, 3]))]
        if run_script(c, f'limit-{n}', spec, arc, calls):
            n += 1


def gen_hand(c):
    """Hand-picked boundary requests, each classified like the generated ones."""
    def add(name, spec, arc, calls):
        assert run_script(c, f'hand-{name}', spec, arc, calls), name

    base = ((10, 0), (0, 10), (-10, 0))
    arc = construct_exact(*base, 0)
    add('half-circle-all-getters', tp(*base), arc,
        [{'call': n} for n in ('central_angle', 'start_angle', 'end_angle', 'length', 'radius', 'center',
                               'is_effective_line', 'stream', 'clone', 'reversed')])
    add('closed', tp((0, 0), (5, 5), (0, 0), 4), construct_exact((0, 0), (5, 5), (0, 0), 4),
        [{'call': 'central_angle'}, {'call': 'length'}, {'call': 'bbox', 'clearance': 2},
         {'call': 'collide_point', 'point': [2, 2], 'actual': 0, 'location': [0, 0]}])
    add('collinear', tp((0, 0), (1, 0), (2, 0)), construct_exact((0, 0), (1, 0), (2, 0), 0),
        [{'call': 'central_angle'}, {'call': 'length'}, {'call': 'radius'}, {'call': 'center'}])
    add('polyline-one-segment', tp((2, 0), (0, 2), (-2, 0)), construct_exact((2, 0), (0, 2), (-2, 0), 0),
        [{'call': 'convert_to_polyline', 'max_error': 5000, 'actual': 0}])
    add('polyline-default', tp((2, 0), (0, 2), (-2, 0)), construct_exact((2, 0), (0, 2), (-2, 0), 0),
        [{'call': 'convert_to_polyline'}])
    add('polyline-deferred', tp((1000000, 0), (0, 1000000), (-1000000, 0)),
        construct_exact((1000000, 0), (0, 1000000), (-1000000, 0), 0),
        [{'call': 'convert_to_polyline', 'max_error': 20000, 'actual': 0}])
    # ConvertToPolyline converts external_radius = r + m_width / 2.0 to GetArcToSegmentCount's
    # int before the call. The arc's exact centre is (5e8, 5e8) and its radius sqrt(1.25e18),
    # about 1118033988.75 (1118033988^2 < 1.25e18 < 1118033989^2); both programs construct it
    # with that centre. The operations of the call before the conversion do not depend on the
    # width beyond the one-segment tests, and are defined (Rust checks each and reaches the call
    # with the narrower width). With m_width = INT_MAX the external radius, about
    # 2191775812.25, is outside int: undefined, refused before the call Rust defers. With
    # m_width = 2058899316 it is about 2147483646.75 and the call is reached (deferred in Rust).
    wide = ((1500000000, 0), (0, 1500000000), (-500000000, 0))
    assert 1118033988 ** 2 < 125 * 10**16 < 1118033989 ** 2
    assert 1118033989 + INT_MAX // 2 > INT_MAX and 1118033989 + 2058899316 // 2 <= INT_MAX
    c.add('hand-polyline-radius-outside-int', {'arc': tp(*wide, INT_MAX),
                                               'calls': [{'call': 'convert_to_polyline', 'max_error': 1}]},
          'undefined')
    c.add('hand-polyline-radius-inside-int', {'arc': tp(*wide, 2058899316),
                                              'calls': [{'call': 'convert_to_polyline', 'max_error': 1000000,
                                                         'actual': 0}]},
          'case')
    add('default-all', {'ctor': 'default'}, Arc('exact', ((0, 0), (0, 0), (0, 0)), 0, [(0, 0), (0, 0)], ((0, 0), 0)),
        [{'call': n} for n in ('central_angle', 'start_angle', 'length', 'radius', 'stream', 'clone',
                               'reversed', 'bbox')])
    add('segments-parallel', {'ctor': 'segments', 'seg_a': [[0, 0], [10, 0]], 'seg_b': [[0, 5], [10, 5]],
                              'radius': 5, 'width': 3},
        construct_exact((0, 0), (5, 5), (10, 0), 3), [{'call': 'center'}])
    add('segments-zero-length', {'ctor': 'segments', 'seg_a': [[3, 3], [3, 3]], 'seg_b': [[0, 5], [10, 5]],
                                 'radius': 5, 'width': 0},
        construct_exact((3, 3), (3, 3), (3, 3), 0), [{'call': 'radius'}])
    # Width conversions of ConstructFromStartEndAngle: NaN, infinities and |w| >= 2^31 are
    # undefined; 2147483647.9 truncates to INT_MAX.
    for i, w in enumerate([NAN, INF, NINF, deg(2147483648.0), deg(-2147483649.0), deg(2147483647.75),
                           deg(-2147483648.75)]):
        verdict_ok = w in (deg(2147483647.75), deg(-2147483648.75))
        calls = [{'call': 'construct_start_end_angle', 'start': [0, 0], 'end': [10000, 0],
                  'angle': deg(90), 'width': w}]
        req = {'arc': {'ctor': 'default'}, 'calls': calls}
        c.add(f'hand-width-{i}', req, 'case' if verdict_ok else 'undefined')
    # Move, Mirror and Rotate at the int limits.
    # A circle reaching to about 1000 below x = INT_MAX (geometry pure p001's limit arc).
    lim = ((INT_MAX - 10**6 - 6000, -10**6), (INT_MAX - 6000, -10**5), (INT_MAX - 10**6 - 6000, 10**6))
    for i, call in enumerate([{'call': 'move', 'vector': [10000, 0]}, {'call': 'move', 'vector': [-10, 0]},
                              {'call': 'mirror', 'vector': [0, 0], 'direction': 'left_right'},
                              {'call': 'mirror', 'vector': [INT_MAX, 0], 'direction': 'left_right'},
                              {'call': 'rotate', 'angle': deg(180), 'center': [0, 0], '_quarter': 2},
                              {'call': 'rotate', 'angle': deg(90), 'center': [INT_MAX, 0], '_quarter': 1}]):
        arc = construct_exact(*lim, 0)
        arc.kind = 'limit'
        add(f'limits-{i}', tp(*lim), arc, [call])
    # Collide's minDist = aClearance + m_width / 2 overflows.
    arc = construct_exact(*base, 4)
    add('collide-min-dist', tp(*base, 4), arc,
        [{'call': 'collide_point', 'point': [0, 10], 'clearance': INT_MAX}])


def gen_malformed(c):
    arc = tp((10, 0), (0, 10), (-10, 0))
    bad = [
        ('missing-calls', {'arc': arc}, 'unexpected or missing field'),
        ('extra-field', {'arc': arc, 'calls': [], 'x': 1}, 'unexpected or missing field'),
        ('arc-not-object', {'arc': [], 'calls': []}, 'expected arc object and calls array'),
        ('calls-not-array', {'arc': arc, 'calls': {}}, 'expected arc object and calls array'),
        ('too-many-calls', {'arc': arc, 'calls': [{'call': 'center'}] * 65}, 'expected arc object and calls array'),
        ('unknown-ctor', {'arc': {'ctor': 'nope'}, 'calls': []}, 'unknown constructor'),
        ('ctor-not-string', {'arc': {'ctor': 3}, 'calls': []}, 'expected string: ctor'),
        ('three-point-missing', {'arc': {'ctor': 'three_point', 'start': [0, 0]}, 'calls': []},
         'unexpected or missing field'),
        ('point-not-pair', {'arc': {'ctor': 'three_point', 'start': [0], 'mid': [0, 0], 'end': [1, 1], 'width': 0},
                            'calls': []}, 'expected point'),
        ('point-out-of-range', {'arc': {'ctor': 'three_point', 'start': [2**31, 0], 'mid': [0, 0], 'end': [1, 1],
                                        'width': 0}, 'calls': []}, 'integer out of range'),
        ('width-float', {'arc': {'ctor': 'three_point', 'start': [0, 0], 'mid': [5, 5], 'end': [10, 0],
                                 'width': 1.5}, 'calls': []}, 'integer out of range'),
        ('angle-bad-hex', {'arc': {'ctor': 'center_angle', 'center': [0, 0], 'start': [1, 0], 'angle': 'xyz',
                                   'width': 0}, 'calls': []}, 'invalid hex: angle'),
        ('angle-not-string', {'arc': {'ctor': 'center_angle', 'center': [0, 0], 'start': [1, 0], 'angle': 1,
                                      'width': 0}, 'calls': []}, 'expected string: angle'),
        ('seg-not-pair', {'arc': {'ctor': 'segments', 'seg_a': [[0, 0]], 'seg_b': [[0, 0], [1, 1]], 'radius': 1,
                                  'width': 0}, 'calls': []}, 'expected segment'),
        ('copy-source-missing', {'arc': {'ctor': 'copy', 'source': 3}, 'calls': []}, 'expected object'),
        ('unknown-call', {'arc': arc, 'calls': [{'call': 'nope'}]}, 'unknown call'),
        ('call-not-object', {'arc': arc, 'calls': [3]}, 'expected object'),
        ('call-name-missing', {'arc': arc, 'calls': [{}]}, 'expected string: call'),
        ('plain-extra', {'arc': arc, 'calls': [{'call': 'center', 'x': 1}]}, 'unexpected or missing field'),
        ('prefill-too-long', {'arc': arc, 'calls': [{'call': 'intersect_line', 'seg': [[0, 0], [1, 1]],
                                                     'prefill': [[0, 0]] * 5}]}, 'expected prefill'),
        ('direction-unknown', {'arc': arc, 'calls': [{'call': 'mirror', 'vector': [0, 0], 'direction': 'up'}]},
         'unknown direction'),
        ('clockwise-not-bool', {'arc': arc, 'calls': [{'call': 'construct_start_end_center', 'start': [1, 0],
                                                       'end': [0, 1], 'center': [0, 0], 'clockwise': 1,
                                                       'width': '0000000000000000'}]}, 'expected bool: clockwise'),
        ('dist-out-of-range', {'arc': arc, 'calls': [{'call': 'nearest_points_seg', 'seg': [[0, 0], [1, 1]],
                                                      'a': [0, 0], 'b': [0, 0], 'dist': 2**63}]},
         'integer out of range'),
        ('arc-field-missing', {'arc': arc, 'calls': [{'call': 'intersect_arc', 'arc': 1, 'prefill': []}]},
         'expected object'),
    ]
    for name, inp, msg in bad:
        c.refuse(f'malformed-{name}', inp, msg)


def generate():
    c = Corpus()
    rng = random.Random(SEED)
    gen_hand(c)
    gen_small(c, rng)
    gen_limits(c, rng)
    gen_malformed(c)
    return c


def lines_text(rows):
    return ''.join(json.dumps(r, sort_keys=False) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    c = generate()
    outputs = [(CASES, lines_text(c.cases)), (CONTROLS, lines_text(c.controls))]
    if args.check:
        for path, text in outputs:
            current = path.read_text(encoding='utf-8').splitlines() if path.exists() else None
            if current != text.splitlines():
                raise SystemExit(f'{path} is not the generator output')
        print('generated files are current')
        return
    for path, text in outputs:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text.encode('utf-8'))
    ops = {}
    for r in c.cases:
        for call in r['input']['calls']:
            ops[call['call']] = ops.get(call['call'], 0) + 1
    print(f'{len(c.cases)} cases, {len(c.controls)} controls; calls:', dict(sorted(ops.items())))


if __name__ == '__main__':
    main()
