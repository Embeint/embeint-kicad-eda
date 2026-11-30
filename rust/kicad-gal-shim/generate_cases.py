#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the include/gal/color4d.h header unit.

Writes port/cases/<unit>.jsonl (requests for the header bodies) and
port/oracle/fixtures/color4d-controls.jsonl (malformed requests both programs must refuse, with
the refusal). No result is written anywhere.

Every inline body of the header is defined for every input: double arithmetic, comparisons and
std::hash, with no integer conversion, loop or allocation that an input controls. So every
generated input is a public case, and the only controls are malformed requests. A colour is
assigned field by field (the adapter never calls the asserting constructor to build an input), so
negative, above-one, infinite, signalling and quiet NaN components with distinct signs and
payloads all reach the bodies. A factor, alpha or constructed component outside [0.0, 1.0] or NaN
fails a wxASSERT: those cases are public too; the production Rust wxOnAssert defers them and a
returning assertion host continues.

Values are IEEE bit strings drawn from a fixed list and from random.Random(SEED) integer bits
(an in-range value is a 53-bit integer over 2^53, exact), so the output is byte-identical on every
host. --check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.gal.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/color4d-controls.jsonl'
SEED = 20261129


def bits(v):
    return struct.pack('>d', v).hex()


# Special values, as bit strings (NaN payloads cannot round-trip through a Python float on every
# host, so NaNs stay strings throughout).
SPECIAL = [
    '0000000000000000',  # 0.0
    '8000000000000000',  # -0.0
    '3fe0000000000000',  # 0.5
    '3ff0000000000000',  # 1.0
    '3fd0000000000000',  # 0.25
    '3fb999999999999a',  # 0.1
    '3fd3333333333333',  # 0.3
    '3fe6666666666666',  # 0.7
    '0000000000000001',  # least subnormal
    '8000000000000001',  # -least subnormal
    '0010000000000000',  # least normal
    '3fefffffffffffff',  # 1 - ulp
    '3ff0000000000001',  # 1 + ulp
    'bfe0000000000000',  # -0.5
    'bff0000000000000',  # -1.0
    '4000000000000000',  # 2.0
    '7fefffffffffffff',  # greatest finite
    'ffefffffffffffff',  # -greatest finite
    '7ff0000000000000',  # inf
    'fff0000000000000',  # -inf
    '7ff8000000000000',  # quiet NaN
    'fff8000000000000',  # -quiet NaN (the SSE2 default NaN)
    '7ff800000000abcd',  # quiet NaN with payload
    'fff8000000001234',  # -quiet NaN with payload
    '7ff0000000000001',  # signalling NaN
    'fff00000000000ef',  # -signalling NaN with payload
]


def unit_bits(rng):
    """A random double in [0, 1): a 53-bit integer over 2^53 (exact)."""
    return bits(rng.getrandbits(53) / 2.0**53)


def any_bits(rng):
    return format(rng.getrandbits(64), '016x')


def color(r, g, b, a, text=False):
    return {'r': r, 'g': g, 'b': b, 'a': a, 'text': text}


def build():
    rng = random.Random(SEED)
    cases = []

    def case(name, inp):
        cases.append({'unit': UNIT, 'case': name, 'input': inp})

    case('default', {'op': 'default'})
    case('eda-colors', {'op': 'eda_colors'})

    # The four-component constructor: each special in each position, then random values.
    half, quarter, three = '3fe0000000000000', '3fd0000000000000', '3fe8000000000000'
    base = [half, quarter, three, '3ff0000000000000']
    for i, s in enumerate(SPECIAL):
        for pos in range(4):
            comps = list(base)
            comps[pos] = s
            case(f'construct-special-{i}-{pos}', {'op': 'construct', **dict(zip('rgba', comps))})
    for i, s in enumerate(SPECIAL):
        case(f'construct-all-{i}', {'op': 'construct', **dict(zip('rgba', [s] * 4))})
    for i in range(300):
        case(f'construct-unit-{i}', {'op': 'construct',
                                     **dict(zip('rgba', [unit_bits(rng) for _ in range(4)]))})
    for i in range(200):
        case(f'construct-bits-{i}', {'op': 'construct',
                                     **dict(zip('rgba', [any_bits(rng) for _ in range(4)]))})

    # Colours for the bodies that take one: random in-range ones, one special in a rotating
    # channel, and colours whose r, g and b are NaNs with distinct payloads (which NaN operand
    # survives shows the compiled operand order).
    colors = []
    for i in range(8):
        colors.append(color(*[unit_bits(rng) for _ in range(4)], text=i % 2 == 1))
    for i, s in enumerate(SPECIAL):
        comps = [unit_bits(rng) for _ in range(4)]
        comps[i % 4] = s
        colors.append(color(*comps, text=i % 3 == 0))
    colors.append(color('7ff8000000000001', '7ff8000000000002', '7ff8000000000003', half))
    colors.append(color('fff0000000000011', '7ff0000000000022', 'fff8000000000033', half, True))
    colors.append(color('7ff8000000000041', '3fe0000000000000', 'fff0000000000043', 'fff8000000000044'))
    colors.append(color('7ff0000000000000', 'fff0000000000000', '0000000000000000', half))

    factors = SPECIAL + [unit_bits(rng) for _ in range(6)]
    for op in ('brighten', 'darken', 'brightened', 'darkened'):
        for i, c in enumerate(colors):
            for j, f in enumerate(factors):
                case(f'{op}-{i}-{j}', {'op': op, 'color': c, 'factor': f})
    for i, c in enumerate(colors):
        for j, f in enumerate(factors):
            case(f'with-alpha-{i}-{j}', {'op': 'with_alpha', 'color': c, 'alpha': f})

    # Mix: pairs of colours, the NaN-payload colours against each other in both orders.
    pairs = [(i, (i * 7 + 3) % len(colors)) for i in range(len(colors))]
    nan_colors = range(len(colors) - 4, len(colors) - 1)
    pairs += [(i, j) for i in nan_colors for j in nan_colors if i != j]
    mix_factors = [SPECIAL[k] for k in (0, 1, 2, 3, 4, 8, 11, 13, 15, 18, 20, 22, 24)]
    mix_factors += [unit_bits(rng) for _ in range(4)]
    for i, j in pairs:
        for k, f in enumerate(mix_factors):
            case(f'mix-{i}-{j}-{k}', {'op': 'mix', 'color': colors[i], 'other': colors[j],
                                      'factor': f})
    for i in range(150):
        case(f'mix-unit-{i}', {
            'op': 'mix', 'color': color(*[unit_bits(rng) for _ in range(4)]),
            'other': color(*[unit_bits(rng) for _ in range(4)]), 'factor': unit_bits(rng)})
    for i in range(150):
        case(f'mix-bits-{i}', {
            'op': 'mix', 'color': color(*[any_bits(rng) for _ in range(4)]),
            'other': color(*[any_bits(rng) for _ in range(4)]), 'factor': any_bits(rng)})

    # Bodies of one colour: the colour list, random in-range and random-bit colours.
    singles = list(colors)
    singles += [color(*[unit_bits(rng) for _ in range(4)], text=i % 2 == 0) for i in range(100)]
    singles += [color(*[any_bits(rng) for _ in range(4)], text=i % 2 == 0) for i in range(300)]
    nan_triples = [color(x, y, z, half) for x in SPECIAL[20:] for y in SPECIAL[20:]
                   for z in SPECIAL[20:]]
    for op in ('invert', 'inverted', 'brightness', 'hash'):
        for i, c in enumerate(singles):
            case(f'{op}-{i}', {'op': op, 'color': c})
        if op in ('brightness', 'hash'):
            for i, c in enumerate(nan_triples):
                case(f'{op}-nan-{i}', {'op': op, 'color': c})
    return cases


def controls():
    out = []
    good = color('3fe0000000000000', '3fd0000000000000', '3fe8000000000000', '3ff0000000000000')
    half = '3fe0000000000000'

    def malformed(name, inp, message):
        out.append({'request': {'unit': UNIT, 'case': f'malformed-{name}', 'input': inp},
                    'error': {'kind': 'invalid_input', 'message': message}})

    malformed('op', {'op': 'saturate', 'color': good}, 'unknown operation')
    malformed('no-op', {'color': good}, 'expected string: op')
    malformed('op-type', {'op': 3}, 'expected string: op')
    malformed('default-extra', {'op': 'default', 'x': 1}, 'unexpected or missing field')
    malformed('eda-extra', {'op': 'eda_colors', 'color': good}, 'unexpected or missing field')
    malformed('construct-missing', {'op': 'construct', 'r': half, 'g': half, 'b': half},
              'unexpected or missing field')
    malformed('construct-hex', {'op': 'construct', 'r': half, 'g': half, 'b': half,
                                'a': '3FE0000000000000'}, 'invalid hex')
    malformed('construct-short', {'op': 'construct', 'r': half, 'g': half, 'b': '3fe0',
                                  'a': half}, 'invalid hex')
    malformed('construct-type', {'op': 'construct', 'r': 0.5, 'g': half, 'b': half, 'a': half},
              'expected hex')
    malformed('brighten-missing', {'op': 'brighten', 'color': good}, 'unexpected or missing field')
    malformed('darken-extra', {'op': 'darken', 'color': good, 'factor': half, 'alpha': half},
              'unexpected or missing field')
    malformed('factor-type', {'op': 'brightened', 'color': good, 'factor': None}, 'expected hex')
    malformed('alpha-name', {'op': 'with_alpha', 'color': good, 'factor': half},
              'unexpected or missing field')
    malformed('mix-missing', {'op': 'mix', 'color': good, 'factor': half},
              'unexpected or missing field')
    malformed('color-type', {'op': 'invert', 'color': [half, half, half, half]}, 'expected object')
    malformed('color-missing', {'op': 'inverted', 'color': {k: v for k, v in good.items()
                                                            if k != 'text'}},
              'unexpected or missing field')
    malformed('color-extra', {'op': 'hash', 'color': {**good, 'm_text': True}},
              'unexpected or missing field')
    malformed('text-type', {'op': 'brightness', 'color': {**good, 'text': 1}},
              'expected boolean: text')
    malformed('text-before-hex', {'op': 'hash', 'color': {**good, 'r': 'zz', 'text': 'yes'}},
              'expected boolean: text')
    malformed('color-hex', {'op': 'hash', 'color': {**good, 'g': 'zz'}}, 'invalid hex')
    malformed('other-type', {'op': 'mix', 'color': good, 'other': 1, 'factor': half},
              'expected object')
    return out


def render(rows):
    return ''.join(json.dumps(r, separators=(', ', ': ')) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, refusals = build(), controls()
    names = [c['case'] for c in cases] + [c['request']['case'] for c in refusals]
    assert len(set(names)) == len(names), 'duplicate case'
    outputs = {CASES: render(cases), CONTROLS: render(refusals)}
    if args.check:
        for path, text in outputs.items():
            assert path.read_bytes() == text.encode(), f'{path} differs from the generator'
        print(f'{len(cases)} cases and {len(refusals)} controls match')
        return
    for path, text in outputs.items():
        path.write_bytes(text.encode())
    print(f'wrote {len(cases)} cases and {len(refusals)} controls')


if __name__ == '__main__':
    main()
