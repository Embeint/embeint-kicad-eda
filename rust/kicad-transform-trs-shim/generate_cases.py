#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the transform_trs.cpp source unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/transform-trs-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined evaluation or a malformed input). No result is written anywhere.

The only undefined operation of these bodies is RescaleAround's int difference
m_translate - aFixedPoint, decided with Python integers. Every other request is defined: the
bodies are double arithmetic, trigo.cpp's RotatePoint and a saturating KiROUND (which logs
through the math util unit's kimathLogOverflow; both programs return the saturated value and
report the logged calls, and the Rust production host defers instead). No floating-point
value is evaluated by the split, so the output is identical on every host.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
import math
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.transform_trs.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/transform-trs-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined transform operation'}
SEED = 20261129
INF = math.inf


def bits(v):
    return struct.pack('>d', v).hex()


def raw(h):
    return struct.unpack('>d', bytes.fromhex(h))[0]


NAN_A = raw('7ff80000000000aa')
NAN_B = raw('fff80000000000bb')
NAN_C = raw('7ff80000000000cc')
SNAN = raw('7ff4000000000001')


def trs(translate, degrees, sx, sy):
    return {'translate': list(translate), 'rotate': bits(degrees), 'scale': [bits(sx), bits(sy)]}


def pd(p):
    return [bits(v) for v in p]


# Scale pairs around the sameScale threshold 1e-9 * max( |a|, |b| ), with exact neighbours.
def threshold_scales():
    result = []
    for base in (1.0, 2.0, 0.5, -1.0, 1e-300, 1e300):
        for k in (5e-10, 9.999999e-10, 1e-9, 1.0000001e-9, 2e-9):
            result.append((base, base * (1 + k)))
            result.append((base * (1 + k), base))
        result.append((base, math.nextafter(base, INF)))
    return result


def build():
    rng = random.Random(SEED)
    cases, controls = [], []

    def add(name, inp, defined=True):
        request = {'unit': UNIT, 'case': name, 'input': inp}
        if defined:
            cases.append(request)
        else:
            controls.append({'request': request, 'error': UNDEFINED})

    angles = [0.0, -0.0, 90.0, 180.0, 270.0, -90.0, 360.0, 45.0, 30.0, -123.456, 1e-7, 1e6,
              NAN_A, INF]
    scales = [(1.0, 1.0), (2.0, 2.0), (2.0, 3.0), (-1.0, 1.0), (1.0, -0.0), (0.0, 1.0),
              (0.5, 0.25), (1 + 1e-10, 1.0), (1e10, 1.0), (INF, 1.0), (NAN_A, 1.0),
              (1.0, NAN_B), (NAN_A, NAN_B), (-2.0, -2.0)]
    translates = [(0, 0), (10, -20), (INT_MAX, INT_MIN), (-1000000, 1000000)]
    transforms = [trs(t, a, sx, sy) for t in translates for a in angles for (sx, sy) in scales]
    transforms = transforms[::3] + ['default']

    ipoints = [(0, 0), (1, 1), (-7, 3), (INT_MAX, INT_MIN), (1000, -1000), (3, 0)]
    dpoints = [(0.0, 0.0), (1.0, 1.0), (-0.0, 0.0), (0.5, -2.5), (1e300, -1e300), (INF, 1.0),
               (NAN_A, 2.0), (1.0, NAN_B), (NAN_C, NAN_A), (SNAN, 0.0), (1234.5678, -0.001)]
    for i, t in enumerate(transforms):
        for op in ('is_identity', 'is_uniform_scale', 'has_unit_scale'):
            add(f'{op}-{i}', {'op': op, 'trs': t})
        for j, p in enumerate(ipoints):
            for op in ('apply_i', 'inverse_apply_i'):
                add(f'{op}-{i}-{j}', {'op': op, 'trs': t, 'point': list(p)})
        for j, p in enumerate(dpoints[i % 3::3]):
            for op in ('apply_d', 'inverse_apply_d'):
                add(f'{op}-{i}-{j}', {'op': op, 'trs': t, 'point': pd(p)})
        for j, length in enumerate([1.0, -2.5, 0.0, NAN_C, INF][i % 2::2]):
            for op in ('apply_linear_scale', 'inverse_apply_linear_scale'):
                add(f'{op}-{i}-{j}', {'op': op, 'trs': t, 'length': bits(length)})

    # KiROUND ties after Apply: x.5 values round away from zero.
    for k, (p, sx) in enumerate([((1, 1), 0.5), ((-1, 3), 0.5), ((3, -5), 1.5), ((5, 7), 2.5)]):
        t = trs((0, 0), 0.0, sx, sx)
        add(f'apply_i-tie-{k}', {'op': 'apply_i', 'trs': t, 'point': list(p)})
        add(f'inverse_apply_i-tie-{k}', {'op': 'inverse_apply_i', 'trs': trs((0, 0), 0.0, 2.0, 2.0),
                                         'point': [2 * p[0] + 1, 2 * p[1] - 1]})

    # sameScale at its threshold, through all three predicates and the linear scale.
    for k, (a, b) in enumerate(threshold_scales()):
        t = trs((0, 0), 0.0, a, b)
        add(f'is_uniform_scale-threshold-{k}', {'op': 'is_uniform_scale', 'trs': t})
        add(f'has_unit_scale-threshold-{k}', {'op': 'has_unit_scale', 'trs': t})
        add(f'is_identity-threshold-{k}', {'op': 'is_identity', 'trs': t})
        add(f'apply_linear_scale-threshold-{k}', {'op': 'apply_linear_scale', 'trs': t,
                                                  'length': bits(3.0)})
        add(f'inverse_apply_linear_scale-threshold-{k}',
            {'op': 'inverse_apply_linear_scale', 'trs': t, 'length': bits(3.0)})

    # RescaleAround: fixed points, scale multipliers, rotations; int differences that overflow.
    multipliers = [(2.0, 3.0), (1.0, 1.0), (0.5, 0.5), (-1.0, 1.0), (0.0, 0.0), (NAN_B, 1.0),
                   (1.0, NAN_A), (INF, 1.0), (1e10, 1e10), (1 + 1e-12, 1.0)]
    fixeds = [(0, 0), (5, 5), (-3, 7), (INT_MAX, INT_MAX), (INT_MIN, 0), (-1, 0)]
    rtrs = [trs((10, 0), 0.0, 1.0, 1.0), trs((10, 20), 90.0, 2.0, 3.0),
            trs((-5, 8), 30.0, 1.5, 0.5), trs((INT_MAX, 0), 0.0, 1.0, 1.0),
            trs((INT_MIN, INT_MIN), 45.0, 1.0, 1.0), trs((0, 0), 0.0, NAN_A, NAN_C),
            trs((7, -7), NAN_A, 1.0, 1.0), 'default']
    for i, t in enumerate(rtrs):
        tt = (0, 0) if t == 'default' else tuple(t['translate'])
        for j, f in enumerate(fixeds):
            for k, (sx, sy) in enumerate(multipliers):
                defined = (INT_MIN <= tt[0] - f[0] <= INT_MAX and INT_MIN <= tt[1] - f[1] <= INT_MAX)
                add(f'rescale_around-{i}-{j}-{k}', {'op': 'rescale_around', 'trs': t,
                                                    'fixed': list(f), 'sx': bits(sx),
                                                    'sy': bits(sy)}, defined)

    # Equality: identical, one member different, NaNs, signed zeros, angles a turn apart.
    base = ((3, 4), 30.0, 2.0, 0.5)
    variants = [((3, 4), 30.0, 2.0, 0.5), ((3, 5), 30.0, 2.0, 0.5), ((3, 4), 390.0, 2.0, 0.5),
                ((3, 4), 30.0, 2.0000000001, 0.5), ((3, 4), 30.0, 2.0, -0.5),
                ((3, 4), NAN_A, 2.0, 0.5), ((3, 4), 30.0, NAN_A, 0.5)]
    for i, a in enumerate(variants):
        for j, b in enumerate(variants):
            add(f'eq-{i}-{j}', {'op': 'eq', 'a': trs(*a), 'b': trs(*b)})
    add('eq-zero-signs', {'op': 'eq', 'a': trs((0, 0), 0.0, 0.0, 1.0),
                          'b': trs((0, 0), -0.0, -0.0, 1.0)})
    add('eq-default', {'op': 'eq', 'a': 'default', 'b': trs((0, 0), 0.0, 1.0, 1.0)})
    add('eq-default-other', {'op': 'eq', 'a': 'default', 'b': trs(*base)})
    add('default', {'op': 'default'})

    # Random transforms and points.
    for k in range(400):
        t = trs((rng.randint(-10**6, 10**6), rng.randint(-10**6, 10**6)),
                rng.choice([0.0, 90.0, 180.0, 270.0, rng.uniform(-720.0, 720.0)]),
                rng.choice([1.0, rng.uniform(-3.0, 3.0)]), rng.choice([1.0, rng.uniform(-3.0, 3.0)]))
        op = ('apply_i', 'inverse_apply_i', 'apply_d', 'inverse_apply_d', 'rescale_around')[k % 5]
        if op in ('apply_i', 'inverse_apply_i'):
            add(f'{op}-random-{k}', {'op': op, 'trs': t,
                                     'point': [rng.randint(-10**7, 10**7), rng.randint(-10**7, 10**7)]})
        elif op == 'rescale_around':
            add(f'{op}-random-{k}', {'op': op, 'trs': t,
                                     'fixed': [rng.randint(-10**7, 10**7), rng.randint(-10**7, 10**7)],
                                     'sx': bits(rng.uniform(0.1, 4.0)), 'sy': bits(rng.uniform(0.1, 4.0))})
        else:
            add(f'{op}-random-{k}', {'op': op, 'trs': t,
                                     'point': pd((rng.uniform(-1e6, 1e6), rng.uniform(-1e6, 1e6)))})

    def malformed(name, inp, message):
        controls.append({'request': {'unit': UNIT, 'case': f'malformed-{name}', 'input': inp},
                         'error': {'kind': 'invalid_input', 'message': message}})

    good = trs((0, 0), 0.0, 1.0, 1.0)
    one = bits(1.0)
    malformed('op', {'op': 'compose', 'trs': good}, 'unknown operation')
    malformed('no-op', {'trs': good}, 'expected string: op')
    malformed('extra', {'op': 'is_identity', 'trs': good, 'x': 1}, 'unexpected or missing field')
    malformed('default-extra', {'op': 'default', 'trs': good}, 'unexpected or missing field')
    malformed('trs-field', {'op': 'is_identity', 'trs': {**good, 'shear': one}},
              'unexpected or missing field')
    malformed('trs-type', {'op': 'is_identity', 'trs': 'identity'}, 'expected object')
    malformed('translate-range', {'op': 'is_identity', 'trs': {**good, 'translate': [0, 2**31]}},
              'integer out of range')
    malformed('point-arity', {'op': 'apply_i', 'trs': good, 'point': [0]}, 'expected point')
    malformed('point-float', {'op': 'apply_i', 'trs': good, 'point': [0.5, 0]},
              'integer out of range')
    malformed('hex', {'op': 'apply_d', 'trs': good, 'point': [one, '3ff']}, 'invalid hex')
    malformed('hex-type', {'op': 'apply_linear_scale', 'trs': good, 'length': 1.0}, 'expected hex')
    malformed('rescale-missing', {'op': 'rescale_around', 'trs': good, 'fixed': [0, 0], 'sx': one},
              'unexpected or missing field')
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
