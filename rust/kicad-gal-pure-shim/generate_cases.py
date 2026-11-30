#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the include/gal pure header unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/gal-pure-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined pinned evaluation or a malformed input). No result is written anywhere,
and the split never consults either program.

The header bodies evaluate no arithmetic: they construct, copy, assign and return values and
dispatch virtual calls. The only evaluations that are not defined for every decodable input
are a RENDER_TARGET formed from an int outside 0..7 (the unscoped enumeration's values; the
scoped enumerations take every int) and a PRINT_CONTEXT member called through the null
pointer GetPrintCtx() returned; the split classifies those from the request alone. Doubles are
written as IEEE bit patterns chosen as integers, so no floating point value is evaluated and
the output is identical on every host.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.gal.application.pure.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/gal-pure-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
UINT_MAX = 2**32 - 1
LIMIT = 4096
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined gal operation'}
SEED = 20261130

ENUM_SIZES = {'RENDER_TARGET': 5, 'KICURSOR': 55, 'GRID_STYLE': 3, 'GAL_ANTIALIASING_MODE': 3,
              'GRID_SNAPPING': 3, 'CROSS_HAIR_MODE': 3}
EDGE_INTS = [0, 1, -1, 2, 3, 7, -7, 55, 1000, INT_MIN, INT_MIN + 1, INT_MAX, INT_MAX - 1]
EDGE_UNSIGNED = [0, 1, 2, 255, 256, 1920, 1080, 65535, 65536, 2**31 - 1, 2**31, UINT_MAX - 1,
                 UINT_MAX]
# IEEE double bit patterns: zeros, ones, limits, subnormals, infinities and NaNs with signs
# and payloads (every value only travels by copy, so each pattern must arrive unchanged).
EDGE_BITS = [
    0x0000000000000000, 0x8000000000000000, 0x3ff0000000000000, 0xbff0000000000000,
    0x3fe0000000000000, 0x4000000000000000, 0x4052000000000000, 0x4082c00000000000,
    0x7fefffffffffffff, 0xffefffffffffffff, 0x0010000000000000, 0x000fffffffffffff,
    0x0000000000000001, 0x8000000000000001, 0x7ff0000000000000, 0xfff0000000000000,
    0x7ff8000000000000, 0xfff8000000000000, 0x7ff8000000000123, 0x7ff0000000000001,
    0xfff4000000000abc, 0x3fb999999999999a,
]


def hexbits(v):
    return f'{v:016x}'


def build():
    rng = random.Random(SEED)
    cases, controls = [], []

    def add(name, inp):
        cases.append({'unit': UNIT, 'case': name, 'input': inp})

    def control(name, inp, error):
        controls.append({'request': {'unit': UNIT, 'case': name, 'input': inp}, 'error': error})

    def malformed(name, inp, message):
        control(f'control-{name}', inp, {'kind': 'invalid_input', 'message': message})

    def rand_int():
        return rng.choice(EDGE_INTS) if rng.randrange(3) == 0 else rng.randrange(INT_MIN, INT_MAX + 1)

    def rand_unsigned():
        return rng.choice(EDGE_UNSIGNED) if rng.randrange(3) == 0 else rng.randrange(UINT_MAX + 1)

    def rand_bits():
        return hexbits(rng.choice(EDGE_BITS) if rng.randrange(2) == 0 else rng.getrandbits(64))

    def rand_small_enum():
        return rng.choice([0, 1, 2, 3, -1]) if rng.randrange(4) else rand_int()

    # constants
    add('constants', {'op': 'constants'})

    # enum: every enumerator, the neighbours and limits of each enumeration, random ints.
    for name, size in ENUM_SIZES.items():
        values = list(range(size)) + [-1, size, size + 1] + EDGE_INTS
        if name == 'RENDER_TARGET':
            values = list(range(8))
        else:
            values += [rng.randrange(INT_MIN, INT_MAX + 1) for _ in range(8)]
        seen = set()
        for value in values:
            if value in seen:
                continue
            seen.add(value)
            add(f'enum-{name}-{value}', {'op': 'enum', 'enum': name, 'value': value})
    for value in [-1, 8, 9, 100, INT_MIN, INT_MAX]:
        control(f'control-enum-RENDER_TARGET-{value}',
                {'op': 'enum', 'enum': 'RENDER_TARGET', 'value': value}, UNDEFINED)

    # cursor_default: GetCursor( aCursor ) with the default aHiDPI, every enumerator and others.
    for value in list(range(55)) + [-1, 55, 1000, INT_MIN, INT_MAX]:
        add(f'cursor-default-{value}', {'op': 'cursor_default', 'cursor': value})

    # observer
    add('observer', {'op': 'observer'})

    # compositor
    def compositor_step(kind):
        if kind in ('size', 'initialize', 'begin', 'present'):
            return {'op': kind}
        if kind in ('set_size', 'resize'):
            return {'op': kind, 'width': rand_unsigned(), 'height': rand_unsigned()}
        if kind in ('create_buffer', 'get_buffer'):
            return {'op': kind, 'reply': rand_unsigned()}
        if kind in ('set_buffer', 'draw_buffer'):
            return {'op': kind, 'handle': rand_unsigned()}
        return {'op': 'clear_buffer', 'color': [rand_bits() for _ in range(4)]}

    compositor_kinds = ['size', 'set_size', 'initialize', 'resize', 'create_buffer',
                        'get_buffer', 'set_buffer', 'clear_buffer', 'begin', 'draw_buffer',
                        'present']
    add('compositor-empty', {'op': 'compositor', 'steps': []})
    for kind in compositor_kinds:
        add(f'compositor-{kind}', {'op': 'compositor', 'steps': [compositor_step(kind)]})
    for value in EDGE_UNSIGNED:
        add(f'compositor-edges-{value}', {'op': 'compositor', 'steps': [
            {'op': 'set_size', 'width': value, 'height': UINT_MAX - value}, {'op': 'size'},
            {'op': 'resize', 'width': value, 'height': value},
            {'op': 'create_buffer', 'reply': value}, {'op': 'get_buffer', 'reply': value},
            {'op': 'set_buffer', 'handle': value}, {'op': 'draw_buffer', 'handle': value},
            {'op': 'size'}]})
    for index, b in enumerate(EDGE_BITS):
        add(f'compositor-color-{index:02d}', {'op': 'compositor', 'steps': [
            {'op': 'clear_buffer', 'color': [hexbits(b), hexbits(b ^ 0x8000000000000000),
                                             hexbits(EDGE_BITS[(index + 1) % len(EDGE_BITS)]),
                                             hexbits(b)]}]})
    # A typical frame: what the OpenGL and Cairo GALs call per redraw.
    add('compositor-frame', {'op': 'compositor', 'steps': [
        {'op': 'initialize'}, {'op': 'resize', 'width': 1920, 'height': 1080},
        {'op': 'set_size', 'width': 1920, 'height': 1080},
        {'op': 'create_buffer', 'reply': 1}, {'op': 'create_buffer', 'reply': 2},
        {'op': 'begin'}, {'op': 'set_buffer', 'handle': 1},
        {'op': 'clear_buffer', 'color': [hexbits(0), hexbits(0), hexbits(0),
                                         hexbits(0x3ff0000000000000)]},
        {'op': 'get_buffer', 'reply': 1}, {'op': 'set_buffer', 'handle': 0},
        {'op': 'draw_buffer', 'handle': 1}, {'op': 'draw_buffer', 'handle': 2},
        {'op': 'present'}, {'op': 'size'}]})
    for index in range(120):
        length = rng.randrange(1, 41)
        add(f'compositor-random-{index:03d}', {'op': 'compositor', 'steps': [
            compositor_step(rng.choice(compositor_kinds)) for _ in range(length)]})
    add('compositor-limit', {'op': 'compositor', 'steps': [
        compositor_step(compositor_kinds[i % len(compositor_kinds)]) for i in range(LIMIT)]})

    # display_options
    def members():
        return {'antialiasing_mode': rand_small_enum(), 'grid_style': rand_small_enum(),
                'grid_snapping': rand_small_enum(), 'grid_line_width': rand_bits(),
                'grid_min_spacing': rand_bits(), 'grid_show_major': rng.randrange(2) == 1,
                'axes_enabled': rng.randrange(2) == 1, 'cross_hair_mode': rand_small_enum(),
                'force_display_cursor': rng.randrange(2) == 1, 'scale_factor': rand_bits()}

    def options_step():
        kind = rng.randrange(3)
        if kind == 0:
            return {'op': 'set_cursor_mode', 'mode': rand_small_enum()}
        return {'op': 'get_cursor_mode'} if kind == 1 else {'op': 'snapshot'}

    # The values the pinned constructor gives, assigned explicitly.
    defaults = {'antialiasing_mode': 0, 'grid_style': 0, 'grid_snapping': 0,
                'grid_line_width': hexbits(0x3ff0000000000000),
                'grid_min_spacing': hexbits(0x4024000000000000), 'grid_show_major': True,
                'axes_enabled': False, 'cross_hair_mode': 0, 'force_display_cursor': False,
                'scale_factor': hexbits(0x3ff0000000000000)}
    add('display-options-empty', {'op': 'display_options', 'members': defaults, 'steps': []})
    add('display-options-modes', {'op': 'display_options', 'members': defaults, 'steps': [
        step for mode in [0, 1, 2, 3, -1, INT_MIN, INT_MAX]
        for step in ({'op': 'set_cursor_mode', 'mode': mode}, {'op': 'get_cursor_mode'})]})
    for index, b in enumerate(EDGE_BITS):
        m = dict(defaults)
        m.update(grid_line_width=hexbits(b), grid_min_spacing=hexbits(b ^ 0x8000000000000000),
                 scale_factor=hexbits(b))
        add(f'display-options-bits-{index:02d}', {'op': 'display_options', 'members': m,
                                                   'steps': [{'op': 'snapshot'}]})
    for value in EDGE_INTS:
        m = {'antialiasing_mode': value, 'grid_style': value, 'grid_snapping': value,
             'grid_line_width': hexbits(0), 'grid_min_spacing': hexbits(0),
             'grid_show_major': False, 'axes_enabled': True, 'cross_hair_mode': value,
             'force_display_cursor': True, 'scale_factor': hexbits(0x4000000000000000)}
        add(f'display-options-enums-{value}', {'op': 'display_options', 'members': m,
                                                'steps': [{'op': 'get_cursor_mode'},
                                                          {'op': 'set_cursor_mode', 'mode': 1},
                                                          {'op': 'snapshot'}]})
    for index in range(120):
        length = rng.randrange(0, 31)
        add(f'display-options-random-{index:03d}', {
            'op': 'display_options', 'members': members(),
            'steps': [options_step() for _ in range(length)]})
    add('display-options-limit', {'op': 'display_options', 'members': defaults, 'steps': [
        {'op': 'set_cursor_mode', 'mode': i - 2048} if i % 2 == 0 else {'op': 'get_cursor_mode'}
        for i in range(LIMIT)]})

    # print
    def print_step(context):
        kinds = ['get_gal', 'get_print_ctx', 'set_native_paper_size', 'set_sheet_size']
        if context:
            kinds += ['get_native_dpi', 'has_native_landscape_rotation']
        kind = rng.choice(kinds)
        if kind in ('get_gal', 'get_print_ctx'):
            return {'op': kind}
        if kind == 'set_native_paper_size':
            return {'op': kind, 'size': [rand_bits(), rand_bits()],
                    'rotate': rng.randrange(2) == 1}
        if kind == 'set_sheet_size':
            return {'op': kind, 'size': [rand_bits(), rand_bits()]}
        if kind == 'get_native_dpi':
            return {'op': kind, 'reply': rand_bits()}
        return {'op': kind, 'reply': rng.randrange(2) == 1}

    for context in (False, True):
        tag = 'context' if context else 'no-context'
        add(f'print-{tag}-empty', {'op': 'print', 'context': context, 'steps': []})
        add(f'print-{tag}-ctx', {'op': 'print', 'context': context, 'steps': [
            {'op': 'get_gal'}, {'op': 'get_print_ctx'}]})
    # A typical print setup: A4 landscape on a 600 dpi printer that rotates natively.
    a4 = [hexbits(0x402762c58b162c59), hexbits(0x4020891224489123)]  # 297 / 25.4, 210 / 25.4
    add('print-context-setup', {'op': 'print', 'context': True, 'steps': [
        {'op': 'get_print_ctx'}, {'op': 'get_native_dpi', 'reply': hexbits(0x4082c00000000000)},
        {'op': 'has_native_landscape_rotation', 'reply': True},
        {'op': 'set_native_paper_size', 'size': a4, 'rotate': True},
        {'op': 'set_sheet_size', 'size': a4}, {'op': 'get_gal'}]})
    for index, b in enumerate(EDGE_BITS):
        add(f'print-bits-{index:02d}', {'op': 'print', 'context': True, 'steps': [
            {'op': 'get_native_dpi', 'reply': hexbits(b)},
            {'op': 'set_native_paper_size', 'size': [hexbits(b), hexbits(b ^ 1)],
             'rotate': index % 2 == 0},
            {'op': 'set_sheet_size', 'size': [hexbits(b ^ 0x8000000000000000), hexbits(b)]}]})
    for index in range(120):
        context = rng.randrange(2) == 1
        length = rng.randrange(1, 31)
        add(f'print-random-{index:03d}', {'op': 'print', 'context': context,
                                          'steps': [print_step(context) for _ in range(length)]})
    add('print-limit', {'op': 'print', 'context': True, 'steps': [
        {'op': 'has_native_landscape_rotation', 'reply': i % 3 == 0} for i in range(LIMIT)]})

    # Undefined: a PRINT_CONTEXT member through the null GetPrintCtx().
    for kind, reply in (('get_native_dpi', hexbits(0x4052000000000000)),
                        ('has_native_landscape_rotation', True)):
        control(f'control-print-null-{kind}', {'op': 'print', 'context': False,
                                               'steps': [{'op': kind, 'reply': reply}]},
                UNDEFINED)
        control(f'control-print-null-{kind}-after-steps', {
            'op': 'print', 'context': False,
            'steps': [{'op': 'get_gal'}, {'op': 'set_sheet_size', 'size': a4},
                      {'op': kind, 'reply': reply}]}, UNDEFINED)

    # Malformed requests.
    malformed('unknown-op', {'op': 'nope'}, 'unknown operation')
    malformed('missing-op', {'steps': []}, 'expected op string')
    malformed('op-type', {'op': 3}, 'expected op string')
    malformed('constants-extra', {'op': 'constants', 'x': 1}, 'unexpected or missing field')
    malformed('enum-unknown', {'op': 'enum', 'enum': 'NOPE', 'value': 0}, 'unknown enumeration')
    malformed('enum-name-type', {'op': 'enum', 'enum': 1, 'value': 0},
              'expected enumeration name')
    malformed('enum-value-range', {'op': 'enum', 'enum': 'KICURSOR', 'value': INT_MAX + 1},
              'integer out of range')
    malformed('enum-value-float', {'op': 'enum', 'enum': 'KICURSOR', 'value': 1.5},
              'integer out of range')
    malformed('enum-missing', {'op': 'enum', 'enum': 'KICURSOR'}, 'unexpected or missing field')
    malformed('cursor-range', {'op': 'cursor_default', 'cursor': INT_MIN - 1},
              'integer out of range')
    malformed('cursor-bool', {'op': 'cursor_default', 'cursor': True}, 'integer out of range')
    malformed('observer-extra', {'op': 'observer', 'steps': []}, 'unexpected or missing field')
    malformed('compositor-steps-type', {'op': 'compositor', 'steps': {}}, 'expected array')
    malformed('compositor-too-many', {'op': 'compositor', 'steps': [{'op': 'size'}] * (LIMIT + 1)},
              'too many steps')
    malformed('compositor-step-type', {'op': 'compositor', 'steps': [1]}, 'expected object')
    malformed('compositor-step-op', {'op': 'compositor', 'steps': [{'op': 'nope'}]},
              'unknown operation')
    malformed('compositor-negative', {'op': 'compositor', 'steps': [
        {'op': 'resize', 'width': -1, 'height': 0}]}, 'integer out of range')
    malformed('compositor-too-wide', {'op': 'compositor', 'steps': [
        {'op': 'set_size', 'width': 0, 'height': UINT_MAX + 1}]}, 'integer out of range')
    malformed('compositor-handle-huge', {'op': 'compositor', 'steps': [
        {'op': 'draw_buffer', 'handle': 2**64 - 1}]}, 'integer out of range')
    malformed('compositor-reply-missing', {'op': 'compositor', 'steps': [
        {'op': 'create_buffer'}]}, 'unexpected or missing field')
    malformed('compositor-color-short', {'op': 'compositor', 'steps': [
        {'op': 'clear_buffer', 'color': [hexbits(0)] * 3}]}, 'expected four components')
    malformed('compositor-color-hex', {'op': 'compositor', 'steps': [
        {'op': 'clear_buffer', 'color': [hexbits(0)] * 3 + ['3FF0000000000000']}]},
        'invalid hex')
    malformed('compositor-color-type', {'op': 'compositor', 'steps': [
        {'op': 'clear_buffer', 'color': [0, 0, 0, 0]}]}, 'expected hex')
    malformed('compositor-after-steps', {'op': 'compositor', 'steps': [
        {'op': 'initialize'}, {'op': 'size'}, {'op': 'present', 'x': 0}]},
        'unexpected or missing field')
    malformed('options-members-type', {'op': 'display_options', 'members': [], 'steps': []},
              'expected object')
    missing = dict(defaults)
    del missing['scale_factor']
    malformed('options-members-missing', {'op': 'display_options', 'members': missing,
                                          'steps': []}, 'unexpected or missing field')
    bad = dict(defaults, grid_show_major=1)
    malformed('options-bool', {'op': 'display_options', 'members': bad, 'steps': []},
              'expected bool')
    bad = dict(defaults, cross_hair_mode=INT_MAX + 1)
    malformed('options-int', {'op': 'display_options', 'members': bad, 'steps': []},
              'integer out of range')
    bad = dict(defaults, scale_factor='1')
    malformed('options-hex', {'op': 'display_options', 'members': bad, 'steps': []},
              'invalid hex')
    malformed('options-steps-type', {'op': 'display_options', 'members': defaults,
                                     'steps': None}, 'expected array')
    malformed('options-mode', {'op': 'display_options', 'members': defaults, 'steps': [
        {'op': 'get_cursor_mode'}, {'op': 'set_cursor_mode', 'mode': 'x'}]},
        'integer out of range')
    malformed('options-step-op', {'op': 'display_options', 'members': defaults, 'steps': [
        {'op': 'notify_changed'}]}, 'unknown operation')
    malformed('print-context-type', {'op': 'print', 'context': 0, 'steps': []}, 'expected bool')
    malformed('print-size-short', {'op': 'print', 'context': True, 'steps': [
        {'op': 'set_sheet_size', 'size': [hexbits(0)]}]}, 'expected two components')
    malformed('print-rotate-type', {'op': 'print', 'context': True, 'steps': [
        {'op': 'set_native_paper_size', 'size': a4, 'rotate': None}]}, 'expected bool')
    malformed('print-reply-type', {'op': 'print', 'context': True, 'steps': [
        {'op': 'has_native_landscape_rotation', 'reply': 'yes'}]}, 'expected bool')
    malformed('print-dpi-hex', {'op': 'print', 'context': False, 'steps': [
        {'op': 'get_native_dpi', 'reply': 'zz'}]}, 'invalid hex')
    malformed('print-step-op', {'op': 'print', 'context': True, 'steps': [{'op': 'create'}]},
              'unknown operation')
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
