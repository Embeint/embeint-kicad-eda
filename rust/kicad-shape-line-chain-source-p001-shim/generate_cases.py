#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Generate the shape_line_chain.cpp p001 corpus (port/cases/<unit>.jsonl) and its controls
(port/oracle/fixtures/shape-line-chain-source-p001-controls.jsonl).

Every request is built from fixed-seed generators (random.Random seeded by the family and the
program's name) and integer arithmetic only: arcs come from the exact integer points of circles
of radius 65 and 325 (sorted by an integer angle order), so no float and no host library function
is evaluated and the output is identical on every host. Angles for Rotate are decimal literals
encoded as their IEEE bits.

The requests cover every body of the record on plain, arc and malformed chains, at ordinary,
large and extreme coordinates, with the default and explicit arguments, the out-parameters of
Collide present or absent, and the protected members through the adapter's member pointers.

Classification is the oracle's, recorded: a request the pinned C++ adapter refuses (an undefined
evaluation it guards, a harness limit, a malformed request) is a control, kept in the controls
fixture with the oracle's exact error; every other request is a public case. The fixture is the
label: a normal run regenerates every request and splits them by the recorded names, and --check
verifies both committed files equal that output byte for byte. --classify REPLIES relabels from
the oracle's replies to every generated request (in generation order, e.g. from
`python3 generate_cases.py --all | kicad-oracle`); with --rust RUST_REPLIES, a control Rust
defers instead of refusing is marked "rust_unported" with Rust's owner: the Rust port stops at a
deferred call (the production wxOnAssert of a failed wxCHECK or wxASSERT) that the C++ evaluation
passes before reaching the undefined operation its guard refuses. compare_controls.py then checks
that the oracle refuses every control exactly as recorded and Rust refuses (or defers) so too.

--check compares raw bytes, including LF endings enforced by .gitattributes.
"""
import argparse
import json
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.shape_line_chain.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/shape-line-chain-source-p001-controls.jsonl'
SEED = 'shape_line_chain.cpp p001'
INT_MIN = -2**31
INT_MAX = 2**31 - 1
I64_MAX = 2**63 - 1
I64_MIN = -2**63


def bits(value):
    return struct.pack('>d', value).hex()


def circle_points(r):
    """The integer points of the circle of radius r, in counter-clockwise order from +x."""
    pts = []
    for x in range(-r, r + 1):
        for y in range(-r, r + 1):
            if x * x + y * y == r * r:
                pts.append((x, y))

    def half(p):
        return 0 if (p[1] > 0 or (p[1] == 0 and p[0] > 0)) else 1

    # Insertion sort by the exact angle order (half plane, then the cross product).
    ordered = []
    for p in pts:
        i = 0
        while i < len(ordered):
            q = ordered[i]
            if half(p) < half(q) or (half(p) == half(q) and q[0] * p[1] - q[1] * p[0] < 0):
                break
            i += 1
        ordered.insert(i, p)
    return ordered


CIRCLES = {65: circle_points(65), 325: circle_points(325)}
ANGLES = [0.0, 90.0, -90.0, 180.0, 45.0, 30.5, -270.0, 360.0, 0.001, 123.456, -17.25, 1e9]
EXTREMES = [INT_MIN, INT_MIN + 1, -1, 0, 1, INT_MAX - 1, INT_MAX]


class Arc:
    """An arc through three integer points of a scaled, translated circle, with the polyline
    points between its start and end."""

    def __init__(self, rng, scale, origin, radius=None, cw=None, span=None):
        r = radius or rng.choice([65, 325])
        circle = CIRCLES[r]
        n = len(circle)
        count = span or rng.randint(3, min(8, n // 2))
        start = rng.randrange(n)
        idx = [(start + k) % n for k in range(count)]
        if cw if cw is not None else rng.random() < 0.4:
            idx.reverse()
        k = scale
        self.points = [[origin[0] + circle[i][0] * k, origin[1] + circle[i][1] * k] for i in idx]
        mid = self.points[len(self.points) // 2]
        self.spec = {'start': self.points[0], 'mid': mid, 'end': self.points[-1], 'width': 0}


def pt(rng, scale):
    return [rng.randint(-scale, scale), rng.randint(-scale, scale)]


def plain_chain(rng, n, scale, closed=None):
    spec = {'points': [pt(rng, scale) for _ in range(n)]}
    if closed if closed is not None else rng.random() < 0.5:
        spec['closed'] = True
    return spec


def arc_chain(rng, scale=1, pieces=None, closed=None, share=None, origin=None):
    """A well-formed chain of plain points and arcs; consecutive arcs may share a point."""
    points, shapes, arcs = [], [], []
    origin = origin or [rng.randint(-2000, 2000), rng.randint(-2000, 2000)]
    pieces = pieces or [rng.choice(['pt', 'arc', 'arc']) for _ in range(rng.randint(1, 4))]
    prev_arc = False
    for piece in pieces:
        if piece == 'pt' or len(arcs) >= 4:
            points.append([origin[0] + rng.randint(-900, 900) * scale,
                           origin[1] + rng.randint(-900, 900) * scale])
            shapes.append([-1, -1])
            prev_arc = False
            continue
        k = len(arcs)
        joined = prev_arc and (share if share is not None else rng.random() < 0.6)
        if joined:
            # Start the new arc at the previous arc's end: a shared point.
            end = points[-1]
            r = rng.choice([65, 325])
            circle = CIRCLES[r]
            j = rng.randrange(len(circle))
            centre = [end[0] - circle[j][0] * scale, end[1] - circle[j][1] * scale]
            count = rng.randint(3, 6)
            idx = [(j + m) % len(circle) for m in range(count)]
            if rng.random() < 0.4:
                idx = [(j - m) % len(circle) for m in range(count)]
            arc_pts = [[centre[0] + circle[i][0] * scale, centre[1] + circle[i][1] * scale]
                       for i in idx]
            spec = {'start': arc_pts[0], 'mid': arc_pts[len(arc_pts) // 2], 'end': arc_pts[-1],
                    'width': 0}
            shapes[-1] = [k - 1, k]
            for p in arc_pts[1:]:
                points.append(p)
                shapes.append([k, -1])
        else:
            a = Arc(rng, scale, [origin[0] + rng.randint(-900, 900) * scale,
                                 origin[1] + rng.randint(-900, 900) * scale])
            spec = a.spec
            for p in a.points:
                points.append(p)
                shapes.append([k, -1])
        arcs.append(spec)
        prev_arc = True
    chain = {'points': points, 'shapes': shapes, 'arcs': arcs}
    if closed if closed is not None else rng.random() < 0.4:
        chain['closed'] = True
    return chain


def malformed(rng, chain):
    """A copy of an arc chain with one inconsistency: short shapes, a shape index outside the
    arcs, a second index without a first, or a huge index."""
    c = json.loads(json.dumps(chain))
    kind = rng.randrange(6)
    if kind == 0 and c['shapes']:
        c['shapes'].pop(rng.randrange(len(c['shapes'])))
    elif kind == 1 and c['shapes']:
        c['shapes'][rng.randrange(len(c['shapes']))][0] = rng.choice([len(c['arcs']), 7, -5])
    elif kind == 2 and c['shapes']:
        c['shapes'][rng.randrange(len(c['shapes']))] = [-1, rng.choice([0, 1])]
    elif kind == 3 and c['shapes']:
        c['shapes'][rng.randrange(len(c['shapes']))][0] = rng.choice([I64_MAX, I64_MIN, I64_MAX - 1])
    elif kind == 4:
        c['shapes'].append([-1, -1])
    elif c['arcs']:
        c['arcs'].pop()
    return c


def extreme_chain(rng, n):
    return {'points': [[rng.choice(EXTREMES), rng.choice(EXTREMES)] for _ in range(n)],
            'closed': rng.random() < 0.5}


def any_chain(rng):
    """A chain of any family, weighted towards arcs."""
    k = rng.randrange(10)
    if k < 4:
        return arc_chain(rng, scale=rng.choice([1, 1, 3, 1000]))
    if k < 7:
        return plain_chain(rng, rng.randint(0, 7), rng.choice([10, 1000, 1 << 20, 1 << 29]))
    if k < 9:
        return malformed(rng, arc_chain(rng))
    return extreme_chain(rng, rng.randint(1, 5))


def index(rng, n, wide=2):
    if rng.random() < 0.08:
        return rng.choice([INT_MIN, INT_MAX, -n - 50, n + 50])
    return rng.randint(-n - wide, n + wide)


def arc_spec(rng, scale=None):
    s = scale or rng.choice([1, 1, 2, 50, 3000])
    return Arc(rng, s, pt(rng, 5000)).spec


def query_point(rng, chain):
    pts = chain['points']
    if pts and rng.random() < 0.35:
        p = rng.choice(pts)
        return [p[0] + rng.randint(-2, 2), p[1] + rng.randint(-2, 2)]
    if rng.random() < 0.05:
        return [rng.choice(EXTREMES), rng.choice(EXTREMES)]
    return pt(rng, rng.choice([100, 3000, 1 << 20]))


class Corpus:
    def __init__(self):
        self.requests = []
        self.names = set()

    def add(self, name, chains, calls):
        assert name not in self.names, name
        assert 1 <= len(chains) <= 4 and len(calls) <= 32, name
        self.names.add(name)
        self.requests.append({'unit': UNIT, 'case': name,
                              'input': {'chains': chains, 'calls': calls}})

    def raw(self, name, inp):
        assert name not in self.names, name
        self.names.add(name)
        self.requests.append({'unit': UNIT, 'case': name, 'input': inp})


def family(corpus, name, count, build):
    for k in range(count):
        rng = random.Random(f'{SEED}/{name}/{k}')
        chains, calls = build(rng, k)
        corpus.add(f'{name}-{k}', chains, calls)


def outs(rng, call):
    if rng.random() < 0.5:
        call['actual'] = rng.choice([-7, 0, 12345])
    if rng.random() < 0.5:
        call['location'] = [rng.randint(-5, 5), rng.randint(-5, 5)]
    return call


def gen(corpus):
    # Constructors -----------------------------------------------------------------------------
    def ctor_ints(rng, k):
        n = rng.randint(0, 9)
        vals = [rng.choice([rng.randint(-50, 50), rng.choice(EXTREMES)]) for _ in range(n)]
        if k % 4 == 0 and vals:
            vals += vals[-2:]  # duplicate the last point
        return [{'points': []}], [{'call': 'from_ints', 'a': 0, 'values': vals}]
    family(corpus, 'ctor-ints', 40, ctor_ints)

    def ctor_points(rng, k):
        n = rng.randint(0, 6)
        pts = [pt(rng, 50) for _ in range(n)]
        if pts and k % 3 == 0:
            pts.append(list(pts[0]))
        call = {'call': 'from_points', 'a': 0, 'points': pts}
        if k % 2:
            call['closed'] = True
        return [{'points': []}], [call, {'call': 'segment', 'a': 0, 'index': 0}]
    family(corpus, 'ctor-points', 30, ctor_points)

    def ctor_arc(rng, k):
        spec = arc_spec(rng, rng.choice([1, 1, 2, 40]))
        if k % 5 == 0:
            spec['width'] = rng.choice([10, 600])
        call = {'call': 'from_arc', 'a': 0, 'arc': spec}
        if k % 3 == 0:
            call['closed'] = True
        if k % 2:
            call['max_error'] = rng.choice([1, 100, 1000, 100000, INT_MAX])
        return [{'points': []}], [call]
    family(corpus, 'ctor-arc', 40, ctor_arc)

    def ctor_clipper(rng, k):
        n = rng.randint(0, 7)
        arcs = [arc_spec(rng, 1) for _ in range(rng.randint(0, 3))]
        z = [[rng.choice([-1, 0, 1, 2, 5, -3]), rng.choice([-1, -1, 0, 1, 3])]
             for _ in range(rng.randint(0, 4))]
        path = []
        for _ in range(n):
            p = pt(rng, 100)
            if path and rng.random() < 0.15:
                p = path[-1][:2]
            zz = rng.choice([-1, 0, 1, 2, 3, 9, 2**32])
            if rng.random() < 0.05:
                p = [rng.choice([2**33 + 5, -2**40]), p[1]]
            path.append([p[0], p[1], zz])
        call = {'call': 'from_clipper', 'a': 0, 'path': path}
        if z or k % 2:
            call['z_values'] = z
        if arcs or k % 3:
            call['arcs'] = arcs
        return [{'points': []}], [call, {'call': 'next_shape', 'a': 0, 'index': 0}]
    family(corpus, 'ctor-clipper', 80, ctor_clipper)

    def to_clipper(rng, k):
        c = any_chain(rng)
        call = {'call': 'convert_to_clipper2', 'a': 0, 'orientation': rng.random() < 0.5}
        if k % 2:
            call['z_values'] = [[-1, -1], [0, 1]][:rng.randint(0, 2)]
        if k % 3:
            call['arcs'] = [arc_spec(rng, 1) for _ in range(rng.randint(0, 2))]
        return [c], [call]
    family(corpus, 'to-clipper', 80, to_clipper)

    # Arc bookkeeping --------------------------------------------------------------------------
    def bookkeeping(rng, k):
        c = arc_chain(rng) if k % 4 else any_chain(rng)
        if c['points'] and k % 3 == 0:
            # Rotate the indices so an arc wraps around the start.
            r = rng.randrange(len(c['points']))
            c['points'] = c['points'][r:] + c['points'][:r]
            if len(c.get('shapes', [])) == len(c['points']):
                c['shapes'] = c['shapes'][r:] + c['shapes'][:r]
        name = ['fix_indices_rotation', 'merge_first_last_point', 'set_closed'][k % 3]
        call = {'call': name, 'a': 0}
        if name == 'set_closed':
            call['closed'] = rng.random() < 0.6
        return [c], [call]
    family(corpus, 'bookkeeping', 150, bookkeeping)

    def closing(rng, k):
        # A chain whose last point repeats the first, opened or closed.
        c = arc_chain(rng, closed=False)
        c['points'].append(list(c['points'][0]))
        c['shapes'].append(list(c['shapes'][0]) if k % 2 else [-1, -1])
        return [c], [{'call': 'set_closed', 'a': 0, 'closed': True},
                     {'call': 'set_closed', 'a': 0, 'closed': False}]
    family(corpus, 'closing', 40, closing)

    def convert(rng, k):
        c = any_chain(rng)
        n = len(c.get('arcs', []))
        if k % 5 == 0:
            return [c], [{'call': 'clear_arcs', 'a': 0}]
        return [c], [{'call': 'convert_arc', 'a': 0,
                      'index': rng.choice([rng.randint(-n - 2, n + 1), I64_MIN, I64_MAX])}]
    family(corpus, 'convert-arc', 100, convert)

    def amend(rng, k):
        c = arc_chain(rng) if k % 3 else any_chain(rng)
        n = len(c.get('arcs', []))
        return [c], [{'call': 'amend_arc', 'a': 0,
                      'index': rng.choice([0, max(0, n - 1), n, 2**64 - 1]),
                      'start': query_point(rng, c), 'end': query_point(rng, c)}]
    family(corpus, 'amend-arc', 60, amend)

    def split_arc(rng, k):
        c = arc_chain(rng) if k % 4 else any_chain(rng)
        n = len(c['points'])
        call = {'call': 'split_arc', 'a': 0, 'index': index(rng, n)}
        if k % 2:
            call['coincident'] = rng.random() < 0.5
        return [c], [call]
    family(corpus, 'split-arc', 150, split_arc)

    # Collide, distance ------------------------------------------------------------------------
    def collide(rng, k):
        c = any_chain(rng)
        if k % 7 == 0 and c.get('arcs'):
            c['arcs'][0]['width'] = 30
        name = ['collide_point', 'collide_seg', 'base_collide_point', 'base_collide_seg'][k % 4]
        call = {'call': name, 'a': 0,
                'clearance': rng.choice([0, 1, 5, 100, 5000, INT_MAX, INT_MIN, -3])}
        if name.endswith('point'):
            call['point'] = query_point(rng, c)
        else:
            call['seg'] = [query_point(rng, c), query_point(rng, c)]
        return [c], [outs(rng, call)]
    family(corpus, 'collide', 320, collide)

    def tri(rng, k):
        verts = [pt(rng, rng.choice([10, 1000, 1 << 29])) for _ in range(3)]
        if k % 11 == 0:
            verts[0] = [rng.choice(EXTREMES), rng.choice(EXTREMES)]
        name = ['tri_collide_point', 'tri_collide_seg', 'tri_squared_distance'][k % 3]
        call = {'call': name, 'vertices': verts}
        if name == 'tri_collide_seg':
            call['seg'] = [pt(rng, 1000), pt(rng, 1000)]
        else:
            call['point'] = pt(rng, rng.choice([10, 1000]))
        if name == 'tri_squared_distance':
            if k % 2:
                call['outline_only'] = True
        else:
            call['clearance'] = rng.choice([0, 3, 100, INT_MAX])
            outs(rng, call)
        return [{'points': []}], [call]
    family(corpus, 'tri', 90, tri)

    def sqdist(rng, k):
        c = any_chain(rng)
        call = {'call': 'squared_distance', 'a': 0, 'point': query_point(rng, c)}
        if k % 2:
            call['outline_only'] = True
        return [c], [call]
    family(corpus, 'squared-distance', 80, sqdist)

    def point_inside(rng, k):
        c = any_chain(rng)
        calls = []
        call = {'call': 'point_inside', 'a': 0, 'point': query_point(rng, c)}
        if k % 2:
            call['accuracy'] = rng.choice([0, 1, 2, 10, INT_MAX])
        if k % 3 == 0:
            calls.append({'call': 'generate_bbox_cache', 'a': 0})
            call['use_bbox_cache'] = True
        elif k % 3 == 1:
            call['use_bbox_cache'] = rng.random() < 0.5
        calls.append(call)
        return [c], calls
    family(corpus, 'point-inside', 90, point_inside)

    # Transforms -------------------------------------------------------------------------------
    def transform(rng, k):
        c = any_chain(rng)
        kind = k % 5
        if kind == 0:
            call = {'call': 'rotate', 'a': 0, 'angle': bits(rng.choice(ANGLES))}
            if rng.random() < 0.6:
                call['center'] = query_point(rng, c)
        elif kind == 1:
            call = {'call': 'mirror', 'a': 0, 'ref': query_point(rng, c),
                    'direction': rng.choice(['left_right', 'top_bottom'])}
        elif kind == 2:
            call = {'call': 'mirror_seg', 'a': 0, 'seg': [query_point(rng, c), query_point(rng, c)]}
        elif kind == 3:
            call = {'call': 'reverse', 'a': 0}
        else:
            call = {'call': 'length', 'a': 0}
        return [c], [call]
    family(corpus, 'transform', 250, transform)

    # Closest ----------------------------------------------------------------------------------
    def closest(rng, k):
        a = plain_chain(rng, rng.randint(0, 6), rng.choice([100, 1 << 20]))
        if k % 6 == 0:
            a = extreme_chain(rng, 3)
        if k % 9 == 0:
            a = plain_chain(rng, rng.randint(21, 64), 1000)
        b = plain_chain(rng, rng.randint(0, 6), rng.choice([100, 1 << 20]))
        name = ['closest_segments_fast', 'closest_points'][k % 2]
        return [a, b], [{'call': name, 'a': 0, 'b': 1, 'pt0': [1, 2], 'pt1': [3, 4]}]
    family(corpus, 'closest', 90, closest)

    def closest_static(rng, k):
        my = [pt(rng, 1000) for _ in range(rng.randint(0, 5))]
        other = [pt(rng, 1000) for _ in range(rng.randint(0, 5))]
        if k % 7 == 0 and my:
            my[0] = [INT_MIN, INT_MAX]
            if other:
                other[0] = [INT_MAX, INT_MIN]
        if k % 2:
            return [{'points': []}], [{'call': 'closest_segments_static', 'my_prev': pt(rng, 1000),
                                       'my': my, 'other_prev': pt(rng, 1000), 'other': other,
                                       'pt0': [0, 0], 'pt1': [0, 0], 'dist': -1}]
        return [{'points': []}], [{'call': 'closest_points_static', 'my': my, 'other': other,
                                   'pt0': [9, 9], 'pt1': [9, 9], 'dist': 77}]
    family(corpus, 'closest-static', 60, closest_static)

    # Editing ----------------------------------------------------------------------------------
    def remove(rng, k):
        c = arc_chain(rng) if k % 3 else any_chain(rng)
        n = len(c['points'])
        s = index(rng, n)
        e = s if k % 4 == 0 else index(rng, n)
        return [c], [{'call': 'remove', 'a': 0, 'start': s, 'end': e}]
    family(corpus, 'remove', 300, remove)

    def remove_shape(rng, k):
        c = arc_chain(rng) if k % 3 else any_chain(rng)
        return [c], [{'call': 'remove_shape', 'a': 0, 'index': index(rng, len(c['points']))}]
    family(corpus, 'remove-shape', 120, remove_shape)

    def set_point(rng, k):
        c = arc_chain(rng) if k % 3 else any_chain(rng)
        return [c], [{'call': 'set_point', 'a': 0, 'index': index(rng, len(c['points'])),
                      'point': query_point(rng, c)}]
    family(corpus, 'set-point', 80, set_point)

    def replace(rng, k):
        c = arc_chain(rng) if k % 3 else any_chain(rng)
        n = len(c['points'])
        s, e = index(rng, n), index(rng, n)
        if k % 2:
            return [c], [{'call': 'replace_point', 'a': 0, 'start': s, 'end': e,
                          'point': query_point(rng, c)}]
        line = arc_chain(rng, closed=False) if k % 4 == 0 else plain_chain(rng, rng.randint(0, 4), 1000, False)
        if c['points'] and line['points'] and rng.random() < 0.5:
            line['points'][0] = list(c['points'][max(0, min(s, n - 1))])
        b = 0 if k % 10 == 0 else 1
        return [c, line], [{'call': 'replace_chain', 'a': 0, 'start': s, 'end': e, 'b': b}]
    family(corpus, 'replace', 200, replace)

    def split(rng, k):
        c = arc_chain(rng) if k % 3 else any_chain(rng)
        pts = c['points']
        if pts and k % 2:
            # A point on (or next to) a segment, between two vertices.
            i = rng.randrange(len(pts))
            j = (i + 1) % len(pts)
            p = [(pts[i][0] + pts[j][0]) // 2, (pts[i][1] + pts[j][1]) // 2]
        else:
            p = query_point(rng, c)
        call = {'call': 'split', 'a': 0, 'point': p}
        if k % 3 == 0:
            call['exact'] = True
        return [c], [call]
    family(corpus, 'split', 150, split)

    def find(rng, k):
        c = any_chain(rng)
        name = ['find', 'find_segment'][k % 2]
        call = {'call': name, 'a': 0, 'point': query_point(rng, c)}
        if k % 3:
            call['threshold'] = rng.choice([0, 1, 5, 1000, INT_MAX, -1])
        return [c], [call]
    family(corpus, 'find', 120, find)

    def shapes(rng, k):
        c = arc_chain(rng) if k % 3 else any_chain(rng)
        n = len(c['points'])
        kind = k % 3
        if kind == 0:
            return [c], [{'call': 'shape_count', 'a': 0}]
        if kind == 1:
            return [c], [{'call': 'next_shape', 'a': 0, 'index': index(rng, n)}]
        return [c], [{'call': 'segment', 'a': 0, 'index': index(rng, n)}]
    family(corpus, 'shapes', 210, shapes)

    def slice_(rng, k):
        c = arc_chain(rng) if k % 4 else any_chain(rng)
        n = len(c['points'])
        s = index(rng, n, 1)
        e = index(rng, n, 1)
        call = {'call': 'slice', 'a': 0, 'start': min(s, e) if k % 3 else s, 'end': max(s, e) if k % 3 else e}
        if k % 5 == 0:
            call['max_error'] = rng.choice([1, 1000, 1 << 20])
        return [c], [call]
    family(corpus, 'slice', 250, slice_)

    def append(rng, k):
        a = arc_chain(rng) if k % 3 else any_chain(rng)
        kind = k % 3
        if kind == 0:
            b = arc_chain(rng, closed=False) if k % 2 else plain_chain(rng, rng.randint(0, 4), 1000, False)
            if a['points'] and b['points'] and rng.random() < 0.5:
                b['points'][0] = list(a['points'][-1])
            return [a, b], [{'call': 'append_chain', 'a': 0, 'b': 1 if k % 12 else 0}]
        call = {'call': 'append_arc', 'a': 0, 'arc': arc_spec(rng, rng.choice([1, 1, 2, 60]))}
        if a['points'] and rng.random() < 0.5:
            call['arc']['start'] = list(a['points'][-1])
        if k % 2:
            call['max_error'] = rng.choice([1, 1000, 1 << 20])
        return [a], [call]
    family(corpus, 'append', 150, append)

    def insert(rng, k):
        c = arc_chain(rng) if k % 3 else any_chain(rng)
        n = len(c['points'])
        vertex = rng.choice([0, 0, 1, max(0, n - 1), n, n + 1, 2**64 - 1, rng.randint(0, n)])
        if k % 2:
            return [c], [{'call': 'insert_point', 'a': 0, 'vertex': vertex, 'point': query_point(rng, c)}]
        call = {'call': 'insert_arc', 'a': 0, 'vertex': vertex, 'arc': arc_spec(rng, rng.choice([1, 2, 60]))}
        if k % 4 == 0:
            call['max_error'] = rng.choice([1, 1 << 20])
        return [c], [call]
    family(corpus, 'insert', 150, insert)

    # Intersections, path length ---------------------------------------------------------------
    def intersect(rng, k):
        a = any_chain(rng)
        kind = k % 3
        if kind == 0:
            call = {'call': 'intersect_seg', 'a': 0, 'seg': [query_point(rng, a), query_point(rng, a)]}
            if k % 2:
                call['ip'] = [{'p': pt(rng, 3000), 'index_our': 3, 'index_their': -1,
                               'is_corner_our': False, 'is_corner_their': True, 'valid': True}
                              for _ in range(rng.randint(1, 3))]
            return [a], [call]
        if kind == 1:
            return [a], [{'call': 'intersects_seg', 'a': 0, 'seg': [query_point(rng, a), query_point(rng, a)]}]
        b = any_chain(rng) if k % 4 else json.loads(json.dumps(a))
        call = {'call': 'intersect_chain', 'a': 0, 'b': 1}
        if k % 2:
            call['exclude'] = True
        if k % 5 == 0:
            call['bbox'] = {'pos': pt(rng, 3000), 'size': [rng.randint(0, 6000), rng.randint(0, 6000)]}
        if k % 7 == 0:
            call['bbox'] = {'pos': [INT_MAX - 5, 0], 'size': [100, 10]}
        if k % 11 == 0:
            call['ip'] = [{'p': [1, 1], 'index_our': 0, 'index_their': 0, 'is_corner_our': True,
                           'is_corner_their': False, 'valid': False}]
        return [a, b], [call]
    family(corpus, 'intersect', 240, intersect)

    def path_length(rng, k):
        c = any_chain(rng)
        call = {'call': 'path_length', 'a': 0, 'point': query_point(rng, c)}
        if k % 2:
            call['index'] = index(rng, len(c['points']))
        return [c], [call]
    family(corpus, 'path-length', 80, path_length)

    # Scripts: several bodies in sequence on the same chains -----------------------------------
    SCRIPT_CALLS = ['remove', 'split', 'insert_point', 'set_point', 'remove_shape', 'reverse',
                    'slice', 'segment', 'next_shape', 'shape_count', 'length', 'find',
                    'squared_distance', 'set_closed', 'append_chain', 'clear_arcs', 'convert_arc',
                    'point_inside', 'intersect_chain']

    def script(rng, k):
        chains = [arc_chain(rng), arc_chain(rng) if rng.random() < 0.5 else plain_chain(rng, 4, 3000)]
        calls = []
        for _ in range(rng.randint(2, 6)):
            name = rng.choice(SCRIPT_CALLS)
            a = rng.randrange(2)
            n = len(chains[a]['points']) + 2
            if name == 'remove':
                calls.append({'call': name, 'a': a, 'start': rng.randint(-n, n), 'end': rng.randint(-n, n)})
            elif name in ('split', 'squared_distance', 'point_inside', 'find'):
                calls.append({'call': name, 'a': a, 'point': query_point(rng, chains[a])})
            elif name == 'insert_point':
                calls.append({'call': name, 'a': a, 'vertex': rng.randint(0, 3), 'point': pt(rng, 3000)})
            elif name == 'set_point':
                calls.append({'call': name, 'a': a, 'index': rng.randint(-n, n), 'point': pt(rng, 3000)})
            elif name in ('remove_shape', 'segment', 'next_shape'):
                calls.append({'call': name, 'a': a, 'index': rng.randint(-n, n)})
            elif name == 'slice':
                s = rng.randint(0, 3)
                calls.append({'call': name, 'a': a, 'start': s, 'end': s + rng.randint(0, 3)})
            elif name == 'set_closed':
                calls.append({'call': name, 'a': a, 'closed': rng.random() < 0.5})
            elif name in ('append_chain', 'intersect_chain'):
                calls.append({'call': name, 'a': a, 'b': 1 - a})
            elif name == 'convert_arc':
                calls.append({'call': name, 'a': a, 'index': rng.randint(-2, 2)})
            else:
                calls.append({'call': name, 'a': a})
        return chains, calls
    family(corpus, 'script', 250, script)

    corpus.add('arc-polygonization-max-error', [{'points': []}],
               [{'call': 'arc_polygonization_max_error'}])

    # Hand programs: edges named by what they reach -------------------------------------------
    sq = {'points': [[0, 0], [100, 0], [100, 100], [0, 100]], 'closed': True}
    corpus.add('edge-collide-inside', [sq], [{'call': 'collide_point', 'a': 0, 'point': [50, 50],
                                               'clearance': 0, 'actual': 9, 'location': [1, 1]}])
    corpus.add('edge-collide-seg-inside', [sq], [{'call': 'collide_seg', 'a': 0, 'seg': [[50, 50], [500, 500]],
                                                   'clearance': 0, 'actual': 9}])
    corpus.add('edge-insert-arc-vertex-0', [arc_chain(random.Random(f'{SEED}/edge'), closed=False)],
               [{'call': 'insert_arc', 'a': 0, 'vertex': 0,
                 'arc': {'start': [0, 0], 'mid': [10, 10], 'end': [20, 0], 'width': 0}}])
    corpus.add('edge-empty-everything', [{'points': []}],
               [{'call': c, 'a': 0} for c in ('reverse', 'clear_arcs', 'length', 'shape_count',
                                               'fix_indices_rotation', 'merge_first_last_point')])
    corpus.add('edge-from-ints-odd', [{'points': []}], [{'call': 'from_ints', 'a': 0, 'values': [1, 2, 3]}])
    corpus.add('edge-clipper-throws', [{'points': []}],
               [{'call': 'from_clipper', 'a': 0, 'path': [[0, 0, 0], [5, 5, 0]], 'z_values': [[3, -1]]}])
    corpus.add('edge-intersect-chain-bbox-outside', [sq, sq],
               [{'call': 'intersect_chain', 'a': 0, 'b': 1, 'bbox': {'pos': [INT_MAX, 0], 'size': [1, 1]}}])
    corpus.add('edge-append-self', [sq], [{'call': 'append_chain', 'a': 0, 'b': 0}])
    corpus.add('edge-rotate-bits', [sq], [{'call': 'rotate', 'a': 0, 'angle': 'not-bits'}])
    corpus.add('edge-mirror-direction', [sq], [{'call': 'mirror', 'a': 0, 'ref': [0, 0], 'direction': 'up'}])
    corpus.raw('malformed-no-calls', {'chains': [sq]})
    corpus.raw('malformed-no-chains', {'chains': [], 'calls': []})
    corpus.add('malformed-unknown-call', [sq], [{'call': 'nope', 'a': 0}])
    corpus.add('malformed-slot', [sq], [{'call': 'length', 'a': 4}])
    corpus.add('malformed-extra-key', [sq], [{'call': 'length', 'a': 0, 'x': 1}])
    corpus.add('malformed-path-point', [sq], [{'call': 'from_clipper', 'a': 0, 'path': [[1, 2]]}])
    corpus.add('malformed-shape-pair', [{'points': [[0, 0]], 'shapes': [[0]]}], [])
    corpus.add('malformed-arc-keys', [{'points': [], 'arcs': [{'start': [0, 0]}]}], [])
    corpus.add('malformed-tri', [{'points': []}], [{'call': 'tri_collide_point', 'vertices': [[0, 0]],
                                                     'point': [0, 0], 'clearance': 0}])
    corpus.add('malformed-ip', [sq], [{'call': 'intersect_seg', 'a': 0, 'seg': [[0, 0], [1, 1]],
                                       'ip': [{'p': [0, 0]}]}])
    corpus.add('malformed-index', [sq], [{'call': 'insert_point', 'a': 0, 'vertex': -1, 'point': [0, 0]}])


def gen_comparator_review(corpus):
    def incoming(points):
        return [{'p': list(p), 'index_our': k, 'index_their': -1,
                 'is_corner_our': False, 'is_corner_their': False, 'valid': True}
                for k, p in enumerate(points)]

    def add(name, points, ip, seg=None):
        corpus.add('sort-review-' + name, [{'points': points}], [
            {'call': 'intersect_seg', 'a': 0, 'seg': seg or [[0, 0], [2, 0]],
             'ip': incoming(ip)},
            {'call': 'length', 'a': 0}, {'call': 'arc_polygonization_max_error'}])

    add('rounded-tie-empty', [], [(1, 1), (1, 0)])
    add('rounded-tie-new-intersections', [[1, 1], [1, -1], [1, 0]], [(1, 1)])
    add('capped-tie-empty', [], [(INT_MAX, INT_MAX), (INT_MAX, 0)])
    add('capped-tie-reversed', [], [(INT_MAX, 0), (INT_MAX, INT_MAX)])
    add('mixed-rounded-ties', [], [(1, 1), (1, 0), (2, 1), (2, 0), (0, 0)])
    add('introsort-ties', [[k, (-1 if k % 2 else 1)] for k in range(8)],
        [(INT_MAX, INT_MAX - k) for k in range(16)], [[0, 0], [10, 0]])
    add('overflow-x', [], [(-1, 0), (0, 0)], [[INT_MAX, 0], [0, 0]])
    add('overflow-y', [], [(0, -1), (0, 0)], [[0, INT_MAX], [0, 0]])
    add('singleton-no-comparison', [], [(-1, 0)], [[INT_MAX, 0], [0, 0]])
    add('empty-no-comparison', [], [], [[INT_MAX, INT_MAX], [0, 0]])


def lines(rows, compact=False):
    if compact:
        return [json.dumps(r, sort_keys=True, separators=(',', ':')) for r in rows]
    return [json.dumps(r, sort_keys=True) for r in rows]


def build():
    corpus = Corpus()
    gen(corpus)
    gen_comparator_review(corpus)
    return corpus.requests


def split(requests, labels):
    cases, controls = [], []
    names = {r['case'] for r in requests}
    missing = sorted(set(labels) - names)
    assert not missing, f'labelled controls not generated: {missing[:5]}'
    for r in requests:
        if r['case'] in labels:
            error, rust = labels[r['case']]
            row = {'error': error, 'request': r}
            if rust:
                row['rust_unported'] = rust
            controls.append(row)
        else:
            cases.append(r)
    return cases, controls


def read_labels():
    if not CONTROLS.exists():
        return {}
    rows = [json.loads(s) for s in CONTROLS.read_text(encoding='utf-8').splitlines()]
    return {row['request']['case']: (row['error'], row.get('rust_unported')) for row in rows}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--all', action='store_true', help='print every request, in order')
    parser.add_argument('--classify', type=Path, help='oracle replies to every request, in order')
    parser.add_argument('--rust', type=Path, help='Rust replies to every request, in order')
    args = parser.parse_args()
    requests = build()
    if args.all:
        for line in lines(requests):
            print(line)
        return
    if args.classify:
        replies = [json.loads(s) for s in args.classify.read_text(encoding='utf-8').splitlines()]
        assert len(replies) == len(requests), (len(replies), len(requests))
        rust = [None] * len(requests)
        if args.rust:
            rust = [json.loads(s) for s in args.rust.read_text(encoding='utf-8').splitlines()]
            assert len(rust) == len(requests), (len(rust), len(requests))
        labels = {}
        for request, reply, rust_reply in zip(requests, replies, rust):
            assert reply.get('case') == request['case'], (reply, request['case'])
            error = reply.get('error')
            if error is not None:
                assert error['kind'] in ('invalid_input', 'invalid_request'), reply
                owner = None
                rust_error = (rust_reply or {}).get('error') or {}
                if rust_error.get('kind') == 'unported':
                    owner = {'unit': rust_error['unit'], 'upstream': rust_error['upstream']}
                labels[request['case']] = (error, owner)
    else:
        labels = read_labels()
    cases, controls = split(requests, labels)
    out = {CASES: lines(cases), CONTROLS: lines(controls, compact=True)}
    if args.check:
        for path, expected in out.items():
            actual = path.read_bytes() if path.exists() else None
            expected_bytes = ''.join(line + '\n' for line in expected).encode('utf-8')
            if actual != expected_bytes:
                raise SystemExit(f'{path.relative_to(ROOT)} differs from the generator output')
    else:
        for path, expected in out.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            with path.open('w', encoding='utf-8', newline='\n') as f:
                f.write(''.join(line + '\n' for line in expected))
    print(f'{len(cases)} public cases, {len(controls)} controls')


if __name__ == '__main__':
    main()
