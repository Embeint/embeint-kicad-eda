#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the shape_poly_set.h / shape_poly_tri_index.h unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/shape-poly-set-headers-controls.jsonl (requests both programs must refuse,
with the refusal). No result is written anywhere.

Every request is a program of steps (the protocol of
port/oracle/shims/kimath_include_geometry_p005.cpp). Each program is replayed here on an exact
model of the adapter's state with Python integers only: no float arithmetic and no host library
function is evaluated, so the output is identical on every host. The replay decides, step by
step, where the pinned evaluation is undefined (signed overflow, an index outside a container, a
null TRI parent, a destroyed set behind an iterator), where an out-of-line call the Rust port
defers is reached (the C++ continues; the replay models that call's effect), and where a request
leaves the verified domain of such a call. A request is a public case when the C++ evaluation is
defined; otherwise it is a control, marked "rust_unported" when the Rust port defers before the
refusal. Out-of-line calls whose effect the replay does not model (Deflate, CacheTriangulation)
end their program.

Generation never depends on the classification, so correcting the model reclassifies a program
without rewriting it or any other. The families of the first corpus (6f6a7bb679) draw from one
shared generator and cut three in four of the programs that corpus refused before the refused
step; legacy_generation.json freezes those decisions ("cuts": the step each such program was
refused at then) and the shared generator's state where the second corpus (99cc353158) began its
distance family ("distance_state"). Later families draw from a generator seeded by the program's
own name and are never cut. The second corpus also gave 297 forwarders identifiers inputs other
than the first corpus's; those identifiers keep the first corpus's inputs, and the second corpus's
inputs are kept verbatim in legacy_generation.json ("forwarders_99cc") as forwarders-99cc-<n>.

Families: accessors and mutators of the polygon list, vertex iterators, segment iterators,
TRIANGULATED_POLYGON, TRI, the triangulation index with VisitTriangleCandidates and
AnyTriangleHit, the forwarders into shape_poly_set.cpp, the limits of int, and malformed inputs.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
UNIT = 'libs.kimath.include.geometry.application.ui.p005'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/shape-poly-set-headers-controls.jsonl'
SEED = 20261130
INT_MIN, INT_MAX = -2**31, 2**31 - 1
DOMAIN = 2**20
# SquaredDistance( aPoint ) on arc-free chains: every int difference fits, rescale's numerator and
# rounding term fit int64, and SEG's dot products and squared norms stay below 8 * B^2 < 2^63.
DIST_BOUND = 2**30 - 1
SETS, TPS, ITERS = 3, 3, 4

P001 = 'libs.kimath.src.geometry.shape_poly_set.application.ui.p001'
P002 = 'libs.kimath.src.geometry.shape_poly_set.application.ui.p002'
SLC1 = 'libs.kimath.src.geometry.shape_line_chain.application.ui.p001'
COLL = 'libs.kimath.src.geometry.shape_collisions.application.ui.p001'
D_MERGE = ('SHAPE_LINE_CHAIN::mergeFirstLastPointIfNeeded', SLC1)
D_SEGMENT = ('SHAPE_LINE_CHAIN::Segment', SLC1)
D_SUBSET = ('SHAPE_POLY_SET::Subset', P001)
D_INFLATE = ('SHAPE_POLY_SET::Inflate', P001)
D_RELATIVE = ('SHAPE_POLY_SET::GetRelativeIndices', P001)
D_SQDIST = ('SHAPE_POLY_SET::SquaredDistance(const VECTOR2I&, bool, VECTOR2I*)', P002)
D_APPEND = ('SHAPE_POLY_SET::Append(const SHAPE_POLY_SET&)', P002)
D_CACHE = ('SHAPE_POLY_SET::cacheTriangulation', P002)
D_BBOX = ('SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRI::BBox', P002)
D_COPY = ('SHAPE_POLY_SET::TRIANGULATED_POLYGON::TRIANGULATED_POLYGON(const TRIANGULATED_POLYGON&)', P002)
D_ASSIGN = ('SHAPE_POLY_SET::TRIANGULATED_POLYGON::operator=(const TRIANGULATED_POLYGON&)', P002)
D_ADDTRI = ('SHAPE_POLY_SET::TRIANGULATED_POLYGON::AddTriangle', P002)
D_REFINE = ('SHAPE_POLY_SET::TRIANGULATED_POLYGON::Refine', P002)
D_TRI_COLLIDE = ('SHAPE_LINE_CHAIN_BASE::Collide(const VECTOR2I&, int, int*, VECTOR2I*)', SLC1)
D_SHAPE_COLLIDE = ('SHAPE::Collide(const SHAPE*, int, int*, VECTOR2I*)', COLL)

UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined p005 operation'}
OUTSIDE = {'kind': 'invalid_input', 'message': 'outside the verified domain'}


def fits(v):
    return INT_MIN <= v <= INT_MAX


def within(v):
    return -DOMAIN <= v <= DOMAIN


def within_pt(p):
    return within(p[0]) and within(p[1])


class Refuse(Exception):
    def __init__(self, error):
        super().__init__(error['message'])
        self.error = error


class Opaque(Exception):
    """An out-of-line effect the replay does not model: the program ends here."""


def undefined():
    raise Refuse(UNDEFINED)


def outside():
    raise Refuse(OUTSIDE)


def malformed(message):
    raise Refuse({'kind': 'invalid_input', 'message': message})


# ---------------------------------------------------------------------------------------------
# The model.

class Chain:
    def __init__(self, points=(), closed=False):
        self.points = []
        for p in points:
            self.append(tuple(p))
        self.closed = closed

    def append(self, p):
        # SHAPE_LINE_CHAIN::Append( aP ): a repeat of the last point is dropped.
        if not self.points or self.points[-1] != p:
            self.points.append(p)

    def pc(self):
        return len(self.points)

    def sc(self):
        return max(0, len(self.points) - 1 + (1 if self.closed else 0))

    def copy(self):
        c = Chain()
        c.points = list(self.points)
        c.closed = self.closed
        return c


class TPoly:
    def __init__(self, source):
        self.source = source
        self.vertices = []
        self.tris = []

    def copy(self):
        t = TPoly(self.source)
        t.vertices = list(self.vertices)
        t.tris = list(self.tris)
        return t


class SetM:
    def __init__(self):
        self.polys = []
        self.tris = []
        self.index = False


class Sim:
    """Replays one program; `rust` is the first deferral the Rust port reaches."""

    def __init__(self):
        self.sets = [SetM() for _ in range(SETS)]
        self.gen = [0] * SETS
        self.tps = [None] * TPS
        self.its = [None] * ITERS   # dict: cp, cc, cv, last, holes, set, gen, const
        self.sis = [None] * ITERS
        self.rust = None

    def defer(self, d):
        # shape_line_chain.cpp p001 is ported: its calls no longer defer in Rust, which continues
        # exactly as the replay models.
        if d[1] == SLC1:
            return
        if self.rust is None:
            self.rust = {'upstream': d[0], 'unit': d[1]}

    # Helpers mirroring the adapter guards.
    def contour(self, s, cp, cc):
        polys = s.polys
        if not (0 <= cp < len(polys)) or not (0 <= cc < len(polys[cp])):
            undefined()
        return polys[cp][cc]

    def make_chain(self, points, closed):
        c = Chain(points)
        if closed:
            if c.pc() > 1 and c.points[0] == c.points[-1]:
                outside()
            self.defer(D_MERGE)
            c.closed = True
        return c

    def tri_count(self, s):
        return sum(len(t.tris) for t in s.tris)

    def triangulation_domain(self, s):
        for t in s.tris:
            if any(not within_pt(v) for v in t.vertices):
                outside()
            for tri in t.tris:
                for i in tri:
                    if not (0 <= i < len(t.vertices)):
                        outside()

    def polys_domain(self, s):
        for poly in s.polys:
            for c in poly:
                if any(not within_pt(p) for p in c.points):
                    outside()

    # TRI.
    def vertex(self, parent, i):
        if parent is None or not (0 <= i < len(parent.vertices)):
            undefined()
        return parent.vertices[i]

    def tri_call(self, tri, parent, step):
        call = step['call']
        a, b, c = tri
        if call == 'get_point':
            i = step['i']
            if i in (0, 1, 2):
                self.vertex(parent, tri[i])
        elif call == 'get_segment':
            i = step['i']
            if i in (0, 1, 2):
                self.vertex(parent, tri[i])
                self.vertex(parent, tri[(i + 1) % 3])
        elif call == 'area':
            aa, bb, cc = (self.vertex(parent, v) for v in tri)
            for d in (bb[0] - aa[0], bb[1] - aa[1], cc[0] - bb[0], cc[1] - bb[1]):
                if not fits(d):
                    undefined()
        elif call == 'bbox':
            for v in tri:
                if not within_pt(self.vertex(parent, v)):
                    outside()
            self.defer(D_BBOX)

    # Steps.
    def step(self, st):
        op = st['op']
        if op == 'tri':
            parent = None if st['parent'] is None else self.tps[st['parent']]
            return self.tri_call(tuple(st['tri']), parent, st)
        if op.startswith('tp_'):
            return self.tp_step(op, st)
        if op.startswith('iter') or op.startswith('seg') or op == 'vertex_index':
            return self.iter_step(op, st)
        return self.set_step(op, st)

    def set_step(self, op, st):
        si = st['set']
        s = self.sets[si]
        if op == 'set_new':
            self.sets[si] = SetM()
            self.gen[si] += 1
        elif op == 'add_polygon':
            s.polys.append([self.make_chain(c['points'], c.get('closed', False)) for c in st['contours']])
        elif op in ('outline', 'outline_const', 'coutline'):
            self.contour(s, st['index'], 0)
        elif op in ('hole', 'chole'):
            if not fits(st['hole'] + 1):
                undefined()
            self.contour(s, st['outline'], st['hole'] + 1)
        elif op in ('polygon', 'polygon_const', 'cpolygon'):
            if not (0 <= st['index'] < len(s.polys)):
                undefined()
        elif op == 'outline_append':
            self.contour(s, st['index'], 0).append(tuple(st['point']))
        elif op == 'hole_append':
            if not fits(st['hole'] + 1):
                undefined()
            self.contour(s, st['outline'], st['hole'] + 1).append(tuple(st['point']))
        elif op == 'polygon_push':
            if not (0 <= st['index'] < len(s.polys)):
                undefined()
            s.polys[st['index']].append(self.make_chain(st['points'], st.get('closed', False)))
        elif op == 'polygon_pop':
            if not (0 <= st['index'] < len(s.polys)) or not s.polys[st['index']]:
                undefined()
            s.polys[st['index']].pop()
        elif op == 'unit_set':
            i = st['index']
            if not fits(i + 1):
                undefined()
            self.defer(D_SUBSET)
            if not (0 <= i < len(s.polys)):
                undefined()
        elif op == 'deflate':
            if st['amount'] == INT_MIN:
                undefined()
            if not within(st['amount']) or not (1 <= st['max_error'] <= DOMAIN):
                outside()
            self.polys_domain(s)
            self.defer(D_INFLATE)
            raise Opaque()
        elif op == 'squared_distance':
            # Every polygon is visited: one without contours makes m_polys[i][0] undefined. The
            # point is read only when there is a polygon. A contour without segments reaches
            # SHAPE_LINE_CHAIN::Segment's defined wxCHECK fallback (recorded by the oracle).
            if s.polys:
                if any(not poly for poly in s.polys):
                    undefined()
                pts = [p for poly in s.polys for c in poly for p in c.points] + [tuple(st['point'])]
                if any(abs(v) > DIST_BOUND for p in pts for v in p):
                    outside()
            self.defer(D_SQDIST)
        elif op == 'transform_to_polygon':
            self.defer(D_APPEND)
            self.sets[st['buffer']].polys.extend([c.copy() for c in p] for p in s.polys)
        elif op == 'cache_triangulation':
            # An outline left to triangulate constructs a POLYGON_TRIANGULATION, which reads
            # ADVANCED_CFG: without simplification that is every outline. Simplifying copies the
            # set, splits its collinear outlines (m_polys[i][0], undefined without contours; an
            # outline of at most two points has nothing to split) and unites it in Clipper2,
            # where contours of at most two points enclose nothing: no outline is left and the
            # loop never runs. Polygons are checked in that order.
            if s.polys:
                if not st.get('simplify', False):
                    outside()
                for poly in s.polys:
                    if not poly:
                        undefined()
                    if any(c.pc() > 2 or not all(within_pt(p) for p in c.points) for c in poly):
                        outside()
            self.defer(D_CACHE)
            raise Opaque()
        elif op == 'set_triangulation':
            s.index = False
            s.tris = []
            for p in st['polys']:
                t = TPoly(p['source'])
                t.vertices = [tuple(v) for v in p['vertices']]
                t.tris = [tuple(x) for x in p['triangles']]
                s.tris.append(t)
        elif op == 'build_index':
            self.triangulation_domain(s)
            if self.tri_count(s) > 0:
                self.defer(D_BBOX)
            s.index = True
        elif op == 'drop_index':
            s.index = False
        elif op == 'triangulated_polygon':
            if not (0 <= st['index'] < len(s.tris)):
                undefined()
        elif op == 'set_tri':
            p, t = st['poly'], st['tri']
            if not (0 <= p < len(s.tris)) or not (0 <= t < len(s.tris[p].tris)):
                undefined()
            self.tri_call(s.tris[p].tris[t], s.tris[p], st)
        elif op == 'index_query':
            if not s.index:
                undefined()
        elif op == 'hit_point':
            if self.tri_count(s) > 0:
                if not within_pt(st['point']):
                    outside()
                self.triangulation_domain(s)
                self.defer(D_TRI_COLLIDE)
        elif op == 'hit_shape':
            shape = st['shape']
            clearance = st.get('clearance', 0)
            if self.tri_count(s) > 0:
                if shape['kind'] == 'circle':
                    if not within_pt(shape['center']) or not (0 <= shape['radius'] <= DOMAIN):
                        outside()
                elif not shape['points'] or any(not within_pt(p) for p in shape['points']):
                    outside()
                if not (0 <= clearance <= DOMAIN):
                    outside()
                self.triangulation_domain(s)
                self.defer(D_SHAPE_COLLIDE)
            elif shape['kind'] == 'circle':
                r = shape['radius']
                cx, cy = shape['center']
                if not (fits(cx - r) and fits(cy - r) and fits(2 * r)):
                    undefined()
            elif shape['points']:
                pts = Chain(shape['points']).points
                xs = [p[0] for p in pts]
                ys = [p[1] for p in pts]
                if not (fits(max(xs) - min(xs)) and fits(max(ys) - min(ys))):
                    undefined()

    def tp_step(self, op, st):
        t = st['tp']
        if op == 'tp_new':
            self.tps[t] = TPoly(st['source'])
            return
        if op == 'tp_copy':
            if self.tps[st['src']] is None:
                malformed('empty slot')
            self.defer(D_COPY)
            self.tps[t] = self.tps[st['src']].copy()
            return
        tp = self.tps[t]
        if tp is None:
            malformed('empty slot')
        if op == 'tp_clear':
            tp.vertices, tp.tris = [], []
        elif op == 'tp_get_triangle':
            i = st['index']
            if not (0 <= i < len(tp.tris)):
                undefined()
            for v in tp.tris[i]:
                if not (0 <= v < len(tp.vertices)):
                    undefined()
        elif op == 'tp_move_assign':
            src = self.tps[st['src']]
            if src is not tp:
                tp.source = src.source
                tp.tris, tp.vertices = src.tris, src.vertices
                src.tris, src.vertices = [], []
        elif op == 'tp_assign':
            self.defer(D_ASSIGN)
            src = self.tps[st['src']]
            tp.source, tp.tris, tp.vertices = src.source, list(src.tris), list(src.vertices)
        elif op == 'tp_add_vertex':
            tp.vertices.append(tuple(st['point']))
        elif op == 'tp_add_triangle':
            self.defer(D_ADDTRI)
            tp.tris.append(tuple(st['tri']))
        elif op == 'tp_set_source':
            tp.source = st['index']
        elif op == 'tp_set_triangles':
            tp.tris = list(self.tps[st['from']].tris) if 'from' in st else [tuple(x) for x in st['triangles']]
        elif op == 'tp_set_vertices':
            tp.vertices = list(self.tps[st['from']].vertices) if 'from' in st else [tuple(x) for x in st['vertices']]
        elif op == 'tp_move':
            vx, vy = st['vector']
            for (x, y) in tp.vertices:
                if not fits(x + vx) or not fits(y + vy):
                    undefined()
            tp.vertices = [(x + vx, y + vy) for (x, y) in tp.vertices]
        elif op == 'tp_refine':
            if len(tp.tris) > 1:
                outside()
            self.defer(D_REFINE)
        elif op == 'tp_tri':
            i = st['index']
            if not (0 <= i < len(tp.tris)):
                undefined()
            self.tri_call(tp.tris[i], tp, st)

    # Iterators.
    def last_outline(self, s):
        return len(s.polys) - 1

    def iter_step(self, op, st):
        if op in ('iter_make', 'seg_make'):
            si = st['set']
            s = self.sets[si]
            f = st['factory']
            if f == 'range':
                first, last, holes = st['first'], st['last'], st.get('holes', False)
                last = self.last_outline(s) if last < 0 else last
            elif f in ('one', 'one_holes', 'from_vertex'):
                first = st['index']
                last = (self.last_outline(s) if first < 0 else first) if f != 'from_vertex' else self.last_outline(s)
                holes = f != 'one'
                if f == 'from_vertex':
                    first = 0
            else:
                first, last, holes = 0, self.last_outline(s), f == 'all_holes'
            it = {'cp': first, 'cc': 0, 'cv': 0, 'last': last, 'holes': holes, 'set': si,
                  'gen': self.gen[si], 'const': st['const']}
            if f == 'from_vertex':
                self.defer(D_RELATIVE)
                g = 0
                found = None
                for pi, poly in enumerate(s.polys):
                    for ci, c in enumerate(poly):
                        for vi in range(c.pc()):
                            if g == st['index'] and found is None:
                                found = (pi, ci, vi)
                            g += 1
                if found is None:
                    self.its[st['it']] = None
                    return
                it['cp'], it['cc'], it['cv'] = found
            (self.its if op == 'iter_make' else self.sis)[st['it']] = it
            return
        if op in ('iter_copy', 'seg_copy'):
            table = self.its if op == 'iter_copy' else self.sis
            if table[st['src']] is None:
                malformed('empty slot')
            table[st['it']] = dict(table[st['src']])
            return
        if op == 'vertex_index':
            return
        if op == 'seg_adjacent':
            a, b = self.sis[st['it']], self.sis[st['other']]
            if a is None or b is None:
                malformed('empty slot')
            if a['const'] != b['const']:
                malformed('iterator kinds differ')
            same = a['set'] == b['set'] and a['gen'] == b['gen']
            if not same and (self.gen[a['set']] != a['gen'] or self.gen[b['set']] != b['gen']):
                outside()
            if same and a['cp'] == b['cp'] and a['cc'] == b['cc']:
                if self.gen[a['set']] != a['gen']:
                    undefined()
                self.contour(self.sets[a['set']], a['cp'], a['cc'])
                d = a['cv'] - b['cv']
                if not fits(d) or d == INT_MIN:
                    undefined()
            return
        call = st['call']
        if op == 'iter':
            it = self.its[st['it']]
            if it is None:
                malformed('empty slot')
            if call in ('index', 'is_last_polygon'):
                return
            # operator bool's first branch reads only the iterator: defined on a dead set.
            if call == 'bool' and it['cp'] < it['last']:
                return
            if self.gen[it['set']] != it['gen']:
                undefined()
            s = self.sets[it['set']]
            self.vertex_call(s, it, call)
        else:
            it = self.sis[st['it']]
            if it is None:
                malformed('empty slot')
            if call in ('index', 'is_last_polygon', 'bool'):
                return
            if self.gen[it['set']] != it['gen']:
                undefined()
            s = self.sets[it['set']]
            self.segment_call(s, it, call)

    def vertex_call(self, s, it, call):
        cp, cc, cv = it['cp'], it['cc'], it['cv']
        if call == 'is_end_contour':
            if not fits(cv + 1):
                undefined()
            self.contour(s, cp, cc)
        elif call == 'bool':
            if cp < it['last']:
                return
            if cp != len(s.polys) - 1:
                return
            if not (0 <= cp < len(s.polys)):
                undefined()
            poly = s.polys[cp]
            if cc < len(poly) - 1:
                return
            if not (0 <= cc < len(poly)):
                undefined()
        elif call in ('advance', 'post', 'pre'):
            if not fits(cv + 1):
                undefined()
            cv += 1
            if it['holes']:
                if cv >= self.contour(s, cp, cc).pc():
                    cv = 0
                    cc += 1
                    if not fits(cc):
                        undefined()
                    if cc >= len(s.polys[cp]):
                        cc = 0
                        if not fits(cp + 1):
                            undefined()
                        cp += 1
            else:
                if cv >= self.contour(s, cp, 0).pc():
                    cv = 0
                    if not fits(cp + 1):
                        undefined()
                    cp += 1
            it['cp'], it['cc'], it['cv'] = cp, cc, cv
        elif call in ('get', 'deref', 'arrow'):
            n = self.contour(s, cp, cc).pc()
            idx = cv + n if cv < 0 else (cv - n if cv >= n else cv)
            if not (0 <= idx < n):
                undefined()

    def segment_call(self, s, it, call):
        cp, cc, cs = it['cp'], it['cc'], it['cv']
        if call in ('advance', 'post', 'pre'):
            if not fits(cs + 1):
                undefined()
            cs += 1
            if it['holes']:
                if cs >= self.contour(s, cp, cc).sc():
                    cs = 0
                    cc += 1
                    if cc >= len(s.polys[cp]):
                        cc = 0
                        cp += 1
            else:
                if cs >= self.contour(s, cp, 0).sc():
                    cs = 0
                    cp += 1
            it['cp'], it['cc'], it['cv'] = cp, cc, cs
        elif call in ('get', 'deref'):
            n = self.contour(s, cp, cc).sc()
            idx = cs + n if cs < 0 else cs
            if not (0 <= idx < n):
                outside()
            self.defer(D_SEGMENT)


def replay(steps):
    """('case', None, rust, len) or ('control', error, rust, index of the refused step)."""
    sim = Sim()
    k = 0
    try:
        for k, st in enumerate(steps):
            sim.step(st)
    except Refuse as r:
        return ('control', r.error, sim.rust, k)
    except Opaque:
        pass
    return ('case', None, sim.rust, len(steps))


# ---------------------------------------------------------------------------------------------
# Program builders.

LEGACY = json.loads((HERE / 'legacy_generation.json').read_text(encoding='utf-8'))
LEGACY_CUTS = LEGACY['cuts']


def own_rng(name):
    """The generator of a program outside the first corpus: seeded by its name alone."""
    return random.Random(f'{SEED}/{name}')

class Corpus:
    def __init__(self):
        self.cases = []
        self.controls = []
        self.names = set()
        self.deferred = 0

    def add(self, name, steps, expect=None, rng=None):
        """Classify a program. `rng` is the shared generator of a first-corpus family: a program
        that corpus refused draws from it, and three in four are cut before the step recorded in
        legacy_generation.json, as that corpus did, so the corpus keeps long defined programs as
        well as refusals. The current replay only classifies the result."""
        assert name not in self.names, name
        self.names.add(name)
        if rng is not None:
            cut = LEGACY_CUTS.get(name)
            if cut is not None and rng.randrange(4) != 0:
                steps = steps[:cut]
        verdict, error, rust, k = replay(steps)
        req = {'unit': UNIT, 'case': name, 'input': {'steps': steps}}
        if expect is not None:
            assert verdict == expect, (name, verdict, error)
        if verdict == 'case':
            self.cases.append(req)
            self.deferred += rust is not None
        else:
            row = {'error': error, 'request': req}
            if rust is not None:
                row['rust_unported'] = rust
            self.controls.append(row)


# One request in BAD[0] draws an edge value (an index at or past an end, an int limit) at each
# choice; every fifth program of a family is a limit program, where one choice in four does.
BAD = [40]


def limits(k):
    BAD[0] = 4 if k % 5 == 0 else 40


def small(rng, lim=100):
    return [rng.randint(-lim, lim), rng.randint(-lim, lim)]


def coord(rng):
    if rng.randrange(BAD[0]) == 0:
        return rng.choice([INT_MIN, INT_MIN + 1, INT_MAX - 1, INT_MAX, 2**30, -2**30])
    if rng.randrange(4) == 0:
        return rng.randint(-DOMAIN, DOMAIN)
    return rng.randint(-100, 100)


def points(rng, n, lim=100):
    return [small(rng, lim) for _ in range(n)]


def contour(rng, closed_rate=0):
    pts = points(rng, rng.randint(0, 6))
    c = {'points': pts}
    if closed_rate and rng.randrange(closed_rate) == 0:
        c['closed'] = True
    elif rng.randrange(6) == 0:
        c['closed'] = False
    return c


def polygon_step(rng, s, closed_rate=0):
    n = rng.choice([0, 1, 1, 1, 2, 2, 3])
    return {'op': 'add_polygon', 'set': s, 'contours': [contour(rng, closed_rate) for _ in range(n)]}


def build(rng, s=0, closed_rate=0, count=None):
    return [polygon_step(rng, s, closed_rate) for _ in range(rng.randint(0, 4) if count is None else count)]


def idx(rng, n):
    """An index mostly inside [0, n), sometimes at or beyond the edges."""
    if n > 0 and rng.randrange(BAD[0]) != 0:
        return rng.randrange(n)
    return rng.choice([-1, n, n + 1, -2, INT_MAX, INT_MIN])


def accessor_programs(c, rng):
    ops = ['outline_count', 'is_empty', 'is_solid', 'triangulated_poly_count', 'has_index', 'type',
           'cpolygons', 'hole_count', 'outline', 'outline_const', 'coutline', 'hole', 'chole',
           'polygon', 'polygon_const', 'cpolygon', 'outline_append', 'hole_append', 'polygon_push',
           'polygon_pop']
    for k in range(700):
        limits(k)
        steps = build(rng, 0, closed_rate=20)
        if rng.randrange(3) == 0:
            steps += build(rng, 1)
        n = sum(1 for st in steps if st['set'] == 0)
        for _ in range(rng.randint(1, 8)):
            op = rng.choice(ops)
            s = 0 if rng.randrange(4) else 1
            if op in ('outline_count', 'is_empty', 'is_solid', 'triangulated_poly_count',
                      'has_index', 'type', 'cpolygons'):
                steps.append({'op': op, 'set': s})
            elif op == 'hole_count':
                steps.append({'op': op, 'set': s, 'outline': idx(rng, n)})
            elif op in ('outline', 'outline_const', 'coutline', 'polygon', 'polygon_const',
                        'cpolygon', 'polygon_pop'):
                steps.append({'op': op, 'set': s, 'index': idx(rng, n)})
            elif op in ('hole', 'chole'):
                steps.append({'op': op, 'set': s, 'outline': idx(rng, n),
                              'hole': rng.choice([-1, 0, 0, 1, 2, INT_MAX, -2])})
            elif op == 'outline_append':
                steps.append({'op': op, 'set': s, 'index': idx(rng, n),
                              'point': [coord(rng), coord(rng)]})
            elif op == 'hole_append':
                steps.append({'op': op, 'set': s, 'outline': idx(rng, n),
                              'hole': rng.choice([-1, 0, 0, 1, INT_MAX]),
                              'point': [coord(rng), coord(rng)]})
            else:
                st = {'op': op, 'set': s, 'index': idx(rng, n), 'points': points(rng, rng.randint(0, 4))}
                if rng.randrange(6) == 0:
                    st['closed'] = rng.randrange(2) == 0
                steps.append(st)
            if rng.randrange(20) == 0:
                steps.append({'op': 'set_new', 'set': s})
        c.add(f'accessors-{k}', steps, rng=rng)


def iterator_programs(c, rng):
    calls = ['bool', 'bool', 'advance', 'advance', 'post', 'pre', 'get', 'deref', 'arrow',
             'index', 'is_end_contour', 'is_last_polygon']
    for k in range(700):
        limits(k)
        steps = build(rng, 0, count=rng.randint(0, 4))
        n = len(steps)
        steps += build(rng, 1, count=rng.randint(0, 2))
        live = []
        for _ in range(rng.randint(1, 24)):
            r = rng.randrange(10)
            if r < 2 or not live:
                it = rng.randrange(ITERS)
                s = 0 if rng.randrange(4) else 1
                is_const = rng.randrange(2) == 0
                f = rng.choice(['range', 'range', 'one', 'one_holes', 'all', 'all_holes']
                               + ([] if is_const else ['from_vertex']))
                st = {'op': 'iter_make', 'it': it, 'set': s, 'const': is_const, 'factory': f}
                if f == 'range':
                    st['first'] = idx(rng, n)
                    st['last'] = rng.choice([-1, idx(rng, n), n - 1])
                    if rng.randrange(2):
                        st['holes'] = rng.randrange(2) == 0
                elif f in ('one', 'one_holes'):
                    st['index'] = rng.choice([-1, idx(rng, n)])
                elif f == 'from_vertex':
                    st['index'] = rng.choice([-1, 0, 1, 2, 5, 9, 30])
                steps.append(st)
                live = [x for x in live if x != it]
                if f != 'from_vertex':
                    live.append(it)
            elif r == 2 and live:
                steps.append({'op': 'iter_copy', 'it': rng.randrange(ITERS), 'src': rng.choice(live)})
                live.append(steps[-1]['it'])
            elif r == 3:
                s = 0
                m = rng.randrange(4)
                if m == 0:
                    steps.append({'op': 'outline_append', 'set': s, 'index': idx(rng, n), 'point': small(rng)})
                elif m == 1:
                    steps.append({'op': 'polygon_push', 'set': s, 'index': idx(rng, n),
                                  'points': points(rng, rng.randint(0, 3))})
                elif m == 2:
                    steps.append({'op': 'polygon_pop', 'set': s, 'index': idx(rng, n)})
                elif rng.randrange(6) == 0:
                    steps.append({'op': 'set_new', 'set': s})
            else:
                steps.append({'op': 'iter', 'it': rng.choice(live), 'call': rng.choice(calls)})
        c.add(f'iterators-{k}', steps, rng=rng)
    # Long walks to the end of every polygon, with and without holes.
    for k in range(120):
        limits(k)
        steps = build(rng, 0, count=rng.randint(1, 3))
        it = 0
        is_const = k % 2 == 1
        f = ['all', 'all_holes', 'range', 'one_holes'][k % 4]
        st = {'op': 'iter_make', 'it': it, 'set': 0, 'const': is_const, 'factory': f}
        if f == 'range':
            st.update(first=0, last=-1, holes=k % 8 < 4)
        elif f == 'one_holes':
            st['index'] = 0
        steps.append(st)
        for _ in range(rng.randint(4, 40)):
            steps.append({'op': 'iter', 'it': 0, 'call': 'bool'})
            steps.append({'op': 'iter', 'it': 0, 'call': rng.choice(['get', 'index', 'is_end_contour'])})
            steps.append({'op': 'iter', 'it': 0, 'call': rng.choice(['advance', 'post', 'pre'])})
            if len(steps) > 120:
                break
        c.add(f'iterator-walk-{k}', steps, rng=rng)


def segment_programs(c, rng):
    calls = ['bool', 'advance', 'post', 'pre', 'index', 'is_last_polygon', 'get', 'deref']
    for k in range(500):
        limits(k)
        steps = build(rng, 0, count=rng.randint(0, 4), closed_rate=6 if k % 5 == 0 else 0)
        n = len(steps)
        steps += build(rng, 1, count=rng.randint(0, 2))
        live = []
        for _ in range(rng.randint(1, 24)):
            r = rng.randrange(10)
            if r < 2 or not live:
                it = rng.randrange(ITERS)
                s = 0 if rng.randrange(4) else 1
                is_const = rng.randrange(3) == 0
                f = rng.choice(['range', 'range', 'one', 'one_holes', 'all', 'all_holes'])
                st = {'op': 'seg_make', 'it': it, 'set': s, 'const': is_const, 'factory': f}
                if f == 'range':
                    st['first'] = idx(rng, n)
                    st['last'] = rng.choice([-1, idx(rng, n), n - 1])
                    if rng.randrange(2):
                        st['holes'] = rng.randrange(2) == 0
                elif f in ('one', 'one_holes'):
                    st['index'] = rng.choice([-1, idx(rng, n)])
                steps.append(st)
                live.append(it)
            elif r == 2 and live:
                steps.append({'op': 'seg_copy', 'it': rng.randrange(ITERS), 'src': rng.choice(live)})
                live.append(steps[-1]['it'])
            elif r == 3 and len(live) >= 1:
                steps.append({'op': 'seg_adjacent', 'it': rng.choice(live), 'other': rng.choice(live)})
            elif r == 4:
                if rng.randrange(3) == 0:
                    steps.append({'op': 'outline_append', 'set': 0, 'index': idx(rng, n), 'point': small(rng)})
                elif rng.randrange(8) == 0:
                    steps.append({'op': 'set_new', 'set': rng.randrange(2)})
            else:
                call = rng.choice(calls)
                # Segment is deferred: keep most programs comparable.
                if call in ('get', 'deref') and rng.randrange(3):
                    call = 'advance'
                steps.append({'op': 'seg', 'it': rng.choice(live), 'call': call})
        c.add(f'segments-{k}', steps, rng=rng)


def grow(rng, steps, propose, count):
    """Extend `steps` with `count` proposals, keeping a proposal the replay accepts. A refused
    proposal is retried; one in six refused proposals is kept and ends the program (a control)."""
    for _ in range(count):
        for _attempt in range(6):
            cand = propose(steps)
            verdict = replay(steps + [cand])[0]
            if verdict == 'case':
                steps.append(cand)
                break
            if rng.randrange(6) == 0:
                steps.append(cand)
                return steps
    return steps


def tp_state(steps):
    """The free triangulated polygons after `steps` (the replay's model)."""
    sim = Sim()
    for st in steps:
        sim.step(st)
    return sim


def tp_value(rng, nv=None, nt=None, lim=100):
    nv = rng.randint(0, 6) if nv is None else nv
    nt = rng.randint(0, 4) if nt is None else nt
    vertices = points(rng, nv, lim)
    tris = []
    for _ in range(nt):
        tris.append([idx(rng, nv) if rng.randrange(10) == 0 else (rng.randrange(nv) if nv else 0)
                     for _ in range(3)])
    return vertices, tris


def triangulated_programs(c, rng):
    for k in range(500):
        limits(k)
        steps = []
        made = []
        for _ in range(rng.randint(1, 16)):
            r = rng.randrange(20)
            t = rng.randrange(TPS)
            if r < 3 or not made:
                steps.append({'op': 'tp_new', 'tp': t, 'source': rng.choice([0, 1, -1, 7, INT_MAX, INT_MIN])})
                made.append(t)
                continue
            t = rng.choice(made)
            if r == 3:
                v, _ = tp_value(rng)
                steps.append({'op': 'tp_set_vertices', 'tp': t, 'vertices': v})
            elif r == 4:
                _, tr = tp_value(rng, nv=rng.randint(0, 6))
                steps.append({'op': 'tp_set_triangles', 'tp': t, 'triangles': tr})
            elif r == 5:
                steps.append({'op': 'tp_set_vertices', 'tp': t, 'from': rng.choice(made)})
            elif r == 6:
                steps.append({'op': 'tp_set_triangles', 'tp': t, 'from': rng.choice(made)})
            elif r == 7:
                steps.append({'op': 'tp_add_vertex', 'tp': t, 'point': [coord(rng), coord(rng)]})
            elif r == 8:
                steps.append({'op': 'tp_get_triangle', 'tp': t, 'index': rng.choice([0, 0, 1, 2, -1, 5])})
            elif r == 9:
                steps.append({'op': 'tp_move_assign', 'tp': t, 'src': rng.choice(made)})
            elif r == 10:
                steps.append({'op': 'tp_move', 'tp': t, 'vector': [coord(rng), coord(rng)]})
            elif r == 11:
                steps.append({'op': rng.choice(['tp_triangle_count', 'tp_vertex_count', 'tp_source',
                                                'tp_triangles', 'tp_vertices']), 'tp': t})
            elif r == 12:
                steps.append({'op': 'tp_set_source', 'tp': t, 'index': rng.choice([3, -5, INT_MAX])})
            elif r == 13:
                steps.append({'op': 'tp_clear', 'tp': t})
            elif r == 14 and rng.randrange(4) == 0:
                if rng.randrange(2):
                    steps.append({'op': 'tp_copy', 'tp': rng.randrange(TPS), 'src': rng.choice(made)})
                    made.append(steps[-1]['tp'])
                else:
                    steps.append({'op': 'tp_assign', 'tp': t, 'src': rng.choice(made)})
            elif r == 15 and rng.randrange(4) == 0:
                steps.append({'op': 'tp_add_triangle', 'tp': t, 'tri': [rng.randrange(4) for _ in range(3)]})
            elif r == 16 and rng.randrange(4) == 0:
                steps.append({'op': 'tp_refine', 'tp': t})
            else:
                steps.append(tri_step(rng, {'op': 'tp_tri', 'tp': t, 'index': rng.choice([0, 0, 1, -1, 3])}))
        c.add(f'triangulated-{k}', steps, rng=rng)


def tri_step(rng, base, allow_bbox=True):
    call = rng.choice(['get_point', 'get_point', 'get_segment', 'get_segment', 'area', 'area',
                       'counts', 'rotate', 'move'] + (['bbox'] if allow_bbox and rng.randrange(3) == 0 else []))
    st = dict(base, call=call)
    if call in ('get_point', 'get_segment'):
        st['i'] = rng.choice([0, 1, 2, 0, 1, 2, -1, 3, INT_MAX, INT_MIN])
    elif call == 'rotate':
        st['center'] = small(rng)
    elif call == 'move':
        st['vector'] = small(rng)
    return st


def consistent_programs(c, rng):
    """TRIANGULATED_POLYGON and TRI on mostly consistent vertex and triangle tables."""
    def propose(steps):
        sim = tp_state(steps)
        made = [t for t in range(TPS) if sim.tps[t] is not None]
        if not made or rng.randrange(10) == 0:
            return {'op': 'tp_new', 'tp': rng.randrange(TPS), 'source': rng.randint(-3, 9)}
        t = rng.choice(made)
        tp = sim.tps[t]
        nv, nt = len(tp.vertices), len(tp.tris)
        r = rng.randrange(14)
        if r < 2 or nv == 0:
            return {'op': 'tp_set_vertices', 'tp': t, 'vertices': points(rng, rng.randint(3, 7), 10**rng.randint(1, 6))}
        if r < 4 or nt == 0:
            return {'op': 'tp_set_triangles', 'tp': t,
                    'triangles': [[rng.randrange(nv) for _ in range(3)] for _ in range(rng.randint(1, 4))]}
        if r == 4:
            return {'op': 'tp_get_triangle', 'tp': t, 'index': rng.randrange(nt)}
        if r == 5:
            return {'op': 'tp_add_vertex', 'tp': t, 'point': small(rng, 1000)}
        if r == 6:
            return {'op': 'tp_move_assign', 'tp': t, 'src': rng.choice(made)}
        if r == 7:
            return {'op': 'tp_move', 'tp': t, 'vector': small(rng, 10**rng.randint(1, 9))}
        if r == 8:
            return {'op': rng.choice(['tp_triangles', 'tp_vertices', 'tp_triangle_count',
                                      'tp_vertex_count', 'tp_source']), 'tp': t}
        if r == 9:
            return {'op': 'tp_set_triangles', 'tp': t, 'from': rng.choice(made)}
        if r == 10:
            return {'op': 'tp_set_vertices', 'tp': t, 'from': rng.choice(made)}
        if r == 11:
            return {'op': 'tri', 'tri': [rng.randrange(nv) for _ in range(3)], 'parent': t,
                    'call': 'area'} if rng.randrange(2) else tri_step(
                        rng, {'op': 'tri', 'tri': [rng.randrange(nv) for _ in range(3)], 'parent': t},
                        allow_bbox=False)
        return tri_step(rng, {'op': 'tp_tri', 'tp': t, 'index': rng.randrange(nt)}, allow_bbox=False)

    for k in range(500):
        limits(k)
        steps = grow(rng, [{'op': 'tp_new', 'tp': 0, 'source': 0}], propose, rng.randint(3, 20))
        c.add(f'consistent-{k}', steps)


def consistent_triangulation(rng):
    polys = []
    for _ in range(rng.randint(1, 3)):
        nv = rng.randint(3, 6)
        polys.append({'source': rng.randint(0, 3), 'vertices': points(rng, nv, 10**rng.randint(1, 6)),
                      'triangles': [[rng.randrange(nv) for _ in range(3)] for _ in range(rng.randint(1, 4))]})
    return polys


def consistent_index_programs(c, rng):
    """The set's triangulation: TriangulatedPolygon, its TRIs and the scan of
    VisitTriangleCandidates, on consistent tables."""
    def propose(steps):
        sim = tp_state(steps)
        s = sim.sets[0]
        r = rng.randrange(10)
        if r == 0 or not s.tris:
            return {'op': 'set_triangulation', 'set': 0, 'polys': consistent_triangulation(rng)}
        p = rng.randrange(len(s.tris))
        if r < 4 and s.tris[p].tris:
            return tri_step(rng, {'op': 'set_tri', 'set': 0, 'poly': p,
                                  'tri': rng.randrange(len(s.tris[p].tris))}, allow_bbox=False)
        if r < 6:
            st = {'op': 'visit', 'set': 0, 'use_index': rng.randrange(2) == 0, 'box': box(rng)}
            if rng.randrange(3):
                st['stop'] = rng.randint(0, 6)
            return st
        if r == 6:
            return {'op': 'triangulated_polygon', 'set': 0, 'index': p}
        if r == 7:
            return {'op': 'triangulated_poly_count', 'set': 0}
        if r == 8:
            return {'op': 'hit_shape', 'set': 0, 'use_index': False,
                    'shape': {'kind': 'circle', 'center': small(rng), 'radius': rng.randint(0, 50)}}
        return {'op': 'drop_index', 'set': 0}

    for k in range(300):
        limits(k)
        steps = grow(rng, [], propose, rng.randint(2, 16))
        c.add(f'consistent-index-{k}', steps)


def tri_programs(c, rng):
    for k in range(400):
        limits(k)
        nv = rng.randint(0, 4)
        lim = rng.choice([100, 100, DOMAIN, 2**30, INT_MAX])
        vertices = [[rng.randint(-lim, lim), rng.randint(-lim, lim)] for _ in range(nv)]
        if rng.randrange(5) == 0 and nv:
            vertices[rng.randrange(nv)] = [rng.choice([INT_MIN, INT_MAX]), rng.choice([INT_MIN, INT_MAX, 0])]
        steps = [{'op': 'tp_new', 'tp': 0, 'source': 0},
                 {'op': 'tp_set_vertices', 'tp': 0, 'vertices': vertices}]
        for _ in range(rng.randint(1, 6)):
            tri = [rng.randrange(nv) if nv and rng.randrange(8) else rng.choice([-1, nv, 0])
                   for _ in range(3)]
            parent = 0 if rng.randrange(8) else None
            steps.append(tri_step(rng, {'op': 'tri', 'tri': tri, 'parent': parent}))
        c.add(f'tri-{k}', steps, rng=rng)


def triangulation(rng, lim=100, n=None):
    polys = []
    for _ in range(rng.randint(0, 3) if n is None else n):
        nv = rng.randint(0, 6)
        vs = points(rng, nv, lim)
        nt = rng.randint(0, 5) if nv else rng.choice([0, 0, 1])
        tris = [[rng.randrange(nv) if nv and rng.randrange(12) else rng.choice([0, nv, -1])
                 for _ in range(3)] for _ in range(nt)]
        polys.append({'source': rng.randint(-1, 3), 'vertices': vs, 'triangles': tris})
    return polys


def box(rng):
    if rng.randrange(8) == 0:
        return {'pos': [coord(rng), coord(rng)], 'size': [coord(rng), coord(rng)]}
    return {'pos': small(rng, 120), 'size': [rng.randint(-50, 200), rng.randint(-50, 200)]}


def shape(rng):
    if rng.randrange(2):
        r = rng.choice([0, 5, 30, 100, DOMAIN, 2**30, INT_MAX, -7])
        return {'kind': 'circle', 'center': rng.choice([small(rng), [coord(rng), coord(rng)]]), 'radius': r}
    return {'kind': 'chain', 'points': [rng.choice([small(rng), [coord(rng), coord(rng)]])
                                       for _ in range(rng.randint(0, 4))]}


def index_programs(c, rng):
    for k in range(600):
        limits(k)
        steps = []
        if rng.randrange(4):
            steps.append({'op': 'set_triangulation', 'set': 0,
                          'polys': triangulation(rng, n=0 if rng.randrange(3) == 0 else None)})
        for _ in range(rng.randint(1, 10)):
            r = rng.randrange(14)
            if r < 2:
                steps.append({'op': 'build_index', 'set': 0})
            elif r == 2:
                steps.append({'op': 'drop_index', 'set': 0})
            elif r == 3:
                steps.append({'op': 'set_triangulation', 'set': 0, 'polys': triangulation(rng)})
            elif r == 4:
                st = {'op': 'index_query', 'set': 0, 'box': box(rng)}
                if rng.randrange(2):
                    st['stop'] = rng.choice([0, 1, 2, -1])
                steps.append(st)
            elif r < 7:
                st = {'op': 'visit', 'set': 0, 'use_index': rng.randrange(2) == 0, 'box': box(rng)}
                if rng.randrange(2):
                    st['stop'] = rng.choice([0, 1, 2, 3, -1])
                steps.append(st)
            elif r == 7:
                steps.append({'op': 'hit_point', 'set': 0, 'use_index': rng.randrange(2) == 0,
                              'point': rng.choice([small(rng), [coord(rng), coord(rng)]])})
            elif r == 8:
                st = {'op': 'hit_shape', 'set': 0, 'use_index': rng.randrange(2) == 0, 'shape': shape(rng)}
                if rng.randrange(2):
                    st['clearance'] = rng.choice([0, 3, 50, -4, DOMAIN, INT_MAX])
                if rng.randrange(3) == 0:
                    st['actual'] = rng.choice([0, 17])
                if rng.randrange(3) == 0:
                    st['location'] = small(rng)
                steps.append(st)
            elif r == 9:
                steps.append({'op': 'triangulated_polygon', 'set': 0, 'index': rng.choice([0, 1, -1, 3])})
            elif r == 10:
                steps.append(tri_step(rng, {'op': 'set_tri', 'set': 0, 'poly': rng.choice([0, 0, 1, -1]),
                                            'tri': rng.choice([0, 0, 1, 2, -1, 9])}))
            elif r == 11:
                steps.append({'op': rng.choice(['triangulated_poly_count', 'has_index']), 'set': 0})
            else:
                steps.append({'op': 'set_new', 'set': 0} if rng.randrange(6) == 0
                             else {'op': 'triangulated_poly_count', 'set': 0})
        c.add(f'index-{k}', steps, rng=rng)


def forwarder_programs(c, rng):
    for k in range(300):
        limits(k)
        steps = build(rng, 0, count=rng.randint(0, 3), closed_rate=10)
        n = len(steps)
        r = rng.randrange(8)
        if r == 0:
            steps.append({'op': 'unit_set', 'set': 0, 'index': rng.choice([0, 1, n - 1, n, -1, INT_MAX])})
            steps.append({'op': 'outline_count', 'set': 0})
        elif r == 1:
            amount = rng.choice([0, 1, 5, -5, 100, DOMAIN, DOMAIN + 1, INT_MIN, INT_MAX])
            steps.append({'op': 'deflate', 'set': 0, 'amount': amount, 'strategy': rng.randrange(5),
                          'max_error': rng.choice([1, 5, 100, 0, DOMAIN + 1])})
        elif r == 2:
            if rng.randrange(3):
                steps = []
            st = {'op': 'squared_distance', 'set': 0, 'point': rng.choice([small(rng), [coord(rng), coord(rng)]])}
            if rng.randrange(2):
                st['outline_only'] = rng.randrange(2) == 0
            steps.append(st)
            steps.append({'op': 'is_empty', 'set': 0})
        elif r == 3:
            steps += build(rng, 1, count=rng.randint(0, 2))
            steps.append({'op': 'transform_to_polygon', 'set': 0, 'buffer': 1,
                          'error': rng.choice([0, 5]), 'error_loc': rng.randrange(2)})
            steps.append({'op': 'outline_count', 'set': 1})
            steps.append({'op': 'polygon', 'set': 1, 'index': rng.choice([0, 1, 2, 3])})
        elif r == 4:
            steps = []
            for _ in range(rng.randint(0, 3) if rng.randrange(3) == 0 else 0):
                x, y = small(rng, 1000)
                w, h = rng.randint(1, 200), rng.randint(1, 200)
                pts = rng.choice([[[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
                                  [[x, y], [x + w, y], [x, y + h]]])
                steps.append({'op': 'add_polygon', 'set': 0, 'contours': [{'points': pts}]})
            st = {'op': 'cache_triangulation', 'set': 0}
            if rng.randrange(2):
                st['simplify'] = rng.randrange(4) == 0
            if rng.randrange(2):
                st['build_indexes'] = rng.randrange(2) == 0
            steps.append(st)
        elif r == 5:
            steps.append({'op': 'iter_make', 'it': 0, 'set': 0, 'const': False, 'factory': 'from_vertex',
                          'index': rng.choice([0, 1, 3, 7, -1, 50])})
            steps.append({'op': 'iter', 'it': 0, 'call': 'index'})
        elif r == 6:
            steps = [{'op': 'set_triangulation', 'set': 0, 'polys': triangulation(rng, n=rng.randint(1, 2))},
                     {'op': 'build_index', 'set': 0},
                     {'op': 'has_index', 'set': 0},
                     {'op': 'visit', 'set': 0, 'use_index': True, 'box': box(rng)},
                     {'op': 'index_query', 'set': 0, 'box': box(rng), 'stop': 1}]
        else:
            steps = [{'op': 'set_triangulation', 'set': 0, 'polys': triangulation(rng, n=1)},
                     tri_step(rng, {'op': 'set_tri', 'set': 0, 'poly': 0, 'tri': 0}),
                     {'op': 'set_tri', 'set': 0, 'poly': 0, 'tri': 0, 'call': 'bbox'}]
        c.add(f'forwarders-{k}', steps, rng=rng)


def distance_programs(c):
    """SquaredDistance on sets of open and closed contours, with holes, inside and outside (the
    second corpus's family, from its frozen shared generator state)."""
    rng = random.Random()
    rng.setstate((3, tuple(LEGACY['distance_state']), None))
    for k in range(240):
        limits(k)
        steps = []
        for _ in range(rng.randint(1, 3)):
            x, y = small(rng, 200)
            w, h = rng.randint(1, 60), rng.randint(1, 60)
            outline = {'points': rng.choice([[[x, y], [x + w, y], [x + w, y + h], [x, y + h]],
                                             [[x, y], [x + w, y], [x, y + h]],
                                             [[x, y], [x + w, y + h]]])}
            if len(outline['points']) > 2 and rng.randrange(3):
                outline['closed'] = True
            contours = [outline]
            if rng.randrange(3) == 0 and w > 4 and h > 4:
                contours.append({'points': [[x + 1, y + 1], [x + 3, y + 1], [x + 3, y + 3]],
                                 'closed': rng.randrange(2) == 0})
            if rng.randrange(BAD[0]) == 0:
                contours.append(rng.choice([{'points': points(rng, rng.randint(0, 1))},
                                            {'points': [[coord(rng), coord(rng)], small(rng)]}]))
            steps.append({'op': 'add_polygon', 'set': 0, 'contours': contours})
        if rng.randrange(BAD[0]) == 0:
            steps.append({'op': 'polygon_pop', 'set': 0, 'index': rng.randrange(len(steps))})
        for _ in range(rng.randint(1, 3)):
            st = {'op': 'squared_distance', 'set': 0,
                  'point': rng.choice([small(rng, 260), small(rng, 260), [coord(rng), coord(rng)]])}
            if rng.randrange(3) == 0:
                st['outline_only'] = rng.randrange(2) == 0
            steps.append(st)
        c.add(f'distance-{k}', steps)


def bound_distance_programs(c):
    """SquaredDistance on open and closed contours with holes, segmentless contours (Segment's
    wxCHECK fallback), polygons without contours, and coordinates up to and past the bound."""
    def value(rng):
        r = rng.randrange(40)
        if r == 0:
            return rng.choice([DIST_BOUND + 1, -DIST_BOUND - 1, INT_MAX, INT_MIN])
        if r < 5:
            return rng.choice([DIST_BOUND, -DIST_BOUND, DIST_BOUND - 1, DOMAIN + 1, -DOMAIN - 1])
        return rng.randint(-200, 200)

    for k in range(300):
        name = f'sqdist-{k}'
        rng = own_rng(name)
        steps = []
        for _ in range(rng.randint(0, 3)):
            x, y = small(rng, 200)
            w, h = rng.randint(1, 60), rng.randint(1, 60)
            shape = rng.randrange(6)
            if shape == 0:
                outline = {'points': [[x, y], [x + w, y], [x + w, y + h], [x, y + h]], 'closed': True}
            elif shape == 1:
                outline = {'points': [[x, y], [x + w, y], [x, y + h]], 'closed': rng.randrange(2) == 0}
            elif shape == 2:
                outline = {'points': [[x, y], [x + w, y + h]]}
            elif shape == 3:
                outline = {'points': [[value(rng), value(rng)] for _ in range(rng.randint(2, 4))]}
            else:
                outline = {'points': points(rng, rng.randint(0, 1))}
            contours = [outline]
            for _ in range(rng.choice([0, 0, 1, 2])):
                hole = rng.randrange(4)
                if hole == 0:
                    contours.append({'points': [[x + 1, y + 1], [x + 3, y + 1], [x + 3, y + 3]],
                                     'closed': rng.randrange(2) == 0})
                elif hole == 1:
                    contours.append({'points': points(rng, rng.randint(0, 1))})
                elif hole == 2:
                    contours.append({'points': [[value(rng), value(rng)], small(rng)]})
                else:
                    contours.append({'points': [[x + 1, y + 1], [x + 2, y + 1]], 'closed': True})
            if rng.randrange(25) == 0:
                contours = []
            steps.append({'op': 'add_polygon', 'set': 0, 'contours': contours})
        for _ in range(rng.randint(1, 3)):
            st = {'op': 'squared_distance', 'set': 0,
                  'point': rng.choice([small(rng, 260), small(rng, 260), [value(rng), value(rng)]])}
            if rng.randrange(4) == 0:
                st['outline_only'] = rng.randrange(2) == 0
            steps.append(st)
        c.add(name, steps)


def cache_programs(c):
    """CacheTriangulation with and without simplification on sets whose contours have at most two
    points (simplified to nothing), and on polygons with longer or no contours."""
    for k in range(150):
        name = f'cache-{k}'
        rng = own_rng(name)
        steps = []
        for _ in range(rng.choice([0, 1, 1, 2, 3])):
            contours = []
            for _ in range(rng.choice([1, 1, 1, 2, 3])):
                n = rng.choice([0, 1, 2, 2, 2, 2, 3])
                lim = rng.choice([100, 100, 100, DOMAIN, DOMAIN + 1])
                cont = {'points': points(rng, n, lim)}
                if n == 2 and rng.randrange(3) == 0 and cont['points'][0] != cont['points'][1]:
                    cont['closed'] = True
                contours.append(cont)
            if rng.randrange(20) == 0:
                contours = []
            steps.append({'op': 'add_polygon', 'set': 0, 'contours': contours})
        st = {'op': 'cache_triangulation', 'set': 0}
        r = rng.randrange(6)
        if r < 4:
            st['simplify'] = True
        elif r == 4:
            st['simplify'] = False
        if rng.randrange(2):
            st['build_indexes'] = rng.randrange(2) == 0
        steps.append(st)
        c.add(name, steps)


def displaced_forwarder_programs(c):
    """The forwarders programs of the second corpus (99cc353158) whose identifier now holds the
    first corpus's input again: each keeps its exact input as forwarders-99cc-<n>, where
    forwarders-<n> was its identifier there, and is classified by the current model."""
    for n, steps in LEGACY['forwarders_99cc'].items():
        c.add(f'forwarders-99cc-{n}', steps)


def hand_programs(c):
    big = [[INT_MAX, INT_MAX], [INT_MIN, INT_MIN], [0, INT_MAX]]
    c.add('hand-empty-program', [], 'case')
    c.add('hand-vertex-index', [{'op': 'vertex_index'}], 'case')
    c.add('hand-area-overflow', [
        {'op': 'tp_new', 'tp': 0, 'source': 0},
        {'op': 'tp_set_vertices', 'tp': 0, 'vertices': big},
        {'op': 'tp_set_triangles', 'tp': 0, 'triangles': [[0, 1, 2]]},
        {'op': 'tp_tri', 'tp': 0, 'index': 0, 'call': 'area'}], 'control')
    c.add('hand-area-limits-defined', [
        {'op': 'tp_new', 'tp': 0, 'source': 0},
        {'op': 'tp_set_vertices', 'tp': 0, 'vertices': [[0, 0], [INT_MAX, 0], [0, INT_MAX]]},
        {'op': 'tp_set_triangles', 'tp': 0, 'triangles': [[0, 1, 2]]},
        {'op': 'tp_tri', 'tp': 0, 'index': 0, 'call': 'area'}], 'case')
    c.add('hand-move-overflow', [
        {'op': 'tp_new', 'tp': 0, 'source': 0},
        {'op': 'tp_add_vertex', 'tp': 0, 'point': [INT_MAX, 0]},
        {'op': 'tp_move', 'tp': 0, 'vector': [1, 0]}], 'control')
    c.add('hand-deflate-int-min', [
        {'op': 'deflate', 'set': 0, 'amount': INT_MIN, 'strategy': 0, 'max_error': 5}], 'control')
    c.add('hand-unit-set-int-max', [{'op': 'unit_set', 'set': 0, 'index': INT_MAX}], 'control')
    c.add('hand-hole-int-max', [{'op': 'hole', 'set': 0, 'outline': 0, 'hole': INT_MAX}], 'control')
    c.add('hand-null-parent', [{'op': 'tri', 'tri': [0, 0, 0], 'parent': None, 'call': 'get_point',
                                'i': 0}], 'control')
    c.add('hand-null-parent-assert', [{'op': 'tri', 'tri': [0, 0, 0], 'parent': None,
                                       'call': 'get_point', 'i': 3}], 'case')
    c.add('hand-null-index-query', [{'op': 'index_query', 'set': 0,
                                     'box': {'pos': [0, 0], 'size': [1, 1]}}], 'control')
    c.add('hand-dangling-iterator', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [1, 0]]}]},
        {'op': 'iter_make', 'it': 0, 'set': 0, 'const': False, 'factory': 'all'},
        {'op': 'set_new', 'set': 0},
        {'op': 'iter', 'it': 0, 'call': 'index'},
        {'op': 'iter', 'it': 0, 'call': 'get'}], 'control')
    for const in (False, True):
        kind = 'const' if const else 'mutable'
        two = [{'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [4, 0], [4, 4]]}]},
               {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[9, 9], [12, 9]]}]}]
        c.add(f'hand-dangling-bool-before-last-{kind}', two + [
            {'op': 'iter_make', 'it': 0, 'set': 0, 'const': const, 'factory': 'range', 'first': 0, 'last': 1},
            {'op': 'set_new', 'set': 0},
            {'op': 'iter', 'it': 0, 'call': 'bool'},
            {'op': 'iter', 'it': 0, 'call': 'index'},
            {'op': 'iter', 'it': 0, 'call': 'is_last_polygon'}], 'case')
        c.add(f'hand-dangling-bool-after-rebuild-{kind}', two + [
            {'op': 'iter_make', 'it': 0, 'set': 0, 'const': const, 'factory': 'all'},
            {'op': 'set_new', 'set': 0},
            {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[1, 1]]}]},
            {'op': 'iter', 'it': 0, 'call': 'bool'}], 'case')
        # At the last polygon operator bool reads m_poly: undefined once the set is gone.
        c.add(f'hand-dangling-bool-at-last-{kind}', two + [
            {'op': 'iter_make', 'it': 0, 'set': 0, 'const': const, 'factory': 'range', 'first': 1, 'last': 1},
            {'op': 'set_new', 'set': 0},
            {'op': 'iter', 'it': 0, 'call': 'bool'}], 'control')
        for call in ('is_end_contour', 'advance', 'get'):
            c.add(f'hand-dangling-{call}-before-last-{kind}', two + [
                {'op': 'iter_make', 'it': 0, 'set': 0, 'const': const, 'factory': 'range', 'first': 0, 'last': 1},
                {'op': 'set_new', 'set': 0},
                {'op': 'iter', 'it': 0, 'call': call}], 'control')
    square = {'points': [[0, 0], [10, 0], [10, 10], [0, 10]], 'closed': True}
    hole = {'points': [[4, 4], [6, 4], [6, 6], [4, 6]], 'closed': True}
    c.add('hand-distance-open-segment', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0]]}]},
        {'op': 'squared_distance', 'set': 0, 'point': [5, 3]}], 'case')
    c.add('hand-distance-two-polygons', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0], [10, 7]]}]},
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[-50, 20], [-40, 30]]},
                                                      {'points': [[3, 3]], 'closed': True}]},
        {'op': 'squared_distance', 'set': 0, 'point': [-41, 25]},
        {'op': 'squared_distance', 'set': 0, 'point': [10, 9], 'outline_only': False}], 'case')
    c.add('hand-distance-inside-and-hole', [
        {'op': 'add_polygon', 'set': 0, 'contours': [square, hole]},
        {'op': 'squared_distance', 'set': 0, 'point': [2, 2]},
        {'op': 'squared_distance', 'set': 0, 'point': [5, 5]},
        {'op': 'squared_distance', 'set': 0, 'point': [20, -3], 'outline_only': True}], 'case')
    c.add('hand-distance-limits', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[-DOMAIN, -DOMAIN], [DOMAIN, DOMAIN]]}]},
        {'op': 'squared_distance', 'set': 0, 'point': [DOMAIN, -DOMAIN]}], 'case')
    c.add('hand-distance-no-contours', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0]]}]},
        {'op': 'add_polygon', 'set': 0, 'contours': []},
        {'op': 'squared_distance', 'set': 0, 'point': [5, 3]}], 'control')
    c.add('hand-distance-popped-outline', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0]]}]},
        {'op': 'polygon_pop', 'set': 0, 'index': 0},
        {'op': 'squared_distance', 'set': 0, 'point': [5, 3]}], 'control')
    # A segmentless contour reaches Segment's wxCHECK fallback (recorded): the last point as a
    # degenerate segment, or the origin for an empty chain.
    c.add('hand-distance-segmentless-contour', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0]]}, {'points': [[1, 1]]}]},
        {'op': 'squared_distance', 'set': 0, 'point': [5, 3]}], 'case')
    c.add('hand-distance-coordinate-domain', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [DOMAIN + 1, 0]]}]},
        {'op': 'squared_distance', 'set': 0, 'point': [5, 3]}], 'case')
    c.add('hand-distance-singleton-outline', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[7, 11]]}]},
        {'op': 'squared_distance', 'set': 0, 'point': [5, 3]}], 'case')
    c.add('hand-distance-empty-outline', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': []}]},
        {'op': 'squared_distance', 'set': 0, 'point': [5, 3]}], 'case')
    # The loop stops at distance 0 on the outline and never reaches the singleton hole.
    c.add('hand-distance-unvisited-singleton-hole', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0]]}, {'points': [[1, 1]]}]},
        {'op': 'squared_distance', 'set': 0, 'point': [5, 0]}], 'case')
    c.add('hand-distance-segmentless-holes-inside', [
        {'op': 'add_polygon', 'set': 0, 'contours': [square, {'points': [[5, 5]]}, {'points': []}]},
        {'op': 'squared_distance', 'set': 0, 'point': [20, 20]},
        {'op': 'squared_distance', 'set': 0, 'point': [5, 5]}], 'case')
    bound = DIST_BOUND
    c.add('hand-distance-bound', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[-bound, -bound], [bound, bound]]}]},
        {'op': 'squared_distance', 'set': 0, 'point': [bound, -bound]}], 'case')
    c.add('hand-distance-bound-closed', [
        {'op': 'add_polygon', 'set': 0, 'contours': [
            {'points': [[-bound, -bound], [bound, -bound], [bound, -bound + 1], [-bound, bound]],
             'closed': True}]},
        {'op': 'squared_distance', 'set': 0, 'point': [bound, bound]},
        {'op': 'squared_distance', 'set': 0, 'point': [-bound, -bound + 1]}], 'case')
    c.add('hand-distance-past-bound', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [bound + 1, 0]]}]},
        {'op': 'squared_distance', 'set': 0, 'point': [5, 3]}], 'control')
    c.add('hand-distance-query-past-bound', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0]]}]},
        {'op': 'squared_distance', 'set': 0, 'point': [-bound - 1, 3]}], 'control')
    # Without polygons the point is never read.
    c.add('hand-distance-empty-set-far-query', [
        {'op': 'squared_distance', 'set': 0, 'point': [INT_MIN, INT_MAX]}], 'case')
    c.add('hand-cache-simplify-empty', [
        {'op': 'cache_triangulation', 'set': 0, 'simplify': True, 'build_indexes': True}], 'case')
    c.add('hand-cache-simplify-default-indexes', [
        {'op': 'cache_triangulation', 'set': 0, 'simplify': True}], 'case')
    c.add('hand-cache-nonempty', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0], [0, 10]]}]},
        {'op': 'cache_triangulation', 'set': 0}], 'control')
    # Simplification removes every outline of at most two points: no POLYGON_TRIANGULATION.
    c.add('hand-cache-simplify-open-segment', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0]]}]},
        {'op': 'cache_triangulation', 'set': 0, 'simplify': True}], 'case')
    c.add('hand-cache-simplify-degenerate-set', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0]], 'closed': True},
                                                      {'points': [[3, 3]]}, {'points': []}]},
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[-5, 7]]}]},
        {'op': 'cache_triangulation', 'set': 0, 'simplify': True, 'build_indexes': True}], 'case')
    c.add('hand-cache-open-segment', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0]]}]},
        {'op': 'cache_triangulation', 'set': 0, 'simplify': False}], 'control')
    c.add('hand-cache-simplify-triangle', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0], [0, 10]]}]},
        {'op': 'cache_triangulation', 'set': 0, 'simplify': True}], 'control')
    c.add('hand-cache-simplify-no-contours', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [10, 0]]}]},
        {'op': 'add_polygon', 'set': 0, 'contours': []},
        {'op': 'cache_triangulation', 'set': 0, 'simplify': True}], 'control')
    c.add('hand-empty-set-bool', [
        {'op': 'iter_make', 'it': 0, 'set': 0, 'const': True, 'factory': 'all'},
        {'op': 'iter', 'it': 0, 'call': 'bool'}], 'case')
    c.add('hand-empty-set-last-polygon', [
        {'op': 'iter_make', 'it': 0, 'set': 0, 'const': True, 'factory': 'one', 'index': -1},
        {'op': 'iter', 'it': 0, 'call': 'bool'}], 'control')
    c.add('hand-circle-bbox-overflow', [
        {'op': 'hit_shape', 'set': 0, 'use_index': False,
         'shape': {'kind': 'circle', 'center': [0, 0], 'radius': INT_MAX}}], 'control')
    c.add('hand-circle-no-triangles', [
        {'op': 'hit_shape', 'set': 0, 'use_index': False, 'clearance': 7, 'actual': 3,
         'location': [1, 2], 'shape': {'kind': 'circle', 'center': [0, 0], 'radius': 2**29}}], 'case')
    c.add('hand-empty-index', [
        {'op': 'set_triangulation', 'set': 0, 'polys': [{'source': 0, 'vertices': [], 'triangles': []}]},
        {'op': 'build_index', 'set': 0},
        {'op': 'index_query', 'set': 0, 'box': {'pos': [0, 0], 'size': [10, 10]}},
        {'op': 'visit', 'set': 0, 'use_index': True, 'box': {'pos': [0, 0], 'size': [10, 10]}},
        {'op': 'hit_point', 'set': 0, 'use_index': True, 'point': [INT_MAX, INT_MIN]}], 'case')
    c.add('hand-closed-merge-domain', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [5, 0], [0, 0]],
                                                      'closed': True}]}], 'control')
    c.add('hand-seg-adjacent', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [5, 0], [5, 5]]}]},
        {'op': 'seg_make', 'it': 0, 'set': 0, 'const': False, 'factory': 'all'},
        {'op': 'seg_make', 'it': 1, 'set': 0, 'const': False, 'factory': 'all'},
        {'op': 'seg', 'it': 1, 'call': 'advance'},
        {'op': 'seg_adjacent', 'it': 0, 'other': 1},
        {'op': 'seg_adjacent', 'it': 1, 'other': 0},
        {'op': 'seg_adjacent', 'it': 0, 'other': 0}], 'case')
    # Malformed inputs, refused alike with the adapter's messages.
    def bad(name, steps, message):
        req = {'unit': UNIT, 'case': name, 'input': {'steps': steps}}
        assert name not in c.names
        c.names.add(name)
        c.controls.append({'error': {'kind': 'invalid_input', 'message': message}, 'request': req})
    bad('bad-unknown-step', [{'op': 'nope', 'set': 0}], 'unknown step')
    bad('bad-missing-set', [{'op': 'outline_count'}], 'unexpected or missing field')
    bad('bad-slot', [{'op': 'outline_count', 'set': 3}], 'invalid slot')
    bad('bad-extra-field', [{'op': 'outline_count', 'set': 0, 'x': 1}], 'unexpected or missing field')
    bad('bad-point', [{'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[1]]}]}], 'expected point')
    bad('bad-int', [{'op': 'hole_count', 'set': 0, 'outline': 2**31}], 'integer out of range')
    bad('bad-empty-tp', [{'op': 'tp_clear', 'tp': 0}], 'empty slot')
    bad('bad-empty-iter', [{'op': 'iter', 'it': 0, 'call': 'get'}], 'empty slot')
    bad('bad-kinds-differ', [
        {'op': 'seg_make', 'it': 0, 'set': 0, 'const': False, 'factory': 'all'},
        {'op': 'seg_make', 'it': 1, 'set': 0, 'const': True, 'factory': 'all'},
        {'op': 'seg_adjacent', 'it': 0, 'other': 1}], 'iterator kinds differ')
    bad('bad-aliased-buffer', [{'op': 'transform_to_polygon', 'set': 0, 'buffer': 0, 'error': 0,
                                'error_loc': 0}], 'aliased buffer')
    bad('bad-const-from-vertex', [{'op': 'iter_make', 'it': 0, 'set': 0, 'const': True,
                                   'factory': 'from_vertex', 'index': 0}], 'unknown factory')
    bad('bad-strategy', [{'op': 'deflate', 'set': 0, 'amount': 1, 'strategy': 5, 'max_error': 1}],
        'unknown strategy')
    bad('bad-triangle', [{'op': 'tri', 'tri': [0, 1], 'parent': None, 'call': 'counts'}],
        'expected triangle')
    bad('bad-call', [{'op': 'tri', 'tri': [0, 1, 2], 'parent': None, 'call': 'nope'}], 'unknown call')
    bad('bad-steps', {'op': 'x'}, 'expected array: steps')


def generate():
    rng = random.Random(SEED)
    c = Corpus()
    hand_programs(c)
    accessor_programs(c, rng)
    iterator_programs(c, rng)
    segment_programs(c, rng)
    triangulated_programs(c, rng)
    tri_programs(c, rng)
    consistent_programs(c, rng)
    consistent_index_programs(c, rng)
    index_programs(c, rng)
    forwarder_programs(c, rng)
    distance_programs(c)
    bound_distance_programs(c)
    cache_programs(c)
    displaced_forwarder_programs(c)
    # SetClosed reaches p001 before these further accesses and mutation.
    c.add('p001-wired-closed-outline-append', [
        {'op': 'add_polygon', 'set': 0, 'contours': [{'points': [[0, 0], [20, 0], [20, 20]], 'closed': True}]},
        {'op': 'coutline', 'set': 0, 'index': 0},
        {'op': 'outline_append', 'set': 0, 'index': 0, 'point': [0, 20]},
        {'op': 'coutline', 'set': 0, 'index': 0}, {'op': 'outline_count', 'set': 0}], 'case')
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
            current = path.read_bytes() if path.exists() else None
            if current != text.encode('utf-8'):
                raise SystemExit(f'{path} is not the generator output')
        print('generated files are current')
        return
    for path, text in outputs:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text.encode('utf-8'))
    after = sum(1 for r in c.controls if 'rust_unported' in r)
    print(f'{len(c.cases)} cases ({c.deferred} expected to defer in Rust), {len(c.controls)} controls '
          f'({after} after a Rust deferral)')


if __name__ == '__main__':
    main()
