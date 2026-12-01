#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the common/io/idf header unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/io-idf-p001-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined pinned evaluation or a malformed input). No result is written anywhere,
and the split never consults either program.

The only inline bodies with an undefined evaluation for some decodable input are
IDF_OUTLINE::front() and back(), which return std::list::front()/back() and are undefined on an
empty list, and writing through an iterator advanced from begin() to or past end(). The split
classifies an outline request from the request alone: it tracks the segment count through the
program (a fixture sets it, clear and reconstruct empty it, nothing else changes it) and marks
the request undefined when front, back, set_front or set_back runs on an empty outline or
set_at's index is not below the count. No arithmetic is evaluated: the output is identical on
every host.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'common.io.idf.application.pure.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/io-idf-p001-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
LIMIT = 4096
BYTES_LIMIT = 65536
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined outline operation'}
SEED = 20261201
SIMPLE_STEPS = ['size', 'empty', 'front', 'back', 'iterate', 'end_distance', 'clear',
                'reconstruct']


def hexbits(value):
    """The IEEE bits of a Python float as 16 lowercase hex digits."""
    return '%016x' % struct.unpack('<Q', struct.pack('<d', value))[0]


def raw(bits):
    return '%016x' % bits


# Doubles with distinct bit patterns: zeros, ones, subnormals, extremes, infinities and NaNs
# (quiet, signalling, negative, with payloads). Copies must preserve every bit.
EDGE_BITS = [
    raw(0x0000000000000000), raw(0x8000000000000000), hexbits(1.0), hexbits(-1.0),
    hexbits(0.5), hexbits(25.4), hexbits(-1.6), raw(0x0000000000000001),
    raw(0x000fffffffffffff), raw(0x0010000000000000), raw(0x7fefffffffffffff),
    raw(0xffefffffffffffff), raw(0x7ff0000000000000), raw(0xfff0000000000000),
    raw(0x7ff8000000000000), raw(0xfff8000000000000), raw(0x7ff0000000000001),
    raw(0x7ff4000000000000), raw(0x7fffffffffffffff), raw(0xfff0000000dead01),
    hexbits(0.01), hexbits(1e-300),
]


def request(case, inp):
    return {'unit': UNIT, 'case': case, 'input': inp}


def rand_bits(rng):
    # Half edge values, half arbitrary 64-bit patterns.
    if rng.random() < 0.5:
        return rng.choice(EDGE_BITS)
    return raw(rng.getrandbits(64))


def rand_point(rng):
    return [rand_bits(rng), rand_bits(rng)]


def rand_segment(rng):
    return {'start': rand_point(rng), 'end': rand_point(rng), 'center': rand_point(rng),
            'angle': rand_bits(rng), 'offset': rand_bits(rng), 'radius': rand_bits(rng)}


def tagged_segment(n):
    """A recognisable segment: every member derived from n."""
    v = float(n)
    return {'start': [hexbits(v), hexbits(-v)], 'end': [hexbits(v + 1), hexbits(v + 2)],
            'center': [hexbits(v / 2), hexbits(v * 3)], 'angle': hexbits(v * 10),
            'offset': hexbits(-v * 10), 'radius': hexbits(v + 0.25)}


def outline(fixture, steps):
    return {'op': 'outline', 'fixture': fixture, 'steps': steps}


def simple(name):
    return {'op': name}


def outline_defined(fixture, steps):
    """Whether the program's every step is defined, from the request alone."""
    count = len(fixture['segments']) if fixture is not None else 0
    for step in steps:
        op = step['op']
        if op in ('front', 'back', 'set_front', 'set_back') and count == 0:
            return False
        if op == 'set_at' and step['index'] >= count:
            return False
        if op in ('clear', 'reconstruct'):
            count = 0
    return True


def rand_program(rng, count, length):
    """A random defined program for an outline holding count segments."""
    steps = []
    for _ in range(length):
        choices = ['size', 'empty', 'iterate', 'end_distance']
        if count:
            choices += ['front', 'back', 'set_front', 'set_back', 'set_at']
        if rng.random() < 0.08:
            choices += ['clear', 'reconstruct']
        op = rng.choice(choices)
        if op in ('set_front', 'set_back'):
            steps.append({'op': op, 'segment': rand_segment(rng)})
        elif op == 'set_at':
            steps.append({'op': op, 'index': rng.randrange(count), 'segment': rand_segment(rng)})
        else:
            steps.append(simple(op))
            if op in ('clear', 'reconstruct'):
                count = 0
    return steps


def build():
    rng = random.Random(SEED)
    cases = []
    controls = []

    def case(name, inp):
        cases.append(request(name, inp))

    def control(name, inp, error):
        controls.append({'request': request(name, inp), 'error': error})

    def malformed(name, inp, message):
        control(f'control-{name}', inp, {'kind': 'invalid_input', 'message': message})

    def add_outline(name, fixture, steps):
        inp = outline(fixture, steps)
        if outline_defined(fixture, steps):
            case(name, inp)
        else:
            control(f'control-{name}', inp, UNDEFINED)

    case('constants', {'op': 'constants'})

    # IDF_POINT() and IDF_POINT( x, y ).
    case('point-default', {'op': 'point', 'args': None})
    for i, x in enumerate(EDGE_BITS):
        for j, y in enumerate(EDGE_BITS):
            if i == j or (i + j) % 3 == 0:
                case(f'point-edge-{i}-{j}', {'op': 'point', 'args': [x, y]})
    for i in range(64):
        case(f'point-random-{i}', {'op': 'point',
                                   'args': [raw(rng.getrandbits(64)), raw(rng.getrandbits(64))]})

    # IDF_OUTLINE: the constructor alone, then every member on fresh and fixture outlines.
    case('outline-fresh', outline(None, []))
    case('outline-fresh-queries', outline(None, [simple(s) for s in
                                                 ('size', 'empty', 'iterate', 'end_distance',
                                                  'clear', 'size', 'reconstruct', 'empty')]))
    for n in (0, 1, 2, 3, 5, 64):
        fixture = {'dir': hexbits(-12.5 * n), 'segments': [tagged_segment(k) for k in range(n)]}
        queries = [simple(s) for s in ('size', 'empty', 'iterate', 'end_distance')]
        if n:
            queries += [simple('front'), simple('back')]
        case(f'outline-fixture-{n}-queries', outline(fixture, queries))
        case(f'outline-fixture-{n}-clear', outline(fixture, [simple('clear'), simple('size'),
                                                            simple('empty'), simple('iterate')]))
        case(f'outline-fixture-{n}-reconstruct',
             outline(fixture, [simple('reconstruct'), simple('size'), simple('iterate')]))
        if n:
            writes = [{'op': 'set_front', 'segment': tagged_segment(100)}, simple('front'),
                      {'op': 'set_back', 'segment': tagged_segment(200)}, simple('back'),
                      {'op': 'set_at', 'index': n - 1, 'segment': tagged_segment(300)},
                      {'op': 'set_at', 'index': 0, 'segment': tagged_segment(400)},
                      simple('front'), simple('back'), simple('iterate')]
            case(f'outline-fixture-{n}-writes', outline(fixture, writes))
    for i, d in enumerate(EDGE_BITS):
        case(f'outline-dir-{i}', outline({'dir': d, 'segments': [tagged_segment(i)]},
                                         [simple('size'), simple('clear')]))
    case('outline-edge-segments',
         outline({'dir': EDGE_BITS[18], 'segments': [
             {'start': [EDGE_BITS[i % len(EDGE_BITS)], EDGE_BITS[(i + 1) % len(EDGE_BITS)]],
              'end': [EDGE_BITS[(i + 2) % len(EDGE_BITS)], EDGE_BITS[(i + 3) % len(EDGE_BITS)]],
              'center': [EDGE_BITS[(i + 4) % len(EDGE_BITS)],
                         EDGE_BITS[(i + 5) % len(EDGE_BITS)]],
              'angle': EDGE_BITS[(i + 6) % len(EDGE_BITS)],
              'offset': EDGE_BITS[(i + 7) % len(EDGE_BITS)],
              'radius': EDGE_BITS[(i + 8) % len(EDGE_BITS)]} for i in range(len(EDGE_BITS))]},
                 [simple('iterate'), simple('front'), simple('back')]))
    for i in range(120):
        n = rng.choice([0, 1, 1, 2, 3, 4, 7, 12])
        fixture = None if (n == 0 and rng.random() < 0.5) else {
            'dir': rand_bits(rng), 'segments': [rand_segment(rng) for _ in range(n)]}
        count = len(fixture['segments']) if fixture else 0
        add_outline(f'outline-random-{i}', fixture, rand_program(rng, count, rng.randrange(1, 13)))

    # GetDrillOwner over named and unnamed owners (KEY_OWNER holds every int).
    for v in [0, 1, 2, 3, -1, 7, 100, INT_MIN, INT_MIN + 1, INT_MAX, INT_MAX - 1]:
        case(f'drill-owner-{v}', {'op': 'drill_owner', 'owner': v})
    for i in range(24):
        case(f'drill-owner-random-{i}', {'op': 'drill_owner',
                                         'owner': rng.randrange(INT_MIN, INT_MAX + 1)})

    # GetError over byte strings (NUL, high bytes, empty, long).
    messages = [b'', b'\x00', b'* BUG: outline\'s parent not set; cannot enforce ownership rules\n',
                bytes(range(256)), b'\xff' * 3, b'a\x00b', b'x' * 4096,
                b'ownership violation; CAD type is MCAD while outline owner is ECAD']
    for i, m in enumerate(messages):
        case(f'board-error-{i}', {'op': 'board_error', 'errormsg': m.hex()})
    for i in range(16):
        m = bytes(rng.getrandbits(8) for _ in range(rng.randrange(0, 200)))
        case(f'board-error-random-{i}', {'op': 'board_error', 'errormsg': m.hex()})
    case('board-error-limit', {'op': 'board_error', 'errormsg': ('ab' * BYTES_LIMIT)})

    # Undefined evaluations: front()/back() of an empty list, an iterator write at end().
    seg = tagged_segment(1)
    one = {'dir': hexbits(0.0), 'segments': [tagged_segment(0)]}
    empty = {'dir': hexbits(3.0), 'segments': []}
    add_outline('outline-front-fresh', None, [simple('front')])
    add_outline('outline-back-fresh', None, [simple('back')])
    add_outline('outline-set-front-fresh', None, [{'op': 'set_front', 'segment': seg}])
    add_outline('outline-set-back-fresh', None, [{'op': 'set_back', 'segment': seg}])
    add_outline('outline-front-empty-fixture', empty, [simple('size'), simple('front')])
    add_outline('outline-back-after-clear', one, [simple('back'), simple('clear'), simple('back')])
    add_outline('outline-front-after-reconstruct', one, [simple('reconstruct'), simple('front')])
    add_outline('outline-set-at-end', one, [{'op': 'set_at', 'index': 1, 'segment': seg}])
    add_outline('outline-set-at-past-end', one, [{'op': 'set_at', 'index': 4096, 'segment': seg}])
    add_outline('outline-set-at-fresh', None, [{'op': 'set_at', 'index': 0, 'segment': seg}])

    # Malformed requests.
    malformed('op-missing', {}, 'expected op string')
    malformed('op-type', {'op': 3}, 'expected op string')
    malformed('op-unknown', {'op': 'IsCCW'}, 'unknown operation')
    malformed('constants-extra', {'op': 'constants', 'x': 1}, 'unexpected or missing field')
    malformed('point-missing', {'op': 'point'}, 'unexpected or missing field')
    malformed('point-args-type', {'op': 'point', 'args': 'x'}, 'expected array')
    malformed('point-args-short', {'op': 'point', 'args': [hexbits(1.0)]},
              'expected two components')
    malformed('point-hex-type', {'op': 'point', 'args': [1, hexbits(1.0)]}, 'expected hex')
    malformed('point-hex-upper', {'op': 'point', 'args': ['3FF0000000000000', hexbits(1.0)]},
              'invalid hex')
    malformed('point-hex-short', {'op': 'point', 'args': [hexbits(1.0), '3ff']}, 'invalid hex')
    malformed('outline-missing', {'op': 'outline', 'steps': []}, 'unexpected or missing field')
    malformed('outline-fixture-type', outline([], []), 'expected object')
    malformed('outline-fixture-keys', outline({'dir': hexbits(0.0)}, []),
              'unexpected or missing field')
    malformed('outline-fixture-segments-type', outline({'dir': hexbits(0.0), 'segments': {}},
                                                        []), 'expected array')
    malformed('outline-segment-keys', outline({'dir': hexbits(0.0), 'segments': [
        {k: v for k, v in seg.items() if k != 'radius'}]}, []), 'unexpected or missing field')
    malformed('outline-segment-point', outline({'dir': hexbits(0.0), 'segments': [
        dict(seg, center=[hexbits(0.0)] * 3)]}, []), 'expected two components')
    malformed('outline-steps-type', outline(None, {}), 'expected array')
    malformed('outline-steps-limit', outline(None, [simple('size')] * (LIMIT + 1)),
              'too many steps')
    malformed('outline-step-type', outline(None, [1]), 'expected object')
    malformed('outline-step-op', outline(None, [{'op': None}]), 'expected op string')
    malformed('outline-step-unknown', outline(None, [simple('push')]), 'unknown step')
    malformed('outline-step-extra', outline(None, [{'op': 'size', 'x': 1}]),
              'unexpected or missing field')
    malformed('outline-set-front-missing', outline(one, [simple('set_front')]),
              'unexpected or missing field')
    malformed('outline-set-at-negative', outline(one, [{'op': 'set_at', 'index': -1,
                                                         'segment': seg}]),
              'integer out of range: index')
    malformed('outline-set-at-limit', outline(one, [{'op': 'set_at', 'index': LIMIT + 1,
                                                      'segment': seg}]),
              'integer out of range: index')
    malformed('outline-set-at-float', outline(one, [{'op': 'set_at', 'index': 1.5,
                                                      'segment': seg}]),
              'integer out of range: index')
    # A malformed later step is refused before any step runs, even after an undefined one.
    malformed('outline-undefined-then-malformed', outline(None, [simple('front'),
                                                                 {'op': 'bogus'}]),
              'unknown step')
    malformed('drill-owner-missing', {'op': 'drill_owner'}, 'unexpected or missing field')
    malformed('drill-owner-high', {'op': 'drill_owner', 'owner': INT_MAX + 1},
              'integer out of range: owner')
    malformed('drill-owner-low', {'op': 'drill_owner', 'owner': INT_MIN - 1},
              'integer out of range: owner')
    malformed('drill-owner-string', {'op': 'drill_owner', 'owner': '1'},
              'integer out of range: owner')
    malformed('drill-owner-float', {'op': 'drill_owner', 'owner': 2.5},
              'integer out of range: owner')
    malformed('board-error-type', {'op': 'board_error', 'errormsg': 1}, 'expected bytes')
    malformed('board-error-odd', {'op': 'board_error', 'errormsg': 'abc'}, 'invalid bytes')
    malformed('board-error-upper', {'op': 'board_error', 'errormsg': 'AB'}, 'invalid bytes')
    malformed('board-error-limit', {'op': 'board_error', 'errormsg': 'ab' * BYTES_LIMIT + 'ab'},
              'too many bytes')
    malformed('board-error-extra', {'op': 'board_error', 'errormsg': '', 'x': 0},
              'unexpected or missing field')
    # Additive coverage: a reference-returning accessor may store nullptr. Deleting it is
    # defined, and reading the pointer (without dereference) must return null.
    case('outline-null-segments', outline({'dir': hexbits(-0.0), 'segments': [None, seg, None]},
         [simple('front'), simple('back'), simple('iterate'),
          {'op': 'set_front', 'segment': seg}, {'op': 'set_back', 'segment': None},
          {'op': 'set_at', 'index': 1, 'segment': None}, simple('iterate'), simple('clear')]))
    case('outline-null-only', outline({'dir': hexbits(1.0), 'segments': [None]},
         [simple('front'), simple('back'), simple('size'), simple('reconstruct')]))
    # The C++ oracle executes real constructors. Rust reaches their actual-owner
    # deferrals; these are deliberately separate from fixture getter comparisons.
    case('drill-constructor-deferred', {'op': 'drill_construct'})
    case('board-constructor-deferred', {'op': 'board_construct'})
    malformed('board-construct-extra', {'op': 'board_construct', 'errormsg': ''},
              'unexpected or missing field')
    malformed('drill-construct-extra', {'op': 'drill_construct', 'owner': 0},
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
