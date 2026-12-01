#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the shape_line_chain.cpp lines 2028-3308 unit
(libs.kimath.src.geometry.shape_line_chain.application.ui.p002).

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined and inside the
adapter's verified domain) and port/oracle/fixtures/shape-line-chain-source-controls.jsonl
(requests both programs must refuse, with the refusal). No result is written anywhere.

Every program draws from a generator seeded by its own name, so adding a family or a program
never changes another, and generation never depends on the classification.

Random programs keep every coordinate within 2^24 and build arcs only as exact semicircles of
small radius. In that regime no int or int64_t operation of any body or callee can overflow, so
the model below classifies them exactly with integers alone: the undefined evaluations left are
structural (an index outside m_points, m_shapes or m_arcs, CPoint or CLastPoint of an empty
chain, the first polyline of a POINT_INSIDE_TRACKER being empty), and the remaining decisions are
the verified domains of calls into deferred bodies and the deferrals themselves. A call that may
defer or mutate the chains is only ever a program's last call, so the model never needs a
deferred body's effect or a geometric result. The ray test of PointInside is replayed exactly
(the int rescale of util.cpp), as is the POINT_INSIDE_TRACKER, whose double determinant is
rounded to binary64 with integers.

Hand programs ("edge-*", "limit-*") probe int and int64_t limits; each carries its
classification, which both programs must reproduce (compare_controls.py and kicad-difftest).
Malformed requests ("malformed-*") are controls with the decoder's message.

Aliased outputs are harness limits, not invalid C++: Split and OffsetLine may legitimately be
given the chain itself or one chain for several outputs (the evaluation stays defined), but the
Rust borrows cannot express that aliasing, so both adapters refuse such a request before any body
runs ("aliased chains") and the program is a control. Two are hand programs that keep their
historical "malformed-*-alias" identifiers; the rest are random programs with too few chains.

--check verifies the committed files equal the generator output byte for byte. Git keeps both
files LF on every host (port/.gitattributes, text eol=lf), so a CRLF copy is stale.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.shape_line_chain.application.ui.p002'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/shape-line-chain-source-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
I64_MIN, I64_MAX = -2**63, 2**63 - 1
U64 = 2**64
DOMAIN = 1 << 20
OFFSET_DOMAIN = 1 << 16
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined shape_line_chain operation'}
OUTSIDE = {'kind': 'invalid_input', 'message': 'outside the verified domain'}
P001 = 'libs.kimath.src.geometry.shape_line_chain.application.ui.p001'
SPS1 = 'libs.kimath.src.geometry.shape_poly_set.application.ui.p001'
SEED = 20261201
ARE_PT = (-1, -1)


class Undefined(Exception):
    """The pinned evaluation reaches undefined behaviour."""


class Outside(Exception):
    """A call into a deferred body outside the adapter's verified domain."""


class Malformed(Exception):
    """A request the decoder refuses before any body runs; carries the message."""


class HarnessLimit(Exception):
    """A defined request the adapters cannot express (aliased output chains); carries the
    refusal both adapters return before any body runs."""


class Deferred(Exception):
    """A call the Rust port defers; carries its owner."""

    def __init__(self, upstream, unit):
        super().__init__(upstream)
        self.owner = {'upstream': upstream, 'unit': unit}


SEGMENT = ('SHAPE_LINE_CHAIN::Segment', P001)


def I(v):
    if not INT_MIN <= v <= INT_MAX:
        raise Undefined()
    return v


def L(v):
    if not I64_MIN <= v <= I64_MAX:
        raise Undefined()
    return v


def trunc_div(a, b):
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q


def to_int(v):
    """The modular int64_t -> int conversion."""
    v &= 0xffffffff
    return v - (1 << 32) if v & 0x80000000 else v


def clamp(v):
    return max(INT_MIN, min(INT_MAX, v))


def rescale_int(num, value, den):
    """util.cpp's int rescale: int64_t product, rounding by half the denominator, modular int."""
    n = num * value
    if (n < 0) != (den < 0):
        q = trunc_div(n - trunc_div(den, 2), den)
    else:
        q = trunc_div(n + trunc_div(den, 2), den)
    return to_int(q)


def round_double(n):
    """An integer rounded to binary64 (nearest, ties to even), exactly."""
    if n == 0:
        return 0
    m = abs(n)
    shift = m.bit_length() - 53
    if shift <= 0:
        return n
    q, r = divmod(m, 1 << shift)
    half = 1 << (shift - 1)
    if r > half or (r == half and q & 1):
        q += 1
    v = q << shift
    return v if n > 0 else -v


class Box:
    """BOX2I as the cached box: position and size (int64_t)."""

    def __init__(self):
        self.pos = [0, 0]
        self.size = [0, 0]

    def compute(self, points):
        if not points:
            return
        lo = [min(p[0] for p in points), min(p[1] for p in points)]
        hi = [max(p[0] for p in points), max(p[1] for p in points)]
        self.pos = lo
        self.size = [I(hi[0] - lo[0]), I(hi[1] - lo[1])]

    def inflate(self, d):
        for k in (0, 1):
            pos, size = self.pos[k], self.size[k]
            if size >= 0:
                if size < -2 * d:
                    self.pos[k], self.size[k] = to_int(pos + trunc_div(size, 2)), 0
                else:
                    lo, hi = clamp(pos - d), clamp(pos + size + d)
                    self.pos[k], self.size[k] = lo, hi - lo
            else:
                if size > 2 * d:
                    self.pos[k], self.size[k] = to_int(pos - trunc_div(size, 2)), 0
                else:
                    hi, lo = clamp(pos + d), clamp(pos + size - d)
                    self.pos[k], self.size[k] = hi, lo - hi

    def contains(self, p):
        rx, ry = p[0] - self.pos[0], p[1] - self.pos[1]
        sx, sy = self.size
        if sx < 0:
            sx = -sx
            rx += sx
        if sy < 0:
            sy = -sy
            ry += sy
        return rx >= 0 and ry >= 0 and ry <= sy and rx <= sx


class Chain:
    def __init__(self, spec):
        self.points = [tuple(p) for p in spec['points']]
        self.shapes = [tuple(s) for s in spec['shapes']] if 'shapes' in spec else [ARE_PT] * len(self.points)
        # A semicircle arc's P0 and P1 are its start and end, unchanged by the constructor.
        self.arcs = [(tuple(a['start']), tuple(a['end'])) for a in spec.get('arcs', [])]
        self.closed = spec.get('closed', False)
        self.width = spec.get('width', 0)
        self.bbox = Box()

    def n(self):
        return len(self.points)

    def segment_count(self):
        c = self.n() - 1
        if self.closed:
            c += 1
        return max(0, c)

    def cpoint(self, i):
        n = self.n()
        if i < 0:
            i += n
        elif i >= n:
            i -= n
        if not 0 <= i < n:
            raise Undefined()
        return self.points[i]

    def plain(self, limit=DOMAIN):
        return (not self.arcs and len(self.shapes) == self.n()
                and all(s == ARE_PT for s in self.shapes)
                and all(abs(x) <= limit and abs(y) <= limit for x, y in self.points))

    # shape_line_chain.cpp p002 and the shape_line_chain.h accessors -----------------------------

    def is_shared_pt(self, i):
        return i < len(self.shapes) and self.shapes[i][0] != -1 and self.shapes[i][1] != -1

    def is_pt_on_arc(self, i):
        return i < len(self.shapes) and self.shapes[i] != ARE_PT

    def arc_index(self, i):
        if self.is_shared_pt(i):
            return self.shapes[i][1]
        if i >= len(self.shapes):
            raise Undefined()
        return self.shapes[i][0]

    def arc(self, index):
        index %= U64
        if index >= len(self.arcs):
            raise Undefined()
        return self.arcs[index]

    def point(self, i):
        if i >= self.n():
            raise Undefined()
        return self.points[i]

    def is_arc_segment(self, seg):
        size = len(self.shapes)
        nxt = (seg + 1) % U64
        if nxt > (size - 1) % U64:
            if nxt == size and self.closed and self.is_shared_pt(0):
                nxt = 0
            else:
                return False
        if not self.is_pt_on_arc(seg):
            return False
        return self.arc_index(seg) == self.shapes[nxt][0]

    def is_arc_start(self, i):
        if not self.is_arc_segment(i) or self.is_shared_pt(i):
            return self.is_arc_segment(i)
        return self.arc(self.arc_index(i))[0] == self.point(i)

    def is_arc_end(self, i):
        n = self.n()
        prev = (i - 1) % U64
        if i == 0:
            prev = (n - 1) % U64
        elif i > (n - 1) % U64:
            return False
        if not self.is_arc_segment(prev):
            return False
        if self.is_shared_pt(i):
            return True
        return self.arc(self.arc_index(i))[1] == self.point(i)

    def ray_inside(self, pt):
        """SHAPE_LINE_CHAIN_BASE::PointInside's even-odd loop, exactly."""
        n = self.n()
        inside = False
        for i in range(n):
            p1 = self.cpoint(i)
            p2 = self.cpoint(0 if i + 1 == n else i + 1)
            dx, dy = I(p2[0] - p1[0]), I(p2[1] - p1[1])
            if dy == 0:
                continue
            d = rescale_int(dx, I(pt[1] - p1[1]), dy)
            if (p1[1] >= pt[1]) != (p2[1] >= pt[1]) and I(pt[0] - p1[0]) < d:
                inside = not inside
        return inside


def within(p, limit=DOMAIN):
    return abs(p[0]) <= limit and abs(p[1]) <= limit


# The model of one call ------------------------------------------------------------------------------

def edge_model(c, pt, accuracy):
    """EdgeContainingPoint on a chain: its segments defer (Segment, p001)."""
    I(accuracy + 1)
    if c.n() == 0:
        return
    if c.n() == 1:
        dx, dy = c.points[0][0] - pt[0], c.points[0][1] - pt[1]
        L(L(dx * dx) + L(dy * dy))
        return
    if c.plain() and within(pt):
        raise Deferred(*SEGMENT)
    raise Outside()


def point_inside_model(c, pt, accuracy, cache):
    if cache and not c.bbox.contains(pt):
        return
    if not c.closed or c.n() < 3:
        return
    if c.ray_inside(pt) or accuracy <= 1:
        return
    edge_model(c, pt, accuracy)


class Tracker:
    def __init__(self, point):
        self.point = tuple(point)
        self.last = (0, 0)
        self.first = (0, 0)
        self.state = 0
        self.count = 0

    def process(self, ip, nxt):
        m = self.point
        if nxt[1] == m[1] and (nxt[0] == m[0] or (ip[1] == m[1] and ((nxt[0] > m[0]) == (ip[0] < m[0])))):
            self.state = -1
            return False
        if (ip[1] < m[1]) != (nxt[1] < m[1]):
            if ip[0] >= m[0] and nxt[0] > m[0]:
                self.state = 1 - self.state
            elif (ip[0] >= m[0]) or nxt[0] > m[0]:
                a, b = I(ip[0] - m[0]), I(nxt[1] - m[1])
                cc, dd = I(nxt[0] - m[0]), I(ip[1] - m[1])
                d = round_double(round_double(a * b) - round_double(cc * dd))
                if d == 0:
                    self.state = -1
                    return False
                if (d > 0) == (nxt[1] > ip[1]):
                    self.state = 1 - self.state
        return True

    def add(self, poly):
        if not self.count:
            self.last = poly.cpoint(0)
            self.first = poly.cpoint(0)
        self.count = I(self.count + poly.n())
        for i in range(1, poly.n()):
            p = poly.cpoint(i)
            if not self.process(self.last, p):
                return
            self.last = p


def unique_model(c):
    """The duplicate-vertex pass: only m_shapes indices can be undefined."""
    np_, i = c.n(), 0

    def shape(k):
        if k >= len(c.shapes):
            raise Undefined()
        return c.shapes[k]

    while i < np_:
        j = i + 1
        while j < np_ and c.points[i] == c.points[j] and (
                shape(i) == shape(j) or shape(i) == ARE_PT or shape(j) == ARE_PT):
            j += 1
        if shape(i) == ARE_PT:
            shape(j - 1)
        i = j


def model(chains, call):
    name = call['call']
    if name == 'tracker':
        t = Tracker(call['point'])
        for op in call['ops']:
            if op['op'] == 'add':
                t.add(chains[op['b']])
            else:
                t.process(t.last, t.first)
        return
    if name.startswith('tri_'):
        return  # small coordinates: no overflow
    c = chains[call['a']]
    if name in ('is_arc_start', 'is_arc_end'):
        getattr(c, name)(call['index'])
    elif name == 'check_clearance':
        if c.n() >= 2:
            if c.plain() and within(call['point']):
                raise Deferred(*SEGMENT)
            raise Outside()
    elif name == 'self_intersecting_with_arcs':
        arci = c.arc_index(0)
        if arci != -1:
            c.arc(arci)
            raise Outside()
        if c.plain():
            raise Deferred(*SEGMENT)
        raise Outside()
    elif name == 'nearest_point':
        if c.n() != 0:
            if c.plain() and within(call['point']):
                raise Deferred(*SEGMENT)
            raise Outside()
    elif name == 'nearest_segment':
        if c.segment_count() != 0:
            if c.plain() and within(call['point']):
                raise Deferred(*SEGMENT)
            raise Outside()
    elif name == 'intersects':
        if c.plain() and chains[call['b']].plain():
            raise Deferred('SHAPE_LINE_CHAIN::Intersect(const SHAPE_LINE_CHAIN&, INTERSECTIONS&, bool, BOX2I*)', P001)
        raise Outside()
    elif name == 'point_along':
        if call['length'] == 0:
            c.cpoint(0)
        elif c.segment_count() == 0:
            if c.n() == 0:
                raise Undefined()
        elif c.plain() and abs(call['length']) <= DOMAIN:
            raise Deferred(*SEGMENT)
        else:
            raise Outside()
    elif name in ('remove_duplicate_points', 'simplify2'):
        if c.n() == 3 and (c.points[0] == c.points[1] or c.points[1] == c.points[2]):
            if c.plain():
                raise Deferred('SHAPE_LINE_CHAIN::Remove(int, int)', P001)
            raise Outside()
        if c.n() > 3:
            unique_model(c)
    elif name == 'simplify':
        if c.n() >= 3 and not c.shapes:
            raise Undefined()
    elif name == 'compare_geometry':
        # Simplify on each copy, this chain's first.
        for k in (call['a'], call['b']):
            if chains[k].n() >= 3 and not chains[k].shapes:
                raise Undefined()
    elif name == 'split':
        slots = [call['a'], call['pre'], call['mid'], call['post']]
        if len(set(slots)) != 4:
            raise HarnessLimit('aliased chains')
        if c.plain() and within(call['start']) and within(call['end']):
            if c.n() == 0:
                raise Deferred('SHAPE_LINE_CHAIN::Split(const VECTOR2I&, bool)', P001)
            raise Deferred(*SEGMENT)
        raise Outside()
    elif name == 'offset_line':
        if len({call['a'], call['left'], call['right']}) != 3:
            raise HarnessLimit('aliased chains')
        if c.n() >= 2:
            if (c.plain(OFFSET_DOMAIN) and c.n() <= 8 and 1 <= call['amount'] <= OFFSET_DOMAIN
                    and 1 <= call['max_error'] <= OFFSET_DOMAIN and 0 <= call['corner'] <= 4):
                raise Deferred('SHAPE_POLY_SET::OffsetLineChain', SPS1)
            raise Outside()
    elif name == 'transform_to_polygon':
        raise Deferred('SHAPE_POLY_SET::AddOutline', SPS1)
    elif name == 'base_point_inside':
        point_inside_model(c, call['point'], call.get('accuracy', 0), call.get('use_bbox_cache', False))
    elif name in ('base_point_on_edge', 'base_edge_containing_point'):
        edge_model(c, call['point'], call.get('accuracy', 0))
    elif name == 'generate_bbox_cache':
        c.bbox = Box()
        c.bbox.compute(c.points)
        if c.width != 0:
            c.bbox.inflate(c.width)


# Corpus ----------------------------------------------------------------------------------------------

class Corpus:
    def __init__(self):
        self.cases = []
        self.controls = []
        self.names = set()
        self.deferred = 0

    def request(self, name, inp):
        assert name not in self.names, name
        self.names.add(name)
        return {'unit': UNIT, 'case': name, 'input': inp}

    def add(self, name, inp, expect=None):
        """Classify a program by the model, or by its hand label `expect` (a case or an error)."""
        if expect is None:
            chains = [Chain(s) for s in inp['chains']]
            outcome = None
            try:
                for call in inp['calls']:
                    model(chains, call)
            except (Undefined, Outside, Deferred, Malformed, HarnessLimit) as e:
                outcome = e
            if isinstance(outcome, (Malformed, HarnessLimit)):
                expect = {'kind': 'invalid_input', 'message': str(outcome)}
            elif isinstance(outcome, Undefined):
                expect = UNDEFINED
            elif isinstance(outcome, Outside):
                expect = OUTSIDE
            else:
                expect = 'deferred' if outcome else 'case'
        if expect in ('case', 'deferred'):
            self.deferred += expect == 'deferred'
            self.cases.append(self.request(name, inp))
        else:
            self.controls.append({'error': expect, 'request': self.request(f'control-{name}', inp)})


def own_rng(name):
    return random.Random(f'{SEED}/{name}')


def coord(rng, scale):
    return rng.randint(-scale, scale)


def rand_point(rng, scale):
    return [coord(rng, scale), coord(rng, scale)]


def semicircle(rng, scale):
    """An arc through (cx + r, cy), (cx, cy + r), (cx - r, cy): exact centre and radius."""
    r = rng.randint(1, max(1, min(scale, 1000)))
    cx, cy = coord(rng, min(scale, 1 << 16)), coord(rng, min(scale, 1 << 16))
    if rng.random() < 0.5:
        return {'start': [cx + r, cy], 'mid': [cx, cy + r], 'end': [cx - r, cy], 'width': rng.choice([0, 0, 2, 10])}
    return {'start': [cx - r, cy], 'mid': [cx, cy - r], 'end': [cx + r, cy], 'width': 0}


def rand_chain(rng, arcs_allowed=True, consistent=False):
    scale = rng.choice([3, 10, 100, 1000, DOMAIN, DOMAIN, 1 << 24] if rng.random() < 0.15 else [3, 10, 100, 1000, 20000])
    n = rng.choice([0, 1, 2, 3, 3, 4, 4, 5, 6, 7, 9, 12])
    pts = []
    for _ in range(n):
        r = rng.random()
        if pts and r < 0.15:
            pts.append(list(pts[-1]))            # a duplicate vertex
        elif len(pts) >= 2 and r < 0.3:
            a, b = pts[-2], pts[-1]                # a collinear continuation
            k = rng.randint(1, 3)
            p = [b[0] + k * (b[0] - a[0]), b[1] + k * (b[1] - a[1])]
            pts.append(p if within(p, 1 << 24) else rand_point(rng, scale))
        else:
            pts.append(rand_point(rng, scale))
    spec = {'points': pts}
    if rng.random() < 0.5:
        spec['closed'] = rng.random() < 0.6
    if rng.random() < 0.2:
        spec['width'] = rng.choice([0, 1, 7, 100, -3])
    if arcs_allowed and rng.random() < 0.4:
        arcs = [semicircle(rng, scale) for _ in range(rng.randint(1, 3))]
        spec['arcs'] = arcs
        shapes = []
        for i in range(n):
            r = rng.random()
            if r < 0.35:
                shapes.append([-1, -1])
            elif r < 0.75:
                shapes.append([rng.randrange(len(arcs)), -1])
            elif r < 0.9:
                a = rng.randrange(len(arcs))
                shapes.append([a, rng.choice([a + 1, rng.randrange(len(arcs))])])
            else:
                shapes.append(rng.choice([[len(arcs), -1], [-1, 0], [5, 6], [-1, len(arcs) + 1]]))
        # Some arc points are placed at the arc's start or end.
        for i in range(n):
            if shapes[i][0] >= 0 and shapes[i][0] < len(arcs) and rng.random() < 0.4:
                pts[i] = list(arcs[shapes[i][0]][rng.choice(['start', 'end'])])
        if not consistent and rng.random() < 0.15:
            shapes = shapes[:rng.randint(0, n)]
        spec['shapes'] = shapes
    elif not consistent and rng.random() < 0.05:
        spec['shapes'] = [[-1, -1]] * rng.randint(0, n)
    return spec


def index_arg(rng, n):
    return rng.choice([0, 0, 1, max(0, n - 1), n, n + 1, rng.randrange(max(1, n + 2)), U64 - 1, 2**63])


NONMUT = ['is_shared_pt', 'is_pt_on_arc', 'is_arc_segment', 'is_arc_start', 'is_arc_end', 'clone',
          'format', 'area', 'self_intersecting', 'nearest_point_seg', 'generate_bbox_cache',
          'tracker', 'tri_point_inside', 'tri_point_on_edge', 'tri_edge_containing_point']
FINAL = ['check_clearance', 'nearest_point', 'nearest_segment', 'point_along',
         'self_intersecting_with_arcs', 'intersects', 'split', 'offset_line',
         'transform_to_polygon', 'remove_duplicate_points', 'simplify', 'simplify2',
         'compare_geometry', 'base_point_inside', 'base_point_on_edge',
         'base_edge_containing_point']


def make_call(rng, chains, name):
    k = len(chains)
    a = rng.randrange(k)
    c = chains[a]
    n = len(c['points'])
    scale = max([abs(v) for p in c['points'] for v in p] + [10])
    near = lambda: (list(rng.choice(c['points'])) if c['points'] and rng.random() < 0.3
                    else rand_point(rng, min(scale * 2, 1 << 24)))
    call = {'call': name, 'a': a}
    if name in ('is_shared_pt', 'is_pt_on_arc', 'is_arc_segment', 'is_arc_start', 'is_arc_end'):
        call['index'] = index_arg(rng, n)
    elif name == 'format':
        if rng.random() < 0.5:
            call['cplusplus'] = rng.random() < 0.5
    elif name == 'area':
        if rng.random() < 0.6:
            call['absolute'] = rng.random() < 0.5
    elif name == 'nearest_point_seg':
        call['seg'] = [rand_point(rng, scale), rand_point(rng, scale)]
        call['dist'] = rng.choice([0, 5, INT_MAX, INT_MIN])
    elif name == 'tracker':
        del call['a']
        call['point'] = near()
        ops = []
        for _ in range(rng.randint(1, 4)):
            if rng.random() < 0.65:
                ops.append({'op': 'add', 'b': rng.randrange(k)})
            else:
                ops.append({'op': 'is_inside'})
        call['ops'] = ops
    elif name.startswith('tri_'):
        del call['a']
        call['vertices'] = [rand_point(rng, 1000) for _ in range(3)]
        call['point'] = rng.choice(call['vertices'] + [rand_point(rng, 1000)] * 3)
        if rng.random() < 0.6:
            call['accuracy'] = rng.choice([0, 1, 2, 10, 100, -5])
        if name == 'tri_point_inside' and rng.random() < 0.3:
            call['use_bbox_cache'] = rng.random() < 0.5
    elif name in ('check_clearance',):
        call['point'] = near()
        call['dist'] = rng.choice([0, 1, 3, 100, -1, INT_MAX])
    elif name in ('nearest_point', 'nearest_segment'):
        call['point'] = near()
        if name == 'nearest_point' and rng.random() < 0.5:
            call['allow_internal'] = rng.random() < 0.5
    elif name == 'point_along':
        call['length'] = rng.choice([0, 0, 1, 10, 1000, -5, DOMAIN + 1, INT_MAX])
    elif name in ('intersects', 'compare_geometry'):
        call['b'] = rng.randrange(k)
        if name == 'compare_geometry':
            if rng.random() < 0.6:
                call['cyclical'] = rng.random() < 0.6
            if rng.random() < 0.5:
                call['epsilon'] = rng.choice([0, 1, 5, 100])
    elif name == 'split':
        others = [i for i in range(k) if i != a]
        rng.shuffle(others)
        call['start'], call['end'] = near(), near()
        call['pre'], call['mid'], call['post'] = (others + [a, a, a])[:3]
    elif name == 'offset_line':
        others = [i for i in range(k) if i != a]
        rng.shuffle(others)
        call['amount'] = rng.choice([1, 10, 500, 0, -10, 70000])
        call['corner'] = rng.choice([0, 1, 2, 3, 4, 5, -1])
        call['max_error'] = rng.choice([1, 5, 100, 0])
        call['left'], call['right'] = (others + [a, a])[:2]
        if rng.random() < 0.4:
            call['simplify'] = rng.random() < 0.5
    elif name == 'transform_to_polygon':
        call['error'] = rng.choice([0, 10, 5000])
        call['error_loc'] = rng.choice(['outside', 'inside'])
    elif name == 'simplify':
        if rng.random() < 0.7:
            call['tolerance'] = rng.choice([0, 0, 1, 2, 10, 1000, -1])
    elif name == 'simplify2':
        if rng.random() < 0.6:
            call['remove_colinear'] = rng.random() < 0.7
    elif name in ('base_point_inside', 'base_point_on_edge', 'base_edge_containing_point'):
        call['point'] = near()
        if rng.random() < 0.7:
            call['accuracy'] = rng.choice([0, 1, 2, 5, 100, -2])
        if name == 'base_point_inside' and rng.random() < 0.5:
            call['use_bbox_cache'] = rng.random() < 0.7
    return call


def consistent(spec):
    return len(spec.get('shapes', spec['points'])) == len(spec['points'])


def gen_random(corpus, family, count, finals):
    for n in range(count):
        name = f'{family}-{n}'
        rng = own_rng(name)
        chains = [rand_chain(rng, consistent=family == 'geometry') for _ in range(rng.choice([1, 1, 2, 3, 4]))]
        calls = []
        for _ in range(rng.choice([0, 1, 2, 3, 4])):
            calls.append(make_call(rng, chains, rng.choice(NONMUT)))
        if rng.random() < 0.85:
            name_final = rng.choice(finals)
            # Split and OffsetLine write distinct chains: most programs give them empty outputs
            # (the rest keep too few chains and are the adapters' aliasing harness limits).
            need = {'split': 4, 'offset_line': 3}.get(name_final, 0)
            if len(chains) < need and rng.random() < 0.85:
                chains += [{'points': []} for _ in range(need - len(chains))]
            final = make_call(rng, chains, name_final)
            # Simplify and CompareGeometry read m_shapes along a geometric path: the random
            # programs give them consistent shapes (or none, read first).
            if final['call'] in ('simplify', 'compare_geometry'):
                for i in {final['a'], final.get('b', final['a'])}:
                    if not consistent(chains[i]) and chains[i].get('shapes'):
                        chains[i]['shapes'] = chains[i]['shapes'] + [[-1, -1]] * (
                            len(chains[i]['points']) - len(chains[i]['shapes']))
            calls.append(final)
        corpus.add(name, {'chains': chains, 'calls': calls})


# Hand programs ------------------------------------------------------------------------------------------

def gen_edges(corpus):
    def prog(name, chains, calls, expect=None):
        corpus.add(f'edge-{name}', {'chains': chains, 'calls': calls}, expect)

    sq = {'points': [[0, 0], [10, 0], [10, 10], [0, 10]], 'closed': True}
    arc = {'start': [10, 0], 'mid': [0, 10], 'end': [-10, 0], 'width': 0}
    arc2 = {'start': [-10, 0], 'mid': [-20, -10], 'end': [-30, 0], 'width': 0}
    # A chain of two arcs sharing a point, then a plain segment, closed back to the start.
    arcs = {'points': [[10, 0], [7, 7], [0, 10], [-7, 7], [-10, 0], [-20, -10], [-30, 0], [-30, 30]],
            'shapes': [[0, -1], [0, -1], [0, -1], [0, -1], [0, 1], [1, -1], [1, -1], [-1, -1]],
            'arcs': [arc, arc2], 'closed': True}
    for i in list(range(9)) + [U64 - 1]:
        prog(f'arcs-{i}', [arcs], [{'call': c, 'a': 0, 'index': i} for c in
                                   ('is_shared_pt', 'is_pt_on_arc', 'is_arc_segment', 'is_arc_start', 'is_arc_end')])
    shared0 = dict(arcs, shapes=[[1, 0]] + arcs['shapes'][1:])
    prog('shared-start-closed', [shared0], [{'call': c, 'a': 0, 'index': i} for i in (0, 6, 7, 8)
                                           for c in ('is_arc_segment', 'is_arc_start', 'is_arc_end')])
    prog('arc-index-minus-one', [{'points': [[0, 0], [1, 0]], 'shapes': [[-1, 0], [-1, 0]], 'arcs': [arc]}],
         [{'call': 'is_arc_start', 'a': 0, 'index': 0}])
    prog('arc-end-past-shapes', [{'points': [[10, 0], [0, 10], [-10, 0]], 'shapes': [[0, -1], [0, -1]],
                                  'arcs': [arc]}], [{'call': 'is_arc_end', 'a': 0, 'index': 2}])
    prog('arc-end-wraps-shared', [shared0], [{'call': 'is_arc_end', 'a': 0, 'index': 0}])
    prog('clone-arcs', [arcs], [{'call': 'clone', 'a': 0}, {'call': 'format', 'a': 0}])
    prog('area-empty-closed', [{'points': [], 'closed': True}], [{'call': 'area', 'a': 0, 'absolute': False}])
    prog('area-limits', [{'points': [[INT_MIN, INT_MIN], [INT_MAX, INT_MIN], [INT_MAX, INT_MAX],
                                     [INT_MIN, INT_MAX]], 'closed': True}],
         [{'call': 'area', 'a': 0}, {'call': 'area', 'a': 0, 'absolute': False}, {'call': 'format', 'a': 0}])
    prog('self-intersect-bow-tie', [{'points': [[0, 0], [10, 10], [10, 0], [0, 10]]}],
         [{'call': 'self_intersecting', 'a': 0}])
    prog('self-intersect-touching', [{'points': [[0, 0], [10, 0], [5, 0], [5, 5]]}],
         [{'call': 'self_intersecting', 'a': 0}])
    prog('self-intersect-closed-normal', [sq], [{'call': 'self_intersecting', 'a': 0}])
    for k, (p, q) in enumerate([([INT_MIN, 0], [0, 0]), ([INT_MIN + 1, 0], [5, 5]), ([0, 0], [INT_MAX, 0]),
                                ([0, INT_MIN], [1, 1]), ([0, INT_MAX - 1], [1, 1])]):
        prog(f'self-intersect-bounds-{k}', [{'points': [p, q, [3, 7]]}], [{'call': 'self_intersecting', 'a': 0}],
             UNDEFINED)
    prog('self-intersect-bounds-fit', [{'points': [[INT_MIN + 2, 0], [INT_MAX - 2, 0], [0, 5]]}],
         [{'call': 'self_intersecting', 'a': 0}], 'case')
    prog('swa-empty', [{'points': []}], [{'call': 'self_intersecting_with_arcs', 'a': 0}], UNDEFINED)
    prog('swa-empty-shapes', [{'points': [], 'shapes': [[-1, -1]]}], [{'call': 'self_intersecting_with_arcs', 'a': 0}],
         OUTSIDE)
    prog('swa-plain', [sq], [{'call': 'self_intersecting_with_arcs', 'a': 0}], 'deferred')
    prog('swa-bad-arc', [{'points': [[0, 0], [1, 1]], 'shapes': [[3, -1], [-1, -1]], 'arcs': [arc]}],
         [{'call': 'self_intersecting_with_arcs', 'a': 0}], UNDEFINED)
    prog('swa-arc', [arcs], [{'call': 'self_intersecting_with_arcs', 'a': 0}], OUTSIDE)
    prog('nearest-empty', [{'points': []}], [{'call': 'nearest_point', 'a': 0, 'point': [5, 5]},
                                             {'call': 'nearest_segment', 'a': 0, 'point': [5, 5]}], 'case')
    prog('nearest-seg-empty', [{'points': []}], [{'call': 'nearest_point_seg', 'a': 0, 'seg': [[0, 0], [1, 1]],
                                                  'dist': 77}], 'case')
    prog('nearest-seg-degenerate', [sq], [{'call': 'nearest_point_seg', 'a': 0, 'seg': [[3, 3], [3, 3]], 'dist': 0}],
         'case')
    prog('nearest-seg-limit', [{'points': [[INT_MAX, INT_MAX]]}],
         [{'call': 'nearest_point_seg', 'a': 0, 'seg': [[INT_MIN, INT_MIN], [INT_MAX, INT_MAX]], 'dist': 0}],
         UNDEFINED)
    prog('nearest-seg-wide', [{'points': [[1 << 30, -(1 << 30)], [0, 0]]}],
         [{'call': 'nearest_point_seg', 'a': 0, 'seg': [[-(1 << 30), 0], [1 << 30, 1]], 'dist': 0}], 'case')
    prog('nearest-one', [{'points': [[3, 4]]}], [{'call': 'nearest_point', 'a': 0, 'point': [0, 0]}], 'deferred')
    prog('nearest-segment-one', [{'points': [[3, 4]]}], [{'call': 'nearest_segment', 'a': 0, 'point': [0, 0]}],
         'case')
    prog('clearance-one', [{'points': [[3, 4]]}], [{'call': 'check_clearance', 'a': 0, 'point': [0, 0], 'dist': 5}],
         'case')
    prog('clearance-one-limit', [{'points': [[INT_MIN, INT_MIN]]}],
         [{'call': 'check_clearance', 'a': 0, 'point': [INT_MAX, INT_MAX], 'dist': INT_MAX}], 'case')
    prog('clearance-outside', [{'points': [[0, 0], [DOMAIN + 1, 0]]}],
         [{'call': 'check_clearance', 'a': 0, 'point': [0, 0], 'dist': 5}], OUTSIDE)
    prog('point-along-empty', [{'points': []}], [{'call': 'point_along', 'a': 0, 'length': 0}], UNDEFINED)
    prog('point-along-empty-length', [{'points': []}], [{'call': 'point_along', 'a': 0, 'length': 5}], UNDEFINED)
    prog('point-along-one', [{'points': [[7, 8]]}], [{'call': 'point_along', 'a': 0, 'length': 5},
                                                     {'call': 'point_along', 'a': 0, 'length': 0}], 'case')
    prog('point-along-long', [sq], [{'call': 'point_along', 'a': 0, 'length': DOMAIN + 1}], OUTSIDE)
    prog('rdp-three-dup', [{'points': [[0, 0], [0, 0], [5, 5]]}], [{'call': 'remove_duplicate_points', 'a': 0}],
         'deferred')
    prog('rdp-three', [{'points': [[0, 0], [1, 0], [5, 5]]}], [{'call': 'remove_duplicate_points', 'a': 0}], 'case')
    prog('rdp-dups', [{'points': [[0, 0], [0, 0], [1, 1], [1, 1], [1, 1], [2, 0]],
                       'shapes': [[-1, -1], [0, -1], [0, -1], [-1, -1], [1, -1], [-1, -1]], 'arcs': [arc, arc2]}],
         [{'call': 'remove_duplicate_points', 'a': 0}], 'case')
    prog('rdp-short-shapes', [{'points': [[0, 0], [0, 0], [1, 1], [2, 2]], 'shapes': [[-1, -1]]}],
         [{'call': 'remove_duplicate_points', 'a': 0}], UNDEFINED)
    prog('simplify-collinear-closed', [{'points': [[0, 0], [5, 0], [10, 0], [10, 10], [0, 10], [0, 5]],
                                        'closed': True}], [{'call': 'simplify', 'a': 0}], 'case')
    prog('simplify-all-collinear-closed', [{'points': [[0, 0], [5, 0], [10, 0], [15, 0]], 'closed': True}],
         [{'call': 'simplify', 'a': 0}], 'case')
    prog('simplify-arc-kept', [arcs], [{'call': 'simplify', 'a': 0, 'tolerance': 3}], 'case')
    prog('simplify-no-shapes', [{'points': [[0, 0], [1, 0], [2, 0]], 'shapes': []}], [{'call': 'simplify', 'a': 0}],
         UNDEFINED)
    prog('simplify-delta-overflow', [{'points': [[INT_MIN, 0], [1, 0], [2, 5]]}], [{'call': 'simplify', 'a': 0}],
         UNDEFINED)
    prog('simplify-bound-overflow', [{'points': [[0, INT_MAX], [0, -2], [5, INT_MAX]]}],
         [{'call': 'simplify', 'a': 0, 'tolerance': 0}], UNDEFINED)
    prog('simplify2-collinear', [{'points': [[0, 0], [5, 0], [5, 0], [10, 0], [10, 10]]}],
         [{'call': 'simplify2', 'a': 0}], 'case')
    prog('simplify2-keep-colinear', [{'points': [[0, 0], [5, 0], [5, 0], [10, 0], [10, 10]]}],
         [{'call': 'simplify2', 'a': 0, 'remove_colinear': False}], 'case')
    prog('simplify2-all-same', [{'points': [[1, 1]] * 5}], [{'call': 'simplify2', 'a': 0}], 'case')
    prog('simplify2-line-overflow', [{'points': [[INT_MIN, INT_MIN], [0, 0], [INT_MAX, INT_MAX], [INT_MAX, 0]]}],
         [{'call': 'simplify2', 'a': 0}], UNDEFINED)
    prog('compare-same', [sq, dict(sq, points=[[0, 10], [0, 0], [10, 0], [10, 10]])],
         [{'call': 'compare_geometry', 'a': 0, 'b': 1}, {'call': 'compare_geometry', 'a': 0, 'b': 1, 'cyclical': True},
          {'call': 'compare_geometry', 'a': 0, 'b': 1, 'epsilon': 10}], 'case')
    prog('compare-overflow', [{'points': [[INT_MAX, 0], [INT_MAX, 0]]}, {'points': [[-1, 0], [-1, 0]]}],
         [{'call': 'compare_geometry', 'a': 0, 'b': 1}], UNDEFINED)
    prog('compare-cyclic-overflow', [{'points': [[INT_MAX, 0], [INT_MAX, 0]]}, {'points': [[-1, 0], [-1, 0]]}],
         [{'call': 'compare_geometry', 'a': 0, 'b': 1, 'cyclical': True}], UNDEFINED)
    prog('compare-abs-min', [{'points': [[-1, 0], [0, 0]]}, {'points': [[INT_MAX, 0], [0, 0]]}],
         [{'call': 'compare_geometry', 'a': 0, 'b': 1}], UNDEFINED)
    prog('compare-abs-fit', [{'points': [[-1, 0], [0, 0]]}, {'points': [[INT_MAX - 1, 0], [0, 0]]}],
         [{'call': 'compare_geometry', 'a': 0, 'b': 1}], 'case')
    prog('compare-empty-cyclic', [{'points': []}, {'points': []}],
         [{'call': 'compare_geometry', 'a': 0, 'b': 1, 'cyclical': True}], 'case')
    prog('intersects', [sq, {'points': [[5, -5], [5, 15]]}], [{'call': 'intersects', 'a': 0, 'b': 1}], 'deferred')
    prog('split', [sq, {'points': []}, {'points': []}, {'points': []}],
         [{'call': 'split', 'a': 0, 'start': [0, 0], 'end': [10, 10], 'pre': 1, 'mid': 2, 'post': 3}], 'deferred')
    prog('split-empty', [{'points': []}, {'points': []}, {'points': []}, {'points': []}],
         [{'call': 'split', 'a': 0, 'start': [0, 0], 'end': [10, 10], 'pre': 1, 'mid': 2, 'post': 3}], 'deferred')
    prog('offset-one', [{'points': [[1, 1]]}, {'points': []}, {'points': []}],
         [{'call': 'offset_line', 'a': 0, 'amount': 10, 'corner': 0, 'max_error': 5, 'left': 1, 'right': 2}], 'case')
    prog('offset-two', [{'points': [[0, 0], [100, 0]]}, {'points': []}, {'points': []}],
         [{'call': 'offset_line', 'a': 0, 'amount': 10, 'corner': 4, 'max_error': 5, 'left': 1, 'right': 2}],
         'deferred')
    prog('offset-corner-outside', [{'points': [[0, 0], [100, 0]]}, {'points': []}, {'points': []}],
         [{'call': 'offset_line', 'a': 0, 'amount': 10, 'corner': 7, 'max_error': 5, 'left': 1, 'right': 2}],
         OUTSIDE)
    prog('transform', [sq], [{'call': 'transform_to_polygon', 'a': 0, 'error': 5, 'error_loc': 'inside'}],
         'deferred')
    prog('transform-open', [{'points': [[0, 0]]}],
         [{'call': 'transform_to_polygon', 'a': 0, 'error': 5, 'error_loc': 'outside'}], 'deferred')
    prog('inside-cache', [sq], [{'call': 'generate_bbox_cache', 'a': 0},
                                {'call': 'base_point_inside', 'a': 0, 'point': [5, 5], 'use_bbox_cache': True},
                                {'call': 'base_point_inside', 'a': 0, 'point': [50, 5], 'use_bbox_cache': True,
                                 'accuracy': 10}], 'case')
    prog('inside-default-cache', [sq], [{'call': 'base_point_inside', 'a': 0, 'point': [5, 5], 'use_bbox_cache': True},
                                        {'call': 'base_point_inside', 'a': 0, 'point': [0, 0], 'use_bbox_cache': True}],
         'case')
    prog('inside-edge-deferred', [sq], [{'call': 'base_point_inside', 'a': 0, 'point': [20, 5], 'accuracy': 3}],
         'deferred')
    prog('inside-ray-overflow', [{'points': [[INT_MIN, 0], [INT_MAX, 10], [0, 20]], 'closed': True}],
         [{'call': 'base_point_inside', 'a': 0, 'point': [0, 5]}], UNDEFINED)
    prog('inside-ray-dy-overflow', [{'points': [[0, INT_MIN], [5, 1], [0, 20]], 'closed': True}],
         [{'call': 'base_point_inside', 'a': 0, 'point': [0, 5]}], UNDEFINED)
    prog('inside-ray-x-overflow', [{'points': [[1, 0], [5, 10], [1, 20]], 'closed': True}],
         [{'call': 'base_point_inside', 'a': 0, 'point': [INT_MIN, 5]}], UNDEFINED)
    prog('inside-threshold-overflow', [sq], [{'call': 'base_point_inside', 'a': 0, 'point': [50, 5],
                                              'accuracy': INT_MAX}], UNDEFINED)
    prog('inside-threshold-inside', [sq], [{'call': 'base_point_inside', 'a': 0, 'point': [5, 5],
                                            'accuracy': INT_MAX}], 'case')
    prog('edge-threshold', [{'points': []}], [{'call': 'base_edge_containing_point', 'a': 0, 'point': [0, 0],
                                               'accuracy': INT_MAX}], UNDEFINED)
    prog('edge-one', [{'points': [[3, 4]]}], [{'call': 'base_edge_containing_point', 'a': 0, 'point': [0, 0],
                                               'accuracy': 4},
                                              {'call': 'base_point_on_edge', 'a': 0, 'point': [0, 0], 'accuracy': 3},
                                              {'call': 'base_point_on_edge', 'a': 0, 'point': [0, 0],
                                               'accuracy': -7}], 'case')
    prog('edge-one-overflow', [{'points': [[INT_MIN, INT_MIN]]}],
         [{'call': 'base_edge_containing_point', 'a': 0, 'point': [INT_MAX, INT_MAX]}], UNDEFINED)
    prog('edge-one-wide', [{'points': [[INT_MIN, 0]]}],
         [{'call': 'base_edge_containing_point', 'a': 0, 'point': [0, 0]}], 'case')
    prog('edge-two', [{'points': [[0, 0], [10, 0]]}],
         [{'call': 'base_edge_containing_point', 'a': 0, 'point': [5, 0]}], 'deferred')
    prog('tracker-square', [sq], [{'call': 'tracker', 'point': [5, 5], 'ops': [{'op': 'add', 'b': 0},
                                                                              {'op': 'is_inside'}]},
                                  {'call': 'tracker', 'point': [10, 5], 'ops': [{'op': 'add', 'b': 0},
                                                                               {'op': 'is_inside'}]},
                                  {'call': 'tracker', 'point': [15, 5], 'ops': [{'op': 'is_inside'},
                                                                               {'op': 'add', 'b': 0},
                                                                               {'op': 'add', 'b': 0},
                                                                               {'op': 'is_inside'}]}], 'case')
    prog('tracker-empty-first', [{'points': []}], [{'call': 'tracker', 'point': [0, 0], 'ops': [{'op': 'add', 'b': 0}]}],
         UNDEFINED)
    prog('tracker-empty-later', [sq, {'points': []}],
         [{'call': 'tracker', 'point': [3, 3], 'ops': [{'op': 'add', 'b': 0}, {'op': 'add', 'b': 1},
                                                       {'op': 'is_inside'}]}], 'case')
    prog('tracker-overflow', [{'points': [[INT_MIN, 0], [5, 10]]}],
         [{'call': 'tracker', 'point': [1, 5], 'ops': [{'op': 'add', 'b': 0}]}], UNDEFINED)
    prog('tracker-collinear', [{'points': [[0, 0], [10, 10], [20, 0]]}],
         [{'call': 'tracker', 'point': [5, 5], 'ops': [{'op': 'add', 'b': 0}, {'op': 'is_inside'}]}], 'case')
    prog('tri', [{'points': []}], [{'call': c, 'vertices': [[0, 0], [10, 0], [0, 10]], 'point': p, 'accuracy': a}
                                   for c in ('tri_point_inside', 'tri_point_on_edge', 'tri_edge_containing_point')
                                   for p in ([1, 1], [10, 0], [6, 6], [20, 20]) for a in (0, 2)], 'case')
    prog('tri-overflow', [{'points': []}], [{'call': 'tri_point_inside', 'vertices': [[INT_MIN, 0], [INT_MAX, 10],
                                                                                    [0, 20]], 'point': [0, 5]}],
         UNDEFINED)
    prog('tri-threshold', [{'points': []}], [{'call': 'tri_edge_containing_point', 'vertices': [[0, 0], [1, 0], [0, 1]],
                                             'point': [5, 5], 'accuracy': INT_MAX}], UNDEFINED)
    prog('tri-segment-overflow', [{'points': []}],
         [{'call': 'tri_edge_containing_point', 'vertices': [[INT_MIN, INT_MIN], [INT_MAX, INT_MAX], [0, 0]],
           'point': [INT_MAX, INT_MIN]}], UNDEFINED)
    prog('bbox-cache-width', [dict(sq, width=7)], [{'call': 'generate_bbox_cache', 'a': 0}], 'case')
    prog('bbox-cache-overflow', [{'points': [[INT_MIN, 0], [1, 0]]}], [{'call': 'generate_bbox_cache', 'a': 0}],
         UNDEFINED)


def gen_malformed(corpus):
    sq = {'points': [[0, 0], [10, 0], [10, 10], [0, 10]], 'closed': True}

    def bad(name, inp, message):
        corpus.add(f'malformed-{name}', inp, {'kind': 'invalid_input', 'message': message})

    bad('no-calls', {'chains': [sq]}, 'unexpected or missing field')
    bad('no-chains', {'chains': [], 'calls': []}, 'expected array: chains')
    bad('five-chains', {'chains': [sq] * 5, 'calls': []}, 'expected array: chains')
    bad('extra-key', {'chains': [sq], 'calls': [], 'x': 1}, 'unexpected or missing field')
    bad('chain-key', {'chains': [dict(sq, bbox=1)], 'calls': []}, 'unexpected or missing field')
    bad('point', {'chains': [{'points': [[1, 2, 3]]}], 'calls': []}, 'expected point')
    bad('int', {'chains': [{'points': [[1, 2**31]]}], 'calls': []}, 'integer out of range')
    bad('shape-pair', {'chains': [{'points': [[1, 2]], 'shapes': [[1]]}], 'calls': []}, 'expected shape pair')
    bad('shape-int', {'chains': [{'points': [[1, 2]], 'shapes': [[2**63, 0]]}], 'calls': []}, 'integer out of range')
    bad('closed', {'chains': [dict(sq, closed=1)], 'calls': []}, 'expected bool: closed')
    bad('arc-key', {'chains': [dict(sq, arcs=[{'start': [0, 0]}])], 'calls': []}, 'unexpected or missing field')
    bad('call', {'chains': [sq], 'calls': [{'a': 0}]}, 'expected string: call')
    bad('unknown', {'chains': [sq], 'calls': [{'call': 'nope', 'a': 0}]}, 'unknown call')
    bad('slot', {'chains': [sq], 'calls': [{'call': 'area', 'a': 1}]}, 'invalid slot')
    bad('slot-missing', {'chains': [sq], 'calls': [{'call': 'area'}]}, 'unexpected or missing field')
    bad('index', {'chains': [sq], 'calls': [{'call': 'is_shared_pt', 'a': 0, 'index': -1}]}, 'integer out of range')
    bad('area-key', {'chains': [sq], 'calls': [{'call': 'area', 'a': 0, 'x': 1}]}, 'unexpected or missing field')
    bad('seg', {'chains': [sq], 'calls': [{'call': 'nearest_point_seg', 'a': 0, 'seg': [[0, 0]], 'dist': 0}]},
        'expected segment')
    # Harness limits, not malformed requests: aliased outputs are defined C++ the Rust borrows
    # cannot express, classified by the model as such. The identifiers predate the distinction.
    def alias(name, inp):
        corpus.add(f'malformed-{name}', inp)

    alias('split-alias', {'chains': [sq, sq, sq], 'calls': [{'call': 'split', 'a': 0, 'start': [0, 0], 'end': [1, 1],
                                                             'pre': 1, 'mid': 1, 'post': 2}]})
    alias('offset-alias', {'chains': [sq, sq], 'calls': [{'call': 'offset_line', 'a': 0, 'amount': 1, 'corner': 0,
                                                          'max_error': 1, 'left': 1, 'right': 0}]})
    bad('error-loc', {'chains': [sq], 'calls': [{'call': 'transform_to_polygon', 'a': 0, 'error': 0,
                                                 'error_loc': 'middle'}]}, 'unknown error location')
    bad('tracker-op', {'chains': [sq], 'calls': [{'call': 'tracker', 'point': [0, 0], 'ops': [{'op': 'x'}]}]},
        'unknown op')
    bad('tracker-op-key', {'chains': [sq], 'calls': [{'call': 'tracker', 'point': [0, 0],
                                                      'ops': [{'op': 'is_inside', 'b': 0}]}]},
        'unexpected or missing field')
    bad('tri-short', {'chains': [sq], 'calls': [{'call': 'tri_point_inside', 'vertices': [[0, 0]], 'point': [0, 0]}]},
        'expected triangle')
    bad('tri-cache', {'chains': [sq], 'calls': [{'call': 'tri_point_on_edge', 'vertices': [[0, 0], [1, 0], [0, 1]],
                                                 'point': [0, 0], 'use_bbox_cache': True}]},
        'unexpected or missing field')
    bad('cache-bool', {'chains': [sq], 'calls': [{'call': 'base_point_inside', 'a': 0, 'point': [0, 0],
                                                  'use_bbox_cache': 1}]}, 'expected bool: use_bbox_cache')


def generate():
    c = Corpus()
    gen_edges(c)
    gen_random(c, 'structure', 1400, FINAL)
    gen_random(c, 'geometry', 700, ['remove_duplicate_points', 'simplify', 'simplify2', 'compare_geometry',
                                    'self_intersecting', 'base_point_inside', 'area', 'format'])
    gen_random(c, 'deferring', 500, FINAL)
    gen_malformed(c)
    c.add('p001-wired-split-continuation', {'chains': [
        {'points': [[0, 0], [10, 0], [20, 0], [30, 0]]}, {'points': []}, {'points': []}, {'points': []}],
        'calls': [{'call': 'split', 'a': 0, 'start': [5, 0], 'end': [25, 0], 'pre': 1, 'mid': 2, 'post': 3},
                  {'call': 'point_along', 'a': 2, 'length': 7},
                  {'call': 'check_clearance', 'a': 3, 'point': [28, 1], 'dist': 2}]}, 'case')
    return c


def lines_text(rows):
    return ''.join(json.dumps(r, sort_keys=True, separators=(',', ':')) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    c = generate()
    outputs = {CASES: lines_text(c.cases), CONTROLS: lines_text(c.controls)}
    if args.check:
        # Compare exact bytes: the files are LF on every host (port/.gitattributes).
        def current(p):
            return p.read_bytes() if p.exists() else None
        stale = [str(p.relative_to(ROOT)) for p, text in outputs.items() if current(p) != text.encode()]
        if stale:
            raise SystemExit(f'stale generated files: {stale}')
    else:
        for p, text in outputs.items():
            p.write_bytes(text.encode())
    print(f'{len(c.cases)} public cases, {len(c.controls)} controls (deferrals measured by the live shim)')


if __name__ == '__main__':
    main()
