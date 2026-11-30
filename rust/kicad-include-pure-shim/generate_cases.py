#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for unit include.application.pure.p003.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/include-pure-p003-controls.jsonl (requests both programs must refuse,
with the refusal: an undefined pinned evaluation or a malformed input). No result is written
anywhere, and the split never consults either program.

The only evaluations reachable from these requests that are undefined for some decodable
inputs are a static_cast of an int outside an unscoped enumeration's values (FRAME_T 0..127,
main_id 0..16383, HASH_FLAGS 0..255, GRLineStypeType 0..3, HOTKEY_ACTION_TYPE 0..1, and
wxWidgets' wxPenStyle -128..127 passed to a gr_basic.h function), and an access outside the
array by json_common.h's std::char_traits<wxUniChar> members; the split classifies both from
the request alone (classify_char_traits mirrors the members' access pattern). GR_DRAWMODE has
the fixed underlying type unsigned int, so every unsigned value is defined. Doubles are
written as IEEE bit patterns chosen as integers, so no floating point value is evaluated and
the output is identical on every host.

--check verifies the committed files equal the generator output, byte for byte.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.application.pure.p003'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/include-pure-p003-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
UINT_MAX = 2**32 - 1
LIMIT = 4096
SEED = 20261201
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined include operation'}

ENUM_DOMAINS = {'FRAME_T': (0, 127, 78), 'main_id': (0, 16383, None), 'HASH_FLAGS': (0, 255, None),
                'GRLineStypeType': (0, 3, None), 'HOTKEY_ACTION_TYPE': (0, 1, None)}
MAIN_ID_RANGE = (5999, 10558)
HASH_VALUES = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0xf9]
DRAWMODES = [0x01000000, 0x02000000, 0x04000000, 0x08000000, 0x10000000, 0x20000000,
             0x40000000, 0x80000000]
EDGE_INTS = [0, 1, -1, 2, 7, 50, -50, 1000, INT_MIN, INT_MIN + 1, INT_MAX, INT_MAX - 1]
EDGE_UNSIGNED = [0, 1, 2, 0x7fffffff, 0x80000000, 0x80000001, UINT_MAX, UINT_MAX - 1,
                 0x00ffffff, 0xff000000]
EDGE_U64 = [0, 1, 2, 0x9e3779b9, 2**32 - 1, 2**32, 2**63 - 1, 2**63, 2**64 - 1, 2**64 - 2,
            0x0123456789abcdef, 0xfedcba9876543210]
EDGE_BITS = [
    0x0000000000000000, 0x8000000000000000, 0x3ff0000000000000, 0xbff0000000000000,
    0x4056800000000000, 0xc056800000000000, 0x4066800000000000, 0x4076800000000000,
    0x7fefffffffffffff, 0x0000000000000001, 0x7ff0000000000000, 0xfff0000000000000,
    0x7ff8000000000000, 0xfff8000000000000, 0x7ff8000000000123, 0x7ff0000000000001,
]
EDGE_CHARS = [0, 1, 0x41, 0x7f, 0x80, 0xff, 0x100, 0xd7ff, 0xd800, 0xdfff, 0xffff, 0x10000,
              0x10ffff, 0x110000, 0x7fffffff, 0x80000000, UINT_MAX]


def hex64(v):
    return f'{v:016x}'


def hexbytes(b):
    return bytes(b).hex()


def classify_char_traits(step):
    """True when the step's member call stays inside its arrays (defined)."""
    op = step['op']
    if op == 'compare':
        s1, s2, n = step['s1'], step['s2'], step['n']
        for i in range(n):
            if i >= len(s1) or i >= len(s2):
                return False
            if s1[i] != s2[i]:
                break
        return True
    if op == 'length':
        return 0 in step['s']
    if op == 'find':
        s, n, a = step['s'], step['n'], step['a']
        for i in range(n):
            if i >= len(s):
                return False
            if s[i] == a:
                break
        return True
    if op in ('move', 'copy'):
        size, d, s, n = len(step['buffer']), step['dest'], step['src'], step['n']
        if n == 0 or (op == 'move' and d == s):
            return True
        return n <= size and d <= size - n and s <= size - n
    if op == 'assign':
        size, start, n = len(step['buffer']), step['start'], step['n']
        return n == 0 or (n <= size and start <= size - n)
    return True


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

    def rand_u64():
        return rng.choice(EDGE_U64) if rng.randrange(3) == 0 else rng.getrandbits(64)

    def rand_bits():
        return hex64(rng.choice(EDGE_BITS) if rng.randrange(2) == 0 else rng.getrandbits(64))

    def rand_color():
        return [rand_bits() for _ in range(4)]

    def rand_bytes(maxlen=24):
        n = rng.randrange(maxlen + 1)
        pool = rng.choice([range(0x20, 0x7f), range(256), [0x61, 0x62, 0x00, 0xff]])
        return [rng.choice(list(pool)) for _ in range(n)]

    def rand_char():
        return rng.choice(EDGE_CHARS) if rng.randrange(3) == 0 else rng.choice(
            [rng.randrange(0x80), rng.randrange(0x110000), rng.randrange(UINT_MAX + 1)])

    def rand_units(maxlen=12):
        return [rng.choice([rng.randrange(0x20, 0x7f), rng.randrange(0x110000), 0, 0xe9])
                for _ in range(rng.randrange(maxlen + 1))]

    # -----------------------------------------------------------------------------------------
    add('constants', {'op': 'constants'})

    # -----------------------------------------------------------------------------------------
    # Enumerations: every enumerator, the domain edges and random values inside the domain;
    # values outside it are undefined (controls).
    frame_values = list(range(0, 78))
    enum_values = {
        'FRAME_T': frame_values + [78, 100, 126, 127],
        'main_id': [5999 + i for i in range(0, 260)] + list(range(6256, 6262)) + list(range(6300, 6470))
        + [10557, 10558, 10559, 0, 1, 5998, 16382, 16383],
        'HASH_FLAGS': HASH_VALUES + [0, 3, 0x7f, 0xfe, 0xff],
        'GRLineStypeType': [0, 1, 2, 3],
        'HOTKEY_ACTION_TYPE': [0, 1],
    }
    for name, (lo, hi, _) in ENUM_DOMAINS.items():
        values = sorted(set(enum_values[name]))
        values += [rng.randrange(lo, hi + 1) for _ in range(12)]
        for i, v in enumerate(values):
            add(f'enum-{name}-{i:03d}', {'op': 'enum', 'enum': name, 'value': v})
        for i, v in enumerate([lo - 1, hi + 1, INT_MIN, INT_MAX, -7, hi * 2 + 1]):
            control(f'control-enum-{name}-undefined-{i}', {'op': 'enum', 'enum': name, 'value': v},
                    UNDEFINED)

    # -----------------------------------------------------------------------------------------
    # GR_DRAWMODE operators.
    steps = []
    for a in DRAWMODES:
        steps.append({'op': 'cast', 'a': a})
        steps.append({'op': 'not', 'a': a})
        for b in DRAWMODES:
            steps.append({'op': 'or', 'a': a, 'b': b})
            steps.append({'op': 'and', 'a': a, 'b': b})
    add('drawmode-enumerators', {'op': 'drawmode', 'steps': steps})
    for c in range(8):
        steps = []
        for _ in range(64):
            kind = rng.choice(['cast', 'not', 'or', 'and'])
            a = rng.choice(DRAWMODES + EDGE_UNSIGNED) if rng.randrange(2) else rand_unsigned()
            step = {'op': kind, 'a': a}
            if kind in ('or', 'and'):
                step['b'] = rng.choice(DRAWMODES + EDGE_UNSIGNED) if rng.randrange(2) else rand_unsigned()
            steps.append(step)
        add(f'drawmode-random-{c}', {'op': 'drawmode', 'steps': steps})
    add('drawmode-empty', {'op': 'drawmode', 'steps': []})

    # -----------------------------------------------------------------------------------------
    # hashtables.h.
    steps = [{'op': 'combine', 'seed': hex64(s), 'value': hex64(v)} for s in EDGE_U64[:6]
             for v in EDGE_U64[:6]]
    add('hash-combine-edges', {'op': 'hashtables', 'steps': steps})
    for c in range(6):
        steps = [{'op': 'combine', 'seed': hex64(rand_u64()), 'value': hex64(rand_u64())}
                 for _ in range(48)]
        add(f'hash-combine-random-{c}', {'op': 'hashtables', 'steps': steps})
    fixed = [b'', b'a', b'abc', b'Eeschema', b'PcbNew', b'\xff', b'\x80\x81', b'a\x00b', b'\x00',
             b'hello world', bytes(range(1, 256)), b'z' * 4000]
    add('hash-fnv-fixed', {'op': 'hashtables', 'steps': [{'op': 'fnv', 's': f.hex()} for f in fixed]})
    for c in range(6):
        add(f'hash-fnv-random-{c}', {'op': 'hashtables', 'steps': [
            {'op': 'fnv', 's': hexbytes(rand_bytes(40))} for _ in range(40)]})
    pairs = [(b'', b''), (b'a', b'a'), (b'a', b'A'), (b'abc', b'abd'), (b'ab', b'abc'),
             (b'abc\x00x', b'abc'), (b'\x00a', b'\x00b'), (b'\xff', b'\x7f'), (b'x' * 100, b'x' * 100)]
    add('hash-equal-fixed', {'op': 'hashtables', 'steps': [
        {'op': 'equal', 'x': x.hex(), 'y': y.hex()} for x, y in pairs]})
    for c in range(4):
        steps = []
        for _ in range(40):
            x = rand_bytes(6)
            y = list(x) if rng.randrange(2) else rand_bytes(6)
            steps.append({'op': 'equal', 'x': hexbytes(x), 'y': hexbytes(y)})
        add(f'hash-equal-random-{c}', {'op': 'hashtables', 'steps': steps})
    for c in range(10):
        keys = [hexbytes(rand_bytes(5)) for _ in range(6)] + ['', '6100', '61006200']
        steps = []
        for _ in range(rng.randrange(10, 80)):
            kind = rng.choice(['emplace', 'emplace', 'find', 'count', 'erase', 'size'])
            step = {'op': kind}
            if kind != 'size':
                step['key'] = rng.choice(keys)
            if kind == 'emplace':
                step['value'] = rand_int()
            steps.append(step)
        add(f'hash-keyword-map-{c}', {'op': 'hashtables', 'steps': steps})

    # -----------------------------------------------------------------------------------------
    # increment.h.
    add('increment-defaults', {'op': 'increment', 'steps': [{'op': 'read'}, {'op': 'copy'}]})
    for c in range(10):
        steps = []
        for _ in range(rng.randrange(1, 30)):
            kind = rng.choice(['set_skip', 'set_max', 'read', 'copy'])
            step = {'op': kind}
            if kind == 'set_skip':
                step['value'] = rng.choice([True, False])
            elif kind == 'set_max':
                step['value'] = rand_int()
            steps.append(step)
        add(f'increment-program-{c}', {'op': 'increment', 'steps': steps})

    # -----------------------------------------------------------------------------------------
    # item_realignment.h.
    def rand_transform():
        return [rand_bits(), rand_int(), rand_int()]

    def rand_points():
        return [[rand_int(), rand_int()] for _ in range(rng.randrange(6))]

    add('realign-defaults', {'op': 'realign', 'steps': [{'op': 'read'}]})
    for c in range(14):
        steps = []
        for _ in range(rng.randrange(1, 16)):
            kind = rng.choice(['assign', 'read', 'get_transform'])
            if kind == 'assign':
                steps.append({'op': 'assign', 'transform': rand_transform()})
            elif kind == 'read':
                steps.append({'op': 'read'})
            else:
                steps.append({'op': 'get_transform', 'a': rand_points(), 'b': rand_points(),
                              'reply': None if rng.randrange(3) == 0 else rand_transform()})
        add(f'realign-program-{c}', {'op': 'realign', 'steps': steps})

    # -----------------------------------------------------------------------------------------
    # The default arguments of gr_basic.h and hotkeys_basic.h (and explicit arguments).
    def rand_dc():
        return rng.choice([None, 0, 1, 2, 3])

    def rand_style():
        return rng.choice([100, 101, 106, 116, -1, 0, -128, 127, 50])

    def gr_call(fn, nargs):
        if fn == 'GRSetColorPen':
            args = [rand_int(), rand_style()][:nargs]
            return {'fn': fn, 'dc': rand_dc(), 'color': rand_color(), 'args': args}
        if fn == 'GRSetBrush':
            return {'fn': fn, 'dc': rand_dc(), 'color': rand_color(),
                    'args': [rng.choice([True, False])][:nargs]}
        if fn == 'GRLine':
            return {'fn': fn, 'dc': rand_dc(), 'start': [rand_int(), rand_int()],
                    'end': [rand_int(), rand_int()], 'width': rand_int(), 'color': rand_color(),
                    'args': [rand_style()][:nargs]}
        return {'fn': fn, 'dc': rand_dc(), 'x1': rand_int(), 'y1': rand_int(), 'x2': rand_int(),
                'y2': rand_int(), 'width': rand_int(), 'color': rand_color(),
                'args': [rand_style()][:nargs]}

    def hotkey_call(fn, nargs):
        if fn == 'KeyNameFromKeyCode':
            args = [rng.choice([None, True, False])][:nargs]
            return {'fn': fn, 'code': rand_int(), 'args': args,
                    'found_reply': rng.choice([True, False]), 'reply': rand_units()}
        return {'fn': fn, 'text': rand_units(), 'hotkey': rand_int(),
                'args': [rng.choice([0, 1])][:nargs], 'reply': rand_units()}

    forms = [('GRSetColorPen', 0), ('GRSetColorPen', 1), ('GRSetColorPen', 2), ('GRSetBrush', 0),
             ('GRSetBrush', 1), ('GRLine', 0), ('GRLine', 1), ('GRLineXY', 0), ('GRLineXY', 1),
             ('KeyNameFromKeyCode', 0), ('KeyNameFromKeyCode', 1), ('AddHotkeyName', 0),
             ('AddHotkeyName', 1)]
    for fn, nargs in forms:
        calls = []
        for _ in range(6):
            calls.append(gr_call(fn, nargs) if fn.startswith('GR') else hotkey_call(fn, nargs))
        add(f'defaults-{fn}-{nargs}', {'op': 'defaults', 'calls': calls})
    for c in range(8):
        calls = []
        for _ in range(rng.randrange(1, 20)):
            fn, nargs = rng.choice(forms)
            calls.append(gr_call(fn, nargs) if fn.startswith('GR') else hotkey_call(fn, nargs))
        add(f'defaults-mixed-{c}', {'op': 'defaults', 'calls': calls})
    control('control-defaults-pen-style-undefined', {'op': 'defaults', 'calls': [
        {'fn': 'GRSetColorPen', 'dc': None, 'color': [hex64(0)] * 4, 'args': [1, 128]}]}, UNDEFINED)
    control('control-defaults-line-style-undefined', {'op': 'defaults', 'calls': [
        {'fn': 'GRLine', 'dc': 0, 'start': [0, 0], 'end': [1, 1], 'width': 1,
         'color': [hex64(0)] * 4, 'args': [-129]}]}, UNDEFINED)
    control('control-defaults-linexy-style-undefined', {'op': 'defaults', 'calls': [
        {'fn': 'GRLineXY', 'dc': 0, 'x1': 0, 'y1': 0, 'x2': 1, 'y2': 1, 'width': 1,
         'color': [hex64(0)] * 4, 'args': [INT_MAX]}]}, UNDEFINED)
    control('control-defaults-action-type-undefined', {'op': 'defaults', 'calls': [
        {'fn': 'AddHotkeyName', 'text': [65], 'hotkey': 1, 'args': [2], 'reply': []}]}, UNDEFINED)

    # -----------------------------------------------------------------------------------------
    # json_common.h's libc++ std::char_traits<wxUniChar>.
    def rand_buffer(maxlen=8, zero=False):
        b = [rng.choice([rand_char(), rng.randrange(4)]) for _ in range(rng.randrange(maxlen + 1))]
        if zero and (not b or 0 not in b):
            b.insert(rng.randrange(len(b) + 1), 0)
        return b

    def char_step():
        kind = rng.choice(['assign1', 'eq', 'lt', 'compare', 'length', 'find', 'move', 'copy',
                           'assign', 'not_eof', 'to_char_type', 'to_int_type', 'eq_int_type',
                           'eof'])
        if kind in ('assign1', 'eq', 'lt'):
            a = rand_char()
            b = a if rng.randrange(3) == 0 else rand_char()
            return {'op': kind, 'a': a, 'b': b}
        if kind == 'compare':
            s1 = rand_buffer()
            s2 = list(s1) if rng.randrange(2) else rand_buffer()
            if s2 and rng.randrange(3) == 0:
                s2[rng.randrange(len(s2))] = rand_char()
            n = rng.randrange(max(len(s1), len(s2)) + 2)
            return {'op': kind, 's1': s1, 's2': s2, 'n': n}
        if kind == 'length':
            return {'op': kind, 's': rand_buffer(zero=True)}
        if kind == 'find':
            s = rand_buffer()
            a = rng.choice(s) if s and rng.randrange(2) else rand_char()
            return {'op': kind, 's': s, 'n': rng.randrange(len(s) + 2), 'a': a}
        if kind in ('move', 'copy'):
            buf = rand_buffer(10)
            size = len(buf)
            return {'op': kind, 'buffer': buf, 'dest': rng.randrange(size + 1),
                    'src': rng.randrange(size + 1), 'n': rng.randrange(size + 2)}
        if kind == 'assign':
            buf = rand_buffer(10)
            size = len(buf)
            return {'op': kind, 'buffer': buf, 'start': rng.randrange(size + 1),
                    'n': rng.randrange(size + 2), 'a': rand_char()}
        if kind in ('not_eof', 'to_char_type'):
            return {'op': kind, 'c': rng.choice([-1, 0, 1, -2, INT_MIN, INT_MAX]) if rng.randrange(2)
                    else rand_int()}
        if kind == 'to_int_type':
            return {'op': kind, 'c': rand_char()}
        if kind == 'eq_int_type':
            a = rand_int()
            return {'op': kind, 'a': a, 'b': a if rng.randrange(2) else rand_int()}
        return {'op': 'eof'}

    fixed_steps = [
        {'op': 'eof'}, {'op': 'not_eof', 'c': -1}, {'op': 'not_eof', 'c': 0},
        {'op': 'to_char_type', 'c': -1}, {'op': 'to_int_type', 'c': UINT_MAX},
        {'op': 'to_int_type', 'c': 0x80000000}, {'op': 'lt', 'a': 0x80000000, 'b': 1},
        {'op': 'compare', 's1': [1, 2, 3], 's2': [1, 2, 4], 'n': 3},
        {'op': 'compare', 's1': [1, 9], 's2': [2], 'n': 1000},
        {'op': 'compare', 's1': [], 's2': [], 'n': 0},
        {'op': 'length', 's': [0]}, {'op': 'length', 's': [5, 6, 0, 7]},
        {'op': 'find', 's': [4, 5, 6], 'n': 3, 'a': 6}, {'op': 'find', 's': [4], 'n': 99, 'a': 4},
        {'op': 'move', 'buffer': [1, 2, 3, 4, 5], 'dest': 1, 'src': 0, 'n': 4},
        {'op': 'move', 'buffer': [1, 2, 3, 4, 5], 'dest': 0, 'src': 1, 'n': 4},
        {'op': 'move', 'buffer': [1, 2, 3], 'dest': 1, 'src': 1, 'n': 1000},
        {'op': 'copy', 'buffer': [1, 2, 3, 4, 5], 'dest': 1, 'src': 0, 'n': 4},
        {'op': 'copy', 'buffer': [], 'dest': 0, 'src': 0, 'n': 0},
        {'op': 'assign', 'buffer': [1, 2, 3], 'start': 3, 'n': 0, 'a': 9},
        {'op': 'assign', 'buffer': [1, 2, 3], 'start': 0, 'n': 3, 'a': UINT_MAX},
    ]
    add('char-traits-fixed', {'op': 'char_traits', 'steps': fixed_steps})
    ub = 0
    for c in range(16):
        steps = []
        while len(steps) < 32:
            step = char_step()
            if classify_char_traits(step):
                steps.append(step)
            elif ub < 12:
                control(f'control-char-traits-undefined-{ub:02d}',
                        {'op': 'char_traits', 'steps': [step]}, UNDEFINED)
                ub += 1
        add(f'char-traits-random-{c:02d}', {'op': 'char_traits', 'steps': steps})
    for i, step in enumerate([
            {'op': 'compare', 's1': [1, 2], 's2': [1, 2], 'n': 3},
            {'op': 'length', 's': [1, 2, 3]},
            {'op': 'find', 's': [1, 2], 'n': 3, 'a': 7},
            {'op': 'move', 'buffer': [1, 2, 3], 'dest': 0, 'src': 1, 'n': 3},
            {'op': 'move', 'buffer': [1, 2, 3], 'dest': 2, 'src': 0, 'n': 2},
            {'op': 'copy', 'buffer': [1, 2, 3], 'dest': 3, 'src': 3, 'n': 1},
            {'op': 'assign', 'buffer': [1, 2, 3], 'start': 1, 'n': 3, 'a': 0}]):
        assert not classify_char_traits(step)
        control(f'control-char-traits-edge-{i}', {'op': 'char_traits', 'steps': [step]}, UNDEFINED)

    # -----------------------------------------------------------------------------------------
    # ki_any.h.
    TYPES = ['int', 'double', 'vector', 'SMALL', 'BIG', 'THROWING_MOVE']
    RECORDS = ['SMALL', 'BIG', 'THROWING_MOVE']
    TARGETS = TYPES + ['const int', 'const SMALL', 'int[2]', 'function', 'unique_ptr']

    def value_args(t, poison=None):
        if t == 'int':
            return {'value': rand_int()}
        if t == 'double':
            return {'bits': rand_bits()}
        if t == 'vector':
            return {'list': [rand_int() for _ in range(rng.randrange(5))]}
        return {'value': rng.randrange(-99, 100),
                'poison': (rng.randrange(6) == 0) if poison is None else poison}

    def place_args(t, poison=None):
        if t == 'vector':
            return {'count': rng.randrange(6), 'value': rand_int()}
        return value_args(t, poison)

    def list_args(t, poison=None):
        l = [rand_int() for _ in range(rng.randrange(5))]
        if t == 'vector':
            return {'list': l}
        return {'list': l, 'value': rng.randrange(-99, 100),
                'poison': (rng.randrange(6) == 0) if poison is None else poison}

    def any_step(nslots):
        s = rng.randrange(nslots)
        other = rng.randrange(nslots)
        kind = rng.choice(['default', 'copy_construct', 'move_construct', 'value', 'value',
                           'in_place', 'in_place', 'make_any', 'in_place_il', 'make_any_il',
                           'destroy', 'copy_assign', 'copy_assign', 'move_assign', 'move_assign',
                           'swap', 'swap_free', 'assign_value', 'assign_value', 'emplace',
                           'emplace_il', 'reset', 'has_value', 'type', 'type', 'cast_ptr',
                           'cast_ptr', 'cast_ref', 'cast_copy', 'cast_move', 'cast_rref'])
        t = rng.choice(TYPES)
        if kind in ('default', 'destroy', 'reset', 'has_value', 'type'):
            return {'op': kind, 'slot': s}
        if kind in ('copy_construct', 'move_construct'):
            if nslots == 1:
                return {'op': 'type', 'slot': s}
            while other == s:
                other = rng.randrange(nslots)
            return {'op': kind, 'slot': s, 'from': other}
        if kind in ('value', 'assign_value'):
            key = 'slot'
            return {'op': kind, key: s, 'type': t, 'args': value_args(t),
                    'rvalue': rng.choice([True, False])}
        if kind in ('in_place', 'make_any', 'emplace'):
            return {'op': kind, 'slot': s, 'type': t, 'args': place_args(t)}
        if kind in ('in_place_il', 'make_any_il', 'emplace_il'):
            t = rng.choice(['BIG', 'vector'])
            return {'op': kind, 'slot': s, 'type': t, 'args': list_args(t)}
        if kind in ('copy_assign', 'move_assign', 'swap', 'swap_free'):
            return {'op': kind, 'a': s, 'b': other}
        if kind == 'cast_ptr':
            return {'op': kind, 'slot': None if rng.randrange(8) == 0 else s,
                    'target': rng.choice(TARGETS), 'const': rng.choice([True, False])}
        if kind in ('cast_ref', 'cast_copy'):
            return {'op': kind, 'slot': s, 'type': t, 'const': rng.choice([True, False])}
        return {'op': kind, 'slot': s, 'type': t}

    def any_case(name, nslots, steps):
        add(name, {'op': 'any', 'slots': nslots, 'steps': steps})

    # Scenarios covering every member and both managers deliberately.
    for t in TYPES:
        a = place_args(t, False)
        any_case(f'any-scenario-lifecycle-{t}', 3, [
            {'op': 'default', 'slot': 0}, {'op': 'has_value', 'slot': 0}, {'op': 'type', 'slot': 0},
            {'op': 'in_place', 'slot': 0, 'type': t, 'args': a},
            {'op': 'has_value', 'slot': 0}, {'op': 'type', 'slot': 0},
            {'op': 'copy_construct', 'slot': 1, 'from': 0},
            {'op': 'move_construct', 'slot': 2, 'from': 1},
            {'op': 'has_value', 'slot': 1}, {'op': 'type', 'slot': 1},
            {'op': 'cast_ref', 'slot': 2, 'type': t, 'const': True},
            {'op': 'cast_copy', 'slot': 2, 'type': t, 'const': False},
            {'op': 'cast_move', 'slot': 2, 'type': t},
            {'op': 'cast_rref', 'slot': 2, 'type': t},
            {'op': 'copy_assign', 'a': 1, 'b': 2}, {'op': 'move_assign', 'a': 0, 'b': 1},
            {'op': 'swap', 'a': 0, 'b': 2}, {'op': 'swap_free', 'a': 1, 'b': 0},
            {'op': 'swap', 'a': 0, 'b': 0}, {'op': 'copy_assign', 'a': 0, 'b': 0},
            {'op': 'move_assign', 'a': 0, 'b': 0}, {'op': 'reset', 'slot': 0},
            {'op': 'move_assign', 'a': 0, 'b': 0}, {'op': 'swap', 'a': 0, 'b': 0},
            {'op': 'copy_assign', 'a': 0, 'b': 0}, {'op': 'swap', 'a': 0, 'b': 1},
            {'op': 'cast_ref', 'slot': 0, 'type': t, 'const': False},
            {'op': 'cast_copy', 'slot': 1, 'type': 'int' if t != 'int' else 'double', 'const': True},
        ])
    for t in RECORDS:
        any_case(f'any-scenario-poison-{t}', 3, [
            {'op': 'in_place', 'slot': 0, 'type': t, 'args': {'value': 5, 'poison': True}},
            {'op': 'copy_construct', 'slot': 1, 'from': 0},
            {'op': 'has_value', 'slot': 1},
            {'op': 'in_place', 'slot': 1, 'type': 'SMALL', 'args': {'value': 6, 'poison': False}},
            {'op': 'copy_assign', 'a': 1, 'b': 0}, {'op': 'type', 'slot': 1},
            {'op': 'copy_assign', 'a': 0, 'b': 0},
            {'op': 'emplace', 'slot': 1, 'type': t, 'args': {'value': 7, 'poison': True}},
            {'op': 'cast_copy', 'slot': 1, 'type': t, 'const': True},
            {'op': 'cast_move', 'slot': 1, 'type': t},
            {'op': 'value', 'slot': 2, 'type': t, 'args': {'value': 8, 'poison': True},
             'rvalue': False},
            {'op': 'has_value', 'slot': 2},
            {'op': 'value', 'slot': 2, 'type': t, 'args': {'value': 9, 'poison': True},
             'rvalue': True},
            {'op': 'has_value', 'slot': 2},
            {'op': 'assign_value', 'slot': 0, 'type': t, 'args': {'value': 10, 'poison': True},
             'rvalue': False},
            {'op': 'assign_value', 'slot': 0, 'type': t, 'args': {'value': 11, 'poison': True},
             'rvalue': True},
            {'op': 'move_construct', 'slot': 2, 'from': 0},
            {'op': 'swap', 'a': 0, 'b': 2}, {'op': 'swap', 'a': 1, 'b': 2},
        ])
    any_case('any-scenario-ordering', 2, [
        {'op': 'in_place', 'slot': 0, 'type': 'BIG', 'args': {'value': 1, 'poison': False}},
        {'op': 'make_any', 'slot': 0, 'type': 'SMALL', 'args': {'value': 2, 'poison': False}},
        {'op': 'in_place', 'slot': 0, 'type': 'SMALL', 'args': {'value': 3, 'poison': False}},
        {'op': 'make_any_il', 'slot': 0, 'type': 'BIG', 'args': {'list': [4, 5], 'value': 6,
                                                                 'poison': False}},
        {'op': 'in_place_il', 'slot': 1, 'type': 'vector', 'args': {'list': [7, 8, 9, 10]}},
        {'op': 'make_any_il', 'slot': 1, 'type': 'vector', 'args': {'list': []}},
        {'op': 'emplace_il', 'slot': 0, 'type': 'vector', 'args': {'list': [1]}},
        {'op': 'emplace_il', 'slot': 1, 'type': 'BIG', 'args': {'list': [2, 3, 4], 'value': 5,
                                                                'poison': False}},
        {'op': 'value', 'slot': 0, 'type': 'THROWING_MOVE', 'args': {'value': 1, 'poison': False},
         'rvalue': True},
        {'op': 'value', 'slot': 0, 'type': 'SMALL', 'args': {'value': 2, 'poison': False},
         'rvalue': False},
        {'op': 'assign_value', 'slot': 0, 'type': 'BIG', 'args': {'value': 3, 'poison': False},
         'rvalue': True},
        {'op': 'assign_value', 'slot': 1, 'type': 'SMALL', 'args': {'value': 4, 'poison': False},
         'rvalue': False},
        {'op': 'destroy', 'slot': 0}, {'op': 'has_value', 'slot': 0},
        {'op': 'copy_construct', 'slot': 1, 'from': 0}, {'op': 'type', 'slot': 1},
        {'op': 'swap', 'a': 0, 'b': 1}, {'op': 'cast_ptr', 'slot': 0, 'target': 'SMALL',
                                         'const': True},
    ])
    any_case('any-scenario-casts', 2, [
        {'op': 'in_place', 'slot': 0, 'type': 'SMALL', 'args': {'value': 1, 'poison': False}},
        {'op': 'in_place', 'slot': 1, 'type': 'int', 'args': {'value': 2}}]
        + [{'op': 'cast_ptr', 'slot': s, 'target': tg, 'const': c} for s in (None, 0, 1)
           for tg in TARGETS for c in (True, False)]
        + [{'op': op, 'slot': s, 'type': ty, 'const': c} for op in ('cast_ref', 'cast_copy')
           for s in (0, 1) for ty in TYPES for c in (True, False)]
        + [{'op': op, 'slot': s, 'type': ty} for op in ('cast_move', 'cast_rref') for s in (0, 1)
           for ty in TYPES])
    for c in range(60):
        nslots = rng.randrange(1, 9)
        steps = [any_step(nslots) for _ in range(rng.randrange(1, 60))]
        any_case(f'any-random-{c:02d}', nslots, steps)
    any_case('any-empty-program', 1, [])

    # -----------------------------------------------------------------------------------------
    # json_schema_validator.h (deferred: the constructor is common.application.ui.p024's).
    schemas = [
        ({'type': 'object', 'properties': {'a': {'type': 'integer'}}, 'required': ['a']},
         [{'a': 1}, {'a': 'x'}, {}, [1]]),
        ({'type': 'object', 'properties': {'b': {'type': 'string', 'default': 'z'}}},
         [{}, {'b': 'y'}, {'b': 3}]),
        ({'type': 'array', 'items': {'type': 'number', 'minimum': 0}, 'maxItems': 2},
         [[1, 2], [1, -1], [1, 2, 3], 'no']),
        ({'definitions': {'x': {'type': 'boolean'}}, '$ref': '#/definitions/x'},
         [True, 1]),
    ]
    for i, (schema, instances) in enumerate(schemas):
        for j, inst in enumerate(instances):
            add(f'schema-validator-{i}-{j}', {'op': 'schema_validator', 'schema': schema,
                                              'instance': inst})

    # -----------------------------------------------------------------------------------------
    # Malformed requests (the same refusal from both programs).
    malformed('op-missing', {}, 'expected op string')
    malformed('op-unknown', {'op': 'nope'}, 'unknown operation')
    malformed('constants-extra', {'op': 'constants', 'x': 1}, 'unexpected or missing field')
    malformed('enum-unknown', {'op': 'enum', 'enum': 'X', 'value': 0}, 'unknown enumeration')
    malformed('enum-name-type', {'op': 'enum', 'enum': 1, 'value': 0}, 'expected string')
    malformed('enum-value-float', {'op': 'enum', 'enum': 'FRAME_T', 'value': 1.5},
              'integer out of range')
    malformed('enum-value-big', {'op': 'enum', 'enum': 'FRAME_T', 'value': 2**31},
              'integer out of range')
    malformed('drawmode-negative', {'op': 'drawmode', 'steps': [{'op': 'cast', 'a': -1}]},
              'integer out of range')
    malformed('drawmode-big', {'op': 'drawmode', 'steps': [{'op': 'not', 'a': 2**32}]},
              'integer out of range')
    malformed('drawmode-step-op', {'op': 'drawmode', 'steps': [{'op': 'xor', 'a': 1, 'b': 2}]},
              'unknown operation')
    malformed('drawmode-too-many', {'op': 'drawmode', 'steps': [{'op': 'cast', 'a': 0}] * (LIMIT + 1)},
              'too many steps')
    malformed('hash-hex-odd', {'op': 'hashtables', 'steps': [{'op': 'fnv', 's': 'abc'}]},
              'invalid hex')
    malformed('hash-hex-upper', {'op': 'hashtables', 'steps': [{'op': 'fnv', 's': 'AB'}]},
              'invalid hex')
    malformed('hash-hex-type', {'op': 'hashtables', 'steps': [{'op': 'fnv', 's': 1}]},
              'expected hex')
    malformed('hash-seed-short', {'op': 'hashtables', 'steps': [
        {'op': 'combine', 'seed': '00', 'value': hex64(0)}]}, 'invalid hex')
    malformed('hash-map-key-missing', {'op': 'hashtables', 'steps': [{'op': 'find'}]},
              'unexpected or missing field')
    malformed('increment-skip-type', {'op': 'increment', 'steps': [{'op': 'set_skip', 'value': 1}]},
              'expected bool')
    malformed('realign-transform-short', {'op': 'realign', 'steps': [
        {'op': 'assign', 'transform': [hex64(0), 1]}]}, 'expected three components')
    malformed('realign-point-short', {'op': 'realign', 'steps': [
        {'op': 'get_transform', 'a': [[1]], 'b': [], 'reply': None}]}, 'expected two components')
    malformed('defaults-fn-unknown', {'op': 'defaults', 'calls': [{'fn': 'GRCircle'}]},
              'unknown operation')
    malformed('defaults-too-many-args', {'op': 'defaults', 'calls': [
        {'fn': 'GRSetBrush', 'dc': None, 'color': [hex64(0)] * 4, 'args': [True, False]}]},
              'too many arguments')
    malformed('defaults-dc-range', {'op': 'defaults', 'calls': [
        {'fn': 'GRSetBrush', 'dc': 4, 'color': [hex64(0)] * 4, 'args': []}]},
              'integer out of range')
    malformed('defaults-color-short', {'op': 'defaults', 'calls': [
        {'fn': 'GRSetBrush', 'dc': None, 'color': [hex64(0)] * 3, 'args': []}]},
              'expected four components')
    malformed('defaults-found-type', {'op': 'defaults', 'calls': [
        {'fn': 'KeyNameFromKeyCode', 'code': 1, 'args': [1], 'found_reply': True, 'reply': []}]},
              'expected bool')
    malformed('char-traits-index', {'op': 'char_traits', 'steps': [
        {'op': 'move', 'buffer': [1], 'dest': 2, 'src': 0, 'n': 0}]}, 'index out of range')
    malformed('char-traits-negative', {'op': 'char_traits', 'steps': [
        {'op': 'compare', 's1': [], 's2': [], 'n': -1}]}, 'integer out of range')
    malformed('char-traits-char-range', {'op': 'char_traits', 'steps': [
        {'op': 'eq', 'a': 2**32, 'b': 0}]}, 'integer out of range')
    malformed('any-slots-zero', {'op': 'any', 'slots': 0, 'steps': []}, 'integer out of range')
    malformed('any-slots-many', {'op': 'any', 'slots': 9, 'steps': []}, 'integer out of range')
    malformed('any-slot-range', {'op': 'any', 'slots': 2, 'steps': [{'op': 'default', 'slot': 2}]},
              'integer out of range')
    malformed('any-alias-copy', {'op': 'any', 'slots': 2, 'steps': [
        {'op': 'copy_construct', 'slot': 1, 'from': 1}]}, 'slot aliases its source')
    malformed('any-alias-move', {'op': 'any', 'slots': 2, 'steps': [
        {'op': 'move_construct', 'slot': 0, 'from': 0}]}, 'slot aliases its source')
    malformed('any-type-unknown', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'in_place', 'slot': 0, 'type': 'long', 'args': {'value': 1}}]}, 'unknown type')
    malformed('any-target-unknown', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'cast_ptr', 'slot': None, 'target': 'const BIG', 'const': True}]}, 'unknown type')
    malformed('any-il-type', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'in_place_il', 'slot': 0, 'type': 'SMALL', 'args': {'list': []}}]},
              'type has no initializer_list constructor')
    malformed('any-il-long', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'in_place_il', 'slot': 0, 'type': 'vector', 'args': {'list': [1, 2, 3, 4, 5]}}]},
              'list too long')
    malformed('any-vector-count', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'in_place', 'slot': 0, 'type': 'vector', 'args': {'count': 65, 'value': 0}}]},
              'integer out of range')
    malformed('any-vector-list', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'value', 'slot': 0, 'type': 'vector', 'args': {'list': [0] * 65},
         'rvalue': True}]}, 'list too long')
    malformed('any-args-keys', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'in_place', 'slot': 0, 'type': 'SMALL', 'args': {'value': 1}}]},
              'unexpected or missing field')
    malformed('any-poison-type', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'in_place', 'slot': 0, 'type': 'BIG', 'args': {'value': 1, 'poison': 0}}]},
              'expected bool')
    malformed('any-step-op', {'op': 'any', 'slots': 1, 'steps': [{'op': 'clear', 'slot': 0}]},
              'unknown operation')
    malformed('any-disengaged-args', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'emplace', 'slot': 0, 'type': 'int', 'args': 1}]}, 'expected object')
    malformed('schema-type', {'op': 'schema_validator', 'schema': [], 'instance': 1},
              'expected object')

    # -----------------------------------------------------------------------------------------
    # ki_any.h with a second module's managers (appended after every earlier case and control,
    # so those stay a byte-identical prefix). "module" objects are made by the adapter's
    # second ki::any module, whose Manager<T>::m_manage_fn are not the adapter's: any_cast
    # accepts them only through the equal type hash_code.
    MODULE_TYPES = ['int', 'double', 'vector']

    def module_step(nslots):
        s = rng.randrange(nslots)
        other = rng.randrange(nslots)
        kind = rng.choice(['module', 'module', 'module', 'same_manager', 'same_manager'])
        if kind == 'same_manager':
            return {'op': kind, 'a': s, 'b': other}
        t = rng.choice(MODULE_TYPES)
        return {'op': kind, 'slot': s, 'type': t, 'args': place_args(t)}

    for t in MODULE_TYPES:
        a = place_args(t)
        others = [o for o in TYPES if o != t]
        any_case(f'any-module-scenario-{t}', 4, [
            {'op': 'module', 'slot': 0, 'type': t, 'args': a},
            {'op': 'in_place', 'slot': 1, 'type': t, 'args': place_args(t)},
            {'op': 'same_manager', 'a': 0, 'b': 1}, {'op': 'same_manager', 'a': 0, 'b': 0},
            {'op': 'type', 'slot': 0}, {'op': 'type', 'slot': 1}, {'op': 'has_value', 'slot': 0},
            {'op': 'cast_ptr', 'slot': 0, 'target': t, 'const': True},
            {'op': 'cast_ptr', 'slot': 0, 'target': t, 'const': False},
            {'op': 'cast_ref', 'slot': 0, 'type': t, 'const': True},
            {'op': 'cast_ref', 'slot': 0, 'type': t, 'const': False},
            {'op': 'cast_copy', 'slot': 0, 'type': t, 'const': True},
            {'op': 'cast_copy', 'slot': 0, 'type': t, 'const': False},
            {'op': 'cast_rref', 'slot': 0, 'type': t}]
            + [{'op': 'cast_ptr', 'slot': 0, 'target': o, 'const': True} for o in others]
            + [{'op': 'cast_ref', 'slot': 0, 'type': o, 'const': False} for o in others]
            + [{'op': 'copy_construct', 'slot': 2, 'from': 0},
               {'op': 'same_manager', 'a': 2, 'b': 0}, {'op': 'same_manager', 'a': 2, 'b': 1},
               {'op': 'cast_copy', 'slot': 2, 'type': t, 'const': True},
               {'op': 'move_construct', 'slot': 3, 'from': 2},
               {'op': 'same_manager', 'a': 3, 'b': 0}, {'op': 'has_value', 'slot': 2},
               {'op': 'same_manager', 'a': 2, 'b': 2},
               {'op': 'cast_move', 'slot': 0, 'type': t},
               {'op': 'cast_ptr', 'slot': 0, 'target': t, 'const': True},
               {'op': 'swap', 'a': 1, 'b': 3}, {'op': 'same_manager', 'a': 1, 'b': 0},
               {'op': 'cast_ref', 'slot': 1, 'type': t, 'const': True},
               {'op': 'copy_assign', 'a': 3, 'b': 0}, {'op': 'same_manager', 'a': 3, 'b': 0},
               {'op': 'emplace', 'slot': 0, 'type': t, 'args': place_args(t)},
               {'op': 'same_manager', 'a': 0, 'b': 3}, {'op': 'same_manager', 'a': 0, 'b': 2},
               {'op': 'reset', 'slot': 3}, {'op': 'reset', 'slot': 2},
               {'op': 'same_manager', 'a': 3, 'b': 2},
               {'op': 'module', 'slot': 2, 'type': t, 'args': a},
               {'op': 'assign_value', 'slot': 2, 'type': t, 'args': value_args(t), 'rvalue': True},
               {'op': 'same_manager', 'a': 2, 'b': 0},
               {'op': 'module', 'slot': 1, 'type': t, 'args': a},
               {'op': 'move_assign', 'a': 3, 'b': 1}, {'op': 'same_manager', 'a': 3, 'b': 0},
               {'op': 'cast_ptr', 'slot': 3, 'target': t, 'const': False},
               {'op': 'destroy', 'slot': 3}, {'op': 'same_manager', 'a': 3, 'b': 0}])
    any_case('any-module-casts', 3, [
        {'op': 'module', 'slot': 0, 'type': 'int', 'args': {'value': 42}},
        {'op': 'module', 'slot': 1, 'type': 'double', 'args': {'bits': hex64(0x4045000000000000)}},
        {'op': 'module', 'slot': 2, 'type': 'vector', 'args': {'count': 3, 'value': -7}}]
        + [{'op': 'cast_ptr', 'slot': s, 'target': tg, 'const': c} for s in (0, 1, 2)
           for tg in TARGETS for c in (True, False)]
        + [{'op': op, 'slot': s, 'type': ty, 'const': c} for op in ('cast_ref', 'cast_copy')
           for s in (0, 1, 2) for ty in TYPES for c in (True, False)]
        + [{'op': op, 'slot': s, 'type': ty} for op in ('cast_rref', 'cast_move')
           for s in (0, 1, 2) for ty in TYPES])
    for c in range(20):
        nslots = rng.randrange(1, 9)
        steps = [module_step(nslots) if rng.randrange(3) == 0 else any_step(nslots)
                 for _ in range(rng.randrange(1, 60))]
        any_case(f'any-module-random-{c:02d}', nslots, steps)
    malformed('any-module-record', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'module', 'slot': 0, 'type': 'SMALL', 'args': {'value': 1, 'poison': False}}]},
              'type has no module constructor')
    malformed('any-module-type', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'module', 'slot': 0, 'type': 'long', 'args': {'value': 1}}]}, 'unknown type')
    malformed('any-module-args-keys', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'module', 'slot': 0, 'type': 'vector', 'args': {'list': [1]}}]},
              'unexpected or missing field')
    malformed('any-module-vector-count', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'module', 'slot': 0, 'type': 'vector', 'args': {'count': 65, 'value': 0}}]},
              'integer out of range')
    malformed('any-module-args-type', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'module', 'slot': 0, 'type': 'int', 'args': 1}]}, 'expected object')
    malformed('any-module-slot-range', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'module', 'slot': 1, 'type': 'int', 'args': {'value': 1}}]},
              'integer out of range')
    malformed('any-same-manager-keys', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'same_manager', 'a': 0}]}, 'unexpected or missing field')
    malformed('any-same-manager-range', {'op': 'any', 'slots': 2, 'steps': [
        {'op': 'same_manager', 'a': 0, 'b': 2}]}, 'integer out of range')

    # -----------------------------------------------------------------------------------------
    # An equal hash_code of distinct types (appended after every earlier case and control). The
    # second module's "probe" object is its own anonymous-namespace Probe, and the adapter has
    # another: two types with the same mangled name N12_GLOBAL__N_15ProbeE, so the same
    # hash_code, and distinct managers. any_cast<Probe> accepts the module's object by the hash
    # and returns a non-null pointer, which is defined; the "probe" target observes only that
    # pointer (reading through it would be undefined, and no request reads a Probe).
    def probe_ptr(s, c=True):
        return {'op': 'cast_ptr', 'slot': s, 'target': 'probe', 'const': c}

    small = {'value': 3, 'poison': False}
    any_case('any-module-probe', 4, [
        {'op': 'module', 'slot': 0, 'type': 'probe', 'args': {'value': 42}},
        {'op': 'type', 'slot': 0}, {'op': 'has_value', 'slot': 0},
        probe_ptr(0, True), probe_ptr(0, False)]
        + [{'op': 'cast_ptr', 'slot': 0, 'target': tg, 'const': c} for tg in TARGETS
           for c in (True, False)]
        + [{'op': op, 'slot': 0, 'type': ty, 'const': c} for op in ('cast_ref', 'cast_copy')
           for ty in TYPES for c in (True, False)]
        + [{'op': op, 'slot': 0, 'type': ty} for op in ('cast_rref', 'cast_move') for ty in TYPES]
        + [{'op': 'module', 'slot': 1, 'type': 'int', 'args': {'value': 42}},
           {'op': 'in_place', 'slot': 2, 'type': 'SMALL', 'args': small},
           probe_ptr(1, True), probe_ptr(1, False), probe_ptr(2, True), probe_ptr(None, True),
           probe_ptr(None, False),
           {'op': 'same_manager', 'a': 0, 'b': 1}, {'op': 'same_manager', 'a': 0, 'b': 0},
           {'op': 'copy_construct', 'slot': 3, 'from': 0}, {'op': 'same_manager', 'a': 3, 'b': 0},
           probe_ptr(3, False),
           {'op': 'swap', 'a': 0, 'b': 2}, probe_ptr(0), probe_ptr(2, False),
           {'op': 'same_manager', 'a': 2, 'b': 3}, {'op': 'type', 'slot': 0},
           {'op': 'move_assign', 'a': 1, 'b': 2}, {'op': 'type', 'slot': 1},
           probe_ptr(1, False), {'op': 'has_value', 'slot': 2}, probe_ptr(2),
           {'op': 'copy_assign', 'a': 2, 'b': 3}, {'op': 'same_manager', 'a': 2, 'b': 1},
           probe_ptr(2),
           {'op': 'module', 'slot': 0, 'type': 'probe', 'args': {'value': -7}},
           {'op': 'same_manager', 'a': 0, 'b': 3}, probe_ptr(0, False),
           {'op': 'emplace', 'slot': 3, 'type': 'int', 'args': {'value': 1}}, probe_ptr(3),
           {'op': 'reset', 'slot': 1}, probe_ptr(1), {'op': 'type', 'slot': 1},
           {'op': 'destroy', 'slot': 0}, probe_ptr(0)])
    malformed('any-module-probe-args', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'module', 'slot': 0, 'type': 'probe', 'args': {'value': 1, 'poison': False}}]},
              'unexpected or missing field')
    malformed('any-probe-in-place', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'in_place', 'slot': 0, 'type': 'probe', 'args': {'value': 1}}]}, 'unknown type')
    malformed('any-probe-cast-ref', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'cast_ref', 'slot': 0, 'type': 'probe', 'const': True}]}, 'unknown type')
    malformed('any-probe-cast-copy', {'op': 'any', 'slots': 1, 'steps': [
        {'op': 'cast_copy', 'slot': 0, 'type': 'probe', 'const': False}]}, 'unknown type')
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
