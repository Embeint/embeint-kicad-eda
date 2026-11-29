#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the line.cpp source unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/line-source-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined pinned evaluation or a malformed input). No result is written anywhere.

The split replays only exact integer arithmetic with Python integers: the int differences and
int64_t norm, dot product and sums of LINE::NearestPoint; the int64_t products, differences and
sums of SEG::intersects (aLines true), SEG::SquaredDistance (reached through SEG::Contains) and
SEG::LineDistance; util.cpp's __int128 rescale with C++ truncating division and the modular
int64_t result. No floating point value is evaluated, so the output is identical on every host.
A request is a control exactly when one of those operations leaves its C++ type's range.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.line.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/line-source-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
I64_MIN, I64_MAX = -2**63, 2**63 - 1
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined line operation'}
SEED = 20261129


class Undefined(Exception):
    """The pinned evaluation reaches signed overflow."""


def I(v):
    if not INT_MIN <= v <= INT_MAX:
        raise Undefined
    return v


def L(v):
    if not I64_MIN <= v <= I64_MAX:
        raise Undefined
    return v


def tdiv(a, b):
    """C++ integer division: truncation toward zero."""
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q


def wrap64(v):
    return (v + 2**63) % 2**64 - 2**63


def rescale(n, v, d):
    """util.cpp rescale<int64_t>, the __int128 branch; the int128 to int64_t return is modular."""
    num = n * v
    if (num < 0) ^ (d < 0):
        return wrap64(tdiv(num - tdiv(d, 2), d))
    return wrap64(tdiv(num + tdiv(d, 2), d))


def cross(a, b):
    return L(L(a[0] * b[1]) - L(a[1] * b[0]))


def dot(a, b):
    return L(L(a[0] * b[0]) + L(a[1] * b[1]))


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1])


def kiround_half(v):
    """KiROUND( v / 2.0 ) of an int sum: llround, half away from zero (always in int range)."""
    q, r = divmod(abs(v), 2)
    q += r
    return q if v >= 0 else -q


def intersect_lines(this, seg):
    """SEG::Intersect( aSeg, false, true ) of `this`: the point or None; raises Undefined."""
    (a, b), (sa, sb) = this, seg
    dir1, dir2, offset = sub(b, a), sub(sb, sa), sub(sa, a)
    det = cross(dir2, dir1)
    if det == 0:
        if cross(dir1, offset) != 0:
            return None
        if sa == sb:
            return sa
        if a == b:
            return a
        return (kiround_half(I(a[0] + sa[0])), kiround_half(I(a[1] + sa[1])))
    cross(dir2, offset)
    param1 = cross(dir1, offset)
    x = L(sa[0] + rescale(param1, dir2[0], det))
    y = L(sa[1] + rescale(param1, dir2[1], det))
    if not (INT_MIN <= x <= INT_MAX and INT_MIN <= y <= INT_MAX):
        return None
    return (x, y)


def guard_squared_distance(seg, p):
    a, b = seg
    ab, ap = sub(b, a), sub(p, a)
    e = dot(ap, ab)
    if e <= 0:
        return
    f = ab[0] * ab[0] + ab[1] * ab[1]   # VECTOR2L::SquaredEuclideanNorm saturates; no UB
    if e >= f:
        bp = sub(p, b)
        dot(bp, bp)


def guard_line_distance(seg, p):
    (a, b) = seg
    pp = a[1] - b[1]
    q = b[0] - a[0]
    r = L(L(-pp * a[0]) - L(q * a[1]))
    L(L(pp * pp) + L(q * q))
    L(L(L(pp * p[0]) + L(q * p[1])) + r)


def guard_nearest_point(seg, p):
    a, b = seg
    d = (I(b[0] - a[0]), I(b[1] - a[1]))
    l2 = L(d[0] * d[0] + d[1] * d[1])
    if l2 == 0:
        return
    pa = (I(p[0] - a[0]), I(p[1] - a[1]))
    t = dot(d, pa)
    L(a[0] + rescale(t, d[0], l2))
    L(a[1] + rescale(t, d[1], l2))


def classify(inp):
    """True when the pinned evaluation is defined."""
    try:
        op = inp['op']
        line = tuple(map(tuple, inp['line']))
        if op == 'intersect_seg':
            seg = tuple(map(tuple, inp['seg']))
            ip = intersect_lines(seg, line)
            if ip is not None:
                guard_squared_distance(seg, ip)
        elif op == 'intersect_line':
            intersect_lines(tuple(map(tuple, inp['other'])), line)
        elif op == 'distance':
            guard_line_distance(line, tuple(inp['point']))
        else:
            guard_nearest_point(line, tuple(inp['point']))
        return True
    except Undefined:
        return False


def coord(rng, scale):
    if scale == 'full':
        return rng.randint(INT_MIN, INT_MAX)
    return rng.randint(-scale, scale)


def point(rng, scale):
    return [coord(rng, scale), coord(rng, scale)]


EXTREMES = [INT_MIN, INT_MIN + 1, -2**30, -1, 0, 1, 2**30, INT_MAX - 1, INT_MAX]


def hand_lines():
    """Axis, diagonal, degenerate and extreme segments a LINE is built from."""
    lines = [
        [[0, 0], [10, 0]], [[0, 0], [0, 10]], [[0, 0], [10, 10]], [[0, 0], [10, -10]],
        [[5, 5], [5, 5]], [[0, 0], [0, 0]], [[-7, 3], [11, 4]], [[100, 0], [0, 1]],
        [[0, 0], [3, 1]], [[INT_MIN, 0], [INT_MAX, 0]], [[0, INT_MIN], [0, INT_MAX]],
        [[INT_MIN, INT_MIN], [INT_MAX, INT_MAX]], [[INT_MAX, INT_MIN], [INT_MIN, INT_MAX]],
        [[-1, 0], [INT_MAX, 0]], [[0, 0], [INT_MAX, 0]], [[INT_MAX - 5, INT_MIN + 12],
                                                         [INT_MAX, INT_MIN + 24]],
        [[0, INT_MAX], [1, 0]], [[0, 0], [1, -1]], [[0, 0], [2, 1]], [[1, 1], [-1, -1]],
    ]
    return lines


def build():
    rng = random.Random(SEED)
    requests = []

    def add(name, inp):
        requests.append((name, inp))

    lines = hand_lines()
    points = [[0, 0], [9, 1], [9, 2], [25, 7], [-3, -7], [5, 9], [INT_MAX, INT_MAX],
              [INT_MIN, INT_MIN], [INT_MIN, 0], [0, -1], [INT_MAX, INT_MIN], [1, 1], [-1, 1]]
    for i, line in enumerate(lines):
        for j, p in enumerate(points):
            add(f'nearest_point-hand-{i}-{j}', {'op': 'nearest_point', 'line': line, 'point': p})
            add(f'distance-hand-{i}-{j}', {'op': 'distance', 'line': line, 'point': p})
        for j, other in enumerate(lines):
            add(f'intersect_seg-hand-{i}-{j}', {'op': 'intersect_seg', 'line': line, 'seg': other})
            add(f'intersect_line-hand-{i}-{j}',
                {'op': 'intersect_line', 'line': line, 'other': other})

    # SEG::Contains' threshold 3 around a line crossing: the crossing lands 1 or 2 units off a
    # short segment's end (squared distances 1..8).
    for k, (dx, dy) in enumerate([(1, 0), (1, 1), (2, 0), (1, 2), (2, 1), (2, 2), (0, 1), (3, 0)]):
        add(f'intersect_seg-threshold-{k}',
            {'op': 'intersect_seg', 'line': [[0, -50], [0, 50]],
             'seg': [[-20 - dx, dy], [-dx, dy]]})
        add(f'intersect_seg-threshold-mirror-{k}',
            {'op': 'intersect_seg', 'line': [[0, -50], [0, 50]],
             'seg': [[dx, -dy], [20 + dx, -dy]]})

    # rescale ties: t * d.x / l^2 lands on exactly half a unit.
    for k, (line, p) in enumerate([([[0, 0], [2, 2]], [1, 0]), ([[0, 0], [2, 2]], [-1, 0]),
                                    ([[0, 0], [4, 2]], [1, 0]), ([[0, 0], [-2, 2]], [1, 0]),
                                    ([[3, 3], [5, 5]], [4, 3]), ([[0, 0], [2, -2]], [0, 1])]):
        add(f'nearest_point-tie-{k}', {'op': 'nearest_point', 'line': line, 'point': p})
        add(f'distance-tie-{k}', {'op': 'distance', 'line': line, 'point': p})

    # Collinear and parallel lines, and the degenerate starts of the midpoint branch.
    for k in range(60):
        a = point(rng, 1000)
        d = [rng.randint(-50, 50), rng.randint(-50, 50)]
        s, u = rng.randint(-5, 5), rng.randint(-5, 5)
        b = [a[0] + d[0], a[1] + d[1]]
        c = [a[0] + s * d[0], a[1] + s * d[1]]
        e = [c[0] + u * d[0], c[1] + u * d[1]]
        shift = [c[0] + rng.choice([0, 1, -1]), c[1] + rng.choice([0, 1])]
        add(f'intersect_line-collinear-{k}', {'op': 'intersect_line', 'line': [a, b],
                                              'other': [c, e]})
        add(f'intersect_seg-collinear-{k}', {'op': 'intersect_seg', 'line': [a, b],
                                             'seg': [c, e]})
        add(f'intersect_line-parallel-{k}', {'op': 'intersect_line', 'line': [a, b],
                                             'other': [shift, [shift[0] + d[0],
                                                               shift[1] + d[1]]]})

    # Nearly parallel lines whose crossing is far away: beyond the int range (no intersection),
    # or with an int64_t sum that overflows (undefined).
    for k in range(120):
        scale = rng.choice([2**20, 2**28, 'full'])
        a = point(rng, scale)
        d = [rng.randint(1, 2**16), rng.randint(-2**16, 2**16)]
        b = [a[0] + d[0], a[1] + d[1]]
        if not (INT_MIN <= b[0] <= INT_MAX and INT_MIN <= b[1] <= INT_MAX):
            continue
        c = [a[0] + rng.randint(-1000, 1000), a[1] + rng.randint(-1000, 1000)]
        e = [c[0] + d[0] + rng.choice([-1, 1]), c[1] + d[1]]
        if not all(INT_MIN <= v <= INT_MAX for v in c + e):
            continue
        add(f'intersect_line-far-{k}', {'op': 'intersect_line', 'line': [a, b], 'other': [c, e]})
        add(f'intersect_seg-far-{k}', {'op': 'intersect_seg', 'line': [a, b], 'seg': [c, e]})

    # Random families at several magnitudes, the full int range included.
    for scale in (100, 10**6, 2**28, 'full'):
        tag = 'full' if scale == 'full' else str(scale)
        for k in range(150):
            line = [point(rng, scale), point(rng, scale)]
            add(f'nearest_point-{tag}-{k}', {'op': 'nearest_point', 'line': line,
                                             'point': point(rng, scale)})
            add(f'distance-{tag}-{k}', {'op': 'distance', 'line': line,
                                        'point': point(rng, scale)})
            add(f'intersect_seg-{tag}-{k}', {'op': 'intersect_seg', 'line': line,
                                             'seg': [point(rng, scale), point(rng, scale)]})
            add(f'intersect_line-{tag}-{k}', {'op': 'intersect_line', 'line': line,
                                              'other': [point(rng, scale), point(rng, scale)]})

    # Extreme coordinates only.
    for k in range(200):
        line = [[rng.choice(EXTREMES), rng.choice(EXTREMES)] for _ in range(2)]
        p = [rng.choice(EXTREMES), rng.choice(EXTREMES)]
        other = [[rng.choice(EXTREMES), rng.choice(EXTREMES)] for _ in range(2)]
        op = ('nearest_point', 'distance', 'intersect_seg', 'intersect_line')[k % 4]
        inp = {'op': op, 'line': line}
        if op in ('nearest_point', 'distance'):
            inp['point'] = p
        else:
            inp['seg' if op == 'intersect_seg' else 'other'] = other
        add(f'{op}-extreme-{k}', inp)

    cases, controls = [], []
    for name, inp in requests:
        request = {'unit': UNIT, 'case': name, 'input': inp}
        if classify(inp):
            cases.append(request)
        else:
            controls.append({'request': request, 'error': UNDEFINED})

    def malformed(name, inp, message):
        controls.append({'request': {'unit': UNIT, 'case': f'malformed-{name}', 'input': inp},
                         'error': {'kind': 'invalid_input', 'message': message}})

    good = [[0, 0], [1, 1]]
    malformed('op', {'op': 'project', 'line': good, 'point': [0, 0]}, 'unknown operation')
    malformed('no-op', {'line': good, 'point': [0, 0]}, 'expected string: op')
    malformed('extra', {'op': 'distance', 'line': good, 'point': [0, 0], 'x': 1},
              'unexpected or missing field')
    malformed('missing', {'op': 'intersect_seg', 'line': good}, 'unexpected or missing field')
    malformed('range', {'op': 'distance', 'line': good, 'point': [0, INT_MAX + 1]},
              'integer out of range')
    malformed('range-low', {'op': 'nearest_point', 'line': [[INT_MIN - 1, 0], [0, 0]],
                            'point': [0, 0]}, 'integer out of range')
    malformed('float', {'op': 'distance', 'line': good, 'point': [0.5, 0]},
              'integer out of range')
    malformed('point', {'op': 'distance', 'line': good, 'point': [0, 0, 0]}, 'expected point')
    malformed('segment', {'op': 'intersect_line', 'line': good, 'other': [[0, 0]]},
              'expected segment')
    return cases, controls


def render(rows):
    return ''.join(json.dumps(r, separators=(', ', ': ')) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, controls = build()
    names = [c['case'] for c in cases] + [c['request']['case'] for c in controls]
    assert len(set(names)) == len(names), 'duplicate case'
    outputs = {CASES: render(cases), CONTROLS: render(controls)}
    if args.check:
        for path, text in outputs.items():
            assert path.read_bytes() == text.encode(), f'{path} differs from the generator'
        print(f'{len(cases)} cases and {len(controls)} controls match')
        return
    for path, text in outputs.items():
        path.write_bytes(text.encode())
    print(f'wrote {len(cases)} cases and {len(controls)} controls')


if __name__ == '__main__':
    main()
