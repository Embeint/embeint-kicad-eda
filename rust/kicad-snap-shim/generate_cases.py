#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the libs/snap header unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/snap-headers-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined pinned evaluation or a malformed input). No result is written anywhere.

The only arithmetic the header bodies reach is the BOX2I( aPos, aSize ) constructor of a BOX2I
member: its range check adds int64_t( m_Pos ) and the int64_t size per axis, and Normalize
negates a negative size and subtracts it from the position. The split replays those int64_t
operations exactly with Python integers; a request is a control exactly when one leaves the
int64_t range. Every other request (identifier comparison, default and aggregate
initialization, the constants, the default clock) is defined for every decodable input. No
floating point value is evaluated, so the output is identical on every host.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.snap.include.snap.application.pure.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/snap-headers-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
I64_MIN, I64_MAX = -2**63, 2**63 - 1
UNDEFINED_BOX = {'kind': 'invalid_input', 'message': 'undefined box operation'}
SEED = 20261129

DEFAULT_TYPES = ['SNAP_STABLE_ID', 'SNAP_GUIDE', 'SNAP_REFERENCE_PREFERENCE',
                 'SNAP_SOURCE_CONTEXT', 'SNAP_CANDIDATE', 'SNAP_RESULT', 'SNAP_OBJECT_BOUNDS',
                 'SNAP_ALIGNMENT_POINT', 'SNAP_RESOLVER', 'SNAP_INFERENCE_PROVIDER']
# Underlying values for enumerations: every SNAP_ID_KIND enumerator, its neighbours and the
# int limits (any int is a value of an enum class over int).
KINDS = list(range(21)) + [-1, 21, 1000, INT_MIN, INT_MAX]
EDGE_INTS = [0, 1, -1, 2, 7, -7, 1000, INT_MIN, INT_MIN + 1, INT_MAX, INT_MAX - 1]


def box_defined(pos, size):
    """The int64_t operations of BOX2I( aPos, aSize ), in exact integers."""
    in_range = lambda v: I64_MIN <= v <= I64_MAX
    if not (in_range(pos[0] + size[0]) and in_range(pos[1] + size[1])):
        return False
    for p, s in ((pos[1], size[1]), (pos[0], size[0])):
        if s < 0 and (s == I64_MIN or not in_range(p - (-s))):
            return False
    return True


def build():
    rng = random.Random(SEED)
    cases, controls = [], []

    def add(name, inp):
        cases.append({'unit': UNIT, 'case': name, 'input': inp})

    def rand_int():
        return rng.choice(EDGE_INTS) if rng.randrange(3) == 0 else rng.randint(INT_MIN, INT_MAX)

    def rand_target():
        style = rng.randrange(4)
        if style == 0:
            return [0] * 16
        if style == 1:
            return [255] * 16
        return [rng.randrange(256) for _ in range(16)]

    def rand_id():
        return {'kind': rng.choice(KINDS), 'target': rand_target(),
                'feature_index': rand_int(), 'solution_branch': rand_int()}

    def rand_point():
        return [rand_int(), rand_int()]

    def rand_size():
        choice = rng.randrange(5)
        if choice == 0:
            return rng.randint(-1000, 1000)
        if choice == 1:
            return rng.randint(INT_MIN, INT_MAX)
        if choice == 2:
            return rng.randint(-2**40, 2**40)
        if choice == 3:
            return rng.choice([0, 1, -1, INT_MAX, INT_MIN, 2**32, -2**32])
        return rng.randint(I64_MIN // 2, I64_MAX // 2)

    def rand_box():
        while True:
            box = {'pos': rand_point(), 'size': [rand_size(), rand_size()]}
            if box_defined(box['pos'], box['size']):
                return box

    def rand_parent():
        return None if rng.randrange(3) == 0 else rand_target()

    def rand_geometry():
        kind = rng.choice(['LINE', 'HALF_LINE', 'SEG', 'BOX2I'])
        if kind == 'BOX2I':
            return {'type': kind, **rand_box()}
        return {'type': kind, 'a': rand_point(), 'b': rand_point()}

    add('constants', {'op': 'constants'})
    for kind in DEFAULT_TYPES:
        for init in ('value', 'default'):
            add(f'default-{kind}-{init}', {'op': 'default', 'type': kind, 'init': init})
    for i in range(3):
        add(f'resolver_clock-{i}', {'op': 'resolver_clock'})

    # operator==: equal copies, each single-member difference, several differences, and
    # independent random pairs.
    for i in range(40):
        a = rand_id()
        add(f'stable_id_compare-same-{i}', {'op': 'stable_id_compare', 'a': a,
                                             'b': json.loads(json.dumps(a))})
    members = ['kind', 'feature_index', 'solution_branch'] + [f'target{j}' for j in range(16)]
    for member in members:
        for i in range(6):
            a = rand_id()
            b = json.loads(json.dumps(a))
            if member.startswith('target'):
                j = int(member[6:])
                b['target'][j] = (b['target'][j] + rng.randint(1, 255)) % 256
            elif member == 'kind':
                b['kind'] = rng.choice([k for k in KINDS if k != a['kind']])
            else:
                b[member] = rng.choice([v for v in EDGE_INTS + [rand_int()] if v != a[member]])
            add(f'stable_id_compare-{member}-{i}', {'op': 'stable_id_compare', 'a': a, 'b': b})
    for i in range(60):
        a = rand_id()
        b = json.loads(json.dumps(a))
        for member in rng.sample(['kind', 'target', 'feature_index', 'solution_branch'],
                                 rng.randint(2, 4)):
            b[member] = rand_id()[member]
        add(f'stable_id_compare-many-{i}', {'op': 'stable_id_compare', 'a': a, 'b': b})
    for i in range(60):
        add(f'stable_id_compare-random-{i}', {'op': 'stable_id_compare', 'a': rand_id(),
                                               'b': rand_id()})
    # Defaults: the default identifier against identifiers one member away from it.
    zero = {'kind': 0, 'target': [0] * 16, 'feature_index': 0, 'solution_branch': 0}
    for member, value in (('kind', 1), ('kind', -1), ('feature_index', 1),
                          ('solution_branch', -1), ('target', [0] * 15 + [1]),
                          ('target', [1] + [0] * 15)):
        b = dict(zero, **{member: value})
        add(f'stable_id_compare-zero-{member}-{len(cases)}',
            {'op': 'stable_id_compare', 'a': zero, 'b': b})

    # Aggregate initialization from each count of leading members.
    makers = {
        'SNAP_STABLE_ID': [lambda: rng.choice(KINDS), rand_target, rand_int, rand_int],
        'SNAP_GUIDE': [rand_point, rand_point, lambda: rng.choice([0, 1, 2, -1, INT_MIN,
                                                                    INT_MAX])],
        'SNAP_REFERENCE_PREFERENCE': [lambda: rng.choice([0, 1, 2, 3, -1, INT_MIN, INT_MAX]),
                                      rand_int, rand_int],
        'SNAP_OBJECT_BOUNDS': [rand_id, rand_box, rand_parent],
        'SNAP_ALIGNMENT_POINT': [rand_id, rand_point, rand_parent],
        'SNAP_OBJECT_PATH': [rand_id, rand_geometry, lambda: rng.choice([False, True]),
                             lambda: rng.choice([False, True])],
    }
    for kind, fields in makers.items():
        fewest = 2 if kind == 'SNAP_OBJECT_PATH' else 0
        for n in range(fewest, len(fields) + 1):
            for i in range(1 if n == 0 else 24):
                add(f'aggregate-{kind}-{n}-{i}', {'op': 'aggregate', 'type': kind,
                                                  'fields': [f() for f in fields[:n]]})
    # Boxes at the int64_t limits that stay defined, including wrapped narrowing.
    edge_boxes = [([INT_MAX, 0], [I64_MAX - INT_MAX, 0]), ([INT_MIN, 0], [I64_MIN - INT_MIN, 0]),
                  ([0, INT_MAX], [0, -I64_MAX]), ([-1, -1], [-(I64_MAX - 1), -(I64_MAX - 1)]),
                  ([0, 0], [-I64_MAX, -I64_MAX]), ([5, -5], [2**32 + 3, -(2**32 + 3)]),
                  ([0, 0], [INT_MAX + 1, INT_MIN - 1])]
    for i, (pos, size) in enumerate(edge_boxes):
        assert box_defined(pos, size)
        box = {'pos': pos, 'size': size}
        add(f'aggregate-SNAP_OBJECT_BOUNDS-edge-{i}',
            {'op': 'aggregate', 'type': 'SNAP_OBJECT_BOUNDS', 'fields': [zero, box]})
        add(f'aggregate-SNAP_OBJECT_PATH-edge-{i}',
            {'op': 'aggregate', 'type': 'SNAP_OBJECT_PATH',
             'fields': [zero, {'type': 'BOX2I', **box}]})

    # Undefined boxes: an int64_t overflow in the range check or in Normalize.
    bad_boxes = [([1, 0], [I64_MAX, 0]), ([0, 1], [0, I64_MAX]), ([-1, 0], [I64_MIN, 0]),
                 ([0, 0], [I64_MIN, 0]), ([0, 0], [0, I64_MIN]), ([5, 0], [I64_MIN, 0]), ([0, 7], [0, I64_MIN]),
                 ([0, -2], [0, -I64_MAX]), ([INT_MIN, INT_MIN], [-I64_MAX, -I64_MAX]),
                 ([INT_MAX, 0], [I64_MAX - INT_MAX + 1, 0])]
    for i, (pos, size) in enumerate(bad_boxes):
        assert not box_defined(pos, size)
        box = {'pos': pos, 'size': size}
        for kind, fields in (('SNAP_OBJECT_BOUNDS', [zero, box, None]),
                             ('SNAP_OBJECT_PATH', [zero, {'type': 'BOX2I', **box}])):
            controls.append({'request': {'unit': UNIT, 'case': f'undefined-box-{kind}-{i}',
                                         'input': {'op': 'aggregate', 'type': kind,
                                                   'fields': fields}},
                             'error': UNDEFINED_BOX})

    def malformed(name, inp, message):
        controls.append({'request': {'unit': UNIT, 'case': f'malformed-{name}', 'input': inp},
                         'error': {'kind': 'invalid_input', 'message': message}})

    def compare(a, b=zero):
        return {'op': 'stable_id_compare', 'a': a, 'b': b}

    def agg(kind, fields):
        return {'op': 'aggregate', 'type': kind, 'fields': fields}

    line = {'type': 'LINE', 'a': [0, 0], 'b': [1, 1]}
    box = {'pos': [0, 0], 'size': [1, 1]}
    malformed('op', {'op': 'resolve'}, 'unknown operation')
    malformed('no-op', {'type': 'SNAP_RESULT'}, 'expected string: op')
    malformed('op-number', {'op': 3}, 'expected string: op')
    malformed('constants-extra', {'op': 'constants', 'x': 1}, 'unexpected or missing field')
    malformed('clock-extra', {'op': 'resolver_clock', 'x': 1}, 'unexpected or missing field')
    malformed('compare-missing', {'op': 'stable_id_compare', 'a': zero},
              'unexpected or missing field')
    malformed('id-number', compare(5), 'expected object')
    malformed('id-missing', compare({'kind': 0, 'target': [0] * 16, 'feature_index': 0}),
              'unexpected or missing field')
    malformed('id-extra', compare(dict(zero, x=0)), 'unexpected or missing field')
    malformed('kind-high', compare(dict(zero, kind=INT_MAX + 1)), 'integer out of range')
    malformed('kind-low', compare(dict(zero, kind=INT_MIN - 1)), 'integer out of range')
    malformed('kind-float', compare(dict(zero, kind=1.5)), 'integer out of range')
    malformed('kind-whole-float', compare(dict(zero, kind=1.0)), 'integer out of range')
    malformed('kind-bool', compare(dict(zero, kind=True)), 'integer out of range')
    malformed('feature-string', compare(dict(zero, feature_index='1')), 'integer out of range')
    malformed('branch-huge', compare(dict(zero, solution_branch=2**64)), 'integer out of range')
    malformed('target-short', compare(dict(zero, target=[0] * 15)), 'expected target')
    malformed('target-long', compare(dict(zero, target=[0] * 17)), 'expected target')
    malformed('target-object', compare(dict(zero, target={})), 'expected target')
    malformed('target-256', compare(dict(zero, target=[0] * 15 + [256])), 'byte out of range')
    malformed('target-negative', compare(dict(zero, target=[-1] + [0] * 15)),
              'byte out of range')
    malformed('target-float', compare(dict(zero, target=[0] * 7 + [1.0] + [0] * 8)),
              'byte out of range')
    malformed('second-id', compare(zero, dict(zero, kind='x')), 'integer out of range')
    malformed('first-id-first', compare(dict(zero, kind='x'), 7), 'integer out of range')
    malformed('id-order', compare(dict(zero, kind='x', target=[])), 'integer out of range')
    malformed('default-type', {'op': 'default', 'type': 'SNAP_GUIDES', 'init': 'value'},
              'unknown type')
    malformed('default-path', {'op': 'default', 'type': 'SNAP_OBJECT_PATH', 'init': 'value'},
              'no default constructor')
    malformed('default-path-default', {'op': 'default', 'type': 'SNAP_OBJECT_PATH',
                                       'init': 'default'}, 'no default constructor')
    malformed('default-init', {'op': 'default', 'type': 'SNAP_GUIDE', 'init': 'zero'},
              'unknown initialization')
    malformed('default-init-first', {'op': 'default', 'type': 'X', 'init': 'zero'},
              'unknown initialization')
    malformed('default-type-number', {'op': 'default', 'type': 1, 'init': 'value'},
              'expected string: type')
    malformed('default-init-number', {'op': 'default', 'type': 'SNAP_GUIDE', 'init': None},
              'expected string: init')
    malformed('default-missing', {'op': 'default', 'type': 'SNAP_GUIDE'},
              'unexpected or missing field')
    malformed('aggregate-fields', {'op': 'aggregate', 'type': 'SNAP_GUIDE', 'fields': {}},
              'expected fields')
    malformed('aggregate-type', agg('SNAP_RESULT', []), 'unknown type')
    malformed('aggregate-type-number', {'op': 'aggregate', 'type': None, 'fields': []},
              'expected string: type')
    malformed('aggregate-fields-first', {'op': 'aggregate', 'type': 'X', 'fields': 0},
              'expected fields')
    malformed('aggregate-too-many-id', agg('SNAP_STABLE_ID', [0, [0] * 16, 0, 0, 0]),
              'too many fields')
    malformed('aggregate-too-many-guide', agg('SNAP_GUIDE', [[0, 0], [0, 0], 0, 0]),
              'too many fields')
    malformed('aggregate-too-many-path', agg('SNAP_OBJECT_PATH',
                                             [zero, line, False, False, False]),
              'too many fields')
    malformed('aggregate-path-0', agg('SNAP_OBJECT_PATH', []), 'too few fields')
    malformed('aggregate-path-1', agg('SNAP_OBJECT_PATH', [zero]), 'too few fields')
    malformed('aggregate-order', agg('SNAP_STABLE_ID', ['x', 'y']), 'integer out of range')
    malformed('aggregate-target', agg('SNAP_STABLE_ID', [0, [0] * 3]), 'expected target')
    malformed('guide-point', agg('SNAP_GUIDE', [[0, 0, 0]]), 'expected point')
    malformed('guide-end', agg('SNAP_GUIDE', [[0, 0], [0, 2**31]]), 'integer out of range')
    malformed('guide-style', agg('SNAP_GUIDE', [[0, 0], [0, 0], 'SNAP_LINE']),
              'integer out of range')
    malformed('preference-feature', agg('SNAP_REFERENCE_PREFERENCE', [0, -2**31 - 1]),
              'integer out of range')
    malformed('bounds-id', agg('SNAP_OBJECT_BOUNDS', [[]]), 'expected object')
    malformed('bounds-box', agg('SNAP_OBJECT_BOUNDS', [zero, [0, 0]]), 'expected object')
    malformed('bounds-box-missing', agg('SNAP_OBJECT_BOUNDS', [zero, {'pos': [0, 0]}]),
              'unexpected or missing field')
    malformed('bounds-box-pos', agg('SNAP_OBJECT_BOUNDS', [zero, {'pos': [0], 'size': [0, 0]}]),
              'expected point')
    malformed('bounds-size', agg('SNAP_OBJECT_BOUNDS', [zero, {'pos': [0, 0], 'size': [0]}]),
              'expected size')
    malformed('bounds-size-float', agg('SNAP_OBJECT_BOUNDS',
                                       [zero, {'pos': [0, 0], 'size': [0.5, 0]}]),
              'integer out of range')
    malformed('bounds-size-huge', agg('SNAP_OBJECT_BOUNDS',
                                      [zero, {'pos': [0, 0], 'size': [0, 2**63]}]),
              'integer out of range')
    malformed('bounds-size-low', agg('SNAP_OBJECT_BOUNDS',
                                     [zero, {'pos': [0, 0], 'size': [-2**63 - 1, 0]}]),
              'integer out of range')
    malformed('bounds-pos-first', agg('SNAP_OBJECT_BOUNDS',
                                      [zero, {'pos': [2**31, 0], 'size': [I64_MAX, 0]}]),
              'integer out of range')
    malformed('bounds-parent', agg('SNAP_OBJECT_BOUNDS', [zero, box, 'parent']),
              'expected target')
    malformed('bounds-parent-byte', agg('SNAP_OBJECT_BOUNDS', [zero, box, [300] * 16]),
              'byte out of range')
    malformed('alignment-point', agg('SNAP_ALIGNMENT_POINT', [zero, None]), 'expected point')
    malformed('alignment-parent', agg('SNAP_ALIGNMENT_POINT', [zero, [0, 0], [0]]),
              'expected target')
    malformed('path-geometry', agg('SNAP_OBJECT_PATH', [zero, [0, 0]]), 'expected object')
    malformed('path-geometry-type', agg('SNAP_OBJECT_PATH', [zero, {'type': 'CIRCLE'}]),
              'unknown geometry')
    malformed('path-geometry-no-type', agg('SNAP_OBJECT_PATH', [zero, {'a': [0, 0]}]),
              'expected string: type')
    malformed('path-geometry-extra', agg('SNAP_OBJECT_PATH', [zero, dict(line, c=[0, 0])]),
              'unexpected or missing field')
    malformed('path-geometry-box-keys', agg('SNAP_OBJECT_PATH',
                                            [zero, {'type': 'BOX2I', 'a': [0, 0], 'b': [0, 0]}]),
              'unexpected or missing field')
    malformed('path-geometry-seg-keys', agg('SNAP_OBJECT_PATH', [zero, {'type': 'SEG', **box}]),
              'unexpected or missing field')
    malformed('path-geometry-point', agg('SNAP_OBJECT_PATH',
                                         [zero, {'type': 'HALF_LINE', 'a': [0, 0], 'b': 1}]),
              'expected point')
    malformed('path-id-first', agg('SNAP_OBJECT_PATH', [7, {'type': 'CIRCLE'}]),
              'expected object')
    malformed('path-flag', agg('SNAP_OBJECT_PATH', [zero, line, 1]), 'expected boolean')
    malformed('path-flag-2', agg('SNAP_OBJECT_PATH', [zero, line, True, 'false']),
              'expected boolean')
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
