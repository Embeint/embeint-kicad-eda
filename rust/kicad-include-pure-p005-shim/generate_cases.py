#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for unit include.application.pure.p005.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/include-pure-p005-controls.jsonl (requests both programs must refuse,
with the refusal: an undefined pinned evaluation or a malformed input). No result is written
anywhere, and the split never consults either program.

The evaluations reachable from these requests that are undefined for some decodable inputs:

- ORIGIN_TRANSFORMS's protected static templates for int and long long: a signed overflow of
  `displayValue -= aUserOrigin` / `internalValue += aUserOrigin`, or the negation of the most
  negative value (classify_origin mirrors each template's steps);
- a PROPERTY_HOLDER or PROPERTY_MIXIN step on a deleted object (use after free);
- SafeCast or SafeDelete of a PROPERTY_MIXIN (read and deleted as another type), or SafeDelete
  of a mixin's holder (a subobject).

The property programs track which objects are alive, so a public program never reaches one.
Doubles and floats are written as IEEE bit patterns chosen as integers, so no floating point
value is evaluated and the output is identical on every host.

--check verifies the committed files equal the generator output, byte for byte.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.application.pure.p005'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/include-pure-p005-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
LL_MIN, LL_MAX = -2**63, 2**63 - 1
UINT_MAX = 2**32 - 1
LIMIT = 4096
SEED = 20261201
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined include operation'}

EDGE_INTS = [0, 1, -1, 2, -2, 7, 1000, -1000, INT_MAX, INT_MIN, INT_MAX - 1, INT_MIN + 1,
             2**30, -2**30]
EDGE_LLS = [0, 1, -1, LL_MAX, LL_MIN, LL_MAX - 1, LL_MIN + 1, INT_MAX, INT_MIN, 2**40, -2**40]
EDGE_DOUBLES = [0x0000000000000000, 0x8000000000000000, 0x3ff0000000000000, 0xbff0000000000000,
                0x7ff0000000000000, 0xfff0000000000000, 0x7ff8000000000000, 0xfff8000000000000,
                0x7ff0000000000001, 0x0000000000000001, 0x800fffffffffffff, 0x7fefffffffffffff,
                0x41dfffffffc00000, 0xc1e0000000000000, 0x4341c37937e08000]
EDGE_FLOATS = [0x00000000, 0x80000000, 0x3f800000, 0x7f800000, 0xff800000, 0x7fc00000,
               0x00000001, 0x7f7fffff]
FNS = ['ToDisplayRel', 'FromDisplayRel', 'ToDisplayAbs', 'FromDisplayAbs']
TYPES = ['int', 'long long', 'double']
VALUE_TYPES = ['bool', 'int', 'unsigned', 'long long', 'double', 'float', 'string', 'cstr', 'any']


def hex64(bits):
    return f'{bits:016x}'


def hex32(bits):
    return f'{bits:08x}'


def hexbytes(data):
    return data.hex()


def classify_origin(fn, typ, value, origin, invert):
    """True when the template's integer evaluation overflows (undefined)."""
    if typ == 'double':
        return False
    lo, hi = (INT_MIN, INT_MAX) if typ == 'int' else (LL_MIN, LL_MAX)

    def neg(v):
        return -v if invert and v != 0 else v

    def fits(v):
        return lo <= v <= hi

    if fn in ('ToDisplayRel', 'FromDisplayRel'):
        return not fits(neg(value))
    if fn == 'ToDisplayAbs':
        difference = value - origin
        return not fits(difference) or not fits(neg(difference))
    inverted = neg(value)
    return not fits(inverted) or not fits(inverted + origin)


def build():
    rng = random.Random(SEED)
    cases = []
    controls = []

    def case(name, inp):
        cases.append({'unit': UNIT, 'case': name, 'input': inp})

    def control(name, inp, error):
        controls.append({'request': {'unit': UNIT, 'case': name, 'input': inp}, 'error': error})

    def malformed(name, inp, message):
        control(f'control-{name}', inp, {'kind': 'invalid_input', 'message': message})

    def rand_int():
        return rng.choice(EDGE_INTS) if rng.randrange(3) == 0 else rng.randrange(INT_MIN, INT_MAX + 1)

    def rand_small():
        return rng.randrange(-1000, 1001)

    def rand_ll():
        return rng.choice(EDGE_LLS) if rng.randrange(3) == 0 else rng.randrange(LL_MIN, LL_MAX + 1)

    def rand_double():
        if rng.randrange(3) == 0:
            return rng.choice(EDGE_DOUBLES)
        return rng.getrandbits(64)

    def rand_float():
        if rng.randrange(3) == 0:
            return rng.choice(EDGE_FLOATS)
        return rng.getrandbits(32)

    def rand_units(maximum=8):
        pool = [0, 1, 0x41, 0x7a, 0xe9, 0x20ac, 0xd800, 0xdfff, 0x10ffff, 0x110000, -1, INT_MIN,
                INT_MAX]
        return [rng.choice(pool) if rng.randrange(2) else rng.randrange(0x20, 0x7f)
                for _ in range(rng.randrange(maximum + 1))]

    # constants and defaults ------------------------------------------------------------
    case('constants', {'op': 'constants'})
    case('defaults', {'op': 'defaults'})

    # default arguments -----------------------------------------------------------------
    for i in range(6):
        case(f'default-args-create-or-update-{i}',
             {'op': 'default_args', 'call': 'CreateOrUpdate', 'key': rand_units(),
              'title': rand_units(), 'description': rand_units(12)})
    case('default-args-get-stock-data-path', {'op': 'default_args', 'call': 'GetStockDataPath'})
    for i in range(3):
        case(f'default-args-ensure-path-exists-{i}',
             {'op': 'default_args', 'call': 'EnsurePathExists', 'path': rand_units(16)})
    case('default-args-calculate-user-settings-path',
         {'op': 'default_args', 'call': 'CalculateUserSettingsPath'})
    for flag in (True, False):
        case(f'default-args-calculate-user-settings-path-{str(flag).lower()}',
             {'op': 'default_args', 'call': 'CalculateUserSettingsPath', 'aIncludeVer': flag})
    case('default-args-get-3d-cache-manager', {'op': 'default_args', 'call': 'Get3DCacheManager'})

    # origin_static ---------------------------------------------------------------------
    undefined_count = 0
    for fn in FNS:
        absolute = fn.endswith('Abs')
        for typ in TYPES:
            for i in range(24):
                invert = bool(rng.randrange(2)) if i >= 4 else (i % 2 == 0)
                if typ == 'int':
                    value = rand_int()
                    encoded = value
                elif typ == 'long long':
                    value = rand_ll()
                    encoded = value
                else:
                    value = rand_double()
                    encoded = hex64(value)
                origin = rand_int() if rng.randrange(2) else rand_small()
                inp = {'op': 'origin_static', 'fn': fn, 'type': typ, 'value': encoded}
                if absolute:
                    inp['origin'] = origin
                inp['invert'] = invert
                slug = typ.replace(' ', '-')
                if classify_origin(fn, typ, value, origin if absolute else 0, invert):
                    control(f'undefined-origin-static-{fn}-{slug}-{undefined_count}', inp,
                            UNDEFINED)
                    undefined_count += 1
                else:
                    case(f'origin-static-{fn}-{slug}-{i}', inp)
    # The boundaries each refusal stands next to.
    boundaries = [
        ('ToDisplayRel', 'int', INT_MIN, 0, True), ('ToDisplayRel', 'int', INT_MIN, 0, False),
        ('ToDisplayRel', 'int', INT_MIN + 1, 0, True),
        ('FromDisplayRel', 'long long', LL_MIN, 0, True),
        ('FromDisplayRel', 'long long', LL_MIN + 1, 0, True),
        ('ToDisplayAbs', 'int', INT_MIN, 1, False), ('ToDisplayAbs', 'int', INT_MIN, 0, False),
        ('ToDisplayAbs', 'int', INT_MAX, -1, False), ('ToDisplayAbs', 'int', -1, INT_MAX, True),
        ('ToDisplayAbs', 'int', 0, INT_MIN, False), ('ToDisplayAbs', 'int', 0, INT_MIN + 1, True),
        ('ToDisplayAbs', 'int', -1, INT_MAX, False), ('ToDisplayAbs', 'int', 5, 5, True),
        ('ToDisplayAbs', 'long long', LL_MIN, 1, False),
        ('ToDisplayAbs', 'long long', LL_MIN + INT_MAX, INT_MAX, False),
        ('ToDisplayAbs', 'long long', LL_MIN + INT_MAX, INT_MAX, True),
        ('FromDisplayAbs', 'int', INT_MIN, 0, True), ('FromDisplayAbs', 'int', INT_MIN, 0, False),
        ('FromDisplayAbs', 'int', INT_MIN, -1, False), ('FromDisplayAbs', 'int', INT_MAX, 1, False),
        ('FromDisplayAbs', 'int', -INT_MAX, 1, True), ('FromDisplayAbs', 'int', INT_MAX, INT_MIN, True),
        ('FromDisplayAbs', 'long long', LL_MAX, 1, False),
        ('FromDisplayAbs', 'long long', LL_MIN + 1, -1, True),
        ('FromDisplayAbs', 'long long', -LL_MAX, 1, True),
    ]
    for index, (fn, typ, value, origin, invert) in enumerate(boundaries):
        inp = {'op': 'origin_static', 'fn': fn, 'type': typ, 'value': value}
        if fn.endswith('Abs'):
            inp['origin'] = origin
        inp['invert'] = invert
        slug = typ.replace(' ', '-')
        if classify_origin(fn, typ, value, origin, invert):
            control(f'undefined-origin-static-boundary-{index}-{fn}-{slug}', inp, UNDEFINED)
        else:
            case(f'origin-static-boundary-{index}-{fn}-{slug}', inp)

    # origin: the public templates --------------------------------------------------------
    def rand_scalar(typ):
        if typ == 'int':
            return rand_int()
        if typ == 'long long':
            return rand_ll()
        return hex64(rand_double())

    for fn in FNS:
        for typ in TYPES:
            for i in range(4):
                case(f'origin-recording-{fn}-{typ.replace(" ", "-")}-{i}',
                     {'op': 'origin', 'host': 'recording', 'fn': fn, 'type': typ,
                      'x': rand_scalar(typ), 'y': rand_scalar(typ),
                      'replies': [rand_scalar(typ), rand_scalar(typ)]})
            case(f'origin-base-{fn}-{typ.replace(" ", "-")}',
                 {'op': 'origin', 'host': 'base', 'fn': fn, 'type': typ,
                  'x': rand_scalar(typ), 'y': rand_scalar(typ)})

    # progress --------------------------------------------------------------------------
    def progress_step():
        kind = rng.choice(['SetNumPhases', 'AddPhases', 'BeginPhase', 'SetMaxProgress',
                           'SetIndeterminate', 'SetCurrentProgress', 'AdvancePhaseMessage',
                           'Report', 'SetTitle', 'KeepRefreshing', 'KeepRefreshingWait',
                           'AdvancePhase', 'AdvanceProgress', 'IsCancelled'])
        if kind in ('SetNumPhases', 'AddPhases', 'BeginPhase', 'SetMaxProgress'):
            return {'do': kind, 'v': rand_int()}
        if kind == 'SetIndeterminate':
            return {'do': kind, 'v': bool(rng.randrange(2))}
        if kind == 'SetCurrentProgress':
            return {'do': kind, 'v': hex64(rand_double())}
        if kind in ('AdvancePhaseMessage', 'Report', 'SetTitle'):
            return {'do': kind, 'text': rand_units()}
        if kind == 'KeepRefreshingWait':
            return {'do': 'KeepRefreshing', 'wait': bool(rng.randrange(2))}
        return {'do': kind}

    case('progress-empty', {'op': 'progress', 'steps': []})
    case('progress-indeterminate', {'op': 'progress', 'steps': [
        {'do': 'SetIndeterminate', 'v': True}, {'do': 'SetIndeterminate', 'v': False},
        {'do': 'KeepRefreshing'}, {'do': 'KeepRefreshing', 'wait': True},
        {'do': 'KeepRefreshing', 'wait': False}, {'do': 'IsCancelled'}]})
    for i in range(8):
        case(f'progress-{i}', {'op': 'progress',
                               'steps': [progress_step() for _ in range(rng.randrange(1, 24))]})

    # pth_standard ----------------------------------------------------------------------
    for i in range(8):
        case(f'pth-standard-{i}', {'op': 'pth_standard', 'level': rand_int(), 'lead': {
            'm_shape': rng.choice([0, 1, 2, 3, -1, INT_MAX, INT_MIN]), 'm_minX': rand_int(),
            'm_maxX': rand_int(), 'm_minY': rand_int(), 'm_maxY': rand_int()}})

    # r_divider_eq ----------------------------------------------------------------------
    def rand_leg():
        return {'Value': hex64(rand_double()), 'A': hex64(rand_double()),
                'B': hex64(rand_double()), 'Parallel': bool(rng.randrange(2))}

    def rand_divider():
        return {'Top': rand_leg(), 'Bottom': rand_leg(), 'Impedance': hex64(rand_double()),
                'TargetError': hex64(rand_double()), 'ImpedanceError': hex64(rand_double())}

    def variant(divider):
        # Change one field, to an equal-comparing or different value.
        copy = json.loads(json.dumps(divider))
        path = rng.choice([('Top', 'Value'), ('Top', 'A'), ('Top', 'B'), ('Top', 'Parallel'),
                           ('Bottom', 'Value'), ('Bottom', 'B'), ('Impedance',),
                           ('TargetError',), ('ImpedanceError',)])
        target = copy
        for key in path[:-1]:
            target = target[key]
        if path[-1] == 'Parallel':
            target['Parallel'] = not target['Parallel']
        else:
            target[path[-1]] = hex64(rng.choice([0, 0x8000000000000000, 0x7ff8000000000000,
                                                  rand_double()]))
        return copy

    zero = {'Value': hex64(0), 'A': hex64(0), 'B': hex64(0), 'Parallel': False}
    negzero = {'Value': hex64(0x8000000000000000), 'A': hex64(0), 'B': hex64(0x8000000000000000),
               'Parallel': False}
    nan = {'Value': hex64(0x7ff8000000000000), 'A': hex64(0), 'B': hex64(0), 'Parallel': False}

    def divider_of(top, bottom, rest=0):
        return {'Top': top, 'Bottom': bottom, 'Impedance': hex64(rest),
                'TargetError': hex64(rest), 'ImpedanceError': hex64(rest)}

    case('r-divider-eq-zero', {'op': 'r_divider_eq', 'a': divider_of(zero, zero),
                               'b': divider_of(zero, zero)})
    case('r-divider-eq-negative-zero', {'op': 'r_divider_eq', 'a': divider_of(zero, zero),
                                        'b': divider_of(negzero, negzero, 0x8000000000000000)})
    case('r-divider-eq-nan', {'op': 'r_divider_eq', 'a': divider_of(nan, zero),
                              'b': divider_of(nan, zero)})
    for i in range(30):
        a = rand_divider()
        b = a if i % 3 == 0 else variant(a) if i % 3 == 1 else rand_divider()
        case(f'r-divider-eq-{i}', {'op': 'r_divider_eq', 'a': a, 'b': b})

    # property programs -----------------------------------------------------------------
    key_pool = [b'persist', b'max_width', b'label', b'', b'\x00', b'k\x00z', b'\xff\xfe',
                b'a', b'b', b'persist2', 'é'.encode()]

    def rand_key(wide=False):
        if wide and rng.randrange(2):
            return hexbytes(b'key' + str(rng.randrange(400)).encode())
        if rng.randrange(4) == 0:
            return hexbytes(bytes(rng.randrange(256) for _ in range(rng.randrange(1, 9))))
        return hexbytes(rng.choice(key_pool))

    def rand_value(typ=None, allow_any=True):
        typ = typ or rng.choice(VALUE_TYPES if allow_any else VALUE_TYPES[:-1])
        if typ == 'bool':
            v = bool(rng.randrange(2))
        elif typ == 'int':
            v = rand_int()
        elif typ == 'unsigned':
            v = rng.choice([0, 1, UINT_MAX, rng.randrange(UINT_MAX + 1)])
        elif typ == 'long long':
            v = rand_ll()
        elif typ == 'double':
            v = hex64(rand_double())
        elif typ == 'float':
            v = hex32(rand_float())
        elif typ in ('string', 'cstr'):
            v = hexbytes(bytes(rng.choice([0, 0x41, 0x61, 0xff, rng.randrange(256)])
                               for _ in range(rng.randrange(6))))
        else:
            v = None if rng.randrange(3) == 0 else rand_value(allow_any=False)
        return {'type': typ, 'v': v}

    def program(length, wide=False, mixins=True):
        slots = []  # (kind, alive)
        steps = []

        def alive(kind=None):
            return [i for i, (k, a) in enumerate(slots) if a and (kind is None or k == kind)]

        def new(kind):
            steps.append({'do': 'new', 'kind': kind})
            slots.append((kind, True))

        new('holder')
        if mixins:
            new('mixin')
        while len(steps) < length:
            live = alive()
            if not live:
                new(rng.choice(['holder', 'mixin'] if mixins else ['holder']))
                continue
            slot = rng.choice(live)
            kind = slots[slot][0]
            roll = rng.randrange(100)
            via = None
            if kind == 'mixin' and rng.randrange(3) == 0:
                via = rng.choice(['holder', 'const_holder'])
            member = kind == 'holder' or via is not None
            if roll < 30:
                if via == 'const_holder':
                    via = 'holder'
                step = {'do': 'set' if not member or rng.randrange(4) else 'set_typed',
                        'slot': slot, 'key': rand_key(wide), 'value': rand_value()}
            elif roll < 42:
                step = {'do': 'get', 'slot': slot, 'key': rand_key(wide),
                        'type': rng.choice(VALUE_TYPES)}
            elif roll < 48:
                step = {'do': 'get_or', 'slot': slot, 'key': rand_key(wide), 'value': rand_value()}
            elif roll < 53:
                step = {'do': 'has', 'slot': slot, 'key': rand_key(wide)}
            elif roll < 60:
                if via == 'const_holder':
                    via = 'holder'
                step = {'do': 'remove', 'slot': slot, 'key': rand_key(wide)}
            elif roll < 64:
                step = {'do': 'has_type', 'slot': slot, 'key': rand_key(wide),
                        'type': rng.choice(VALUE_TYPES + ['void'])}
            elif roll < 72:
                if kind == 'mixin' and via is None:
                    via = rng.choice(['holder', 'const_holder'])
                what = rng.choice(['state', 'state', 'keys', 'size', 'empty', 'type', 'is_valid',
                                   'clear'])
                if what == 'clear' and via == 'const_holder':
                    via = 'holder'
                step = {'do': what, 'slot': slot}
                if what == 'type':
                    step['key'] = rand_key(wide)
            elif roll < 78:
                what = rng.choice(['copy', 'move'])
                steps.append({'do': what, 'from': slot})
                slots.append((kind, True))
                continue
            elif roll < 84:
                same = [i for i in alive(kind)]
                other = rng.choice(same)
                steps.append({'do': rng.choice(['copy_assign', 'move_assign']), 'to': slot,
                              'from': other})
                continue
            elif roll < 88 and kind == 'holder':
                steps.append({'do': 'safe_cast', 'slot': slot, 'const': bool(rng.randrange(2))})
                continue
            elif roll < 90:
                steps.append({'do': rng.choice(['safe_cast', 'safe_delete_void', 'safe_delete']),
                              'slot': None, **({'const': True} if rng.randrange(2) else {})})
                if steps[-1]['do'] != 'safe_cast':
                    steps[-1].pop('const', None)
                elif 'const' not in steps[-1]:
                    steps[-1]['const'] = False
                continue
            elif roll < 94:
                if kind == 'holder' and rng.randrange(2):
                    steps.append({'do': rng.choice(['safe_delete_void', 'safe_delete']),
                                  'slot': slot})
                else:
                    steps.append({'do': 'delete', 'slot': slot})
                slots[slot] = (kind, False)
                continue
            else:
                new(rng.choice(['holder', 'mixin'] if mixins else ['holder']))
                continue
            if via is not None:
                step['via'] = via
            steps.append(step)
        # End with the state of every live object.
        for slot in alive():
            step = {'do': 'state', 'slot': slot}
            if slots[slot][0] == 'mixin':
                step['via'] = 'const_holder'
            steps.append(step)
        return steps

    case('property-persist', {'op': 'property', 'steps': [
        {'do': 'new', 'kind': 'holder'},
        {'do': 'set', 'slot': 0, 'key': hexbytes(b'persist'), 'value': {'type': 'bool', 'v': False}},
        {'do': 'get_or', 'slot': 0, 'key': hexbytes(b'persist'), 'value': {'type': 'bool', 'v': True}},
        {'do': 'get_or', 'slot': 0, 'key': hexbytes(b'missing'), 'value': {'type': 'bool', 'v': False}},
        {'do': 'safe_cast', 'slot': 0, 'const': False}, {'do': 'safe_cast', 'slot': None, 'const': True},
        {'do': 'state', 'slot': 0}, {'do': 'safe_delete_void', 'slot': 0},
        {'do': 'safe_delete_void', 'slot': None}, {'do': 'safe_delete', 'slot': None}]})
    case('property-literal-and-any', {'op': 'property', 'steps': [
        {'do': 'new', 'kind': 'holder'},
        {'do': 'set', 'slot': 0, 'key': hexbytes(b'label'), 'value': {'type': 'cstr', 'v': hexbytes(b'My Label')}},
        {'do': 'type', 'slot': 0, 'key': hexbytes(b'label')},
        {'do': 'get', 'slot': 0, 'key': hexbytes(b'label'), 'type': 'string'},
        {'do': 'get', 'slot': 0, 'key': hexbytes(b'label'), 'type': 'cstr'},
        {'do': 'set', 'slot': 0, 'key': hexbytes(b'label'), 'value': {'type': 'any', 'v': None}},
        {'do': 'type', 'slot': 0, 'key': hexbytes(b'label')},
        {'do': 'has_type', 'slot': 0, 'key': hexbytes(b'label'), 'type': 'void'},
        {'do': 'has_type', 'slot': 0, 'key': hexbytes(b'label'), 'type': 'any'},
        {'do': 'get', 'slot': 0, 'key': hexbytes(b'label'), 'type': 'any'},
        {'do': 'set', 'slot': 0, 'key': hexbytes(b'label'), 'value': {'type': 'any', 'v': {'type': 'int', 'v': 5}}},
        {'do': 'get', 'slot': 0, 'key': hexbytes(b'label'), 'type': 'int'},
        {'do': 'get_or', 'slot': 0, 'key': hexbytes(b'label'), 'value': {'type': 'any', 'v': {'type': 'float', 'v': hex32(0x3f800000)}}},
        {'do': 'state', 'slot': 0}]})
    # Growth through every rehash up to a few hundred keys, then erasure above and below the
    # small-size threshold (20) and a clear that keeps the bucket count.
    growth = [{'do': 'new', 'kind': 'holder'}]
    for i in range(300):
        growth.append({'do': 'set', 'slot': 0, 'key': hexbytes(b'key' + str(i).encode()),
                       'value': {'type': 'int', 'v': i}})
        if i in (0, 12, 13, 28, 29, 58, 59, 126, 127, 256, 299):
            growth.append({'do': 'state', 'slot': 0})
    for i in range(0, 300, 7):
        growth.append({'do': 'remove', 'slot': 0, 'key': hexbytes(b'key' + str(i).encode())})
    growth.append({'do': 'state', 'slot': 0})
    growth.append({'do': 'copy', 'from': 0})
    growth.append({'do': 'state', 'slot': 1})
    for i in range(300):
        if i % 7:
            growth.append({'do': 'remove', 'slot': 1, 'key': hexbytes(b'key' + str(i).encode())})
        if i in (150, 280):
            growth.append({'do': 'state', 'slot': 1})
    growth.append({'do': 'state', 'slot': 1})
    growth.append({'do': 'clear', 'slot': 0})
    growth.append({'do': 'state', 'slot': 0})
    growth.append({'do': 'set', 'slot': 0, 'key': hexbytes(b'again'), 'value': {'type': 'bool', 'v': True}})
    growth.append({'do': 'state', 'slot': 0})
    growth.append({'do': 'move_assign', 'to': 1, 'from': 0})
    growth.append({'do': 'state', 'slot': 0})
    growth.append({'do': 'state', 'slot': 1})
    case('property-growth', {'op': 'property', 'steps': growth})
    case('property-self-assign', {'op': 'property', 'steps': [
        {'do': 'new', 'kind': 'holder'}, {'do': 'new', 'kind': 'mixin'},
        {'do': 'set', 'slot': 0, 'key': hexbytes(b'a'), 'value': {'type': 'int', 'v': 1}},
        {'do': 'set', 'slot': 1, 'key': hexbytes(b'a'), 'value': {'type': 'int', 'v': 2}},
        {'do': 'copy_assign', 'to': 0, 'from': 0}, {'do': 'move_assign', 'to': 0, 'from': 0},
        {'do': 'copy_assign', 'to': 1, 'from': 1}, {'do': 'move_assign', 'to': 1, 'from': 1},
        {'do': 'state', 'slot': 0}, {'do': 'state', 'slot': 1, 'via': 'holder'},
        {'do': 'move', 'from': 1}, {'do': 'state', 'slot': 1, 'via': 'const_holder'},
        {'do': 'get', 'slot': 2, 'key': hexbytes(b'a'), 'type': 'int'},
        {'do': 'has_type', 'slot': 2, 'key': hexbytes(b'a'), 'type': 'int'},
        {'do': 'remove', 'slot': 2, 'key': hexbytes(b'a')},
        {'do': 'delete', 'slot': 2}, {'do': 'delete', 'slot': 0}]})
    # A moved-from holder keeps its magic and an empty one-bucket map with _M_next_resize 0, so
    # its next insertion rehashes to 13 buckets again; a moved-from mixin likewise.
    case('property-moved-from', {'op': 'property', 'steps': [
        {'do': 'new', 'kind': 'holder'},
        {'do': 'set', 'slot': 0, 'key': hexbytes(b'x'), 'value': {'type': 'int', 'v': 1}},
        {'do': 'move', 'from': 0}, {'do': 'state', 'slot': 0}, {'do': 'state', 'slot': 1},
        {'do': 'set', 'slot': 0, 'key': hexbytes(b'y'), 'value': {'type': 'int', 'v': 2}},
        {'do': 'state', 'slot': 0},
        {'do': 'new', 'kind': 'mixin'},
        {'do': 'set', 'slot': 2, 'key': hexbytes(b'x'), 'value': {'type': 'bool', 'v': True}},
        {'do': 'new', 'kind': 'mixin'}, {'do': 'move_assign', 'to': 3, 'from': 2},
        {'do': 'state', 'slot': 2, 'via': 'const_holder'},
        {'do': 'state', 'slot': 3, 'via': 'holder'},
        {'do': 'set', 'slot': 2, 'key': hexbytes(b'z'), 'value': {'type': 'bool', 'v': False}},
        {'do': 'state', 'slot': 2, 'via': 'const_holder'}]})
    for i in range(40):
        case(f'property-random-{i}', {'op': 'property', 'steps': program(rng.randrange(10, 90))})
    for i in range(10):
        case(f'property-wide-{i}', {'op': 'property',
                                    'steps': program(rng.randrange(150, 400), wide=True,
                                                     mixins=i % 2 == 1)})

    # undefined property steps (controls) -------------------------------------------------
    new_holder = {'do': 'new', 'kind': 'holder'}
    new_mixin = {'do': 'new', 'kind': 'mixin'}
    for name, steps in [
        ('use-after-delete', [new_holder, {'do': 'delete', 'slot': 0},
                              {'do': 'has', 'slot': 0, 'key': ''}]),
        ('use-after-safe-delete', [new_holder, {'do': 'safe_delete_void', 'slot': 0},
                                   {'do': 'state', 'slot': 0}]),
        ('safe-cast-after-delete', [new_holder, {'do': 'safe_delete', 'slot': 0},
                                    {'do': 'safe_cast', 'slot': 0, 'const': True}]),
        ('double-delete', [new_holder, {'do': 'delete', 'slot': 0}, {'do': 'delete', 'slot': 0}]),
        ('double-safe-delete', [new_holder, {'do': 'safe_delete', 'slot': 0},
                                {'do': 'safe_delete', 'slot': 0}]),
        ('copy-after-delete', [new_mixin, {'do': 'delete', 'slot': 0}, {'do': 'copy', 'from': 0}]),
        ('assign-from-deleted', [new_holder, new_holder, {'do': 'delete', 'slot': 1},
                                 {'do': 'copy_assign', 'to': 0, 'from': 1}]),
        ('mixin-via-after-delete', [new_mixin, {'do': 'delete', 'slot': 0},
                                    {'do': 'size', 'slot': 0, 'via': 'holder'}]),
        ('safe-cast-mixin', [new_mixin, {'do': 'safe_cast', 'slot': 0, 'const': False}]),
        ('safe-delete-void-mixin', [new_mixin, {'do': 'safe_delete_void', 'slot': 0}]),
        ('safe-delete-mixin-holder', [new_mixin, {'do': 'safe_delete', 'slot': 0}]),
    ]:
        control(f'undefined-property-{name}', {'op': 'property', 'steps': steps}, UNDEFINED)

    # malformed requests ----------------------------------------------------------------
    malformed('no-op', {}, 'expected op string')
    malformed('unknown-op', {'op': 'nothing'}, 'unknown op')
    malformed('constants-extra', {'op': 'constants', 'x': 1}, 'unexpected or missing field')
    malformed('default-args-unknown', {'op': 'default_args', 'call': 'Load'}, 'unknown call')
    malformed('default-args-no-call', {'op': 'default_args'}, 'unexpected or missing field')
    malformed('default-args-text', {'op': 'default_args', 'call': 'EnsurePathExists', 'path': 'x'},
              'expected array')
    malformed('default-args-unit', {'op': 'default_args', 'call': 'EnsurePathExists',
                                    'path': [2**31]}, 'integer out of range')
    malformed('default-args-order', {'op': 'default_args', 'call': 'CreateOrUpdate', 'key': 'k',
                                     'title': [1.5], 'description': 7}, 'expected array')
    malformed('default-args-flag', {'op': 'default_args', 'call': 'CalculateUserSettingsPath',
                                    'aIncludeVer': 1}, 'expected bool')
    malformed('origin-static-fn', {'op': 'origin_static', 'fn': 'ToDisplay', 'type': 'int',
                                   'value': 0, 'invert': False}, 'unknown fn')
    malformed('origin-static-rel-origin', {'op': 'origin_static', 'fn': 'ToDisplayRel',
                                           'type': 'int', 'value': 0, 'origin': 0,
                                           'invert': False}, 'unexpected or missing field')
    malformed('origin-static-type', {'op': 'origin_static', 'fn': 'ToDisplayAbs', 'type': 'short',
                                     'value': 0, 'origin': 0, 'invert': False}, 'unknown type')
    malformed('origin-static-type-before-origin',
              {'op': 'origin_static', 'fn': 'ToDisplayAbs', 'type': 'short', 'value': 0,
               'origin': 2**31, 'invert': False}, 'integer out of range')
    malformed('origin-static-value', {'op': 'origin_static', 'fn': 'ToDisplayRel', 'type': 'int',
                                      'value': 2**31, 'invert': True}, 'integer out of range')
    malformed('origin-static-ll', {'op': 'origin_static', 'fn': 'ToDisplayRel',
                                   'type': 'long long', 'value': 2**63, 'invert': True},
              'integer out of range')
    malformed('origin-static-double', {'op': 'origin_static', 'fn': 'ToDisplayRel',
                                       'type': 'double', 'value': '3FF0000000000000',
                                       'invert': True}, 'expected hex')
    malformed('origin-static-invert', {'op': 'origin_static', 'fn': 'ToDisplayRel', 'type': 'int',
                                       'value': 0, 'invert': 0}, 'expected bool')
    malformed('origin-host', {'op': 'origin', 'host': 'pcb', 'fn': 'ToDisplayAbs', 'type': 'int',
                              'x': 0, 'y': 0}, 'unknown host')
    malformed('origin-base-replies', {'op': 'origin', 'host': 'base', 'fn': 'ToDisplayAbs',
                                      'type': 'int', 'x': 0, 'y': 0, 'replies': [0, 0]},
              'unexpected or missing field')
    malformed('origin-replies', {'op': 'origin', 'host': 'recording', 'fn': 'ToDisplayAbs',
                                 'type': 'int', 'x': 0, 'y': 0, 'replies': [0]},
              'expected 2 replies')
    malformed('origin-reply-type', {'op': 'origin', 'host': 'recording', 'fn': 'ToDisplayAbs',
                                    'type': 'double', 'x': hex64(0), 'y': hex64(0),
                                    'replies': [hex64(0), 0]}, 'expected hex')
    malformed('origin-fn', {'op': 'origin', 'host': 'base', 'fn': 'ToDisplay', 'type': 'int',
                            'x': 0, 'y': 0}, 'unknown fn')
    malformed('progress-step', {'op': 'progress', 'steps': [{'do': 'AdvancePhase'},
                                                            {'do': 'Cancel'}]}, 'unknown step')
    malformed('progress-late-invalid', {'op': 'progress', 'steps': [
        {'do': 'Report', 'text': [65]}, {'do': 'SetMaxProgress', 'v': 'x'}]},
              'integer out of range')
    malformed('progress-wait', {'op': 'progress', 'steps': [{'do': 'KeepRefreshing',
                                                             'wait': None}]}, 'expected bool')
    malformed('progress-too-many', {'op': 'progress',
                                    'steps': [{'do': 'AdvancePhase'}] * (LIMIT + 1)},
              'too many steps')
    malformed('pth-lead', {'op': 'pth_standard', 'level': 0, 'lead': {'m_shape': 0}},
              'unexpected or missing field')
    malformed('r-divider-leg', {'op': 'r_divider_eq', 'a': divider_of(zero, zero),
                                'b': divider_of(zero, {**zero, 'Parallel': 0})}, 'expected bool')
    malformed('property-unknown-step', {'op': 'property', 'steps': [new_holder,
                                                                     {'do': 'frob', 'slot': 0}]},
              'unknown step')
    malformed('property-no-slot', {'op': 'property', 'steps': [new_holder,
                                                                {'do': 'size', 'slot': 1}]},
              'no such slot')
    malformed('property-negative-slot', {'op': 'property', 'steps': [new_holder,
                                                                      {'do': 'size', 'slot': -1}]},
              'no such slot')
    malformed('property-kind', {'op': 'property', 'steps': [{'do': 'new', 'kind': 'board'}]},
              'unknown kind')
    malformed('property-kind-mismatch', {'op': 'property', 'steps': [
        new_holder, new_mixin, {'do': 'copy_assign', 'to': 0, 'from': 1}]}, 'slot kind mismatch')
    malformed('property-mixin-member', {'op': 'property', 'steps': [
        new_mixin, {'do': 'clear', 'slot': 0}]}, 'not a PROPERTY_MIXIN member')
    malformed('property-holder-via', {'op': 'property', 'steps': [
        new_holder, {'do': 'size', 'slot': 0, 'via': 'holder'}]}, 'not a PROPERTY_MIXIN member')
    malformed('property-via', {'op': 'property', 'steps': [
        new_mixin, {'do': 'size', 'slot': 0, 'via': 'parent'}]}, 'unknown via')
    malformed('property-const-holder', {'op': 'property', 'steps': [
        new_mixin, {'do': 'set', 'slot': 0, 'via': 'const_holder', 'key': '61',
                    'value': {'type': 'int', 'v': 1}}]}, 'const holder')
    malformed('property-const-before-key', {'op': 'property', 'steps': [
        new_mixin, {'do': 'remove', 'slot': 0, 'via': 'const_holder', 'key': 'zz'}]},
              'const holder')
    malformed('property-key', {'op': 'property', 'steps': [
        new_holder, {'do': 'has', 'slot': 0, 'key': 'abc'}]}, 'expected hex')
    malformed('property-key-upper', {'op': 'property', 'steps': [
        new_holder, {'do': 'has', 'slot': 0, 'key': 'AB'}]}, 'expected hex')
    malformed('property-key-long', {'op': 'property', 'steps': [
        new_holder, {'do': 'has', 'slot': 0, 'key': '00' * (LIMIT + 1)}]}, 'expected hex')
    malformed('property-type', {'op': 'property', 'steps': [
        new_holder, {'do': 'get', 'slot': 0, 'key': '', 'type': 'void'}]}, 'unknown type')
    malformed('property-nested-any', {'op': 'property', 'steps': [
        new_holder, {'do': 'set', 'slot': 0, 'key': '',
                     'value': {'type': 'any', 'v': {'type': 'any', 'v': None}}}]}, 'unknown type')
    malformed('property-value-shape', {'op': 'property', 'steps': [
        new_holder, {'do': 'set', 'slot': 0, 'key': '', 'value': {'type': 'int'}}]},
              'unexpected or missing field')
    malformed('property-unsigned', {'op': 'property', 'steps': [
        new_holder, {'do': 'set', 'slot': 0, 'key': '', 'value': {'type': 'unsigned', 'v': -1}}]},
              'integer out of range')
    malformed('property-float', {'op': 'property', 'steps': [
        new_holder, {'do': 'set', 'slot': 0, 'key': '', 'value': {'type': 'float',
                                                                  'v': hex64(0)}}]},
              'expected hex')
    malformed('property-step-shape', {'op': 'property', 'steps': [new_holder, 3]},
              'unexpected or missing field')
    malformed('property-member-extra', {'op': 'property', 'steps': [
        new_holder, {'do': 'size', 'slot': 0, 'key': ''}]}, 'unexpected or missing field')
    malformed('property-safe-cast-const', {'op': 'property', 'steps': [
        {'do': 'safe_cast', 'slot': None}]}, 'unexpected or missing field')
    malformed('property-slot-float', {'op': 'property', 'steps': [
        new_holder, {'do': 'size', 'slot': 0.5}]}, 'integer out of range')

    # copies of a stored value ------------------------------------------------------------
    # Appended after the original corpus, which they leave unchanged. "counted" is a value
    # whose copy constructor increments a counter of the request; "copies" reads and resets
    # it. SetProperty moves an rvalue in (no copy), GetProperty copies once (any_cast),
    # GetPropertyOr copies twice when the key holds a T (`return *aValue;` copies again) and
    # moves its default otherwise, and a holder copy copies every stored value once. The
    # mixin's members, direct or through GetPropertyHolder(), copy as the holder does.
    copies = {'do': 'copies'}
    key, other, missing = hexbytes(b'k'), hexbytes(b'i'), hexbytes(b'missing')

    def counted(v):
        return {'type': 'counted', 'v': v}

    def reads(slot, via=None, has_type_step=True):
        extra = {'via': via} if via is not None else {}
        steps = [
            {'do': 'get', 'slot': slot, 'key': key, 'type': 'counted', **extra}, copies,
            {'do': 'get_or', 'slot': slot, 'key': key, 'value': counted(-1), **extra}, copies,
            {'do': 'get_or', 'slot': slot, 'key': missing, 'value': counted(3), **extra}, copies,
            {'do': 'get', 'slot': slot, 'key': missing, 'type': 'counted', **extra}, copies,
            {'do': 'get_or', 'slot': slot, 'key': other, 'value': counted(4), **extra}, copies,
            {'do': 'get', 'slot': slot, 'key': other, 'type': 'counted', **extra}, copies,
            {'do': 'get', 'slot': slot, 'key': key, 'type': 'int', **extra}, copies,
            {'do': 'get_or', 'slot': slot, 'key': key, 'value': {'type': 'int', 'v': 9}, **extra},
            copies]
        if has_type_step:
            steps.append({'do': 'has_type', 'slot': slot, 'key': key, 'type': 'counted', **extra})
        return steps

    case('property-copies-holder', {'op': 'property', 'steps': [
        new_holder, copies,
        {'do': 'set', 'slot': 0, 'key': key, 'value': counted(7)}, copies,
        {'do': 'set', 'slot': 0, 'key': other, 'value': {'type': 'int', 'v': 5}},
        *reads(0),
        {'do': 'type', 'slot': 0, 'key': key},
        {'do': 'set_typed', 'slot': 0, 'key': hexbytes(b'typed'), 'value': counted(8)}, copies,
        {'do': 'get_or', 'slot': 0, 'key': hexbytes(b'typed'), 'value': counted(0)}, copies,
        {'do': 'copy', 'from': 0}, copies,
        {'do': 'get', 'slot': 1, 'key': key, 'type': 'counted'}, copies,
        new_holder, {'do': 'copy_assign', 'to': 2, 'from': 0}, copies,
        {'do': 'move', 'from': 0}, copies,
        {'do': 'move_assign', 'to': 1, 'from': 3}, copies,
        *reads(1),
        {'do': 'set', 'slot': 1, 'key': key, 'value': counted(11)}, copies,
        {'do': 'get_or', 'slot': 1, 'key': key, 'value': counted(12)}, copies,
        {'do': 'remove', 'slot': 1, 'key': key}, copies,
        {'do': 'state', 'slot': 1}, {'do': 'state', 'slot': 2}]})
    case('property-copies-mixin', {'op': 'property', 'steps': [
        new_mixin,
        {'do': 'set', 'slot': 0, 'key': key, 'value': counted(7)}, copies,
        {'do': 'set', 'slot': 0, 'key': other, 'value': {'type': 'int', 'v': 5}},
        *reads(0),
        *reads(0, 'holder'),
        *reads(0, 'const_holder'),
        {'do': 'type', 'slot': 0, 'via': 'const_holder', 'key': key},
        {'do': 'set_typed', 'slot': 0, 'via': 'holder', 'key': key, 'value': counted(21)}, copies,
        {'do': 'get_or', 'slot': 0, 'key': key, 'value': counted(0)}, copies,
        {'do': 'copy', 'from': 0}, copies,
        {'do': 'get_or', 'slot': 1, 'key': key, 'value': counted(0)}, copies,
        new_mixin, {'do': 'copy_assign', 'to': 2, 'from': 1}, copies,
        {'do': 'move', 'from': 1}, copies,
        {'do': 'get', 'slot': 3, 'key': key, 'type': 'counted'}, copies,
        {'do': 'delete', 'slot': 0}, copies,
        {'do': 'state', 'slot': 2, 'via': 'const_holder'}]})
    # A std::any holding a counted value: storing it moves the contents (no copy), and the
    # held value is copied as a T, or with the std::any when the holder is copied.
    case('property-copies-any', {'op': 'property', 'steps': [
        new_holder, new_mixin,
        {'do': 'set', 'slot': 0, 'key': key, 'value': {'type': 'any', 'v': counted(6)}}, copies,
        {'do': 'type', 'slot': 0, 'key': key},
        {'do': 'has_type', 'slot': 0, 'key': key, 'type': 'any'},
        {'do': 'get', 'slot': 0, 'key': key, 'type': 'counted'}, copies,
        {'do': 'get', 'slot': 0, 'key': key, 'type': 'any'}, copies,
        {'do': 'get_or', 'slot': 0, 'key': key, 'value': counted(1)}, copies,
        {'do': 'get_or', 'slot': 0, 'key': key, 'value': {'type': 'any', 'v': counted(2)}}, copies,
        {'do': 'get_or', 'slot': 0, 'key': missing, 'value': {'type': 'any', 'v': counted(3)}},
        copies,
        {'do': 'copy', 'from': 0}, copies,
        {'do': 'set', 'slot': 1, 'key': key, 'value': {'type': 'any', 'v': counted(5)}}, copies,
        {'do': 'get_or', 'slot': 1, 'key': key, 'value': counted(1)}, copies,
        {'do': 'get', 'slot': 1, 'key': key, 'type': 'counted'}, copies,
        {'do': 'get_or', 'slot': 1, 'via': 'holder', 'key': key, 'value': counted(1)}, copies,
        {'do': 'copy', 'from': 1}, copies,
        {'do': 'set', 'slot': 0, 'key': key, 'value': {'type': 'any', 'v': None}}, copies,
        {'do': 'get_or', 'slot': 0, 'key': key, 'value': counted(4)}, copies]})
    malformed('property-copies-extra', {'op': 'property', 'steps': [
        new_holder, {'do': 'copies', 'slot': 0}]}, 'unexpected or missing field')
    malformed('property-counted-value', {'op': 'property', 'steps': [
        new_holder, {'do': 'set', 'slot': 0, 'key': '', 'value': counted(2**31)}]},
              'integer out of range')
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
