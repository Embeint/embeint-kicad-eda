#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for unit include.application.ui.p010.

Writes port/cases/<unit>.jsonl (requests for the include/page_info.h, printout.h and logging.h
bodies) and port/oracle/fixtures/include-ui-p010-controls.jsonl (requests both programs must
refuse, with the refusal). No result is written anywhere.

Generation is independent of classification: every request is generated first, in a fixed
order, then classified. A request is a control when its C++ evaluation is undefined (an
int-returning GetWidthIU/GetHeightIU/GetSizeIU whose double product, truncated, is not
representable in int, including NaN and infinite products; a wxPaperSize member value outside
0..127) or when it is malformed. Every other request is a public case. The double product is
computed exactly (fractions.Fraction) and rounded to the nearest double with ties to even, so
classification does not depend on the host's floating point. NaN operands stay bit strings.

Values are IEEE bit strings from fixed lists and from random.Random(SEED) integer bits, so the
output is byte-identical on every host. --check verifies the committed files equal the output.
"""
import argparse
from fractions import Fraction
import json
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.application.ui.p010'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/include-ui-p010-controls.jsonl'
SEED = 20261130
UNDEFINED_CONVERSION = 'undefined: double to int conversion out of range'
UNDEFINED_PAPER = "undefined: wxPaperSize value outside the enumeration's range"
INT32_MIN, INT32_MAX = -2**31, 2**31 - 1


def exact_bits(fraction):
    """The bit string of the double nearest the rational value (ties to even); inf on overflow."""
    if fraction == 0:
        return '0000000000000000'
    sign = 1 if fraction < 0 else 0
    v = -fraction if sign else fraction
    # Find e with 2^e <= v < 2^(e+1).
    e = v.numerator.bit_length() - v.denominator.bit_length()
    if Fraction(2) ** e > v:
        e -= 1
    if e > 1023:
        return ('fff' if sign else '7ff') + '0000000000000'
    if e < -1022:
        scale = Fraction(2) ** 1074  # subnormal: units of 2^-1074
        q = v * scale
        biased = 0
    else:
        q = v / Fraction(2) ** (e - 52)
        biased = e + 1023
    n, r = divmod(q.numerator, q.denominator)
    rem = Fraction(r, q.denominator)
    if rem > Fraction(1, 2) or (rem == Fraction(1, 2) and n % 2 == 1):
        n += 1
    if biased == 0:
        bits = n  # may carry into the least normal exponent, which the encoding absorbs
    else:
        if n == 2**53:
            n //= 2
            biased += 1
        if biased > 2046:
            return ('fff' if sign else '7ff') + '0000000000000'
        bits = (biased << 52) | (n - 2**52)
    return f'{(sign << 63) | bits:016x}'


def value_of(bits):
    """The exact rational value of a finite bit string, 'inf'/'-inf', or None for a NaN."""
    raw = int(bits, 16)
    sign = -1 if raw >> 63 else 1
    exponent = (raw >> 52) & 0x7ff
    mantissa = raw & (2**52 - 1)
    if exponent == 0x7ff:
        return None if mantissa else ('inf' if sign > 0 else '-inf')
    if exponent == 0:
        return sign * Fraction(mantissa, 2**1074)
    return sign * Fraction(2**52 + mantissa) * Fraction(2) ** (exponent - 1075)


def product_defined(a_bits, b_bits):
    """Whether the double a * b, converted to int, is defined."""
    a, b = value_of(a_bits), value_of(b_bits)
    if a is None or b is None:
        return False
    if isinstance(a, str) or isinstance(b, str):
        return False  # infinite or NaN (inf * 0)
    rounded = value_of(exact_bits(a * b))
    if isinstance(rounded, str) or rounded is None:
        return False
    return -2147483649 < rounded < 2147483648


def bits_of(x):
    return struct.pack('>d', x).hex()


SPECIAL = [
    '0000000000000000', '8000000000000000', '3ff0000000000000', 'bff0000000000000',
    '0000000000000001', '8000000000000001', '0010000000000000', '7fefffffffffffff',
    'ffefffffffffffff', '7ff0000000000000', 'fff0000000000000', '7ff8000000000000',
    'fff8000000000000', '7ff0000000000001', 'fff4000000000123', '7ffc00000000abcd',
    bits_of(16535.0), bits_of(11693.0), bits_of(11000.0), bits_of(8500.0), bits_of(17000.0),
    bits_of(48000.0), bits_of(120000.0), bits_of(1000.0), bits_of(10.0), bits_of(0.1),
    bits_of(25.4), bits_of(2147483647.0), bits_of(2147483648.0), bits_of(-2147483648.0),
    bits_of(-2147483649.0), bits_of(2147483647.75), bits_of(-2147483648.75), bits_of(1e300),
]
SCALES = [bits_of(25400.0), bits_of(254000.0), bits_of(10.0), bits_of(1.0), bits_of(0.0),
          bits_of(-1.0), bits_of(1e-3), bits_of(42.5), '7ff0000000000000', '7ff8000000000000',
          bits_of(1e6), bits_of(-25400.0), '8000000000000000']
TYPES = list(range(16)) + [-1, 16, 99, INT32_MIN, INT32_MAX]
PAPERS = [0, 1, 8, 9, 66, 118, 119, 127]
DESCRIPTIONS = [[], [65, 52, 32, 50, 49, 48], [0], [0x263a, -1, 0x10ffff, 0x7fffffff, INT32_MIN],
                [0xd800], [85, 115, 101, 114]]
NAMES = [[65, 52], [97, 52], [85, 83, 76, 101, 116, 116, 101, 114], [117, 115, 101, 114],
         [71, 69, 82, 66, 69, 82], [98, 111, 103, 117, 115], [], [0xe4], [65, 52, 0]]


def request(case, inp):
    return {'unit': UNIT, 'case': case, 'input': inp}


def generate(rng):
    """Every request, in a fixed order, as (case, input, refusal_or_None for malformed)."""
    out = []

    def add(case, inp, malformed=None):
        out.append((case, inp, malformed))

    def rbits():
        return f'{rng.getrandbits(64):016x}'

    def rfinite(limit):
        # A random double in (-limit, limit) with 53 bits of resolution, exactly.
        return exact_bits(Fraction(rng.randrange(-2**53, 2**53), 2**53) * Fraction(limit))

    def page(i, width=None, height=None):
        return {'type': TYPES[i % len(TYPES)],
                'width': width if width is not None else SPECIAL[i % len(SPECIAL)],
                'height': height if height is not None else SPECIAL[(i * 7 + 3) % len(SPECIAL)],
                'portrait': i % 3 == 1, 'paper_id': PAPERS[i % len(PAPERS)],
                'description': DESCRIPTIONS[i % len(DESCRIPTIONS)]}

    add('constants', {'op': 'page_constants'})
    getters = ['get_type', 'get_page_format_description', 'is_default', 'is_portrait',
               'get_wx_orientation', 'get_paper_id', 'get_width_mils', 'get_width_mm',
               'get_height_mils', 'get_height_mm', 'get_size_mils']
    for i in range(48):
        p = page(i) if i < 40 else page(i, rbits(), rbits())
        for call in getters:
            add(f'page-{i:02d}-{call}', {'op': 'page', 'page': p, 'call': call, 'arg': None})
    # IsDefault's two conditions on every type and orientation.
    for t in TYPES:
        for portrait in (False, True):
            p = {'type': t, 'width': bits_of(1.0), 'height': bits_of(2.0), 'portrait': portrait,
                 'paper_id': 0, 'description': []}
            add(f'default-{t}-{int(portrait)}', {'op': 'page', 'page': p, 'call': 'is_default',
                                                 'arg': None})
    # Millimetres of random finite and random-bit sizes.
    for i in range(40):
        p = page(i, rfinite(1e6) if i % 2 else rbits(), rfinite(1e300))
        for call in ('get_width_mm', 'get_height_mm'):
            add(f'mm-{i:02d}-{call}', {'op': 'page', 'page': p, 'call': call, 'arg': None})
    # Internal units: every special size with every scale, then random ones near the limits.
    for i, size in enumerate(SPECIAL):
        for j, scale in enumerate(SCALES):
            p = page(i, size, SPECIAL[(i + j) % len(SPECIAL)])
            for call in ('get_width_iu', 'get_height_iu', 'get_size_iu'):
                add(f'iu-{i:02d}-{j:02d}-{call}', {'op': 'page', 'page': p, 'call': call,
                                                    'arg': scale})
    for i in range(60):
        limit = [2.0**31, 2.0**31 + 2, 1e5, 2.0**40][i % 4]
        p = page(i, rfinite(limit), rfinite(limit))
        scale = [bits_of(1.0), rfinite(4.0), bits_of(-1.0)][i % 3]
        for call in ('get_width_iu', 'get_height_iu', 'get_size_iu'):
            add(f'iu-random-{i:02d}-{call}', {'op': 'page', 'page': p, 'call': call,
                                               'arg': scale})
    # The setters whose continuation is page_info.cpp (deferred in Rust, genuine in C++).
    for i in range(24):
        p = page(i, SPECIAL[(i * 5) % len(SPECIAL)], SPECIAL[(i * 3) % len(SPECIAL)])
        v = SPECIAL[(i * 11 + 1) % len(SPECIAL)] if i < 16 else rfinite(1e4)
        for call in ('set_width_mm', 'set_height_mm', 'set_width_mils', 'set_height_mils'):
            add(f'set-{i:02d}-{call}', {'op': 'page', 'page': p, 'call': call, 'arg': v})
    for i, t in enumerate(TYPES):
        add(f'set-type-{i:02d}', {'op': 'page', 'page': page(i), 'call': 'set_type',
                                  'arg': {'type': t, 'portrait': i % 2 == 0}})
    for i, name in enumerate(NAMES):
        add(f'set-type-str-{i:02d}', {'op': 'page', 'page': page(i), 'call': 'set_type_str',
                                      'arg': {'name': name, 'portrait': i % 2 == 1}})
    for i in range(8):
        for call, arg in (('get_type_as_string', None), ('is_custom', None),
                          ('set_portrait', i % 2 == 0)):
            add(f'deferred-{i:02d}-{call}', {'op': 'page', 'page': page(i * 3), 'call': call,
                                             'arg': arg})
    add('new-default', {'op': 'page_new_default'})
    for i, t in enumerate(TYPES):
        add(f'new-{i:02d}', {'op': 'page_new', 'type': t, 'portrait': i % 2 == 1})
    for i in range(6):
        add(f'with-size-{i:02d}', {'op': 'page_with_size', 'width': SPECIAL[i * 5],
                                   'height': SPECIAL[i * 3 + 1], 'type': TYPES[i * 3],
                                   'paper_id': PAPERS[i], 'description': DESCRIPTIONS[i]})
    # The custom size statics.
    for i in range(12):
        statics = {'user_width': SPECIAL[i], 'user_height': SPECIAL[(i * 5 + 2) % len(SPECIAL)]}
        for call in ('get_custom_width_mils', 'get_custom_height_mils'):
            add(f'statics-{i:02d}-{call}', {'op': 'page_statics', 'statics': statics,
                                            'call': call, 'arg': None})
    for call in ('get_custom_width_mils', 'get_custom_height_mils'):
        add(f'statics-initial-{call}', {'op': 'page_statics', 'statics': None, 'call': call,
                                        'arg': None})
    for i, v in enumerate([bits_of(5.0), bits_of(10.0), bits_of(12345.5), '7ff8000000000000']):
        for call in ('set_custom_width_mils', 'set_custom_height_mils'):
            add(f'statics-set-{i:02d}-{call}', {'op': 'page_statics',
                                                'statics': None if i % 2 else
                                                {'user_width': bits_of(1.0),
                                                 'user_height': bits_of(2.0)},
                                                'call': call, 'arg': v})
    # PRINTOUT_SETTINGS.
    writes = [{}, {'title_block': True}, {'title_block': False, 'scale': bits_of(0.5)},
              {'scale': '7ff8000000000001', 'black_white': False, 'page_count': INT32_MIN,
               'background': True, 'color_settings': 3},
              {'page_count': INT32_MAX, 'color_settings': None, 'title_block': True},
              {'color_settings': 0, 'scale': 'fff0000000000000'}]
    for i, w in enumerate(writes):
        for call in ('construct', 'print_border_and_title_block', 'destroy'):
            add(f'printout-{i:02d}-{call}', {'op': 'printout', 'page': page(i * 5), 'writes': w,
                                             'call': call})
    # WX_LOG_TRACE_ONLY.
    levels = [0, 1, 2, 3, 4, 5, 6, 7, 8, 100, 10000, 2**32 + 7, 2**63, 2**64 - 1, 7]
    add('log-none', {'op': 'log_trace_only', 'records': []})
    for i, level in enumerate(levels):
        add(f'log-{i:02d}', {'op': 'log_trace_only',
                             'records': [{'level': level, 'msg': NAMES[i % len(NAMES)],
                                          'info': i % 4}]})
    for i in range(6):
        records = [{'level': levels[rng.randrange(len(levels))],
                    'msg': DESCRIPTIONS[rng.randrange(len(DESCRIPTIONS))],
                    'info': rng.randrange(4)} for _ in range(rng.randrange(1, 17))]
        add(f'log-mixed-{i:02d}', {'op': 'log_trace_only', 'records': records})

    # Malformed requests (controls with the adapters' refusal).
    good = page(2, bits_of(1.0), bits_of(2.0))
    m = [
        ('op-missing', {'call': 'get_type'}, 'expected string: op'),
        ('op-type', {'op': 1}, 'expected string: op'),
        ('op-unknown', {'op': 'pages'}, 'unknown operation'),
        ('page-extra', {'op': 'page', 'page': good, 'call': 'get_type', 'arg': None, 'x': 1},
         'unexpected or missing field'),
        ('page-not-object', {'op': 'page', 'page': [], 'call': 'get_type', 'arg': None},
         'expected object'),
        ('page-type-float', {'op': 'page', 'page': {**good, 'type': 1.5}, 'call': 'get_type',
                             'arg': None}, 'expected integer: type'),
        ('page-type-range', {'op': 'page', 'page': {**good, 'type': 2**31}, 'call': 'get_type',
                             'arg': None}, 'expected integer: type'),
        ('page-width-upper', {'op': 'page', 'page': {**good, 'width': '3FF0000000000000'},
                              'call': 'get_type', 'arg': None}, 'expected bits: width'),
        ('page-height-short', {'op': 'page', 'page': {**good, 'height': '3ff0'},
                               'call': 'get_type', 'arg': None}, 'expected bits: height'),
        ('page-portrait', {'op': 'page', 'page': {**good, 'portrait': 1}, 'call': 'get_type',
                           'arg': None}, 'expected bool: portrait'),
        ('page-paper-float', {'op': 'page', 'page': {**good, 'paper_id': 1.0},
                              'call': 'get_type', 'arg': None}, 'expected integer: paper_id'),
        ('page-paper-huge', {'op': 'page', 'page': {**good, 'paper_id': 2**63},
                             'call': 'get_type', 'arg': None}, 'expected integer: paper_id'),
        ('page-description', {'op': 'page', 'page': {**good, 'description': 'A4'},
                              'call': 'get_type', 'arg': None}, 'expected units: description'),
        ('page-description-unit', {'op': 'page', 'page': {**good, 'description': [2**31]},
                                   'call': 'get_type', 'arg': None},
         'expected integer: description'),
        ('page-description-long', {'op': 'page', 'page': {**good, 'description': [65] * 4097},
                                   'call': 'get_type', 'arg': None},
         'expected units: description'),
        ('page-call-type', {'op': 'page', 'page': good, 'call': 3, 'arg': None},
         'expected string: call'),
        ('page-call-unknown', {'op': 'page', 'page': good, 'call': 'set_size', 'arg': None},
         'unknown call'),
        ('page-page-before-call', {'op': 'page', 'page': {**good, 'portrait': None},
                                   'call': 'set_size', 'arg': None}, 'expected bool: portrait'),
        ('page-arg-unexpected', {'op': 'page', 'page': good, 'call': 'is_default', 'arg': 0},
         'expected null: arg'),
        ('page-arg-missing', {'op': 'page', 'page': good, 'call': 'get_width_iu', 'arg': None},
         'expected bits: arg'),
        ('page-set-type-arg', {'op': 'page', 'page': good, 'call': 'set_type', 'arg': 3},
         'expected object'),
        ('page-set-type-portrait', {'op': 'page', 'page': good, 'call': 'set_type',
                                    'arg': {'type': 1, 'portrait': 'yes'}},
         'expected bool: portrait'),
        ('page-set-type-str-name', {'op': 'page', 'page': good, 'call': 'set_type_str',
                                    'arg': {'name': 'A4', 'portrait': False}},
         'expected units: name'),
        ('page-set-portrait', {'op': 'page', 'page': good, 'call': 'set_portrait', 'arg': None},
         'expected bool: arg'),
        ('new-extra', {'op': 'page_new_default', 'type': 1}, 'unexpected or missing field'),
        ('new-type', {'op': 'page_new', 'type': '1', 'portrait': False},
         'expected integer: type'),
        ('with-size-paper', {'op': 'page_with_size', 'width': bits_of(1.0),
                             'height': bits_of(1.0), 'type': 0, 'paper_id': 200,
                             'description': []}, UNDEFINED_PAPER),
        ('statics-call', {'op': 'page_statics', 'statics': {'user_width': 1}, 'call': 4,
                          'arg': None}, 'expected string: call'),
        ('statics-shape', {'op': 'page_statics', 'statics': {'user_width': bits_of(1.0)},
                           'call': 'get_custom_width_mils', 'arg': None},
         'unexpected or missing field'),
        ('statics-arg', {'op': 'page_statics', 'statics': None,
                         'call': 'get_custom_height_mils', 'arg': bits_of(1.0)},
         'expected null: arg'),
        ('statics-set-arg', {'op': 'page_statics', 'statics': None,
                             'call': 'set_custom_width_mils', 'arg': None},
         'expected bits: arg'),
        ('statics-unknown', {'op': 'page_statics', 'statics': None, 'call': 'reset',
                             'arg': None}, 'unknown call'),
        ('constants-extra', {'op': 'page_constants', 'x': None}, 'unexpected or missing field'),
        ('printout-writes', {'op': 'printout', 'page': good, 'writes': [], 'call': 'construct'},
         'expected object: writes'),
        ('printout-write-unknown', {'op': 'printout', 'page': good,
                                    'writes': {'zoom': 1, 'margin': 2, 'scale': 'x'},
                                    'call': 'construct'}, 'unknown write: margin'),
        ('printout-write-scale', {'op': 'printout', 'page': good,
                                  'writes': {'scale': 1.0, 'title_block': 'x'},
                                  'call': 'construct'}, 'expected bits: scale'),
        ('printout-write-count', {'op': 'printout', 'page': good,
                                  'writes': {'page_count': -2**31 - 1}, 'call': 'construct'},
         'expected integer: page_count'),
        ('printout-write-color', {'op': 'printout', 'page': good,
                                  'writes': {'color_settings': 4}, 'call': 'destroy'},
         'expected integer: color_settings'),
        ('printout-call', {'op': 'printout', 'page': good, 'writes': {'background': True},
                           'call': 'save'}, 'unknown call'),
        ('printout-writes-before-call', {'op': 'printout', 'page': good,
                                         'writes': {'background': 0}, 'call': 'save'},
         'expected bool: background'),
        ('log-records', {'op': 'log_trace_only', 'records': {}}, 'expected 0 to 16 records'),
        ('log-records-long', {'op': 'log_trace_only',
                              'records': [{'level': 7, 'msg': [], 'info': 0}] * 17},
         'expected 0 to 16 records'),
        ('log-level-negative', {'op': 'log_trace_only',
                                'records': [{'level': -1, 'msg': [], 'info': 0}]},
         'expected unsigned: level'),
        ('log-level-huge', {'op': 'log_trace_only',
                            'records': [{'level': 2**64, 'msg': [], 'info': 0}]},
         'expected unsigned: level'),
        ('log-info', {'op': 'log_trace_only', 'records': [{'level': 7, 'msg': [], 'info': 4}]},
         'expected integer: info'),
        ('log-msg', {'op': 'log_trace_only', 'records': [{'level': 7, 'msg': None, 'info': 0}]},
         'expected units: msg'),
        ('log-record-extra', {'op': 'log_trace_only',
                              'records': [{'level': 7, 'msg': [], 'info': 0, 'x': 1}]},
         'unexpected or missing field'),
    ]
    for case, inp, refusal in m:
        add('malformed-' + case, inp, refusal)
    # Undefined member values.
    for paper in (-1, 128, 255, 2**40):
        add(f'paper-{paper}', {'op': 'page', 'page': {**good, 'paper_id': paper},
                               'call': 'get_paper_id', 'arg': None})
    return out


def classify(inp):
    """The refusal of a well-formed request whose evaluation is undefined, else None."""
    page = inp.get('page')
    if isinstance(page, dict) and isinstance(page.get('paper_id'), int):
        if not 0 <= page['paper_id'] <= 127:
            return UNDEFINED_PAPER
    if inp.get('op') == 'page' and inp.get('call') in ('get_width_iu', 'get_height_iu',
                                                        'get_size_iu'):
        scale = inp['arg']
        if inp['call'] != 'get_height_iu' and not product_defined(scale, page['width']):
            return UNDEFINED_CONVERSION
        if inp['call'] != 'get_width_iu' and not product_defined(scale, page['height']):
            return UNDEFINED_CONVERSION
    return None


def build():
    cases, controls = [], []
    for case, inp, malformed in generate(random.Random(SEED)):
        refusal = malformed if malformed is not None else classify(inp)
        if refusal is None:
            cases.append(request(case, inp))
        else:
            controls.append({'request': request(case, inp),
                             'error': {'kind': 'invalid_input', 'message': refusal}})
    return cases, controls


def render(rows):
    return ''.join(json.dumps(r, separators=(', ', ': ')) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, refusals = build()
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
