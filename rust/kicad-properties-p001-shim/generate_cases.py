#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the include/properties property.h unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/properties-p001-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined pinned evaluation or a malformed input). No result is written anywhere.

The requests are generated first, in a fixed order with a splitmix64 generator (seed SEED);
each is then classified, which only decides the file it goes to. Doubles are written as IEEE
bit patterns, never computed; the classifier compares them exactly.

Undefined evaluations, which are controls: wxPGChoices::GetLabel / GetValue past the end; a
double converted to an integer value type outside static_cast's domain (wxAny's ConvertValue
after its range tests, wxVariant::Convert( long* )); a call through a null getter; get<T> of an
enum T on an int value (RawAs reads the buffer as the enum); a static_cast of wxVariant data to
another class in set<wxVariant>; PositiveRatioValidator on a value that is not a double.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.properties.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/properties-p001-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
I64_MIN, I64_MAX = -2**63, 2**63 - 1
U32_MAX, U64_MAX = 2**32 - 1, 2**64 - 1
SEED = 0x70726F705F703031
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined property operation'}

TYPES = [
    'PROPS_P001_ITEM', 'PROPS_P001_BASE_A', 'PROPS_P001_BASE_B', 'PROPS_P001_ENUM_A',
    'PROPS_P001_ENUM_B', 'PROPERTY_BASE', 'TYPE_CAST_BASE', 'PROPERTY_DISPLAY',
    'ORIGIN_TRANSFORMS::COORD_TYPES_T', 'COLOR4D_VARIANT_DATA', 'EDA_ANGLE_VARIANT_DATA',
    'INSPECTABLE', 'int', 'unsigned', 'long long', 'double', 'bool', 'wxString', 'EDA_ANGLE',
    'KIGFX::COLOR4D', 'std::optional<int>', 'std::optional<double>',
]

# IEEE patterns: zeros, ones, halves, the integer conversion limits (2^63, 2^64 and their
# neighbours), subnormals, infinities and NaNs with sign and payload variants.
DOUBLES = [
    0x0000000000000000, 0x8000000000000000, 0x3FF0000000000000, 0xBFF0000000000000,
    0x3FE0000000000000, 0xBFE0000000000000, 0xBFEFFFFFFFFFFFFF, 0x4059000000000000,
    0x4056800000000000, 0x43E0000000000000, 0x43DFFFFFFFFFFFFF, 0xC3E0000000000000,
    0xC3E0000000000001, 0x43F0000000000000, 0x43EFFFFFFFFFFFFF, 0x43F0000000000001,
    0x0000000000000001, 0x8000000000000001, 0x7FEFFFFFFFFFFFFF, 0xFFEFFFFFFFFFFFFF,
    0x7FF0000000000000, 0xFFF0000000000000, 0x7FF8000000000000, 0xFFF8000000000000,
    0x7FF4000000000123, 0x41DFFFFFFFC00000, 0xC1E0000000000000, 0x41EFFFFFFFE00000,
    0x400921FB54442D18, 0xC076800000000000,
]
INTS = [0, 1, -1, 2, 7, 100, -100, 255, 256, INT_MAX, INT_MIN, 1 << 20, -(1 << 20)]
LONGS = [0, 1, -1, INT_MAX + 1, INT_MIN - 1, I64_MAX, I64_MIN, 1 << 40, -(1 << 40)]
UNSIGNEDS = [0, 1, 2, 255, U32_MAX, INT_MAX, INT_MAX + 1]
ULONGS = [0, 1, U64_MAX, I64_MAX, I64_MAX + 1, 1 << 40]
STRINGS = [
    '', 'true', 'TRUE', 'True', 'yes', 'YeS', '1', 'false', 'FALSE', 'no', 'NO', '0', 'maybe',
    ' true', 'true ', '10', '-1', '1.5', 'abc', 'tru', 'truee', 'İ', 'YÉS', 'nO',
    'K', 'ÿ', 'Z',
]
TARGETS = ['int', 'unsigned', 'long_long', 'unsigned_long_long', 'double', 'bool', 'string',
           'angle', 'color', 'optional_int', 'optional_double', 'enum_a', 'enum_b']
GET_TARGETS = [t for t in TARGETS if t != 'unsigned_long_long']
FIELDS = ['int', 'uint', 'long_long', 'double', 'bool', 'string', 'angle', 'color', 'opt_int',
          'opt_double', 'enum_a', 'enum_b', 'a_int', 'b_string']
FIELD_CLASS = {
    'int': 'int', 'long_long': 'int', 'a_int': 'int', 'uint': 'uint', 'double': 'double',
    'bool': 'bool', 'string': 'string', 'b_string': 'string', 'angle': 'angle', 'color': 'color',
    'opt_int': 'opt_int', 'opt_double': 'opt_double', 'enum_a': 'enum_a', 'enum_b': 'enum_b',
}
TARGET_CLASS = {
    'int': 'int', 'long_long': 'int', 'unsigned': 'uint', 'unsigned_long_long': 'uint',
    'double': 'double', 'bool': 'bool', 'string': 'string', 'angle': 'angle', 'color': 'color',
    'optional_int': 'opt_int', 'optional_double': 'opt_double', 'enum_a': 'enum_a',
    'enum_b': 'enum_b',
}
ANY_CLASS = {
    'null': 'null', 'int': 'int', 'long_long': 'int', 'unsigned': 'uint',
    'unsigned_long_long': 'uint', 'double': 'double', 'bool': 'bool', 'string': 'string',
    'optional_int': 'opt_int', 'optional_double': 'opt_double', 'angle': 'angle',
    'color': 'color', 'enum_a': 'enum_a', 'enum_b': 'enum_b',
}
PREDICATES = ['true', 'false', 'is_null', 'even', 'empty']
HANDLES = [None, 0, 1, 2, 3]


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
        return self.next() % n

    def choice(self, items):
        return items[self.below(len(items))]

    def coin(self):
        return self.next() & 1 == 1


def units(text):
    return [ord(c) for c in text]


def hex16(bits):
    return f'{bits:016x}'


def value_of(bits):
    return struct.unpack('<d', struct.pack('<Q', bits))[0]


def color(rng):
    """A COLOR4D: components from the patterns or in [0, 1], an optional text."""
    comps = [0x0000000000000000, 0x3FF0000000000000, 0x3FE0000000000000, 0x3FD0000000000000]
    pick = lambda: rng.choice(comps + [rng.choice(DOUBLES)])
    text = rng.choice([None, None, units('#FF0000'), units('rgb(0,0,255)'), units('')])
    return {'r': hex16(pick()), 'g': hex16(pick()), 'b': hex16(pick()), 'a': hex16(pick()),
            'text': text}


def any_value(rng, kind=None):
    kind = kind or rng.choice(list(ANY_CLASS))
    if kind == 'null':
        return {'type': 'null'}
    if kind == 'int':
        return {'type': 'int', 'value': rng.choice(INTS)}
    if kind == 'long_long':
        return {'type': 'long_long', 'value': rng.choice(LONGS)}
    if kind == 'unsigned':
        return {'type': 'unsigned', 'value': rng.choice(UNSIGNEDS)}
    if kind == 'unsigned_long_long':
        return {'type': 'unsigned_long_long', 'value': rng.choice(ULONGS)}
    if kind == 'double':
        return {'type': 'double', 'bits': hex16(rng.choice(DOUBLES))}
    if kind == 'bool':
        return {'type': 'bool', 'value': rng.coin()}
    if kind == 'string':
        return {'type': 'string', 'units': units(rng.choice(STRINGS))}
    if kind == 'optional_int':
        return {'type': 'optional_int', 'value': rng.choice([None] + INTS)}
    if kind == 'optional_double':
        return {'type': 'optional_double', 'bits': rng.choice([None, hex16(rng.choice(DOUBLES))])}
    if kind == 'angle':
        return {'type': 'angle', 'bits': hex16(rng.choice(DOUBLES))}
    if kind == 'color':
        return {'type': 'color', 'color': color(rng)}
    if kind == 'enum_a':
        return {'type': 'enum_a', 'value': rng.choice(INTS)}
    return {'type': 'enum_b', 'value': rng.choice([0, 1, 2, 3, 7, 200, 255])}


def any_class(value):
    return ANY_CLASS[value['type']]


def conversion_undefined(value, dst):
    """GetAs of a double into an integer value type reaching static_cast<unsigned long long>
    outside its domain after wx's range tests."""
    if value['type'] != 'double':
        return False
    v = value_of(int(value['bits'], 16))
    in_domain = -1.0 < v < 2.0**64
    if dst == 'int':
        rejected = v < -2.0**63 or v > 2.0**63
        return not rejected and not in_domain
    if dst == 'uint':
        rejected = v < 0.0 or v > 2.0**64
        return not rejected and not in_domain
    return False


def variant(rng, kind=None):
    kind = kind or rng.choice(['null', 'long', 'double', 'bool', 'string', 'optional_int',
                               'optional_double', 'angle', 'color'])
    if kind == 'null':
        return {'type': 'null'}
    if kind == 'long':
        return {'type': 'long', 'value': rng.choice(LONGS + INTS)}
    if kind == 'double':
        return {'type': 'double', 'bits': hex16(rng.choice(DOUBLES))}
    if kind == 'bool':
        return {'type': 'bool', 'value': rng.coin()}
    if kind == 'string':
        return {'type': 'string', 'units': units(rng.choice(STRINGS))}
    if kind == 'optional_int':
        return {'type': 'optional_int', 'value': rng.choice([None] + INTS)}
    if kind == 'optional_double':
        return {'type': 'optional_double', 'bits': rng.choice([None, hex16(rng.choice(DOUBLES))])}
    if kind == 'angle':
        return {'type': 'angle', 'bits': hex16(rng.choice(DOUBLES))}
    return {'type': 'color', 'color': color(rng)}


def set_value(rng, kind=None):
    kind = kind or rng.choice(['int', 'double', 'bool', 'string', 'variant', 'variant'])
    if kind == 'int':
        return {'type': 'int', 'value': rng.choice(INTS)}
    if kind == 'double':
        return {'type': 'double', 'bits': hex16(rng.choice(DOUBLES))}
    if kind == 'bool':
        return {'type': 'bool', 'value': rng.coin()}
    if kind == 'string':
        return {'type': 'string', 'units': units(rng.choice(STRINGS))}
    return {'type': 'variant', 'variant': variant(rng)}


def field_value(rng, field):
    if field in ('int', 'a_int', 'enum_a'):
        return rng.choice(INTS)
    if field == 'uint':
        return rng.choice(UNSIGNEDS)
    if field == 'long_long':
        return rng.choice(LONGS)
    if field in ('double', 'angle'):
        return hex16(rng.choice(DOUBLES))
    if field == 'bool':
        return rng.coin()
    if field in ('string', 'b_string'):
        return units(rng.choice(STRINGS))
    if field == 'color':
        return color(rng)
    if field == 'opt_int':
        return rng.choice([None] + INTS)
    if field == 'opt_double':
        return rng.choice([None, hex16(rng.choice(DOUBLES))])
    return rng.choice([0, 1, 2, 7, 255])


def enum_values(which):
    if which == 'enum_b':
        return [0, 1, 2, 3, 7, 200, 255]
    return [0, 1, 2, 3, -1, 7, 100, INT_MAX, INT_MIN]


def enum_init(rng, which):
    count = rng.below(5)
    names = ['ZERO', 'ONE', 'TWO', 'Red', 'réd', 'ONE', '']
    entries = [[rng.choice(enum_values(which)), units(rng.choice(names))] for _ in range(count)]
    undefined = rng.choice([None, None, rng.choice(enum_values(which))])
    return {'map': entries, 'undefined': undefined}


def choice_list(rng):
    count = rng.below(4)
    labels = ['a', 'b', 'Alpha', 'é', '']
    return [[units(rng.choice(labels)), rng.choice([0, 1, 5, -3, INT_MAX, 2])] for _ in range(count)]


def property_steps(rng, field, count):
    steps = []
    for _ in range(count):
        op = rng.choice([
            'name', 'help', 'set_help', 'available', 'set_available', 'writeable',
            'set_writeable', 'indeterminate', 'set_indeterminate', 'choices', 'has_choices',
            'set_choices', 'translate_choices', 'get_choices', 'set_choices_func', 'ignore_value',
            'hashes', 'display', 'set_display', 'coord', 'set_coord', 'flags', 'set_flag', 'group',
            'set_group', 'set_validator', 'validate', 'set', 'set', 'set', 'get', 'get', 'get',
            'getter', 'getter', 'setter', 'setter', 'object'])
        if op in ('set_help', 'set_group'):
            steps.append({'do': op, 'text': units(rng.choice(['Help', '', 'grün', 'Pads']))})
        elif op in ('available', 'writeable', 'indeterminate', 'get_choices'):
            steps.append({'do': op, 'object': rng.choice(HANDLES)})
        elif op in ('set_available', 'set_writeable', 'set_indeterminate'):
            steps.append({'do': op, 'func': rng.choice(PREDICATES)})
        elif op == 'set_choices':
            steps.append({'do': op, 'choices': choice_list(rng)})
        elif op == 'set_choices_func':
            steps.append({'do': op, 'func': rng.choice(['empty', 'fixed', 'by_object'])})
        elif op == 'set_display':
            steps.append({'do': op, 'value': rng.below(16)})
        elif op == 'set_coord':
            steps.append({'do': op, 'value': rng.below(8)})
        elif op == 'set_flag':
            steps.append({'do': op, 'flag': rng.choice(['properties_manager', 'rules_editor',
                                                        'library_editors', 'design_editors',
                                                        'copyable']),
                          'value': rng.choice([None, True, False])})
        elif op == 'set_validator':
            steps.append({'do': op, 'validator': rng.choice(['null', 'empty', 'positive_int',
                                                             'positive_ratio', 'range_int'])})
        elif op == 'validate':
            steps.append({'do': op, 'value': any_value(rng), 'item': rng.choice(HANDLES)})
        elif op == 'set':
            steps.append({'do': op, 'value': set_value(rng)})
        elif op == 'get':
            # Mostly the field's own type.
            own = {'int': 'int', 'a_int': 'int', 'uint': 'unsigned', 'long_long': 'long_long',
                   'double': 'double', 'bool': 'bool', 'string': 'string', 'b_string': 'string',
                   'angle': 'angle', 'color': 'color', 'opt_int': 'optional_int',
                   'opt_double': 'optional_double', 'enum_a': 'enum_a', 'enum_b': 'enum_b'}
            steps.append({'do': op, 'type': own[field] if rng.coin() else rng.choice(GET_TARGETS)})
        elif op == 'setter':
            steps.append({'do': op, 'value': any_value(rng)})
        else:
            steps.append({'do': op})
    return steps


def property_undefined(inp):
    """The static classifier the adapters share."""
    kind, field = inp['kind'], inp['field']
    getter_class = 'null' if kind == 'dummy' else FIELD_CLASS[field]
    null_getter = kind != 'dummy' and not inp['getter']

    def setter_undefined(value):
        return kind == 'property' and inp['setter'] and conversion_undefined(value, FIELD_CLASS[field])

    validator = 'null'
    for s in inp['steps']:
        op = s['do']
        if op == 'getter' and null_getter:
            return True
        if op == 'get':
            if null_getter:
                return True
            cls = getter_class
            if cls == 'bool' and s['type'] != 'bool':
                cls = 'int'
            if s['type'] in ('enum_a', 'enum_b') and cls == 'int':
                return True
        if op == 'setter' and setter_undefined(s['value']):
            return True
        if op == 'set':
            v = s['value']
            if v['type'] == 'variant':
                if kind == 'dummy':
                    continue
                if null_getter:
                    return True
                var = v['variant']
                vt = var['type']
                if getter_class == 'uint':
                    if vt == 'double':
                        d = value_of(int(var['bits'], 16))
                        if not (-2.0**63 <= d < 2.0**63):
                            return True
                    continue
                if getter_class in ('opt_int', 'opt_double') and vt == 'null':
                    continue
                if (getter_class, vt) in (('opt_int', 'optional_int'),
                                          ('opt_double', 'optional_double'),
                                          ('angle', 'angle'), ('color', 'color')):
                    continue
                if getter_class in ('opt_int', 'opt_double', 'angle', 'color'):
                    return True
                if vt != 'double':
                    continue
                a = {'type': 'double', 'bits': var['bits']}
            elif v['type'] == 'double':
                a = v
            else:
                continue
            if setter_undefined(a):
                return True
        if op == 'set_validator':
            validator = s['validator']
        if op == 'validate' and validator == 'positive_ratio' and any_class(s['value']) != 'double':
            return True
    return False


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

    def route(prefix, inp, undefined):
        if undefined:
            n = counters.get('control-' + prefix, 0)
            counters['control-' + prefix] = n + 1
            control(f'{prefix}-{n:05d}', inp)
        else:
            case(prefix, inp)

    # type_name: every modelled type.
    for t in TYPES:
        case('type-name', {'op': 'type_name', 'type': t})

    # choices: fixed programs, then random ones.
    fixed = [
        [{'do': 'add_default', 'label': units('a')}, {'do': 'add_default', 'label': units('b')},
         {'do': 'value', 'index': 0}, {'do': 'value', 'index': 1}, {'do': 'count'}],
        [{'do': 'add', 'label': units('x'), 'value': INT_MAX}, {'do': 'add', 'label': units('y'), 'value': INT_MAX},
         {'do': 'index', 'value': INT_MAX}, {'do': 'index', 'value': 1}, {'do': 'label', 'index': 1}],
        [{'do': 'add', 'label': units('d'), 'value': 3}, {'do': 'add', 'label': units('d'), 'value': 3},
         {'do': 'index', 'value': 3}, {'do': 'clear'}, {'do': 'count'}, {'do': 'index', 'value': 3}],
        [{'do': 'clear'}, {'do': 'count'}, {'do': 'index', 'value': 0}],
        [{'do': 'add', 'label': units('n'), 'value': INT_MIN}, {'do': 'value', 'index': 0},
         {'do': 'index', 'value': INT_MIN}, {'do': 'label', 'index': 0}],
    ]
    for program in fixed:
        case('choices', {'op': 'choices', 'steps': program})
    for _ in range(80):
        program, count = [], 0
        for _ in range(1 + rng.below(10)):
            op = rng.choice(['add', 'add', 'add_default', 'clear', 'count', 'index', 'label', 'value'])
            if op == 'add':
                program.append({'do': op, 'label': units(rng.choice(['a', 'b', '', 'é'])),
                                'value': rng.choice(INTS + [INT_MAX, INT_MAX])})
                count += 1
            elif op == 'add_default':
                program.append({'do': op, 'label': units(rng.choice(['p', 'q']))})
                count += 1
            elif op == 'clear':
                program.append({'do': op})
                count = 0
            elif op == 'count':
                program.append({'do': op})
            elif op == 'index':
                program.append({'do': op, 'value': rng.choice(INTS + [INT_MAX])})
            else:
                program.append({'do': op, 'index': rng.below(count + 2)})
        undefined, count = False, 0
        for s in program:
            if s['do'] in ('add', 'add_default'):
                count += 1
            elif s['do'] == 'clear':
                count = 0
            elif s['do'] in ('label', 'value') and s['index'] >= count:
                undefined = True
        route('choices', {'op': 'choices', 'steps': program}, undefined)

    # any_convert: every source kind against every target, with the double patterns all.
    for kind in ANY_CLASS:
        for target in TARGETS:
            draws = len(DOUBLES) if kind in ('double',) else (len(STRINGS) if kind == 'string' else 4)
            for i in range(draws):
                if kind == 'double':
                    value = {'type': 'double', 'bits': hex16(DOUBLES[i])}
                elif kind == 'string':
                    value = {'type': 'string', 'units': units(STRINGS[i])}
                else:
                    value = any_value(rng, kind)
                inp = {'op': 'any_convert', 'value': value, 'to': target}
                route('any-convert', inp, conversion_undefined(value, TARGET_CLASS[target]))

    # enum_map: programs on each map.
    for which in ['enum_a', 'enum_b', 'int']:
        for _ in range(40):
            program = []
            for _ in range(1 + rng.below(12)):
                op = rng.choice(['map', 'map', 'map', 'undefined', 'get_undefined', 'to_string',
                                 'is_value_defined', 'to_enum', 'choices', 'convert', 'convert'])
                if op == 'map':
                    program.append({'do': op, 'value': rng.choice(enum_values(which)),
                                    'name': units(rng.choice(['ZERO', 'ONE', 'Two', 'ONE', '', 'é']))})
                elif op in ('undefined', 'to_string', 'is_value_defined'):
                    program.append({'do': op, 'value': rng.choice(enum_values(which))})
                elif op == 'to_enum':
                    program.append({'do': op, 'name': units(rng.choice(['ZERO', 'ONE', 'Two', 'missing', '']))})
                elif op == 'convert':
                    if which == 'int':
                        program.append({'do': 'choices'})
                    else:
                        program.append({'do': op, 'value': rng.choice(enum_values(which)),
                                        'to': rng.choice(TARGETS)})
                else:
                    program.append({'do': op})
            case('enum-map', {'op': 'enum_map', 'enum': which, 'steps': program})

    # property: every field and kind, with and without setter and getter.
    for field in FIELDS:
        kinds = ['property', 'dummy'] + (['enum'] if field in ('int', 'enum_a', 'enum_b') else [])
        for kind in kinds:
            for setter, getter in [(True, True), (False, True), (True, False), (False, False)]:
                for n in range(6 if (setter and getter) else 2):
                    display = 0 if kind == 'dummy' else rng.below(16)
                    coord = 0 if kind == 'dummy' else rng.below(8)
                    obj = {}
                    for f in FIELDS:
                        if rng.below(3) == 0:
                            obj[f] = field_value(rng, f)
                    enums = {}
                    for which in ['enum_a', 'enum_b', 'int']:
                        if rng.below(3) != 0:
                            enums[which] = enum_init(rng, which)
                    inp = {'op': 'property', 'kind': kind, 'field': field, 'setter': setter,
                           'getter': getter, 'display': display, 'coord': coord,
                           'name': units(rng.choice(['Width', 'Layer', '', 'Näme'])),
                           'object': obj, 'enums': enums,
                           'steps': property_steps(rng, field, 4 + rng.below(20))}
                    route('property', inp, property_undefined(inp))

    # property, targeted: for every field and kind, every set<T> argument, raw setter value and
    # get<T> target in its own program, leaving out the combinations that reach a deferred wx
    # string conversion or variant data constructor, so the rest of the program is compared.
    safe_doubles = [0x0000000000000000, 0x8000000000000000, 0x3FF0000000000000,
                    0x3FE0000000000000, 0xBFE0000000000000, 0x4059000000000000,
                    0x43E0000000000000, 0x43DFFFFFFFFFFFFF, 0x43EFFFFFFFFFFFFF,
                    0x7FF0000000000000, 0x41DFFFFFFFC00000]
    safe_strings = ['yes', 'No', '0', 'TRUE', 'maybe', '']

    def deferred_conversion(field, value):
        cls = FIELD_CLASS[field]
        if value['type'] == 'double' and cls == 'string':
            return True
        if value['type'] == 'string' and cls in ('int', 'uint', 'double'):
            return True
        return False

    for field in FIELDS:
        kinds = ['property', 'dummy'] + (['enum'] if field in ('int', 'enum_a', 'enum_b') else [])
        for kind in kinds:
            steps = []
            values = ([{'type': 'int', 'value': v} for v in (7, -1, 0, 300)]
                      + [{'type': 'double', 'bits': hex16(b)} for b in safe_doubles]
                      + [{'type': 'bool', 'value': b} for b in (True, False)]
                      + [{'type': 'string', 'units': units(s)} for s in safe_strings]
                      + [{'type': 'variant', 'variant': v} for v in (
                          {'type': 'long', 'value': -1}, {'type': 'long', 'value': 5},
                          {'type': 'long', 'value': I64_MIN}, {'type': 'bool', 'value': True},
                          {'type': 'double', 'bits': hex16(0x4059000000000000)},
                          {'type': 'double', 'bits': hex16(0x3FE0000000000000)},
                          {'type': 'null'})])
            for v in values:
                cls = FIELD_CLASS[field]
                if v['type'] in ('double', 'string') and deferred_conversion(field, v):
                    continue
                if v['type'] == 'variant':
                    vt = v['variant']['type']
                    # A variant of another class is undefined for these fields' static_casts.
                    if cls in ('opt_int', 'opt_double', 'angle', 'color') and vt != 'null':
                        continue
                    if cls in ('angle', 'color'):
                        continue
                    if vt == 'double' and cls == 'string':
                        continue
                steps.append({'do': 'set', 'value': v})
                steps.append({'do': 'object'})
            for t in GET_TARGETS:
                # get<enum> of an int value (or a bool, read as one) is a control.
                if t in ('enum_a', 'enum_b') and kind != 'dummy' and FIELD_CLASS[field] in ('int', 'bool'):
                    continue
                steps.append({'do': 'get', 'type': t})
            steps.append({'do': 'getter'})
            for kind_name in ANY_CLASS:
                value = any_value(rng, kind_name)
                if kind_name == 'double':
                    value = {'type': 'double', 'bits': hex16(rng.choice(safe_doubles))}
                if deferred_conversion(field, value):
                    continue
                steps.append({'do': 'setter', 'value': value})
            steps += [{'do': 'writeable', 'object': None}, {'do': 'set_writeable', 'func': 'even'},
                      {'do': 'writeable', 'object': 2}, {'do': 'writeable', 'object': 1},
                      {'do': 'set_writeable', 'func': 'empty'}, {'do': 'writeable', 'object': 0},
                      {'do': 'choices'}, {'do': 'has_choices'}, {'do': 'translate_choices'},
                      {'do': 'choices'}, {'do': 'set_choices_func', 'func': 'by_object'},
                      {'do': 'has_choices'}, {'do': 'get_choices', 'object': 3},
                      {'do': 'get_choices', 'object': None},
                      {'do': 'set_choices', 'choices': [[units('x'), INT_MAX], [units('y'), 4]]},
                      {'do': 'choices'}, {'do': 'translate_choices'}, {'do': 'choices'},
                      {'do': 'hashes'}, {'do': 'ignore_value'}]
            # Programs of at most LIMIT steps.
            for setter, getter in [(True, True), (False, True)]:
                for part in range(0, len(steps), 60):
                    enums = {'enum_a': {'map': [[0, units('ZERO')], [1, units('ONE')], [INT_MAX, units('MAX')]],
                                        'undefined': 9},
                             'enum_b': {'map': [[0, units('Off')], [255, units('Full')]], 'undefined': None},
                             'int': {'map': [[3, units('three')]], 'undefined': None}}
                    if kind == 'enum' and part == 0 and not setter:
                        enums = {}
                    inp = {'op': 'property', 'kind': kind, 'field': field, 'setter': setter,
                           'getter': getter, 'display': 0, 'coord': 0 if kind == 'dummy' else 3,
                           'name': units('Targeted'), 'object': {}, 'enums': enums,
                           'steps': steps[part:part + 60]}
                    route('property-targeted', inp, property_undefined(inp))

    # validators through PROPERTY_BASE::Validate.
    for validator in ['null', 'empty', 'positive_int', 'positive_ratio', 'range_int']:
        for kind_name in ANY_CLASS:
            for _ in range(2):
                inp = {'op': 'property', 'kind': 'property', 'field': 'int', 'setter': True,
                       'getter': True, 'display': 0, 'coord': 0, 'name': units('V'), 'object': {},
                       'enums': {}, 'steps': [{'do': 'set_validator', 'validator': validator},
                                              {'do': 'validate', 'value': any_value(rng, kind_name),
                                               'item': rng.choice(HANDLES)}]}
                route('property-validate', inp, property_undefined(inp))

    # variant_data: every constructor, fixture or not.
    for cls, kinds in [('color4d', ['default', 'color', 'string']),
                       ('eda_angle', ['default', 'angle', 'degrees'])]:
        for kind in kinds:
            for fixture in [False, True]:
                if fixture and kind in ('string', 'degrees'):
                    continue
                for _ in range(6):
                    if kind == 'default':
                        ctor = {'kind': 'default'}
                    elif kind == 'color':
                        ctor = {'kind': 'color', 'color': color(rng)}
                    elif kind == 'string':
                        ctor = {'kind': 'string', 'units': units(rng.choice(['#FF0000', 'red', 'rgb(1,2,3)', '']))}
                    else:
                        ctor = {'kind': kind, 'bits': hex16(rng.choice(DOUBLES))}
                    steps = []
                    for _ in range(1 + rng.below(5)):
                        op = rng.choice(['get_type', 'value', 'set'])
                        if op == 'set':
                            steps.append({'do': op, 'value': color(rng) if cls == 'color4d'
                                          else hex16(rng.choice(DOUBLES))})
                        else:
                            steps.append({'do': op})
                    case('variant-data', {'op': 'variant_data', 'class': cls, 'ctor': ctor,
                                          'fixture': fixture, 'steps': steps})

    # type_cast: every base, const or not, null or not.
    for base in ['item', 'base_a', 'base_b']:
        for constant in [False, True]:
            for null in [False, True]:
                case('type-cast', {'op': 'type_cast', 'base': base, 'const': constant, 'null': null})

    # Malformed inputs, refused identically.
    invalid('unknown-op', {'op': 'nothing'}, 'unknown operation')
    invalid('type-name-unknown', {'op': 'type_name', 'type': 'FOO'}, 'unknown type')
    invalid('enum-kind-field', {'op': 'property', 'kind': 'enum', 'field': 'double', 'setter': True,
                                'getter': True, 'display': 0, 'coord': 0, 'name': [], 'object': {},
                                'enums': {}, 'steps': []}, 'no such property')
    invalid('dummy-coord', {'op': 'property', 'kind': 'dummy', 'field': 'int', 'setter': True,
                            'getter': True, 'display': 0, 'coord': 1, 'name': [], 'object': {},
                            'enums': {}, 'steps': []}, 'no such constructor')
    invalid('get-ull', {'op': 'property', 'kind': 'property', 'field': 'int', 'setter': True,
                        'getter': True, 'display': 0, 'coord': 0, 'name': [], 'object': {},
                        'enums': {}, 'steps': [{'do': 'get', 'type': 'unsigned_long_long'}]},
            'unknown type')
    invalid('fixture-string', {'op': 'variant_data', 'class': 'color4d',
                               'ctor': {'kind': 'string', 'units': []}, 'fixture': True,
                               'steps': []}, 'no fixture for this constructor')
    invalid('enum-b-range', {'op': 'enum_map', 'enum': 'enum_b',
                             'steps': [{'do': 'map', 'value': 256, 'name': []}]},
            'integer out of range')
    invalid('display-range', {'op': 'property', 'kind': 'property', 'field': 'int', 'setter': True,
                              'getter': True, 'display': 16, 'coord': 0, 'name': [], 'object': {},
                              'enums': {}, 'steps': []}, 'integer out of range')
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
