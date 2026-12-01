#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the include/properties header unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/properties-p002-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined pinned evaluation or a malformed input). No result is written anywhere.

The shared oracle observes the property registry relative to KiCad's initialised state; the
absolute state of a freshly constructed PROPERTY_MANAGER is compared against the separate
properties bootstrap executable (port/oracle/properties_baseline/), with its own requests in
port/oracle/fixtures/properties-p002-bootstrap.jsonl and controls in
properties-p002-bootstrap-controls.jsonl (compare_bootstrap.py). The bootstrap requests are the
former absolute "instance" cases, as "bootstrap_instance".

Only exact integer arithmetic is evaluated, with Python integers and a splitmix64 generator
(seed SEED), so the output is identical on every host. Doubles and floats are written as IEEE
bit patterns, never computed.

Undefined evaluations, which are controls: Format of a VALIDATION_ERROR_TOO_LARGE/TOO_SMALL
through a null UNITS_PROVIDER* (it reads the limit through aUnits), PositiveRatioValidator on a
value that is not a float or double, and VariantDataFactory on a value of another type (both
reach wxAny::As<T>, which reads the buffer as the wrong type after wxFAIL_MSG).

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.properties.application.ui.p002'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/properties-p002-controls.jsonl'
BOOTSTRAP = ROOT / 'port/oracle/fixtures/properties-p002-bootstrap.jsonl'
BOOTSTRAP_CONTROLS = ROOT / 'port/oracle/fixtures/properties-p002-bootstrap-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
I64_MIN, I64_MAX = -2**63, 2**63 - 1
U64_MAX = 2**64 - 1
SEED = 0x70726F705F703032
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined property operation'}
TYPE_INFO_SEED = 0xC70F6907

TYPES = [
    'PROPERTY_MANAGER', 'PROPERTY_MANAGER::CLASS_INFO', 'PROPERTY_LISTENER_SUBSCRIPTION',
    'PROPERTY_COMMIT_HANDLER', 'PROPERTY_VALIDATORS', 'VALIDATION_ERROR', 'VALIDATION_ERROR_MSG',
    'VALIDATION_ERROR_TOO_LARGE<int>', 'VALIDATION_ERROR_TOO_LARGE<double>',
    'VALIDATION_ERROR_TOO_SMALL<int>', 'VALIDATION_ERROR_TOO_SMALL<double>',
    'STD_OPTIONAL_INT_VARIANT_DATA', 'STD_OPTIONAL_DOUBLE_VARIANT_DATA', 'EDA_DATA_TYPE',
    'PROPERTY_BASE*', 'TYPE_CAST_BASE*', 'INSPECTABLE*', 'COMMIT*', 'EDA_ITEM*', 'UNITS_PROVIDER*',
    'ORIGIN_TRANSFORMS*', 'int', 'double', 'bool', 'size_t', 'std::optional<int>',
    'std::optional<double>', 'wxString', 'wxAny', 'wxVariantData', 'anonymous',
]

# Classes KiCad registers with TYPE_HASH (global namespace): their type-info names hashed with
# the hash_code() seed are the TYPE_IDs later property units see.
KICAD_CLASSES = [
    'EDA_ITEM', 'INSPECTABLE', 'BOARD_ITEM', 'BOARD_CONNECTED_ITEM', 'BOARD_ITEM_CONTAINER',
    'FOOTPRINT', 'PAD', 'PCB_TRACK', 'PCB_ARC', 'PCB_VIA', 'ZONE', 'PCB_SHAPE', 'PCB_TEXT',
    'PCB_TEXTBOX', 'PCB_FIELD', 'PCB_DIMENSION_BASE', 'PCB_GROUP', 'PCB_TABLE', 'PCB_REFERENCE_IMAGE',
    'SCH_ITEM', 'SCH_SYMBOL', 'SCH_PIN', 'SCH_FIELD', 'SCH_LABEL_BASE', 'SCH_LINE', 'SCH_SHAPE',
    'SCH_SHEET', 'SCH_TEXT', 'SCH_TEXTBOX', 'SCH_JUNCTION', 'SCH_NO_CONNECT', 'SCH_BUS_ENTRY_BASE',
    'LIB_SYMBOL', 'EDA_SHAPE', 'EDA_TEXT', 'DS_DRAW_ITEM_BASE', 'NETINFO_ITEM', 'BOARD',
]

RANGES = [
    (0, 100_000_000), (25_000, INT_MAX), (INT_MIN, INT_MAX), (0, 0), (-5, 5), (10, -10),
    (INT_MIN, INT_MIN), (INT_MAX, INT_MAX), (1, 1), (-1, 1),
]
DATA_TYPES = ['DISTANCE', 'AREA', 'VOLUME', 'UNITLESS', 'TIME', 'LENGTH_DELAY', 'ANGLE']
SCALES = ['pcb', 'sch', 'drawing_sheet', 'gerb', 'unity']
USER_UNITS = ['INCH', 'MM', 'UNSCALED', 'DEGREES', 'PERCENT', 'MILS', 'UM', 'CM', 'FS', 'PS',
              'PS_PER_INCH', 'PS_PER_CM', 'PS_PER_MM']

# IEEE patterns, never computed: zeros, ones, limits, subnormals, infinities and NaNs with sign
# and payload variants (quiet and signalling).
DOUBLES = [
    0x0000000000000000, 0x8000000000000000, 0x3FF0000000000000, 0x3FF0000000000001,
    0x3FEFFFFFFFFFFFFF, 0xBFF0000000000000, 0x3FE0000000000000, 0x8000000000000001,
    0x0000000000000001, 0x000FFFFFFFFFFFFF, 0x0010000000000000, 0x7FEFFFFFFFFFFFFF,
    0xFFEFFFFFFFFFFFFF, 0x7FF0000000000000, 0xFFF0000000000000, 0x7FF8000000000000,
    0xFFF8000000000000, 0x7FF0000000000001, 0xFFF4000000000123, 0x7FFFFFFFFFFFFFFF,
    0x4000000000000000, 0xC000000000000000, 0x3CB0000000000000, 0xBCB0000000000000,
]
FLOATS = [
    0x00000000, 0x80000000, 0x3F800000, 0x3F800001, 0x3F7FFFFF, 0xBF800000, 0x3F000000,
    0x00000001, 0x80000001, 0x007FFFFF, 0x7F7FFFFF, 0xFF7FFFFF, 0x7F800000, 0xFF800000,
    0x7FC00000, 0xFFC00000, 0x7F800001, 0xFF800001, 0x7FA00123, 0xFFFFFFFF,
]


class Rng:
    """splitmix64."""

    def __init__(self, seed):
        self.state = seed % 2**64

    def next(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) % 2**64
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) % 2**64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) % 2**64
        return z ^ (z >> 31)

    def below(self, n):
        """Uniform in [0, n) by rejection, exact for every n <= 2**64."""
        assert 0 < n <= 2**64
        limit = 2**64 - 2**64 % n
        while True:
            v = self.next()
            if v < limit:
                return v % n

    def between(self, lo, hi):
        return lo + self.below(hi - lo + 1)

    def choice(self, seq):
        return seq[self.below(len(seq))]

    def chance(self, num, den):
        return self.below(den) < num


def hex16(v):
    return f'{v:016x}'


def hex8(v):
    return f'{v:08x}'


def class_name(identifier):
    return f'{len(identifier)}{identifier}'


def any_values(rng):
    """wxAny values of every modelled C++ type: (value, holds an int class, holds a double class,
    holds std::optional<int>, holds std::optional<double>)."""
    out = []
    signed = [('signed_char', -128, 127), ('short', -32768, 32767), ('int', INT_MIN, INT_MAX),
              ('long', I64_MIN, I64_MAX), ('long_long', I64_MIN, I64_MAX)]
    for name, lo, hi in signed:
        for v in sorted({lo, hi, 0, 1, -1, max(lo, -6), min(hi, 6)}):
            out.append({'type': name, 'value': v})
    # Wider integers truncated by As<int>().
    for v in [2**31, -2**31 - 1, 2**32 + 5, -2**32 - 7, 2**40 + 100_000_001, -2**40, 2**32 - 1,
              2**63 - 2**31, 25_000 + 2**32, 100_000_001 - 2**32]:
        out.append({'type': rng.choice(['long', 'long_long']), 'value': v})
    unsigned = [('unsigned_char', 255), ('unsigned_short', 65535), ('unsigned_int', 2**32 - 1),
                ('unsigned_long', U64_MAX), ('unsigned_long_long', U64_MAX)]
    for name, hi in unsigned:
        for v in [0, 1, hi]:
            out.append({'type': name, 'value': v})
    out += [{'type': 'bool', 'value': False}, {'type': 'bool', 'value': True}, {'type': 'null'}]
    out += [{'type': 'string', 'units': []}, {'type': 'string', 'units': [49, 50]},
            {'type': 'string', 'units': [-1, 0, 0x10FFFF, 0xD800]}]
    out += [{'type': 'double', 'bits': hex16(b)} for b in DOUBLES]
    out += [{'type': 'float', 'bits': hex8(b)} for b in FLOATS]
    out += [{'type': 'optional_int', 'value': None}]
    for v in sorted({INT_MIN, INT_MIN + 1, -1, 0, 1, 5, 25_000, 100_000_000, INT_MAX}):
        out.append({'type': 'optional_int', 'value': v})
    out += [{'type': 'optional_double', 'bits': None},
            {'type': 'optional_double', 'bits': hex16(0x3FE0000000000000)},
            {'type': 'optional_double', 'bits': hex16(0xFFF8000000000001)}]
    return out


def int_value_set(lo, hi):
    vals = {INT_MIN, INT_MIN + 1, -1, 0, 1, INT_MAX - 1, INT_MAX}
    for b in (lo, hi):
        for d in (-1, 0, 1):
            if INT_MIN <= b + d <= INT_MAX:
                vals.add(b + d)
    return sorted(vals)


def build():
    rng = Rng(SEED)
    cases, controls = [], []
    counters = {}

    def case(prefix, inp):
        n = counters.get(prefix, 0)
        counters[prefix] = n + 1
        cases.append({'unit': UNIT, 'case': f'{prefix}-{n:05d}', 'input': inp})

    def control(name, inp, error=None):
        controls.append({'request': {'unit': UNIT, 'case': f'control-{name}', 'input': inp},
                         'error': error or UNDEFINED})

    def invalid(name, inp, message):
        control(name, inp, {'kind': 'invalid_input', 'message': message})

    item = lambda: rng.choice([None, 0, 1, 2, 3])

    # type_name: every modelled type.
    for t in TYPES:
        case('type-name', {'op': 'type_name', 'type': t})

    # hash_bytes: every tail length, the hash_code() seed and others, and KiCad class names.
    pattern = [(i * 37 + 11) % 256 for i in range(64)]
    for length in range(0, 41):
        for seed in (TYPE_INFO_SEED, 0):
            case('hash-bytes', {'op': 'hash_bytes', 'bytes': pattern[:length], 'seed': hex16(seed)})
    for _ in range(60):
        length = rng.between(0, 256)
        data = [rng.below(256) for _ in range(length)]
        seed = rng.choice([TYPE_INFO_SEED, 0, U64_MAX, rng.next()])
        case('hash-bytes', {'op': 'hash_bytes', 'bytes': data, 'seed': hex16(seed)})
    for name in KICAD_CLASSES:
        case('hash-class', {'op': 'hash_bytes', 'bytes': list(class_name(name).encode()),
                            'seed': hex16(TYPE_INFO_SEED)})

    # instance: singleton identity and the request's own effects, relative to the registry
    # baseline (the bootstrap requests below observe the constructor's absolute state).
    for calls in range(1, 9):
        case('instance', {'op': 'instance', 'calls': calls})

    # subscription programs: constructions only (compared), and with the out-of-line move
    # assignment and reset (deferred in Rust).
    special = [0, 1, 2, U64_MAX, 2**63, 0xC70F6907]
    case('subscription', {'op': 'subscription', 'steps': []})
    case('subscription', {'op': 'subscription', 'steps': [{'make': 'default'}]})
    case('subscription', {'op': 'subscription', 'steps': [
        {'make': 'value', 'type': hex16(7), 'handle': hex16(9)}, {'make': 'move', 'from': 0},
        {'make': 'move', 'from': 0}, {'make': 'move', 'from': 1}]})
    for deferred in (False, True):
        for _ in range(80 if not deferred else 30):
            steps, count = [], 0
            for _ in range(rng.between(1, 64)):
                kinds = ['default', 'value', 'value']
                if count:
                    kinds += ['move', 'move']
                    if deferred:
                        kinds += ['move_assign', 'reset']
                kind = rng.choice(kinds)
                if kind == 'default':
                    steps.append({'make': 'default'})
                elif kind == 'value':
                    t = rng.choice(special + [rng.next()])
                    h = rng.choice(special + [rng.next()])
                    steps.append({'make': 'value', 'type': hex16(t), 'handle': hex16(h)})
                elif kind == 'move':
                    steps.append({'make': 'move', 'from': rng.below(count)})
                elif kind == 'move_assign':
                    steps.append({'move_assign': [rng.below(count), rng.below(count)]})
                else:
                    steps.append({'reset': rng.below(count)})
                if kind in ('default', 'value', 'move'):
                    count += 1
            if deferred and not any('make' not in s for s in steps):
                steps.append({'reset': 0} if count else {'make': 'default'})
            case('subscription-deferred' if deferred else 'subscription',
                 {'op': 'subscription', 'steps': steps})
    case('subscription-deferred', {'op': 'subscription', 'steps': [
        {'make': 'value', 'type': hex16(3), 'handle': hex16(4)}, {'move_assign': [0, 0]}]})

    # type_cast on the empty manager.
    for const in (True, False):
        for source in (None, 0, 1, 2, 3):
            for base, target in ((5, 5), (5, 6), (0, U64_MAX)):
                case('type-cast', {'op': 'type_cast', 'const': const, 'source': source,
                                   'base': hex16(base), 'target': hex16(target)})

    # validators.
    values = any_values(rng)
    for lo, hi in RANGES:
        for v in int_value_set(lo, hi):
            case('range-int', {'op': 'validator', 'validator': 'range_int', 'range': [lo, hi],
                               'value': {'type': 'int', 'value': v}, 'item': item()})
            case('range-int', {'op': 'validator', 'validator': 'range_int', 'range': [lo, hi],
                               'value': {'type': 'optional_int', 'value': v}, 'item': item()})
        for value in values:
            case('range-int', {'op': 'validator', 'validator': 'range_int', 'range': [lo, hi],
                               'value': value, 'item': item()})
    for v in int_value_set(0, 0):
        case('positive-int', {'op': 'validator', 'validator': 'positive_int',
                              'value': {'type': 'int', 'value': v}, 'item': item()})
    for value in values:
        case('positive-int', {'op': 'validator', 'validator': 'positive_int', 'value': value,
                              'item': item()})
    for value in values:
        inp = {'op': 'validator', 'validator': 'positive_ratio', 'value': value, 'item': item()}
        if value['type'] in ('double', 'float'):
            case('positive-ratio', inp)
        else:
            control(f'positive-ratio-{value["type"]}-{len(controls):03d}', inp)
    for _ in range(40):
        bits = rng.next()
        case('positive-ratio', {'op': 'validator', 'validator': 'positive_ratio',
                                'value': {'type': 'double', 'bits': hex16(bits)}, 'item': item()})
        case('positive-ratio', {'op': 'validator', 'validator': 'positive_ratio',
                                'value': {'type': 'float', 'bits': hex8(bits >> 32)}, 'item': item()})

    # errors: construction with and without the EDA_DATA_TYPE argument, Format.
    def limits(kind, ty):
        if ty == 'int':
            pairs = [(0, 0), (INT_MIN, INT_MAX), (INT_MAX, INT_MIN), (100_000_001, 100_000_000),
                     (-1, 0), (rng.between(INT_MIN, INT_MAX), rng.between(INT_MIN, INT_MAX))]
            return pairs
        return [(hex16(a), hex16(b)) for a, b in
                [(0x3FF8000000000000, 0x3FF0000000000000), (0xBFF0000000000000, 0x0000000000000000),
                 (0x7FF8000000000001, 0xFFF0000000000000), (rng.next(), rng.next())]]

    for kind in ('too_large', 'too_small'):
        for ty in ('int', 'double'):
            for actual, limit in limits(kind, ty):
                for data_type in [None] + DATA_TYPES:
                    inp = {'op': 'error', 'kind': kind, 'type': ty, 'actual': actual,
                           'limit': limit, 'format': None}
                    if data_type is not None:
                        inp['data_type'] = data_type
                    case('error', inp)
            # Format through a provider (deferred in Rust at UNITS_PROVIDER's constructor).
            for scale in SCALES:
                for units in USER_UNITS:
                    for data_type in (None, 'UNITLESS', 'AREA'):
                        actual, limit = limits(kind, ty)[3 if ty == 'int' else 0][:2]
                        if ty == 'int':
                            actual, limit = 12345, rng.choice([0, 1, 25_000, 100_000_000, -7, 2540000])
                        inp = {'op': 'error', 'kind': kind, 'type': ty, 'actual': actual,
                               'limit': limit,
                               'format': {'units': {'scale': scale, 'user_units': units}}}
                        if data_type is not None:
                            inp['data_type'] = data_type
                        case('error-format', inp)
            control(f'format-null-{kind}-{ty}',
                    {'op': 'error', 'kind': kind, 'type': ty, 'actual': limits(kind, ty)[0][0],
                     'limit': limits(kind, ty)[0][1], 'format': {'units': None}})
    messages = [[], [86, 97, 108], [0], [104, 0, 105], [-1, INT_MAX, INT_MIN, 0xD800, 0x10FFFF],
                [rng.between(0, 0x10FFFF) for _ in range(256)]]
    for message in messages:
        for fmt in (None, {'units': None}, {'units': {'scale': 'pcb', 'user_units': 'MM'}}):
            case('error-msg', {'op': 'error', 'kind': 'msg', 'message': message, 'format': fmt})

    # optional variants (both constructors deferred in Rust).
    steps_all = ['get_type', 'opt_value', {'get_as_any': {'type': 'null'}},
                 {'get_as_any': {'type': 'int', 'value': 3}}, {'get_as_any': {'type': 'string',
                                                                             'units': [65]}}]
    for ty in ('int', 'double'):
        constructs = ['default', {'value': None} if ty == 'int' else {'bits': None}]
        if ty == 'int':
            constructs += [{'value': v} for v in (INT_MIN, -1, 0, 7, INT_MAX)]
        else:
            constructs += [{'bits': hex16(b)} for b in DOUBLES[:6] + DOUBLES[15:19]]
        for c in constructs:
            case('optional-variant', {'op': 'optional_variant', 'type': ty, 'construct': c,
                                      'steps': steps_all})
        case('optional-variant', {'op': 'optional_variant', 'type': ty, 'construct': 'default',
                                  'steps': []})
    for ty, field in (('int', 'optional_int'), ('double', 'optional_double')):
        for value in values:
            inp = {'op': 'variant_factory', 'type': ty, 'any': value}
            if value['type'] == field:
                case('variant-factory', inp)
            else:
                control(f'factory-{ty}-{value["type"]}-{len(controls):03d}', inp)

    # Malformed requests: every refusal message of the adapters.
    v_int = {'type': 'int', 'value': 1}
    invalid('missing-op', {}, 'expected op string')
    invalid('op-number', {'op': 3}, 'expected op string')
    invalid('unknown-op', {'op': 'nope'}, 'unknown operation')
    invalid('type-name-extra', {'op': 'type_name', 'type': 'int', 'x': 1}, 'unexpected or missing field')
    invalid('type-name-unknown', {'op': 'type_name', 'type': 'long double'}, 'unknown type')
    invalid('type-name-number', {'op': 'type_name', 'type': 1}, 'expected string')
    invalid('hash-bytes-not-array', {'op': 'hash_bytes', 'bytes': 'ab', 'seed': hex16(0)}, 'expected array')
    invalid('hash-bytes-too-many', {'op': 'hash_bytes', 'bytes': [0] * 257, 'seed': hex16(0)}, 'too many bytes')
    invalid('hash-bytes-byte', {'op': 'hash_bytes', 'bytes': [256], 'seed': hex16(0)}, 'integer out of range')
    invalid('hash-bytes-negative', {'op': 'hash_bytes', 'bytes': [-1], 'seed': hex16(0)}, 'integer out of range')
    invalid('hash-bytes-seed-case', {'op': 'hash_bytes', 'bytes': [], 'seed': 'C70F6907C70F6907'}, 'invalid hex')
    invalid('hash-bytes-seed-short', {'op': 'hash_bytes', 'bytes': [], 'seed': 'c70f6907'}, 'invalid hex')
    invalid('instance-zero', {'op': 'instance', 'calls': 0}, 'integer out of range')
    invalid('instance-nine', {'op': 'instance', 'calls': 9}, 'integer out of range')
    invalid('instance-float', {'op': 'instance', 'calls': 1.0}, 'integer out of range')
    invalid('subscription-too-many', {'op': 'subscription', 'steps': [{'make': 'default'}] * 65}, 'too many steps')
    invalid('subscription-not-object', {'op': 'subscription', 'steps': [1]}, 'invalid step')
    invalid('subscription-unknown', {'op': 'subscription', 'steps': [{'drop': 0}]}, 'invalid step')
    invalid('subscription-make-unknown', {'op': 'subscription', 'steps': [{'make': 'copy'}]}, 'invalid step')
    invalid('subscription-make-extra', {'op': 'subscription', 'steps': [{'make': 'default', 'reset': 0}]},
            'unexpected or missing field')
    invalid('subscription-move-first', {'op': 'subscription', 'steps': [{'make': 'move', 'from': 0}]},
            'index out of range')
    invalid('subscription-reset-later', {'op': 'subscription', 'steps': [{'reset': 0}, {'make': 'default'}]},
            'index out of range')
    invalid('subscription-assign-one', {'op': 'subscription', 'steps': [{'make': 'default'}, {'move_assign': [0]}]},
            'invalid step')
    invalid('subscription-assign-range', {'op': 'subscription', 'steps': [{'make': 'default'}, {'move_assign': [0, 1]}]},
            'index out of range')
    invalid('subscription-handle-hex', {'op': 'subscription', 'steps': [
        {'make': 'value', 'type': hex16(0), 'handle': 5}]}, 'invalid hex')
    invalid('type-cast-source', {'op': 'type_cast', 'const': True, 'source': 4, 'base': hex16(0),
                                 'target': hex16(0)}, 'index out of range')
    invalid('type-cast-const', {'op': 'type_cast', 'const': 1, 'source': None, 'base': hex16(0),
                                'target': hex16(0)}, 'expected bool')
    invalid('validator-unknown', {'op': 'validator', 'validator': 'negative_int', 'value': v_int, 'item': None},
            'unknown validator')
    invalid('validator-missing', {'op': 'validator', 'value': v_int, 'item': None}, 'unexpected or missing field')
    invalid('validator-range-missing', {'op': 'validator', 'validator': 'range_int', 'value': v_int, 'item': None},
            'unexpected or missing field')
    invalid('validator-range-unlisted', {'op': 'validator', 'validator': 'range_int', 'range': [0, 1],
                                         'value': v_int, 'item': None}, 'range not instantiated')
    invalid('validator-range-short', {'op': 'validator', 'validator': 'range_int', 'range': [0],
                                      'value': v_int, 'item': None}, 'range not instantiated')
    invalid('validator-range-wide', {'op': 'validator', 'validator': 'range_int', 'range': [0, 2**31],
                                     'value': v_int, 'item': None}, 'integer out of range')
    invalid('validator-item', {'op': 'validator', 'validator': 'positive_int', 'value': v_int, 'item': 4},
            'index out of range')
    invalid('validator-positive-range', {'op': 'validator', 'validator': 'positive_int', 'range': [0, 0],
                                         'value': v_int, 'item': None}, 'unexpected or missing field')
    for name, value, message in [
            ('any-not-object', 1, 'expected object'),
            ('any-no-type', {'value': 1}, 'unexpected or missing field'),
            ('any-unknown', {'type': 'char', 'value': 1}, 'unknown type'),
            ('any-schar-range', {'type': 'signed_char', 'value': 128}, 'integer out of range'),
            ('any-short-range', {'type': 'short', 'value': -32769}, 'integer out of range'),
            ('any-int-range', {'type': 'int', 'value': 2**31}, 'integer out of range'),
            ('any-long-range', {'type': 'long', 'value': 2**63}, 'integer out of range'),
            ('any-uchar-range', {'type': 'unsigned_char', 'value': 256}, 'integer out of range'),
            ('any-uint-negative', {'type': 'unsigned_int', 'value': -1}, 'integer out of range'),
            ('any-ulong-float', {'type': 'unsigned_long', 'value': 1.5}, 'integer out of range'),
            ('any-bool', {'type': 'bool', 'value': 1}, 'expected bool'),
            ('any-double-value', {'type': 'double', 'value': 1}, 'unexpected or missing field'),
            ('any-double-hex', {'type': 'double', 'bits': '3ff'}, 'invalid hex'),
            ('any-float-hex', {'type': 'float', 'bits': hex16(0)}, 'invalid hex'),
            ('any-string-units', {'type': 'string', 'units': [2**31]}, 'integer out of range'),
            ('any-string-long', {'type': 'string', 'units': [65] * 257}, 'too many units'),
            ('any-null-extra', {'type': 'null', 'value': 0}, 'unexpected or missing field'),
            ('any-optional-int', {'type': 'optional_int', 'value': 'x'}, 'integer out of range'),
            ('any-optional-double', {'type': 'optional_double', 'bits': 1}, 'invalid hex')]:
        invalid(name, {'op': 'validator', 'validator': 'positive_int', 'value': value, 'item': None}, message)
    invalid('error-kind', {'op': 'error', 'kind': 'too_wide', 'format': None}, 'unknown kind')
    invalid('error-type', {'op': 'error', 'kind': 'too_large', 'type': 'float', 'actual': 0, 'limit': 0,
                           'format': None}, 'unknown type')
    invalid('error-data-type', {'op': 'error', 'kind': 'too_large', 'type': 'int', 'actual': 0, 'limit': 0,
                                'data_type': 'LENGTH', 'format': None}, 'unknown data type')
    invalid('error-data-type-number', {'op': 'error', 'kind': 'too_small', 'type': 'int', 'actual': 0,
                                       'limit': 0, 'data_type': 3, 'format': None}, 'unknown data type')
    invalid('error-actual', {'op': 'error', 'kind': 'too_small', 'type': 'double', 'actual': 0, 'limit': 0,
                             'format': None}, 'invalid hex')
    invalid('error-msg-extra', {'op': 'error', 'kind': 'msg', 'message': [], 'format': None, 'type': 'int'},
            'unexpected or missing field')
    invalid('error-format-object', {'op': 'error', 'kind': 'msg', 'message': [], 'format': 1}, 'expected object')
    invalid('error-format-keys', {'op': 'error', 'kind': 'msg', 'message': [], 'format': {}},
            'unexpected or missing field')
    invalid('error-format-scale', {'op': 'error', 'kind': 'msg', 'message': [],
                                   'format': {'units': {'scale': 'cm', 'user_units': 'MM'}}}, 'unknown scale')
    invalid('error-format-units', {'op': 'error', 'kind': 'msg', 'message': [],
                                   'format': {'units': {'scale': 'pcb', 'user_units': 'mm'}}}, 'unknown units')
    invalid('error-format-units-object', {'op': 'error', 'kind': 'msg', 'message': [],
                                          'format': {'units': 'pcb'}}, 'expected object')
    invalid('variant-type', {'op': 'optional_variant', 'type': 'float', 'construct': 'default', 'steps': []},
            'unknown type')
    invalid('variant-construct', {'op': 'optional_variant', 'type': 'int', 'construct': 'value', 'steps': []},
            'invalid construct')
    invalid('variant-construct-bits', {'op': 'optional_variant', 'type': 'int', 'construct': {'bits': None},
                                       'steps': []}, 'unexpected or missing field')
    invalid('variant-step', {'op': 'optional_variant', 'type': 'double', 'construct': 'default',
                             'steps': ['eq']}, 'invalid step')
    invalid('variant-steps', {'op': 'optional_variant', 'type': 'double', 'construct': 'default',
                              'steps': ['get_type'] * 65}, 'too many steps')
    invalid('variant-any', {'op': 'optional_variant', 'type': 'int', 'construct': 'default',
                            'steps': [{'get_as_any': {'type': 'pointer'}}]}, 'unknown type')
    invalid('factory-type', {'op': 'variant_factory', 'type': 'bool', 'any': {'type': 'null'}}, 'unknown type')
    return cases, controls


def build_bootstrap():
    """The bootstrap executable's requests (the former absolute instance cases) and controls."""
    cases = [{'unit': UNIT, 'case': f'bootstrap-instance-{n:05d}',
              'input': {'op': 'bootstrap_instance', 'calls': calls}}
             for n, calls in enumerate(range(1, 9))]
    controls = [{'request': {'unit': UNIT, 'case': f'control-bootstrap-{name}', 'input': inp},
                 'error': {'kind': 'invalid_input', 'message': message}}
                for name, inp, message in [
                    ('zero', {'op': 'bootstrap_instance', 'calls': 0}, 'integer out of range'),
                    ('nine', {'op': 'bootstrap_instance', 'calls': 9}, 'integer out of range'),
                    ('float', {'op': 'bootstrap_instance', 'calls': 1.0}, 'integer out of range'),
                    ('negative', {'op': 'bootstrap_instance', 'calls': -1}, 'integer out of range'),
                    ('string', {'op': 'bootstrap_instance', 'calls': '1'}, 'integer out of range'),
                    ('missing', {'op': 'bootstrap_instance'}, 'unexpected or missing field'),
                    ('extra', {'op': 'bootstrap_instance', 'calls': 1, 'x': 1},
                     'unexpected or missing field'),
                    ('op-number', {'op': 1, 'calls': 1}, 'expected op string'),
                ]]
    return cases, controls


def render(rows):
    return ''.join(json.dumps(r, separators=(', ', ': ')) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, controls = build()
    bootstrap, bootstrap_controls = build_bootstrap()
    names = ([c['case'] for c in cases + bootstrap]
             + [c['request']['case'] for c in controls + bootstrap_controls])
    assert len(set(names)) == len(names), 'duplicate case'
    outputs = {CASES: render(cases), CONTROLS: render(controls), BOOTSTRAP: render(bootstrap),
               BOOTSTRAP_CONTROLS: render(bootstrap_controls)}
    counts = (f'{len(cases)} cases and {len(controls)} controls, {len(bootstrap)} bootstrap cases '
              f'and {len(bootstrap_controls)} bootstrap controls')
    if args.check:
        for path, text in outputs.items():
            assert path.read_bytes() == text.encode(), f'{path} differs from the generator'
        print(f'{counts} match')
        return
    for path, text in outputs.items():
        path.write_bytes(text.encode())
    print(f'wrote {counts}')


if __name__ == '__main__':
    main()
