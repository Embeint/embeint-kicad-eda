#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for include.application.thin.replacement.p004.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/include-thin-p004-controls.jsonl (requests both programs must refuse, with
the refusal). No result is written anywhere.

Public cases exercise every inline body of include/richio.h, stroke_params.h,
stroke_params_parser.h and template_fieldnames.h: fixture line readers of the four classes
(their constructors are out of line, so a fixture stands in and the reply is its state),
STRING_FORMATTER's genuine constructor and inline members, STROKE_PARAMS, the TEMPLATE_FIELDNAME
and TEMPLATES constructors, the constants and labels. The requests that reach an out-of-line body
(a reader constructor and ReadLine, Print, Indent, Quotes, Quotew, GetQuoteChar, StripUseless, the
STROKE_PARAMS_PARSER constructor's generated base) are defined: they are public cases the oracle
evaluates genuinely and Rust defers.

Controls are built one defect at a time, each with the exact refusal both programs give: a
malformed request, an undefined evaluation (rewind( nullptr ), &m_buffer[0] of an empty buffer
reached by Print or Indent, FILE_LINE_READER::ReadLine writing past a 5-byte buffer when
aMaxLineLength is UINT_MAX), or a harness limit (an OUTPUTFORMATTER buffer above 65536 bytes).
Doubles come from integers, so the output is byte-identical on every host.

--check verifies the committed files equal the generator output, byte for byte.
"""
import argparse
import copy
import json
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.application.thin.replacement.p004'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/include-thin-p004-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
U32_MAX = 2**32 - 1
MAX_UNITS, MAX_BYTES, MAX_CAPACITY, MAX_RESERVE, MAX_CALLS = 4096, 4096, 4096, 65536, 32
SEED = 20261201
INVALID = 'invalid_input'
EMPTY_BUFFER = 'undefined: &m_buffer[0] of an empty OUTPUTFORMATTER buffer'
NULL_REWIND = 'undefined: rewind( nullptr ) in FILE_LINE_READER::Rewind'
UINT_MAX_READ = ('undefined: FILE_LINE_READER::ReadLine writes past m_line when aMaxLineLength '
                 'is UINT_MAX')
RESERVE_LIMIT = 'harness limit: an OUTPUTFORMATTER buffer above 65536 bytes'
NEGATIVE_ISSPACE = 'undefined: isspace() of a negative char in STRING_FORMATTER::StripUseless'


def envelope(case, inp):
    return {'unit': UNIT, 'case': case, 'input': inp}


def hexb(data):
    return bytes(data).hex()


def bits(value):
    return struct.pack('>d', value).hex()


def units(text):
    return [ord(c) for c in text]


def rand_units(g, n=None):
    n = g.randint(0, 12) if n is None else n
    pool = [0x41, 0x7a, 0x30, 0x20, 0xe9, 0x3a9, 0x4e2d, 0xd83d, 0x1f600, 0x10ffff, 0, -1,
            0x110000, INT_MIN, INT_MAX]
    return [g.choice(pool) if g.random() < 0.2 else g.randint(0x20, 0x7e) for _ in range(n)]


def rand_bytes(g, n):
    return [g.randint(0, 255) for _ in range(n)]


def rand_u32(g):
    return g.choice([0, 1, 2, 5000, 16000000, U32_MAX, U32_MAX - 1, g.randint(0, U32_MAX),
                     g.randint(0, 100)])


def rand_int(g):
    return g.choice([0, 1, -1, INT_MIN, INT_MAX, g.randint(INT_MIN, INT_MAX),
                     g.randint(-1000, 1000)])


# Line readers ------------------------------------------------------------------------------------

def reader_fixture(g, kind):
    capacity = g.choice([0, 1, 4, 5, 64, MAX_CAPACITY, g.randint(0, 200)])
    size = capacity + 5
    if g.random() < 0.15:
        line = None
    else:
        n = g.randint(0, size)
        data = rand_bytes(g, n)
        if g.random() < 0.6:
            data = [b if b else 0x2e for b in data]
        line = hexb(data)
    f = {'kind': kind, 'length': rand_u32(g), 'line_num': rand_u32(g), 'line': line,
         'capacity': capacity, 'max_line_length': rand_u32(g), 'source': rand_units(g)}
    if kind == 'file':
        f['own'] = g.random() < 0.5
        if g.random() < 0.15:
            f['file'] = None
        else:
            content = rand_bytes(g, g.randint(0, 40))
            eof = bool(content) is False or g.random() < 0.3
            position = len(content) if eof else g.randint(0, len(content))
            f['file'] = {'content': hexb(content), 'position': position, 'eof': eof}
    elif kind == 'string':
        lines = rand_bytes(g, g.randint(0, 60))
        f['lines'] = hexb(lines)
        f['ndx'] = g.randint(0, len(lines))
    elif kind == 'inputstream':
        f['stream'] = None if g.random() < 0.3 else hexb(rand_bytes(g, g.randint(0, 30)))
    return f


READER_CALLS = ['get_source', 'line', 'char_ptr', 'line_number', 'length']


def reader_calls(g, f):
    names = list(READER_CALLS)
    if f['kind'] == 'file' and f['file'] is not None:
        names.append('rewind')
    return [g.choice(names) for _ in range(g.randint(0, 10))]


def line_reader_cases(g):
    out = []
    for kind in ('base', 'file', 'string', 'inputstream'):
        for i in range(60):
            f = reader_fixture(g, kind)
            out.append((f'line-reader-{kind}-{i:02d}',
                        {'op': 'line_reader', 'fixture': f, 'calls': reader_calls(g, f)}))
        # Boundaries: every call once on the extreme states.
        for j, (line, capacity) in enumerate([(None, 0), ('', 0), ('00' * 5, 0),
                                              ('61' * 4101, MAX_CAPACITY),
                                              ('610062', 0), ('ff' * 5, 0)]):
            f = reader_fixture(g, kind)
            f.update({'line': line, 'capacity': capacity, 'length': U32_MAX, 'line_num': U32_MAX,
                      'max_line_length': 0, 'source': [] if j % 2 else rand_units(g, MAX_UNITS)})
            calls = list(READER_CALLS) * 2
            if kind == 'file' and f['file'] is not None:
                calls.insert(3, 'rewind')
            out.append((f'line-reader-{kind}-edge-{j}',
                        {'op': 'line_reader', 'fixture': f, 'calls': calls}))
    # Rewind after reads past the end, at a middle position, and on an owned file.
    for j, (content, position, eof, own) in enumerate([
            ('', 0, True, False), ('0a0a0a', 3, True, True), ('616263', 1, False, False),
            ('61', 0, False, True)]):
        f = reader_fixture(g, 'file')
        f.update({'own': own, 'file': {'content': content, 'position': position, 'eof': eof},
                  'line_num': 41})
        out.append((f'line-reader-file-rewind-{j}',
                    {'op': 'line_reader', 'fixture': f,
                     'calls': ['line_number', 'rewind', 'line_number', 'rewind', 'line_number']}))
    return out


def construct_cases(g):
    out = []
    for j, maxv in enumerate([None, 0, 1, 2, 4999, 5000, 5001, 16000000, U32_MAX - 1, U32_MAX]):
        out.append((f'construct-base-{j}', {'op': 'line_reader_construct', 'kind': 'base',
                                            'max': maxv}))
    texts = [b'', b'one', b'one\ntwo\n', b'a\n\nb', b'\n\n\n', b'x' * 300 + b'\ny',
             b'nul\x00inside\nend']
    for j, text in enumerate(texts):
        out.append((f'construct-string-{j}', {'op': 'line_reader_construct', 'kind': 'string',
                                              'text': hexb(text), 'source': units('clipboard'),
                                              'reads': 5}))
        out.append((f'construct-string-copy-{j}',
                    {'op': 'line_reader_construct', 'kind': 'string_copy', 'text': hexb(text),
                     'source': units('copy'), 'reads': j % 3, 'copy_reads': 4}))
    variants = [(None, None, None), (False, None, None), (True, 7, None), (False, 0, 3),
                (True, 10, 1), (False, 0, 2), (True, U32_MAX, 0), (False, 2, U32_MAX),
                (False, 0, 16000000), (True, 1, 4)]
    for j, (own, start, maxv) in enumerate(variants):
        content = [b'abc\nde\nf', b'1234\n', b'', b'ab\ncd\n\nlonger line\n'][j % 4]
        if maxv == U32_MAX:
            # Every line shorter than 5 bytes: the 5-byte buffer of aMaxLineLength UINT_MAX
            # holds it.
            content = b'ab\ncd\n\n'
        elif j % 2 == 0:
            # 0xff (EOF as a signed char) and a high byte: getc_unlocked returns them as data.
            content += b'\xff\x80\n'
        out.append((f'construct-file-{j}',
                    {'op': 'line_reader_construct', 'kind': 'file', 'content': hexb(content),
                     'name': units('board.kicad_pcb'), 'own': own, 'start': start, 'max': maxv,
                     'reads': 4}))
    for j, text in enumerate([b'', b'stream\nlines\n', b'no newline', b'\n']):
        out.append((f'construct-inputstream-{j}',
                    {'op': 'line_reader_construct', 'kind': 'inputstream', 'content': hexb(text),
                     'source': units('stream'), 'reads': 3}))
    return out


# STRING_FORMATTER --------------------------------------------------------------------------------

COMPARED_FORMATTER = ['get_string', 'append', 'assign', 'clear', 'finish']
DEFERRED_FORMATTER = ['print', 'indent', 'quotes', 'quotew', 'get_quote_char', 'strip_useless']
WRAPEES = [b'', b'#x', b'plain', b'a b', b'(x)', b'a-b', b'-a', b'50%', b'{', b'tab\there',
           b'q"uote', b'nl\nx', b'back\\slash']


def formatter_call(g, name):
    if name in ('append', 'assign'):
        return {'call': name, 'bytes': hexb(rand_bytes(g, g.randint(0, 20)))}
    if name in ('quotes', 'get_quote_char'):
        return {'call': name, 'bytes': hexb(g.choice(WRAPEES))}
    if name == 'quotew':
        return {'call': name, 'units': units(g.choice(['', 'Résistance', 'a b', 'x"y', 'Ω']))}
    if name == 'indent':
        return {'call': name, 'nest': g.choice([-3, 0, 1, 2, 5])}
    if name == 'print':
        return {'call': name, 'nest': g.choice([None, 0, 1, 3]),
                'text': hexb(g.choice([b'', b'(kicad_sch)', b'x' * 600, b'%d %s']))}
    return {'call': name}


def formatter_args(g):
    shape = g.randint(0, 2)
    reserve = g.choice([0, 1, 2, 500, 499, MAX_RESERVE, g.randint(0, 4000)])
    quote = g.choice([34, 39, 0, -128, 127, g.randint(-128, 127)])
    return [[], [reserve], [reserve, quote]][shape]


def formatter_cases(g):
    out = []
    for i in range(140):
        args = formatter_args(g)
        calls = [formatter_call(g, g.choice(COMPARED_FORMATTER)) for _ in range(g.randint(0, 8))]
        reserve = args[0] if args else 500
        if i % 4 == 3:
            name = DEFERRED_FORMATTER[(i // 4) % len(DEFERRED_FORMATTER)]
            call = formatter_call(g, name)
            if name == 'strip_useless':
                # StripUseless's isspace() takes each byte as a signed char: keep them ASCII.
                for c in calls:
                    if 'bytes' in c:
                        c['bytes'] = hexb([b & 0x7f for b in bytes.fromhex(c['bytes'])])
            if reserve == 0 and (name == 'print' or (name == 'indent' and call['nest'] > 0)):
                call = {'call': 'indent', 'nest': 0} if name == 'indent' else \
                    formatter_call(g, 'quotes')
            calls.append(call)
        out.append((f'string-formatter-{i:03d}',
                    {'op': 'string_formatter', 'args': args, 'calls': calls}))
    for j, reserve in enumerate([-1, -500, INT_MIN, -2**30]):
        out.append((f'string-formatter-length-error-{j}',
                    {'op': 'string_formatter', 'args': [reserve] if j % 2 else [reserve, 39],
                     'calls': [{'call': 'finish'}]}))
    for j, name in enumerate(DEFERRED_FORMATTER):
        call = formatter_call(g, name)
        if name == 'indent':
            call['nest'] = 2
        out.append((f'string-formatter-deferred-{j}',
                    {'op': 'string_formatter', 'args': [], 'calls': [{'call': 'append',
                                                                      'bytes': '28612029'},
                                                                     call]}))
    # Indent with no positive nesting never reaches the buffer: defined on an empty one.
    out.append(('string-formatter-indent-empty',
                {'op': 'string_formatter', 'args': [0], 'calls': [{'call': 'indent', 'nest': -2}]}))
    return out


# STROKE_PARAMS -----------------------------------------------------------------------------------

DOUBLE_POOL = [0.0, -0.0, 1.0, 0.5, 2.0, -1.0, float('inf'), float('-inf'), 1e-310, 0.1]
NAN_BITS = ['7ff8000000000000', 'fff8000000000001', '7ff0000000000001']


def rand_color(g):
    def component():
        if g.random() < 0.1:
            return g.choice(NAN_BITS)
        if g.random() < 0.5:
            return bits(g.choice(DOUBLE_POOL))
        return bits(g.randint(0, 255) / 255)
    text = None if g.random() < 0.7 else rand_units(g, g.randint(0, 6))
    return {'r': component(), 'g': component(), 'b': component(), 'a': component(), 'text': text}


def stroke_args(g):
    n = g.randint(0, 3)
    args = []
    if n >= 1:
        args.append(rand_int(g))
    if n >= 2:
        args.append(g.choice([-1, 0, 1, 2, 3, 4, 5, -2, INT_MIN, INT_MAX, rand_int(g)]))
    if n >= 3:
        args.append(rand_color(g))
    return args


def stroke_call(g, base_args):
    name = g.choice(['get_width', 'set_width', 'get_line_style', 'set_line_style', 'get_color',
                     'set_color', 'eq', 'ne', 'eq_self'])
    if name in ('set_width', 'set_line_style'):
        return {'call': name, 'value': rand_int(g)}
    if name == 'set_color':
        return {'call': name, 'color': rand_color(g)}
    if name in ('eq', 'ne'):
        other = copy.deepcopy(base_args) if g.random() < 0.4 else stroke_args(g)
        return {'call': name, 'other': other}
    return {'call': name}


def stroke_cases(g):
    out = []
    for i in range(150):
        args = stroke_args(g)
        calls = [stroke_call(g, args) for _ in range(g.randint(0, 10))]
        out.append((f'stroke-{i:03d}', {'op': 'stroke', 'args': args, 'calls': calls}))
    # Equality branches: each member differing alone, texts against components, NaN.
    black = {'r': bits(0.0), 'g': bits(0.0), 'b': bits(0.0), 'a': bits(1.0), 'text': None}
    unspecified = {'r': bits(0.0), 'g': bits(0.0), 'b': bits(0.0), 'a': bits(0.0), 'text': None}
    texted = dict(unspecified, text=units('red'))
    texted2 = dict(black, text=units('red'))
    empty_text = dict(unspecified, text=[])
    nan = dict(unspecified, r=NAN_BITS[0])
    negzero = dict(unspecified, g=bits(-0.0))
    pairs = [([], [0]), ([], [0, -1]), ([], [0, -1, unspecified]), ([1], [0]), ([0, 1], [0, 2]),
             ([0, -1, black], [0, -1, unspecified]), ([0, -1, texted], [0, -1, texted2]),
             ([0, -1, texted], [0, -1, unspecified]), ([0, -1, empty_text], [0, -1, unspecified]),
             ([0, -1, nan], [0, -1, nan]), ([0, -1, negzero], [0, -1, unspecified]),
             ([5, 2, texted], [5, 2, dict(texted, r=bits(1.0))])]
    for j, (a, b) in enumerate(pairs):
        out.append((f'stroke-equality-{j:02d}',
                    {'op': 'stroke', 'args': a,
                     'calls': [{'call': 'eq', 'other': b}, {'call': 'ne', 'other': b},
                               {'call': 'eq_self'}, {'call': 'get_color'}]}))
    return out


# Templates and the parser ------------------------------------------------------------------------

def template_cases(g):
    out = [('template-fieldname-default', {'op': 'template_fieldname', 'ctor': 'default'}),
           ('templates', {'op': 'templates'})]
    for j, name in enumerate([[], units('MPN'), units('Manufacturer'), rand_units(g, MAX_UNITS),
                              [0, 0x41], [-5, 0x10ffff, 0x110000]]):
        out.append((f'template-fieldname-name-{j}',
                    {'op': 'template_fieldname', 'ctor': 'name', 'name': name}))
    for j in range(16):
        out.append((f'template-fieldname-copy-{j:02d}',
                    {'op': 'template_fieldname', 'ctor': 'copy',
                     'source': {'name': rand_units(g), 'visible': bool(j & 1),
                                'url': bool(j & 2)}}))
    return out


def parser_cases(g):
    out = []
    for j, iu in enumerate([1000000, 10000, 0, -1, INT_MIN, INT_MAX]):
        out.append((f'parser-null-reader-{j}', {'op': 'parser', 'reader': None, 'iu_per_mm': iu}))
    for j, text in enumerate([b'', b'(stroke (width 0.1) (type dash))']):
        out.append((f'parser-string-reader-{j}',
                    {'op': 'parser', 'reader': {'text': hexb(text), 'source': units('s')},
                     'iu_per_mm': 1000000}))
    return out


# Controls ----------------------------------------------------------------------------------------

def controls(g):
    out = []

    def add(case, inp, message, kind=INVALID):
        out.append((case, inp, {'kind': kind, 'message': message}))

    base = reader_fixture(random.Random(1), 'base')
    base.update({'line': '61', 'capacity': 4})
    filef = reader_fixture(random.Random(2), 'file')
    filef.update({'line': None, 'capacity': 0,
                  'file': {'content': '616263', 'position': 1, 'eof': False}})

    def reader(f, calls=()):
        return {'op': 'line_reader', 'fixture': f, 'calls': list(calls)}

    def changed(f, **kw):
        out_f = copy.deepcopy(f)
        out_f.update(kw)
        return out_f

    add('control-unknown-op', {'op': 'nope'}, 'unknown operation')
    add('control-op-not-string', {'op': 3}, 'expected string: op')
    add('control-constants-extra', {'op': 'constants', 'x': 1}, 'unexpected or missing field')
    add('control-reader-extra-field', dict(reader(base), x=1), 'unexpected or missing field')
    add('control-reader-unknown-kind', reader(changed(base, kind='pipe')), 'unknown reader kind')
    add('control-reader-fixture-not-object', {'op': 'line_reader', 'fixture': [], 'calls': []},
        'unexpected or missing field')
    add('control-reader-missing-extra', reader({k: v for k, v in filef.items() if k != 'own'}),
        'unexpected or missing field')
    add('control-reader-capacity-range', reader(changed(base, capacity=MAX_CAPACITY + 1)),
        'integer out of range: capacity')
    add('control-reader-capacity-u32', reader(changed(base, capacity=U32_MAX + 1)),
        'integer out of range: capacity')
    add('control-reader-length-negative', reader(changed(base, length=-1)),
        'integer out of range: length')
    add('control-reader-line-num-float', reader(changed(base, line_num=1.5)),
        'integer out of range: line_num')
    add('control-reader-max-range', reader(changed(base, max_line_length=U32_MAX + 1)),
        'integer out of range: max_line_length')
    add('control-reader-source-not-units', reader(changed(base, source='x')),
        'expected units: source')
    add('control-reader-source-too-long', reader(changed(base, source=[65] * (MAX_UNITS + 1))),
        'expected units: source')
    add('control-reader-source-unit-range', reader(changed(base, source=[2**31])),
        'integer out of range: source')
    add('control-reader-line-odd-hex', reader(changed(base, line='abc')), 'invalid hex: line')
    add('control-reader-line-upper-hex', reader(changed(base, line='AB')), 'invalid hex: line')
    add('control-reader-line-not-string', reader(changed(base, line=7)), 'expected hex: line')
    add('control-reader-line-over-buffer', reader(changed(base, capacity=1, line='00' * 7)),
        'line exceeds capacity + 5')
    add('control-reader-own-not-bool', reader(changed(filef, own=1)), 'expected boolean: own')
    add('control-reader-position-past-end',
        reader(changed(filef, file={'content': '61', 'position': 2, 'eof': False})),
        'integer out of range: position')
    add('control-reader-eof-not-at-end',
        reader(changed(filef, file={'content': '6162', 'position': 1, 'eof': True})),
        'eof requires the end position')
    add('control-reader-file-extra',
        reader(changed(filef, file={'content': '', 'position': 0, 'eof': False, 'x': 0})),
        'unexpected or missing field')
    strf = reader_fixture(random.Random(3), 'string')
    add('control-reader-ndx-past-end', reader(changed(strf, lines='6162', ndx=3)),
        'integer out of range: ndx')
    add('control-reader-calls-not-array', dict(reader(base), calls={}), 'expected calls')
    add('control-reader-too-many-calls', reader(base, ['length'] * (MAX_CALLS + 1)),
        'expected calls')
    add('control-reader-call-not-string', reader(base, [{'call': 'line'}]), 'expected call name')
    add('control-reader-unknown-call', reader(base, ['read_line']), 'unknown call')
    for kind in ('base', 'string', 'inputstream'):
        f = reader_fixture(random.Random(4), kind)
        add(f'control-reader-rewind-not-member-{kind}', reader(f, ['rewind']),
            'rewind is no member of this reader')
    for j, calls in enumerate([['rewind'], ['length', 'line', 'rewind'], ['rewind', 'rewind']]):
        add(f'control-reader-rewind-null-{j}', reader(changed(filef, file=None), calls),
            NULL_REWIND)

    construct = {'op': 'line_reader_construct', 'kind': 'file', 'content': '61', 'name': [],
                 'own': None, 'start': None, 'max': None, 'reads': 1}
    add('control-construct-unknown-kind', dict(construct, kind='pipe'), 'unknown reader kind')
    add('control-construct-reads-range', dict(construct, reads=9), 'integer out of range: reads')
    add('control-construct-default-not-trailing', dict(construct, start=1),
        'default arguments must be trailing')
    add('control-construct-default-not-trailing-max', dict(construct, own=True, max=4),
        'default arguments must be trailing')
    add('control-construct-own-not-bool', dict(construct, own=0), 'expected boolean: own')
    add('control-construct-base-max-range',
        {'op': 'line_reader_construct', 'kind': 'base', 'max': -1}, 'integer out of range: max')
    add('control-construct-string-copy-missing',
        {'op': 'line_reader_construct', 'kind': 'string_copy', 'text': '', 'source': [],
         'reads': 0}, 'unexpected or missing field')
    for j, content in enumerate([b'12345', b'ab\n1234\n', b'\n\n\nabcd\n']):
        add(f'control-construct-file-uint-max-{j}',
            dict(construct, content=hexb(content), own=False, start=0, max=U32_MAX, reads=4),
            UINT_MAX_READ)

    fmt = {'op': 'string_formatter', 'args': [], 'calls': []}
    add('control-formatter-args-not-array', dict(fmt, args=5), 'expected args')
    add('control-formatter-too-many-args', dict(fmt, args=[1, 2, 3]), 'expected args')
    add('control-formatter-reserve-range', dict(fmt, args=[2**31]), 'integer out of range: reserve')
    add('control-formatter-quote-range', dict(fmt, args=[1, 128]), 'integer out of range: quote')
    add('control-formatter-quote-negative-range', dict(fmt, args=[1, -129]),
        'integer out of range: quote')
    for j, reserve in enumerate([MAX_RESERVE + 1, INT_MAX]):
        add(f'control-formatter-reserve-limit-{j}', dict(fmt, args=[reserve]), RESERVE_LIMIT)
    add('control-formatter-call-not-object', dict(fmt, calls=['finish']),
        'unexpected or missing field')
    add('control-formatter-unknown-call', dict(fmt, calls=[{'call': 'write'}]), 'unknown call')
    add('control-formatter-call-extra', dict(fmt, calls=[{'call': 'finish', 'x': 1}]),
        'unexpected or missing field')
    add('control-formatter-bytes-bad', dict(fmt, calls=[{'call': 'append', 'bytes': 'zz'}]),
        'invalid hex: bytes')
    add('control-formatter-nest-range', dict(fmt, calls=[{'call': 'indent', 'nest': 65}]),
        'integer out of range: nest')
    add('control-formatter-deferred-not-last',
        dict(fmt, calls=[{'call': 'quotes', 'bytes': ''}, {'call': 'finish'}]),
        'a call reaching an out-of-line body must be the last')
    for j, (args, call) in enumerate([
            ([0], {'call': 'print', 'nest': None, 'text': '61'}),
            ([0, 39], {'call': 'print', 'nest': 2, 'text': ''}),
            ([0], {'call': 'indent', 'nest': 1})]):
        add(f'control-formatter-empty-buffer-{j}',
            dict(fmt, args=args, calls=[{'call': 'append', 'bytes': '61'}, call]), EMPTY_BUFFER)

    for j, data in enumerate([bytes([0x80]), b'a b' + bytes([0xfe]), b'(' + bytes([0xc3, 0xa9]) + b')']):
        add(f'control-formatter-strip-negative-char-{j}',
            dict(fmt, calls=[{'call': 'assign', 'bytes': hexb(data)}, {'call': 'strip_useless'}]),
            NEGATIVE_ISSPACE)

    add('control-stroke-too-many-args', {'op': 'stroke', 'args': [0, 0, None, 1], 'calls': []},
        'expected args')
    add('control-stroke-width-range', {'op': 'stroke', 'args': [2**31], 'calls': []},
        'integer out of range: width')
    add('control-stroke-width-before-style',
        {'op': 'stroke', 'args': [2**31, 2**31], 'calls': []}, 'integer out of range: width')
    add('control-stroke-color-bits',
        {'op': 'stroke', 'args': [0, 0, {'r': '0', 'g': '0', 'b': '0', 'a': '0', 'text': None}],
         'calls': []}, 'invalid hex')
    add('control-stroke-unknown-call', {'op': 'stroke', 'args': [], 'calls': [{'call': 'less'}]},
        'unknown call')
    add('control-stroke-value-range',
        {'op': 'stroke', 'args': [], 'calls': [{'call': 'set_width', 'value': -2**31 - 1}]},
        'integer out of range: value')
    add('control-template-unknown-ctor', {'op': 'template_fieldname', 'ctor': 'move'},
        'unknown constructor')
    add('control-template-copy-bool',
        {'op': 'template_fieldname', 'ctor': 'copy',
         'source': {'name': [], 'visible': 1, 'url': False}}, 'expected boolean: visible')
    add('control-templates-extra', {'op': 'templates', 'scope': 0}, 'unexpected or missing field')
    add('control-parser-iu-range', {'op': 'parser', 'reader': None, 'iu_per_mm': 2**31},
        'integer out of range: iu_per_mm')
    add('control-parser-reader-extra',
        {'op': 'parser', 'reader': {'text': '', 'source': [], 'x': 0}, 'iu_per_mm': 1},
        'unexpected or missing field')
    return out


def requests():
    g = random.Random(SEED)
    out = [('constants', {'op': 'constants'})]
    out += line_reader_cases(g)
    out += construct_cases(g)
    out += formatter_cases(g)
    out += stroke_cases(g)
    out += template_cases(g)
    out += parser_cases(g)
    return out, controls(g)


def lines(records):
    return ''.join(json.dumps(r) + '\n' for r in records)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    public, refused = requests()
    cases = [envelope(case, inp) for case, inp in public]
    control_records = [{'request': envelope(case, inp), 'error': error}
                       for case, inp, error in refused]
    names = [c['case'] for c in cases] + [c['request']['case'] for c in control_records]
    assert len(set(names)) == len(names), 'duplicate case id'
    outputs = {CASES: lines(cases), CONTROLS: lines(control_records)}
    for path, content in outputs.items():
        if args.check:
            if path.read_bytes() != content.encode('utf-8'):
                raise SystemExit(f'{path} differs from generate_cases.py output')
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content.encode('utf-8'))
    print(f'{len(cases)} cases and {len(control_records)} controls',
          'checked' if args.check else 'written')


if __name__ == '__main__':
    main()
