#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for unit include.application.pure.p001.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/include-pure-p001-controls.jsonl (requests both programs must refuse,
with the refusal: an undefined pinned evaluation or a malformed input). No result is written
anywhere, and the split never consults either program.

The evaluations reachable from these requests that are undefined for some decodable inputs:

- a static_cast of an int outside an unscoped enumeration's values (ARRAY_AXIS::NUMBERING_TYPE
  0..3, ARRAY_OPTIONS::ARRAY_TYPE_T 0..1, RESOLUTION_CONTEXT 0..7); the enum classes take
  every int;
- an EDA_IU_SCALE conversion of a double to int or int64_t whose truncation is out of range
  (NaN included), and IUToNm's int64_t product overflowing. The classification evaluates the
  header's binary64 expressions in Python floats (correctly rounded IEEE-754 operations, the
  same on every host), with IEEE division by zero;
- UTIL::GetConfigForVal / GetValFromConfig reading aMap[0] of an empty map;
- a BASE_SET access outside its block storage: set/reset/flip of SIZE_MAX (pos + 1 wraps to 0,
  so the set is emptied and the bit is outside it), a read (operator[], an iterator's
  operator*, set_bits_reverse_iterator's start) or write (operator[]'s reference) at or beyond
  64 * num_blocks(), ParseHex( const char*, int ) with a count outside the buffer, an
  iterator difference overflowing ptrdiff_t, and set_bits_reverse_iterator's --m_index below
  SSIZE_MIN. The generator tracks every slot's size to classify them;
- every ParseHex whose aStart is the start of its buffer (both unprefixed overloads): the
  parser forms aStart - 1 before its loop ([expr.add]). These programs are controls under
  their original ids, and each also has a public "-prefixed" twin with every parse step
  replaced by parse_hex_at (aStart inside a larger buffer, one prefix byte before it), so the
  parser and every other step stay compared on a defined domain;
- ARRAY_GRID_OPTIONS::GetTransform on the default options: getGridCoords evaluates the
  integer n % axisSize with axisSize 0. The circular GetTransform divides a double by
  double( m_nPts ) = 0, which is defined (NaN or an infinity, which EDA_ANGLE::Normalize maps
  to 0), so those calls are public (deferred) cases.

--check verifies the committed files equal the generator output, byte for byte.
"""
import argparse
import json
import math
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.application.pure.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/include-pure-p001-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
I64_MIN, I64_MAX = -2**63, 2**63 - 1
U64_MAX = 2**64 - 1
LIMIT = 4096
MAX_BITS = 1 << 16
SLOTS = 8
SEED = 20261201
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined include operation'}
PARSE_HEX_UNDEFINED = {'kind': 'invalid_input',
                       'message': 'undefined: BASE_SET::ParseHex forms aStart - 1 before the buffer'}
GRID_COORDS_UNDEFINED = {
    'kind': 'invalid_input',
    'message': 'undefined: ARRAY_GRID_OPTIONS::getGridCoords evaluates n % axisSize with axisSize 0'}
PREFIXES = [b'1', b'f', b'_', b'z', b'0', b'\x80']

SCOPED = {
    'ROTATION_DIR': 6, 'CAMERA_TYPE': 1, 'PROJECTION_TYPE': 2, 'GRID3D_TYPE': 5,
    'RENDER_ENGINE': 2, 'MATERIAL_MODE': 3, 'VIEW3D_TYPE': 15, 'BOOL_FORMAT': 2,
}
UNSCOPED = {'NUMBERING_TYPE': 3, 'ARRAY_TYPE_T': 1, 'RESOLUTION_CONTEXT': 7}
SCALES = {'gerb': 1e5, 'pcb': 1e6, 'draw_sheet': 1e3, 'sch': 1e4, 'unity': 1.0}
EDGE_INTS = [0, 1, -1, 2, 7, 50, -50, 1000, -1000, 254, 2540, 127000, INT_MIN, INT_MIN + 1,
             INT_MAX, INT_MAX - 1, 84554, -84554, 845, 2147483, -2147483]
EDGE_I64 = [0, 1, -1, 999999, 1000000, -1000000, 1500000, 2147483647, 2147483648,
            -2147483648, -2147483649, 2147483647499999, 2147483647500000, I64_MIN, I64_MAX,
            9007199254740993, -9007199254740993, 123456789012345]
EDGE_BITS = [
    0x0000000000000000, 0x8000000000000000, 0x3ff0000000000000, 0xbff0000000000000,
    0x3fe0000000000000, 0xbfe0000000000000, 0x3fdfffffffffffff, 0xbfdfffffffffffff,
    0x3ff8000000000000, 0xbff8000000000000, 0x7fefffffffffffff, 0x0000000000000001,
    0x7ff0000000000000, 0xfff0000000000000, 0x7ff8000000000000, 0xfff8000000000000,
    0x41dfffffffc00000, 0xc1e0000000000000, 0x41e0000000000000, 0xc1e0000000200000,
    0x3f947ae147ae147b, 0x3f747ae147ae147b, 0x408f400000000000, 0x4005bf0a8b145769,
    0x40a7700000000000, 0xc0a7700000000000, 0x3eb0c6f7a0b5ed8d,
]
SCALE_BITS = [
    0x3ff0000000000000, 0x40f86a0000000000, 0x412e848000000000, 0x408f400000000000,
    0x40c3880000000000, 0x0000000000000000, 0x8000000000000000, 0x7ff0000000000000,
    0x7ff8000000000000, 0xbff0000000000000, 0x3e112e0be826d695, 0x3d719799812dea11,
    0x0000000000000001, 0x7fefffffffffffff, 0x3fa0000000000000, 0x4415af1d78b58c40,
]


def hex64(v):
    return f'{v:016x}'


def f64(bits):
    import struct
    return struct.unpack('<d', struct.pack('<Q', bits))[0]


def ieee_div(a, b):
    """a / b with IEEE-754 division by zero (Python raises instead)."""
    if b == 0.0:
        if a == 0.0 or math.isnan(a):
            return math.nan
        negative = (math.copysign(1.0, a) < 0) != (math.copysign(1.0, b) < 0)
        return -math.inf if negative else math.inf
    return a / b


def int_ok(x):
    return -2147483649.0 < x < 2147483648.0


def i64_ok(x):
    return -9223372036854775808.0 <= x < 9223372036854775808.0


def round_away(x):
    return x - 0.5 if x < 0 else x + 0.5


def iu_defined(iu_per_mm, fn, arg):
    """Whether EDA_IU_SCALE( iu_per_mm ).fn( arg ) is defined."""
    iu_per_mils = iu_per_mm * 0.0254
    if fn in ('IUTomm', 'NmToIUD'):
        return True
    if fn == 'mmToIU':
        mm = f64(int(arg, 16))
        x = mm * iu_per_mm - 0.5 if mm < 0 else mm * iu_per_mm + 0.5
        return int_ok(x)
    if fn == 'MilsToIU':
        return int_ok(round_away(float(arg) * iu_per_mils))
    if fn == 'IUToMils':
        return int_ok(round_away(ieee_div(float(arg), iu_per_mils)))
    if fn == 'IUToNm':
        factor = ieee_div(1000000.0, iu_per_mm)
        if not i64_ok(factor):
            return False
        return I64_MIN <= arg * int(factor) <= I64_MAX
    if fn == 'NmToIU':
        return int_ok(round_away(float(arg) * iu_per_mm / 1000000.0))
    raise ValueError(fn)


def blocks(size):
    return (size + 63) // 64


def signed(u):
    return u - 2**64 if u >= 2**63 else u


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

    def rand_small_int():
        return rng.randrange(-200000, 200001)

    def rand_i64():
        return rng.choice(EDGE_I64) if rng.randrange(3) == 0 else rng.randrange(I64_MIN, I64_MAX + 1)

    def rand_bits():
        if rng.randrange(3) == 0:
            return hex64(rng.choice(EDGE_BITS))
        if rng.randrange(2) == 0:
            # A moderate magnitude, so most conversions are defined.
            import struct
            v = rng.uniform(-3000.0, 3000.0)
            return hex64(struct.unpack('<Q', struct.pack('<d', v))[0])
        return hex64(rng.getrandbits(64))

    # -- constants ----------------------------------------------------------------------------
    add('constants', {'op': 'constants'})

    # -- enumerations -------------------------------------------------------------------------
    for ty, count in SCOPED.items():
        values = list(range(count)) + [-1, count, INT_MIN, INT_MAX, 1000, -1000]
        values += [rng.randrange(INT_MIN, INT_MAX + 1) for _ in range(3)]
        for v in values:
            add(f'enum-{ty}-{v}', {'op': 'enum', 'type': ty, 'value': v})
    for ty, top in UNSCOPED.items():
        for v in range(top + 1):
            add(f'enum-{ty}-{v}', {'op': 'enum', 'type': ty, 'value': v})
        for v in sorted({-1, top + 1, INT_MIN, INT_MAX, 8, 16, rng.randrange(top + 2, INT_MAX)}):
            control(f'enum-{ty}-{v}', {'op': 'enum', 'type': ty, 'value': v}, UNDEFINED)

    # -- EDA_IU_SCALE -------------------------------------------------------------------------
    fns = ['IUTomm', 'mmToIU', 'MilsToIU', 'IUToMils', 'IUToNm', 'NmToIU', 'NmToIUD']

    def iu_arg(fn, edge):
        if fn == 'mmToIU':
            return hex64(EDGE_BITS[edge]) if edge is not None else rand_bits()
        if fn in ('NmToIU', 'NmToIUD'):
            return EDGE_I64[edge] if edge is not None else rand_i64()
        if edge is not None:
            return EDGE_INTS[edge]
        return rand_small_int() if rng.randrange(2) == 0 else rand_int()

    def edge_count(fn):
        if fn == 'mmToIU':
            return len(EDGE_BITS)
        return len(EDGE_I64) if fn in ('NmToIU', 'NmToIUD') else len(EDGE_INTS)

    serial = 0
    for scale, iu in SCALES.items():
        for fn in fns:
            args = [iu_arg(fn, e) for e in range(edge_count(fn))]
            args += [iu_arg(fn, None) for _ in range(6)]
            for a in args:
                serial += 1
                inp = {'op': 'iu_scale', 'scale': scale, 'fn': fn, 'arg': a}
                name = f'iu-{scale}-{fn}-{serial}'
                if iu_defined(iu, fn, a):
                    add(name, inp)
                else:
                    control(name, inp, UNDEFINED)
    for sb in SCALE_BITS + [rng.getrandbits(64) for _ in range(4)]:
        iu = f64(sb)
        for fn in fns:
            for _ in range(3):
                a = iu_arg(fn, None)
                serial += 1
                inp = {'op': 'iu_scale', 'scale': {'iu_per_mm': hex64(sb)}, 'fn': fn, 'arg': a}
                name = f'iu-custom-{fn}-{serial}'
                if iu_defined(iu, fn, a):
                    add(name, inp)
                else:
                    control(name, inp, UNDEFINED)

    # -- config maps --------------------------------------------------------------------------
    for i in range(48):
        kind = 'int' if i % 2 == 0 else 'rotation_dir'
        n = 1 + rng.randrange(6)
        mp = [[rng.randrange(-3, 8), rng.choice([rng.randrange(-4, 6), rng.randrange(I64_MIN, I64_MAX + 1)])]
              for _ in range(n)]
        lookups = []
        for _ in range(1 + rng.randrange(8)):
            if rng.randrange(2) == 0:
                arg = rng.choice([e[0] for e in mp] + [rng.randrange(-5, 10), INT_MIN, INT_MAX])
                lookups.append({'fn': 'conf', 'arg': arg})
            else:
                arg = rng.choice([e[1] for e in mp] + [rng.randrange(-5, 10), I64_MIN, I64_MAX])
                lookups.append({'fn': 'val', 'arg': arg})
        add(f'config-map-{i}', {'op': 'config_map', 'kind': kind, 'map': mp, 'lookups': lookups})
    add('config-map-empty-no-lookup', {'op': 'config_map', 'kind': 'int', 'map': [], 'lookups': []})
    for kind in ('int', 'rotation_dir'):
        for fn, arg in (('conf', 0), ('val', 0)):
            control(f'config-map-empty-{kind}-{fn}',
                    {'op': 'config_map', 'kind': kind, 'map': [], 'lookups': [{'fn': fn, 'arg': arg}]},
                    UNDEFINED)

    # -- ARRAY_OPTIONS ------------------------------------------------------------------------
    setters = ['SetShouldNumber', 'SetShouldArrangeSelection', 'SetSShouldReannotateFootprints',
               'SetNumberingStartIsSpecified']
    getters = ['ShouldNumberItems', 'ShouldArrangeSelection', 'ShouldReannotateFootprints',
               'GetNumberingStartIsSpecified']

    def option_steps(count):
        steps = []
        for _ in range(count):
            if rng.randrange(2) == 0:
                steps.append({'do': rng.choice(setters), 'value': rng.randrange(2) == 0})
            else:
                steps.append({'do': rng.choice(getters)})
        return steps

    for t in (0, 1):
        add(f'array-options-{t}-getters', {'op': 'array_options', 'type': t,
                                           'steps': [{'do': g} for g in getters]})
        for a in (False, True):
            for b in (False, True):
                add(f'array-options-{t}-start-{int(a)}{int(b)}',
                    {'op': 'array_options', 'type': t,
                     'steps': [{'do': 'SetShouldNumber', 'value': a},
                               {'do': 'SetNumberingStartIsSpecified', 'value': b},
                               {'do': 'GetNumberingStartIsSpecified'}]})
    for i in range(16):
        add(f'array-options-random-{i}', {'op': 'array_options', 'type': rng.randrange(2),
                                          'steps': option_steps(1 + rng.randrange(12))})
    for t in (-1, 2, INT_MIN, INT_MAX):
        control(f'array-options-type-{t}', {'op': 'array_options', 'type': t, 'steps': []}, UNDEFINED)

    for kind in ('grid', 'circular'):
        op = f'array_{kind}'
        for i in range(6):
            add(f'array-{kind}-fixture-{i}', {'op': op, 'mode': 'fixture',
                                              'steps': option_steps(rng.randrange(8)), 'call': None})
        # Production construction defers ARRAY_AXIS() (common.application.thin.replacement.p001).
        for i in range(3):
            add(f'array-{kind}-production-{i}', {'op': op, 'mode': 'production',
                                                 'steps': option_steps(rng.randrange(4)), 'call': None})
        # The overrides are deferred to common.application.ui.p001.
        add(f'array-{kind}-GetArraySize', {'op': op, 'mode': 'fixture', 'steps': [],
                                           'call': {'fn': 'GetArraySize', 'n': 0}})
        for n in (0, 1, 9, 26, 27):
            add(f'array-{kind}-GetItemNumber-{n}', {'op': op, 'mode': 'fixture', 'steps': [],
                                                    'call': {'fn': 'GetItemNumber', 'n': n}})

    # GetTransform on the default options: the circular body's double division by m_nPts = 0
    # is defined (deferred cases); the grid body's integer n % 0 is not (controls).
    for n in (0, 1, -1, 5, INT_MAX, INT_MIN):
        for x, y in ((0, 0), (1000, -2500), (INT_MAX, INT_MIN)):
            add(f'array-circular-GetTransform-{n}-{x}-{y}',
                {'op': 'array_circular', 'mode': 'fixture', 'steps': [],
                 'call': {'fn': 'GetTransform', 'n': n, 'pos': [x, y]}})
    for n in (0, 1, -1):
        control(f'array-grid-GetTransform-{n}',
                {'op': 'array_grid', 'mode': 'fixture', 'steps': [],
                 'call': {'fn': 'GetTransform', 'n': n, 'pos': [0, 0]}}, GRID_COORDS_UNDEFINED)

    # -- BASE_SET -----------------------------------------------------------------------------
    base_set_cases(rng, add, control)

    # -- COLUMN_FORMATTER, CLIPBOARD_MIME_DATA ------------------------------------------------
    for p in range(4):
        for r in range(4):
            add(f'column-formatter-{p}{r}', {'op': 'column_formatter', 'units_provider': p,
                                             'include_units': (p + r) % 2 == 0,
                                             'bool_format': (p * 4 + r) % 2, 'reporter': r})
    for bf in (-1, 2, INT_MIN, INT_MAX):
        add(f'column-formatter-bool-format-{bf}', {'op': 'column_formatter', 'units_provider': 1,
                                                   'include_units': True, 'bool_format': bf,
                                                   'reporter': 2})
    add('clipboard-mime', {'op': 'clipboard_mime'})

    # -- default arguments --------------------------------------------------------------------
    def title():
        return rng.choice(['', 'KiCad', 'Pcbnew é', 'x' * 40, 'Schematic Editor', '${VAR}'])

    calls = [
        {'fn': 'GetVersionInfoData', 'args': ['KiCad']},
        {'fn': 'GetVersionInfoData', 'args': ['KiCad', True]},
        {'fn': 'GetVersionInfoData', 'args': ['KiCad', False]},
        {'fn': 'GetVersionInfoData', 'args': ['KiCad', True, True]},
        {'fn': 'GetVersionInfoData', 'args': ['', False, True]},
    ]
    add('defaults-build-version', {'op': 'defaults', 'calls': calls})
    calls = [{'fn': 'AddPngToClipboardData', 'args': [d]} for d in (None, 0, 3)]
    calls += [{'fn': 'AddPngToClipboardData', 'args': [d, f]} for d in (None, 1) for f in (None, 2)]
    add('defaults-clipboard', {'op': 'defaults', 'calls': calls})
    calls = [{'fn': 'EnsureFileDirectoryExists', 'args': [f, title()]} for f in (None, 0, 2)]
    calls += [{'fn': 'EnsureFileDirectoryExists', 'args': [1, title(), r]} for r in (None, 3)]
    calls += [{'fn': 'ExpandEnvVarSubstitutions', 'args': [title(), p]} for p in (None, 1)]
    calls += [{'fn': 'ExpandEnvVarSubstitutions', 'args': [title(), 2, a]} for a in (False, True)]
    calls += [{'fn': 'ExpandTextVars', 'args': [title(), r, c]} for r in (None, 0) for c in range(8)]
    calls += [{'fn': 'ExpandTextVars', 'args': [title(), 1, 4, d]} for d in (0, 1, 7, INT_MIN, INT_MAX)]
    for fn in ('ExpandPathVariables', 'ResolveProjectPath'):
        calls += [{'fn': fn, 'args': [title(), p]} for p in (None, 3)]
        calls += [{'fn': fn, 'args': [title(), 0, r]} for r in (None, 1)]
    add('defaults-common', {'op': 'defaults', 'calls': calls})
    for i in range(6):
        pool = cases[-3:]
        mixed = []
        for _ in range(1 + rng.randrange(10)):
            mixed.append(rng.choice(rng.choice(pool)['input']['calls']))
        add(f'defaults-mixed-{i}', {'op': 'defaults', 'calls': mixed})
    for c in (-1, 8, INT_MAX):
        control(f'defaults-context-{c}', {'op': 'defaults', 'calls': [
            {'fn': 'ExpandTextVars', 'args': ['x', None, c]}]}, UNDEFINED)

    malformed_controls(malformed)
    return cases, controls


def prefixed(steps, prefix):
    """The program with every unprefixed ParseHex replaced by parse_hex_at with a prefix."""
    out = []
    for st in steps:
        if st['do'] == 'parse_hex':
            st = {'do': 'parse_hex_at', 'slot': st['slot'], 'prefix': prefix.hex(),
                  'bytes': st['bytes'], 'count': len(bytes.fromhex(st['bytes']))}
        elif st['do'] == 'parse_hex_n':
            st = {'do': 'parse_hex_at', 'slot': st['slot'], 'prefix': prefix.hex(),
                  'bytes': st['bytes'], 'count': st['count']}
        out.append(st)
    return out


def base_set_cases(rng, add, control):
    twins = [0]

    def program(name, steps):
        sizes = [None] * SLOTS
        error = simulate(steps, sizes)
        inp = {'op': 'base_set', 'steps': steps}
        if error is None:
            add(name, inp)
            return
        control(name, inp, error)
        if error is PARSE_HEX_UNDEFINED:
            # The twin compares the parser through an interior aStart and every other step.
            twin = prefixed(steps, PREFIXES[twins[0] % len(PREFIXES)])
            twins[0] += 1
            if simulate(twin, [None] * SLOTS) is None:
                add(f'{name}-prefixed', {'op': 'base_set', 'steps': twin})

    # Hand-written programs over every member.
    program('base-set-default', [{'do': 'default', 'slot': 0}, {'do': 'state', 'slot': 0},
                                 {'do': 'fmt_hex', 'slot': 0}, {'do': 'fmt_bin', 'slot': 0},
                                 {'do': 'hash', 'slot': 0}])
    program('base-set-empty', [{'do': 'new', 'slot': 0, 'size': 0}, {'do': 'fmt_hex', 'slot': 0},
                               {'do': 'fmt_bin', 'slot': 0}, {'do': 'hash', 'slot': 0},
                               {'do': 'set_bits', 'slot': 0}, {'do': 'set_bits_reverse', 'slot': 0},
                               {'do': 'not', 'slot': 1, 'from': 0}, {'do': 'set_all', 'slot': 0},
                               {'do': 'flip_all', 'slot': 0}, {'do': 'compare', 'a': 0, 'b': 1},
                               {'do': 'iter', 'slot': 0, 'const': True, 'a': 'begin', 'b': 'end',
                                'add': 0, 'deref': False}])
    for size in (1, 3, 4, 5, 63, 64, 65, 127, 128, 129, 200):
        steps = [{'do': 'new', 'slot': 0, 'size': size}, {'do': 'set_all', 'slot': 0},
                 {'do': 'state', 'slot': 0}, {'do': 'fmt_hex', 'slot': 0},
                 {'do': 'fmt_bin', 'slot': 0}, {'do': 'flip', 'slot': 0, 'pos': size // 2},
                 {'do': 'set_bits', 'slot': 0}, {'do': 'set_bits_reverse', 'slot': 0},
                 {'do': 'flip_all', 'slot': 0}, {'do': 'state', 'slot': 0},
                 {'do': 'hash', 'slot': 0}, {'do': 'reset_all', 'slot': 0},
                 {'do': 'test', 'slot': 0, 'pos': blocks(size) * 64 - 1}]
        program(f'base-set-size-{size}', steps)
    for pos in (0, 1, 63, 64, 65, 1000, MAX_BITS):
        program(f'base-set-grow-{pos}', [
            {'do': 'new', 'slot': 0, 'size': 3}, {'do': 'set', 'slot': 0, 'pos': pos},
            {'do': 'state', 'slot': 0}, {'do': 'reset', 'slot': 0, 'pos': pos + 2 if pos < MAX_BITS else pos},
            {'do': 'state', 'slot': 0}, {'do': 'flip', 'slot': 0, 'pos': pos // 2},
            {'do': 'set_value', 'slot': 0, 'pos': pos // 3, 'value': True},
            {'do': 'set_value', 'slot': 0, 'pos': pos // 4, 'value': False},
            {'do': 'fmt_hex', 'slot': 0}, {'do': 'set_bits', 'slot': 0}])
    for op in ('set', 'reset', 'flip'):
        program(f'base-set-{op}-size-max', [{'do': 'new', 'slot': 0, 'size': 5},
                                            {'do': op, 'slot': 0, 'pos': U64_MAX}])
    program('base-set-set-value-size-max', [{'do': 'new', 'slot': 0, 'size': 5},
                                            {'do': 'set_value', 'slot': 0, 'pos': U64_MAX, 'value': False}])
    # Compound operators with every size relation, aliasing included.
    for a, b in ((10, 10), (10, 70), (70, 10), (0, 5), (5, 0), (64, 128), (129, 64)):
        for op in ('and', 'or', 'xor'):
            steps = [{'do': 'new', 'slot': 0, 'size': a}, {'do': 'new', 'slot': 1, 'size': b}]
            for _ in range(6):
                if a:
                    steps.append({'do': 'set', 'slot': 0, 'pos': rng.randrange(a)})
                if b:
                    steps.append({'do': 'set', 'slot': 1, 'pos': rng.randrange(b)})
            steps += [{'do': op, 'slot': 2, 'lhs': 0, 'rhs': 1},
                      {'do': op, 'slot': 3, 'lhs': 1, 'rhs': 0},
                      {'do': 'copy', 'slot': 4, 'from': 0},
                      {'do': f'{op}_assign', 'slot': 4, 'other': 1},
                      {'do': 'copy', 'slot': 5, 'from': 1},
                      {'do': f'{op}_assign', 'slot': 5, 'other': 0},
                      {'do': 'copy', 'slot': 6, 'from': 0},
                      {'do': f'{op}_assign', 'slot': 6, 'other': 6},
                      {'do': 'not', 'slot': 7, 'from': 2},
                      {'do': 'compare', 'a': 2, 'b': 3}, {'do': 'lt', 'a': 4, 'b': 5}]
            program(f'base-set-{op}-{a}-{b}', steps)
    # Formatting round trips and parser termination.
    for size in (1, 4, 9, 32, 33, 100):
        steps = [{'do': 'new', 'slot': 0, 'size': size}]
        for _ in range(size // 3 + 1):
            steps.append({'do': 'set', 'slot': 0, 'pos': rng.randrange(size)})
        steps += [{'do': 'fmt_hex', 'slot': 0}, {'do': 'new', 'slot': 1, 'size': size}]
        program(f'base-set-hex-{size}', steps)
    texts = [b'', b'0', b'f', b'F', b'1_0', b'_', b'__', b'z', b'zz1', b'1z', b'ffff', b'FFFF_FFFF',
             b'123456789abcdef', b'\x80', b'1\x801', b'g1', b' 1', b'1 ', b'0x1f', b'|1',
             b'deadbeef_deadbeef_1', b'aBcD', b'0' * 40, b'1' + b'0' * 30]
    for size in (0, 3, 8, 9, 64, 70):
        for i, text in enumerate(texts):
            program(f'base-set-parse-{size}-{i}', [
                {'do': 'new', 'slot': 0, 'size': size}, {'do': 'set_all', 'slot': 0},
                {'do': 'parse_hex', 'slot': 0, 'bytes': text.hex()}, {'do': 'state', 'slot': 0}])
    for count in (0, 1, 3, 5, 6, -1, 7, INT_MIN):
        program(f'base-set-parse-n-{count}', [
            {'do': 'new', 'slot': 0, 'size': 16},
            {'do': 'parse_hex_n', 'slot': 0, 'bytes': b'1f_a2z'.hex(), 'count': count},
            {'do': 'state', 'slot': 0}])
    # The pointer/count overload with aStart inside a larger buffer: the prefix bytes before it
    # are never read.
    for i, prefix in enumerate((b'f' * 8, b'_1', b'\x80', b'12345678')):
        program(f'base-set-parse-at-prefix-{i}', [
            {'do': 'new', 'slot': 0, 'size': 40}, {'do': 'set_all', 'slot': 0},
            {'do': 'parse_hex_at', 'slot': 0, 'prefix': prefix.hex(), 'bytes': b'a_5'.hex(),
             'count': 3}, {'do': 'state', 'slot': 0},
            {'do': 'parse_hex_at', 'slot': 0, 'prefix': prefix.hex(), 'bytes': b''.hex(),
             'count': 0}, {'do': 'state', 'slot': 0}])
    program('base-set-parse-at-no-prefix', [
        {'do': 'new', 'slot': 0, 'size': 16},
        {'do': 'parse_hex_at', 'slot': 0, 'prefix': '', 'bytes': b'1f'.hex(), 'count': 2}])
    # Iterators.
    for size in (0, 5, 64, 70):
        for a, b, add_n in (('begin', 'end', 1), ('end', 'begin', -1), (2, 'end', 3),
                            ('end', 'end', 0), (0, 2**63, 5), (2**63, 0, -5), (U64_MAX, 0, 2),
                            (1, U64_MAX, -2), (2**63 - 1, 2**64 - 1, I64_MIN), (5, 4, I64_MAX)):
            for const in (False, True):
                pos_a = 0 if a == 'begin' else size if a == 'end' else a
                deref = pos_a < blocks(size) * 64
                program(f'base-set-iter-{size}-{a}-{b}-{add_n}-{int(const)}', [
                    {'do': 'new', 'slot': 0, 'size': size}, {'do': 'set', 'slot': 0, 'pos': 2} if size > 2 else
                    {'do': 'state', 'slot': 0},
                    {'do': 'iter', 'slot': 0, 'const': const, 'a': a, 'b': b, 'add': add_n,
                     'deref': deref}])
        for pos in (blocks(size) * 64, blocks(size) * 64 + 1, U64_MAX):
            program(f'base-set-iter-deref-{size}-{pos}', [
                {'do': 'new', 'slot': 0, 'size': size},
                {'do': 'iter', 'slot': 0, 'const': True, 'a': pos, 'b': 'begin', 'add': 0,
                 'deref': True}])
    for size in (0, 1, 70):
        for index, steps in ((0, 3), (size, 2), (U64_MAX, 2), (U64_MAX - 1, 3), (2**63, 1), (60, 10)):
            program(f'base-set-set-bits-from-{size}-{index}-{steps}', [
                {'do': 'new', 'slot': 0, 'size': size}, {'do': 'set', 'slot': 0, 'pos': 0},
                {'do': 'set', 'slot': 0, 'pos': 65} if size > 65 else {'do': 'state', 'slot': 0},
                {'do': 'set_bits_from', 'slot': 0, 'index': index, 'steps': steps}])
        for index, steps in ((-1, 3), (0, 2), (size - 1, 4), (63, 2), (64, 1), (127, 5), (128, 1),
                             (I64_MIN, 0), (I64_MIN, 1), (I64_MIN + 2, 2), (I64_MIN + 2, 3),
                             (I64_MAX, 0)):
            program(f'base-set-set-bits-reverse-from-{size}-{index}-{steps}', [
                {'do': 'new', 'slot': 0, 'size': size}, {'do': 'set', 'slot': 0, 'pos': 0},
                {'do': 'set', 'slot': 0, 'pos': 65} if size > 65 else {'do': 'state', 'slot': 0},
                {'do': 'set_bits_reverse_from', 'slot': 0, 'index': index, 'steps': steps}])
    # Library members BASE_SET relies on.
    for size, new, value in ((5, 70, True), (70, 5, True), (64, 65, True), (65, 64, False),
                             (3, 3, True), (0, 10, True), (10, 0, False), (100, 129, True),
                             (129, 200, False), (1, 64, True)):
        program(f'base-set-resize-{size}-{new}-{int(value)}', [
            {'do': 'new', 'slot': 0, 'size': size}, {'do': 'set_all', 'slot': 0},
            {'do': 'resize', 'slot': 0, 'size': new, 'value': value}, {'do': 'state', 'slot': 0},
            {'do': 'fmt_hex', 'slot': 0}])
    for size, pos in ((3, 2), (3, 3), (3, 63), (3, 64), (64, 64), (65, 127), (65, 128), (0, 0)):
        program(f'base-set-assign-index-{size}-{pos}', [
            {'do': 'new', 'slot': 0, 'size': size},
            {'do': 'assign_index', 'slot': 0, 'pos': pos, 'value': True},
            {'do': 'state', 'slot': 0}, {'do': 'resize', 'slot': 0, 'size': 130, 'value': False},
            {'do': 'state', 'slot': 0}])
        program(f'base-set-test-{size}-{pos}', [
            {'do': 'new', 'slot': 0, 'size': size}, {'do': 'set_all', 'slot': 0},
            {'do': 'test', 'slot': 0, 'pos': pos}])
    program('base-set-assign', [{'do': 'new', 'slot': 0, 'size': 9}, {'do': 'set', 'slot': 0, 'pos': 4},
                                {'do': 'new', 'slot': 1, 'size': 130},
                                {'do': 'assign', 'slot': 1, 'from': 0}, {'do': 'state', 'slot': 1},
                                {'do': 'assign', 'slot': 1, 'from': 1}, {'do': 'state', 'slot': 1}])
    program('base-set-max-bits', [{'do': 'new', 'slot': 0, 'size': MAX_BITS},
                                  {'do': 'set', 'slot': 0, 'pos': MAX_BITS - 1},
                                  {'do': 'set', 'slot': 0, 'pos': MAX_BITS},
                                  {'do': 'hash', 'slot': 0}, {'do': 'set_bits_reverse', 'slot': 0},
                                  {'do': 'compare', 'a': 0, 'b': 0}])
    # Random programs.
    for i in range(80):
        program(f'base-set-random-{i}', random_program(rng))


def random_program(rng):
    sizes = [None] * SLOTS
    steps = []
    for _ in range(4 + rng.randrange(28)):
        filled_slots = [i for i, s in enumerate(sizes) if s is not None]
        slot = rng.randrange(SLOTS)
        if not filled_slots or rng.randrange(8) == 0:
            size = rng.choice([0, 1, 7, 64, 65, 100, rng.randrange(300)])
            steps.append({'do': 'new', 'slot': slot, 'size': size})
            sizes[slot] = size
            continue
        s = rng.choice(filled_slots)
        size = sizes[s]
        kind = rng.randrange(20)
        if kind < 4:
            pos = rng.randrange(size + 70)
            op = rng.choice(['set', 'reset', 'flip'])
            steps.append({'do': op, 'slot': s, 'pos': pos})
            sizes[s] = max(size, pos + 1)
        elif kind == 4:
            pos = rng.randrange(size + 70)
            steps.append({'do': 'set_value', 'slot': s, 'pos': pos, 'value': rng.randrange(2) == 0})
            sizes[s] = max(size, pos + 1)
        elif kind == 5:
            steps.append({'do': rng.choice(['set_all', 'reset_all', 'flip_all']), 'slot': s})
        elif kind == 6:
            o = rng.choice(filled_slots)
            op = rng.choice(['and_assign', 'or_assign', 'xor_assign'])
            steps.append({'do': op, 'slot': s, 'other': o})
            sizes[s] = max(size, sizes[o])
        elif kind == 7:
            o = rng.choice(filled_slots)
            op = rng.choice(['and', 'or', 'xor'])
            steps.append({'do': op, 'slot': slot, 'lhs': s, 'rhs': o})
            sizes[slot] = max(size, sizes[o])
        elif kind == 8:
            steps.append({'do': 'not', 'slot': slot, 'from': s})
            sizes[slot] = size
        elif kind == 9:
            steps.append({'do': 'copy', 'slot': slot, 'from': s})
            sizes[slot] = size
        elif kind == 10:
            o = rng.choice(filled_slots)
            steps.append({'do': rng.choice(['compare', 'lt']), 'a': s, 'b': o})
        elif kind == 11:
            steps.append({'do': rng.choice(['fmt_bin', 'fmt_hex', 'hash', 'set_bits',
                                            'set_bits_reverse', 'state']), 'slot': s})
        elif kind == 12:
            steps.append({'do': 'test', 'slot': s, 'pos': rng.randrange(blocks(size) * 64)
                          if blocks(size) else 0})
            if not blocks(size):
                steps[-1] = {'do': 'state', 'slot': s}
        elif kind == 13:
            text = ''.join(rng.choice('0123456789abcdefABCDEF___z') for _ in range(rng.randrange(30)))
            steps.append({'do': 'parse_hex', 'slot': s, 'bytes': text.encode().hex()})
        elif kind == 14:
            new = rng.randrange(300)
            steps.append({'do': 'resize', 'slot': s, 'size': new, 'value': rng.randrange(2) == 0})
            sizes[s] = new
        elif kind == 15 and blocks(size):
            steps.append({'do': 'assign_index', 'slot': s, 'pos': rng.randrange(blocks(size) * 64),
                          'value': rng.randrange(2) == 0})
        elif kind == 16:
            a = rng.choice(['begin', 'end', rng.randrange(size + 1)])
            b = rng.choice(['begin', 'end', rng.randrange(size + 1)])
            pos_a = 0 if a == 'begin' else size if a == 'end' else a
            steps.append({'do': 'iter', 'slot': s, 'const': rng.randrange(2) == 0, 'a': a, 'b': b,
                          'add': rng.randrange(-5, 6), 'deref': pos_a < size})
        elif kind == 17:
            steps.append({'do': 'set_bits_from', 'slot': s, 'index': rng.randrange(size + 3),
                          'steps': rng.randrange(5)})
        elif kind == 18:
            steps.append({'do': 'set_bits_reverse_from', 'slot': s,
                          'index': rng.randrange(-2, size) if size else -1, 'steps': rng.randrange(5)})
        else:
            o = rng.choice(filled_slots)
            steps.append({'do': 'assign', 'slot': s, 'from': o})
            sizes[s] = sizes[o]
    steps += [{'do': 'state', 'slot': i} for i, s in enumerate(sizes) if s is not None]
    return steps


def simulate(steps, sizes):
    """Track the slot sizes; the refusal of the first step whose pinned evaluation is
    undefined, or None."""
    def storage(slot):
        return blocks(sizes[slot]) * 64

    for st in steps:
        d = st['do']
        if d == 'new':
            sizes[st['slot']] = st['size']
        elif d == 'default':
            sizes[st['slot']] = 64
        elif d in ('copy', 'not'):
            sizes[st['slot']] = sizes[st['from']]
        elif d == 'assign':
            sizes[st['slot']] = sizes[st['from']]
        elif d in ('set', 'reset', 'flip', 'set_value'):
            if st['pos'] == U64_MAX:
                return UNDEFINED
            sizes[st['slot']] = max(sizes[st['slot']], st['pos'] + 1)
        elif d in ('and_assign', 'or_assign', 'xor_assign'):
            sizes[st['slot']] = max(sizes[st['slot']], sizes[st['other']])
        elif d in ('and', 'or', 'xor'):
            sizes[st['slot']] = max(sizes[st['lhs']], sizes[st['rhs']])
        elif d == 'resize':
            sizes[st['slot']] = st['size']
        elif d in ('assign_index', 'test'):
            if st['pos'] >= storage(st['slot']):
                return UNDEFINED
        elif d == 'parse_hex':
            return PARSE_HEX_UNDEFINED
        elif d == 'parse_hex_n':
            if st['count'] < 0 or st['count'] > len(bytes.fromhex(st['bytes'])):
                return UNDEFINED
            return PARSE_HEX_UNDEFINED
        elif d == 'parse_hex_at':
            if not st['prefix']:
                return PARSE_HEX_UNDEFINED
        elif d == 'iter':
            size = sizes[st['slot']]
            a = 0 if st['a'] == 'begin' else size if st['a'] == 'end' else st['a']
            b = 0 if st['b'] == 'begin' else size if st['b'] == 'end' else st['b']
            if not I64_MIN <= signed(a) - signed(b) <= I64_MAX:
                return UNDEFINED
            if st['deref'] and a >= storage(st['slot']):
                return UNDEFINED
        elif d == 'set_bits_reverse_from':
            index = st['index']
            if index >= 0 and index >= storage(st['slot']):
                return UNDEFINED
            if index < 0 and index - st['steps'] < I64_MIN:
                return UNDEFINED
    return None


def malformed_controls(malformed):
    m = malformed
    m('not-object-op', {'op': 3}, 'expected op string')
    m('unknown-op', {'op': 'nothing'}, 'unknown operation')
    m('constants-extra', {'op': 'constants', 'x': 1}, 'unexpected or missing field')
    m('enum-missing', {'op': 'enum', 'type': 'ROTATION_DIR'}, 'unexpected or missing field')
    m('enum-type', {'op': 'enum', 'type': 'FRAME_T', 'value': 0}, 'unknown type')
    m('enum-type-string', {'op': 'enum', 'type': 1, 'value': 0}, 'expected string')
    m('enum-value', {'op': 'enum', 'type': 'ROTATION_DIR', 'value': 2**31}, 'integer out of range')
    m('enum-value-float', {'op': 'enum', 'type': 'ROTATION_DIR', 'value': 1.5}, 'integer out of range')
    m('iu-scale-name', {'op': 'iu_scale', 'scale': 'mil', 'fn': 'IUTomm', 'arg': 0}, 'unknown scale')
    m('iu-scale-bits', {'op': 'iu_scale', 'scale': {'iu_per_mm': '3ff'}, 'fn': 'IUTomm', 'arg': 0},
      'invalid hex')
    m('iu-scale-keys', {'op': 'iu_scale', 'scale': {}, 'fn': 'IUTomm', 'arg': 0},
      'unexpected or missing field')
    m('iu-scale-type', {'op': 'iu_scale', 'scale': 5, 'fn': 'IUTomm', 'arg': 0}, 'expected object')
    m('iu-fn', {'op': 'iu_scale', 'scale': 'pcb', 'fn': 'mmToMils', 'arg': 0}, 'unknown function')
    m('iu-arg-int', {'op': 'iu_scale', 'scale': 'pcb', 'fn': 'IUTomm', 'arg': 2**31}, 'integer out of range')
    m('iu-arg-hex', {'op': 'iu_scale', 'scale': 'pcb', 'fn': 'mmToIU', 'arg': '3FF0000000000000'}, 'invalid hex')
    m('iu-arg-i64', {'op': 'iu_scale', 'scale': 'pcb', 'fn': 'NmToIU', 'arg': 2**63}, 'integer out of range')
    m('config-kind', {'op': 'config_map', 'kind': 'long', 'map': [], 'lookups': []}, 'unknown kind')
    m('config-pair', {'op': 'config_map', 'kind': 'int', 'map': [[1]], 'lookups': []}, 'expected pair')
    m('config-pair-type', {'op': 'config_map', 'kind': 'int', 'map': [3], 'lookups': []}, 'expected array')
    m('config-lookup-fn', {'op': 'config_map', 'kind': 'int', 'map': [[1, 2]],
                           'lookups': [{'fn': 'both', 'arg': 1}]}, 'unknown function')
    m('config-lookup-keys', {'op': 'config_map', 'kind': 'int', 'map': [[1, 2]],
                             'lookups': [{'fn': 'conf'}]}, 'unexpected or missing field')
    m('config-too-many', {'op': 'config_map', 'kind': 'int', 'map': [[1, 2]] * (LIMIT + 1),
                          'lookups': []}, 'too many steps')
    m('options-step', {'op': 'array_options', 'type': 0, 'steps': [{'do': 'SetType'}]}, 'unknown step')
    m('options-step-keys', {'op': 'array_options', 'type': 0, 'steps': [{'do': 'SetShouldNumber'}]},
      'unexpected or missing field')
    m('options-step-bool', {'op': 'array_options', 'type': 0,
                            'steps': [{'do': 'SetShouldNumber', 'value': 1}]}, 'expected bool')
    m('grid-mode', {'op': 'array_grid', 'mode': 'real', 'steps': [], 'call': None}, 'unknown mode')
    m('grid-call', {'op': 'array_grid', 'mode': 'fixture', 'steps': [],
                    'call': {'fn': 'GetTransform2', 'n': 0}}, 'unknown function')
    m('circular-call-keys', {'op': 'array_circular', 'mode': 'fixture', 'steps': [],
                             'call': {'fn': 'GetArraySize'}}, 'unexpected or missing field')
    m('base-set-step', {'op': 'base_set', 'steps': [{'do': 'grow'}]}, 'unknown step')
    m('base-set-slot', {'op': 'base_set', 'steps': [{'do': 'new', 'slot': 8, 'size': 1}]}, 'slot out of range')
    m('base-set-empty-slot', {'op': 'base_set', 'steps': [{'do': 'state', 'slot': 2}]}, 'empty slot')
    m('base-set-size', {'op': 'base_set', 'steps': [{'do': 'new', 'slot': 0, 'size': MAX_BITS + 1}]},
      'integer out of range')
    m('base-set-negative-size', {'op': 'base_set', 'steps': [{'do': 'new', 'slot': 0, 'size': -1}]},
      'integer out of range')
    m('base-set-pos', {'op': 'base_set', 'steps': [{'do': 'new', 'slot': 0, 'size': 1},
                                                   {'do': 'set', 'slot': 0, 'pos': MAX_BITS + 1}]},
      'integer out of range')
    m('base-set-pos-near-max', {'op': 'base_set', 'steps': [{'do': 'new', 'slot': 0, 'size': 1},
                                                            {'do': 'set', 'slot': 0, 'pos': U64_MAX - 1}]},
      'integer out of range')
    m('base-set-hex', {'op': 'base_set', 'steps': [{'do': 'new', 'slot': 0, 'size': 1},
                                                   {'do': 'parse_hex', 'slot': 0, 'bytes': 'abc'}]},
      'invalid hex')
    m('base-set-parse-at-count', {'op': 'base_set', 'steps': [
        {'do': 'new', 'slot': 0, 'size': 1},
        {'do': 'parse_hex_at', 'slot': 0, 'prefix': '31', 'bytes': '3132', 'count': 3}]},
      'integer out of range')
    m('base-set-parse-at-negative-count', {'op': 'base_set', 'steps': [
        {'do': 'new', 'slot': 0, 'size': 1},
        {'do': 'parse_hex_at', 'slot': 0, 'prefix': '31', 'bytes': '3132', 'count': -1}]},
      'integer out of range')
    m('circular-transform-keys', {'op': 'array_circular', 'mode': 'fixture', 'steps': [],
                                  'call': {'fn': 'GetTransform', 'n': 0}}, 'unexpected or missing field')
    m('circular-transform-pos', {'op': 'array_circular', 'mode': 'fixture', 'steps': [],
                                 'call': {'fn': 'GetTransform', 'n': 0, 'pos': [1]}}, 'expected pair')
    m('grid-transform-pos', {'op': 'array_grid', 'mode': 'fixture', 'steps': [],
                             'call': {'fn': 'GetTransform', 'n': 0, 'pos': [0, 2**31]}},
      'integer out of range')
    m('base-set-iter-pos', {'op': 'base_set', 'steps': [{'do': 'new', 'slot': 0, 'size': 1},
                                                        {'do': 'iter', 'slot': 0, 'const': True, 'a': 'middle',
                                                         'b': 'end', 'add': 0, 'deref': False}]},
      'unknown position')
    m('base-set-steps', {'op': 'base_set', 'steps': [{'do': 'state', 'slot': 0}] * (LIMIT + 1)},
      'too many steps')
    m('base-set-count', {'op': 'base_set', 'steps': [{'do': 'new', 'slot': 0, 'size': 1},
                                                     {'do': 'set_bits_from', 'slot': 0, 'index': 0,
                                                      'steps': LIMIT + 1}]},
      'integer out of range')
    m('base-set-step-object', {'op': 'base_set', 'steps': [3]}, 'expected object')
    m('formatter-index', {'op': 'column_formatter', 'units_provider': 4, 'include_units': True,
                          'bool_format': 0, 'reporter': 0}, 'integer out of range')
    m('formatter-bool', {'op': 'column_formatter', 'units_provider': 0, 'include_units': 1,
                         'bool_format': 0, 'reporter': 0}, 'expected bool')
    m('clipboard-extra', {'op': 'clipboard_mime', 'x': None}, 'unexpected or missing field')
    m('defaults-fn', {'op': 'defaults', 'calls': [{'fn': 'GetBuildVersion', 'args': []}]}, 'unknown function')
    m('defaults-arity', {'op': 'defaults', 'calls': [{'fn': 'GetVersionInfoData', 'args': []}]},
      'wrong argument count')
    m('defaults-arity-high', {'op': 'defaults', 'calls': [
        {'fn': 'ExpandPathVariables', 'args': ['a', None, None, None]}]}, 'wrong argument count')
    m('defaults-pointer', {'op': 'defaults', 'calls': [{'fn': 'AddPngToClipboardData', 'args': [4]}]},
      'integer out of range')
    m('defaults-string', {'op': 'defaults', 'calls': [{'fn': 'GetVersionInfoData', 'args': [1]}]},
      'expected string')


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
