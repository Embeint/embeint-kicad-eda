#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the library_table.h header unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/library-table-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined std::deque operation on a table's rows, or a malformed input). No result
is written anywhere.

Every library_table.h inline body is defined for every decoded input: the LIBRARY_ERROR and
LIBRARY_TABLE_OK constructors copy texts, the LIBRARY_TABLE_ROW and LIBRARY_TABLE members store
or return a member, and every int is a valid value of the two enumerations (fixed underlying
type int). The only undefined operations are on the table's std::deque: Rows()[i] with i not
below Rows().size(), and pop_back() on no rows. A table is built by the genuine buffer
constructor (library_table.cpp, out of this unit), so its initial row count is that of the
parsed text: the generator writes every buffer from a known number of rows (a malformed buffer
has none) and indexes only rows it knows exist. The generator uses integers only, so the output
is identical on every host.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.libraries.application.thin.replacement.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/library-table-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
MAX_UNITS, MAX_BUFFER, MAX_CALLS, MAX_INDEX = 4096, 16384, 64, 4095
SEED = 20261130
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined library table operation'}
CONSTRUCTOR = {'upstream': 'LIBRARY_TABLE::LIBRARY_TABLE(bool, const wxString&, LIBRARY_TABLE_SCOPE)',
               'unit': 'common.libraries.application.ui.p003'}


def units(text):
    return [ord(c) for c in text]


TEXTS = [
    [],
    [0],
    [0x41],
    units('KiCad'),
    units('${KICAD9_SYMBOL_DIR}/Device.kicad_sym'),
    units('pcb_layer_count=4|other=a\\|b'),
    [0x41, 0, 0x42],
    [-1],
    [INT_MIN],
    [INT_MAX],
    [0xD800, 0xDFFF],
    [0x10FFFF, 0x110000],
    [0xE9, 0x4E2D, 0x1F600],
    [0x20] * 7,
]

SCOPES = [0, 1, 2, 3, -1, 4, INT_MIN, INT_MAX]
TYPES = [0, 1, 2, 3, -1, 4, INT_MIN, INT_MAX]
VERSIONS = [None, 0, 7, -1, INT_MIN, INT_MAX]

ROW_GETTERS = ['nickname', 'uri', 'type', 'options', 'description', 'error_description', 'scope',
               'disabled', 'hidden', 'is_ok']
ROW_DEFAULTS = ['set_disabled_default', 'set_hidden_default', 'set_ok_default']
ROW_TEXT_SETTERS = ['set_nickname', 'set_uri', 'set_type', 'set_options', 'set_description',
                    'set_error_description']
ROW_FLAG_SETTERS = ['set_disabled', 'set_hidden', 'set_ok']
TABLE_PLAIN = ['path', 'type', 'scope', 'version', 'is_ok', 'error_description', 'set_ok', 'rows',
               'copy']


def quote(text):
    """A QUOTED_TEXT of the grammar: backslash and quote escaped."""
    return '"' + text.replace('\\', '\\\\').replace('"', '\\"') + '"'


def lib_row(name, uri, type_='KiCad', options='', descr='', hidden=False, disabled=False,
            quoted=True):
    q = quote if quoted else (lambda s: s)
    out = f'(lib (name {q(name)})(type {q(type_)})(uri {q(uri)})'
    out += f'(options {quote(options)})(descr {quote(descr)})'
    if disabled:
        out += '(disabled)'
    if hidden:
        out += '(hidden)'
    return out + ')'


def table_text(kind, rows, version='7', separator='\n  '):
    head = f'({kind}' + (f'{separator}(version {version})' if version is not None else '')
    return head + ''.join(separator + row for row in rows) + '\n)\n'


def buffers():
    """(name, text, rows) for every handwritten buffer; rows is the parsed row count."""
    sym = [lib_row('Device', '${KICAD9_SYMBOL_DIR}/Device.kicad_sym', descr='Generic symbols'),
           lib_row('power', '${KICAD9_SYMBOL_DIR}/power.kicad_sym', hidden=True),
           lib_row('MCU_ST', '${KICAD9_SYMBOL_DIR}/MCU_ST.kicad_sym', disabled=True,
                   options='a=1|b')]
    fp = [lib_row('Resistor_SMD', '${KICAD9_FOOTPRINT_DIR}/Resistor_SMD.pretty'),
          lib_row('local', '${KIPRJMOD}/local.pretty', descr='say "hi" \\ there',
                  hidden=True, disabled=True)]
    out = [
        ('empty', '', 0),
        ('space', ' ', 0),
        ('garbage', 'not a table', 0),
        ('open', '(', 0),
        ('unknown-kind', '(foo_lib_table)', 0),
        ('sym-bare', '(sym_lib_table)', 0),
        ('fp-bare', '(fp_lib_table)', 0),
        ('block-bare', '(design_block_lib_table)', 0),
        ('sym-version', '(sym_lib_table (version 7))', 0),
        ('sym-rows', table_text('sym_lib_table', sym), 3),
        ('fp-rows', table_text('fp_lib_table', fp), 2),
        ('block-rows', table_text('design_block_lib_table', sym[:1]), 1),
        ('no-version', table_text('fp_lib_table', fp[:1], version=None), 1),
        ('version-word', table_text('sym_lib_table', [], version='seven'), 0),
        ('version-negative', table_text('sym_lib_table', [], version='-3'), 0),
        ('version-plus', table_text('sym_lib_table', [], version='+12'), 0),
        ('version-huge', table_text('sym_lib_table', [], version='99999999999'), 0),
        ('version-max', table_text('sym_lib_table', [], version='2147483647'), 0),
        ('version-quoted', table_text('sym_lib_table', [], version='"8"'), 0),
        ('unquoted', table_text('fp_lib_table', [lib_row('a', 'b/c', type_='Legacy',
                                                         quoted=False)]), 1),
        ('one-line', table_text('sym_lib_table', sym, separator=' '), 3),
        ('trailing-text', table_text('sym_lib_table', sym[:1]) + 'x', 0),
        ('unclosed-row', '(sym_lib_table\n  (version 7)\n  (lib (name "a")\n', 0),
        ('bad-row-key', '(sym_lib_table (lib (nick "a")))', 0),
        ('second-line-error', '(sym_lib_table\n(version 7)\n(lib))', 0),
        ('crlf', table_text('sym_lib_table', sym[:2], separator='\r\n  '), 2),
        ('tabs', table_text('fp_lib_table', fp[:1], separator='\t'), 1),
    ]
    many = [lib_row(f'lib{i}', f'/libs/lib{i}.pretty', descr=f'row {i}') for i in range(40)]
    out.append(('many-rows', table_text('fp_lib_table', many), 40))
    return [(name, units(text), rows) for name, text, rows in out] + [
        ('non-ascii', units('(sym_lib_table (lib (name "') + [0xE9] + units('")))'), 0),
        ('embedded-nul', units('(sym_lib_table') + [0] + units(')'), 0),
    ]


def random_text(rng):
    kind = rng.randrange(4)
    if kind == 0:
        return []
    if kind == 1:
        return [rng.randint(0x20, 0x7E) for _ in range(rng.randint(1, 16))]
    if kind == 2:
        return [rng.randint(INT_MIN, INT_MAX) for _ in range(rng.randint(1, 8))]
    return [rng.choice([0, 0xD800, 0x10FFFF, 0x110000, -1, INT_MIN, INT_MAX])
            for _ in range(rng.randint(1, 4))]


def random_int(rng, values):
    return rng.choice(values) if rng.randrange(3) else rng.randint(INT_MIN, INT_MAX)


def random_row_call(rng):
    kind = rng.randrange(5)
    if kind == 0:
        return {'call': rng.choice(ROW_GETTERS)}
    if kind == 1:
        return {'call': rng.choice(ROW_DEFAULTS + ['copy'])}
    if kind == 2:
        return {'call': rng.choice(ROW_TEXT_SETTERS), 'text': random_text(rng)}
    if kind == 3:
        return {'call': 'set_scope', 'scope': random_int(rng, SCOPES)}
    return {'call': rng.choice(ROW_FLAG_SETTERS), 'value': rng.randrange(2) == 1}


def random_table_calls(rng, rows, count):
    """A script that indexes and pops only rows it knows exist."""
    calls = []
    for _ in range(count):
        kind = rng.randrange(9)
        if kind == 0:
            calls.append({'call': rng.choice(TABLE_PLAIN)})
        elif kind == 1:
            calls.append({'call': 'set_path', 'text': random_text(rng)})
        elif kind == 2:
            calls.append({'call': 'set_type', 'type': random_int(rng, TYPES)})
        elif kind == 3:
            calls.append({'call': 'set_scope', 'scope': random_int(rng, SCOPES)})
        elif kind == 4:
            calls.append({'call': 'set_version', 'version': rng.choice(VERSIONS)
                          if rng.randrange(3) else rng.randint(INT_MIN, INT_MAX)})
        elif kind == 5:
            calls.append({'call': 'rows_push'})
            rows += 1
        elif kind == 6 and rows:
            calls.append({'call': 'rows_pop'})
            rows -= 1
        elif kind == 7 and rng.randrange(4) == 0:
            calls.append({'call': 'rows_clear'})
            rows = 0
        elif rows:
            calls.append({'call': 'row', 'index': rng.randrange(rows), 'row': random_row_call(rng)})
        else:
            calls.append({'call': 'rows'})
    return calls


def cases():
    rng = random.Random(SEED)
    out = []

    def add(case, value):
        out.append({'unit': UNIT, 'case': case, 'input': value})

    # LIBRARY_ERROR with one and two arguments, LIBRARY_TABLE_OK.
    for t, text in enumerate(TEXTS):
        add(f'error-1-text{t}', {'op': 'error', 'args': [text]})
        add(f'error-2-text{t}', {'op': 'error', 'args': [text, TEXTS[(t + 3) % len(TEXTS)]]})
    add('error-max', {'op': 'error', 'args': [[rng.randint(INT_MIN, INT_MAX)
                                               for _ in range(MAX_UNITS)], [0x44] * MAX_UNITS]})
    for i in range(40):
        add(f'error-random-{i}', {'op': 'error',
                                  'args': [random_text(rng) for _ in range(rng.randint(1, 2))]})
    add('table-ok', {'op': 'table_ok'})

    # Rows: the defaults, each call alone, then scripts.
    def row(calls):
        return {'op': 'row', 'calls': calls}
    add('row-default', row([]))
    for name in ROW_GETTERS + ROW_DEFAULTS + ['copy']:
        add(f'row-{name}', row([{'call': name}]))
    for name in ROW_TEXT_SETTERS:
        for t, text in enumerate(TEXTS):
            getter = 'is_ok' if name == 'set_ok' else name[len('set_'):]
            add(f'row-{name}-text{t}', row([{'call': name, 'text': text}, {'call': getter}]))
    for s, scope in enumerate(SCOPES):
        add(f'row-set_scope-{s}', row([{'call': 'set_scope', 'scope': scope}, {'call': 'scope'}]))
    for name in ROW_FLAG_SETTERS:
        getter = {'set_disabled': 'disabled', 'set_hidden': 'hidden', 'set_ok': 'is_ok'}[name]
        for value in (False, True):
            add(f'row-{name}-{str(value).lower()}', row([{'call': name, 'value': value},
                                                          {'call': getter}]))
            add(f'row-{name}-{str(value).lower()}-then-default',
                row([{'call': name, 'value': value}, {'call': name + '_default'},
                     {'call': getter}, {'call': name, 'value': value}, {'call': getter}]))
    every = [{'call': name, 'text': TEXTS[3 + i]} for i, name in enumerate(ROW_TEXT_SETTERS)]
    every += [{'call': 'set_scope', 'scope': 2}] + [{'call': name} for name in ROW_DEFAULTS]
    add('row-every-member', row(every + [{'call': name} for name in ROW_GETTERS]
                                + [{'call': 'copy'}]))
    add('row-overwrite', row([{'call': 'set_nickname', 'text': TEXTS[3]},
                              {'call': 'set_nickname', 'text': []}, {'call': 'nickname'},
                              {'call': 'set_uri', 'text': TEXTS[4]}, {'call': 'copy'},
                              {'call': 'set_uri', 'text': TEXTS[0]}, {'call': 'copy'}]))
    add('row-max-text', row([{'call': 'set_description',
                              'text': [rng.randint(INT_MIN, INT_MAX) for _ in range(MAX_UNITS)]}]))
    add('row-max-calls', row([random_row_call(rng) for _ in range(MAX_CALLS)]))
    for i in range(200):
        add(f'row-random-{i}', row([random_row_call(rng) for _ in range(rng.randint(0, 20))]))

    # Tables through the genuine buffer constructor: every buffer in every scope, each call
    # alone, then scripts over the parsed rows and pushed ones.
    def table(buffer, scope, calls, from_clipboard=True):
        return {'op': 'table', 'from_clipboard': from_clipboard, 'buffer': buffer, 'scope': scope,
                'calls': calls}
    bufs = buffers()
    for b, (name, text, rows) in enumerate(bufs):
        add(f'table-{name}', table(text, SCOPES[b % len(SCOPES)], [{'call': 'rows'}],
                                   from_clipboard=b % 2 == 0))
        for scope in SCOPES[:4]:
            add(f'table-{name}-scope{scope}', table(text, scope, []))
        if rows:
            add(f'table-{name}-row-last', table(text, 1, [
                {'call': 'row', 'index': rows - 1, 'row': {'call': 'copy'}},
                {'call': 'row', 'index': 0, 'row': {'call': 'set_nickname', 'text': TEXTS[3]}},
                {'call': 'rows_pop'}, {'call': 'rows'}]))
    sym = bufs[9][1]
    for name in TABLE_PLAIN + ['rows_push', 'rows_clear']:
        add(f'table-call-{name}', table(sym, 2, [{'call': name}]))
    for t, text in enumerate(TEXTS):
        add(f'table-set_path-text{t}', table(sym, 1, [{'call': 'set_path', 'text': text},
                                                      {'call': 'path'}]))
    for v, value in enumerate(TYPES):
        add(f'table-set_type-{v}', table(sym, 1, [{'call': 'set_type', 'type': value},
                                                  {'call': 'type'}]))
    for s, value in enumerate(SCOPES):
        add(f'table-set_scope-{s}', table(sym, 1, [{'call': 'set_scope', 'scope': value},
                                                   {'call': 'scope'}]))
    for v, value in enumerate(VERSIONS):
        add(f'table-set_version-{v}', table(sym, 1, [{'call': 'set_version', 'version': value},
                                                     {'call': 'version'}]))
    add('table-set_ok-failed', table(bufs[2][1], 1, [{'call': 'is_ok'}, {'call': 'set_ok'},
                                                     {'call': 'is_ok'}, {'call': 'set_ok'},
                                                     {'call': 'error_description'}]))
    add('table-push-script', table([], 3, [
        {'call': 'rows_push'}, {'call': 'rows_push'},
        {'call': 'row', 'index': 1, 'row': {'call': 'set_uri', 'text': TEXTS[4]}},
        {'call': 'row', 'index': 0, 'row': {'call': 'set_ok_default'}}, {'call': 'copy'},
        {'call': 'rows_pop'}, {'call': 'rows'}, {'call': 'rows_clear'}, {'call': 'rows'}]))
    add('table-max-buffer', table(units('(fp_lib_table') + [0x20] * (MAX_BUFFER - 14)
                                  + units(')'), 1, []))
    add('table-max-calls', table(sym, 2, random_table_calls(rng, 3, MAX_CALLS)))
    for i in range(120):
        name, text, rows = bufs[rng.randrange(len(bufs))]
        add(f'table-random-{i}', table(text, random_int(rng, SCOPES),
                                       random_table_calls(rng, rows, rng.randint(0, 16)),
                                       from_clipboard=rng.randrange(2) == 1))
    return out


def invalid(message):
    return {'kind': 'invalid_input', 'message': message}


def controls():
    out = []

    def add(case, value, error, rust_unported=None):
        record = {'request': {'unit': UNIT, 'case': case, 'input': value}, 'error': error}
        if rust_unported:
            record['rust_unported'] = rust_unported
        out.append(record)

    def table(buffer, calls, **extra):
        return {'op': 'table', 'from_clipboard': True, 'buffer': buffer, 'scope': 1,
                'calls': calls, **extra}
    bufs = {name: (text, rows) for name, text, rows in buffers()}
    # The undefined std::deque operations. The Rust port defers at the constructor first.
    for name in ('empty', 'garbage', 'sym-bare', 'fp-bare'):
        text = bufs[name][0]
        add(f'control-pop-empty-{name}', table(text, [{'call': 'rows_pop'}]), UNDEFINED,
            CONSTRUCTOR)
        add(f'control-row-empty-{name}', table(text, [{'call': 'row', 'index': 0,
                                                       'row': {'call': 'uri'}}]),
            UNDEFINED, CONSTRUCTOR)
    for name in ('sym-rows', 'fp-rows', 'block-rows', 'many-rows'):
        text, rows = bufs[name]
        add(f'control-row-past-{name}', table(text, [{'call': 'row', 'index': rows,
                                                      'row': {'call': 'copy'}}]),
            UNDEFINED, CONSTRUCTOR)
        add(f'control-row-max-{name}', table(text, [{'call': 'row', 'index': MAX_INDEX,
                                                     'row': {'call': 'nickname'}}]),
            UNDEFINED, CONSTRUCTOR)
        add(f'control-pop-after-clear-{name}', table(text, [{'call': 'rows_clear'},
                                                           {'call': 'rows_pop'}]),
            UNDEFINED, CONSTRUCTOR)
        add(f'control-row-after-pop-{name}', table(text, [
            {'call': 'rows_pop'}, {'call': 'row', 'index': rows - 1, 'row': {'call': 'is_ok'}}]),
            UNDEFINED, CONSTRUCTOR)
    add('control-pop-twice-after-push', table([], [{'call': 'rows_push'}, {'call': 'rows_pop'},
                                                   {'call': 'rows_pop'}]), UNDEFINED, CONSTRUCTOR)
    add('control-row-late-undefined', table(bufs['sym-rows'][0], [
        {'call': 'set_path', 'text': [0x41]}, {'call': 'rows_push'},
        {'call': 'row', 'index': 4, 'row': {'call': 'uri'}}]), UNDEFINED, CONSTRUCTOR)

    # Malformed requests, refused while decoding (before any constructor, in both programs).
    add('control-op-missing', {}, invalid('expected string: op'))
    add('control-op-type', {'op': 3}, invalid('expected string: op'))
    add('control-op-unknown', {'op': 'parse_options'}, invalid('unknown operation'))
    for n, args in enumerate([[], [[], [], []], 'x', None, {}]):
        add(f'control-error-args-{n}', {'op': 'error', 'args': args},
            invalid('expected 1 or 2 constructor arguments'))
    add('control-error-extra', {'op': 'error', 'args': [[]], 'x': 1},
        invalid('unexpected or missing field'))
    add('control-error-missing', {'op': 'error'}, invalid('unexpected or missing field'))
    add('control-error-message-type', {'op': 'error', 'args': ['abc']},
        invalid('expected units: message'))
    add('control-error-message-long', {'op': 'error', 'args': [[0x41] * (MAX_UNITS + 1)]},
        invalid('expected units: message'))
    for n, unit in enumerate([INT_MAX + 1, INT_MIN - 1, 2**64, 1.5, 'A', True, None]):
        add(f'control-error-message-unit-{n}', {'op': 'error', 'args': [[0x41, unit]]},
            invalid('integer out of range: message'))
        add(f'control-error-details-unit-{n}', {'op': 'error', 'args': [[0x41], [unit]]},
            invalid('integer out of range: details'))
    add('control-error-message-first', {'op': 'error', 'args': [[1.5], [1.5]]},
        invalid('integer out of range: message'))
    add('control-table-ok-extra', {'op': 'table_ok', 'args': []},
        invalid('unexpected or missing field'))

    def row(calls, **extra):
        return {'op': 'row', 'calls': calls, **extra}
    add('control-row-extra', row([], x=1), invalid('unexpected or missing field'))
    add('control-row-calls-type', row({}), invalid('expected calls'))
    add('control-row-calls-many', row([{'call': 'uri'}] * (MAX_CALLS + 1)), invalid('expected calls'))
    add('control-row-call-not-object', row([['uri']]), invalid('expected object'))
    add('control-row-call-missing', row([{}]), invalid('expected string: call'))
    add('control-row-call-type', row([{'call': 1}]), invalid('expected string: call'))
    for n, name in enumerate(['URI', 'get_options_map', 'equals', 'table_type_name', 'set_path',
                              'rows']):
        add(f'control-row-call-unknown-{n}', row([{'call': name}]), invalid('unknown call'))
    add('control-row-call-extra', row([{'call': 'uri', 'text': []}]),
        invalid('unexpected or missing field'))
    for name in ROW_TEXT_SETTERS:
        add(f'control-row-{name}-missing', row([{'call': name}]),
            invalid('unexpected or missing field'))
        add(f'control-row-{name}-type', row([{'call': name, 'text': 'x'}]),
            invalid('expected units: text'))
        add(f'control-row-{name}-unit', row([{'call': name, 'text': [INT_MAX + 1]}]),
            invalid('integer out of range: text'))
    add('control-row-text-long', row([{'call': 'set_uri', 'text': [0] * (MAX_UNITS + 1)}]),
        invalid('expected units: text'))
    for n, value in enumerate([INT_MAX + 1, INT_MIN - 1, 1.0, '1', None, True]):
        add(f'control-row-scope-{n}', row([{'call': 'set_scope', 'scope': value}]),
            invalid('expected int: scope'))
    for name in ROW_FLAG_SETTERS:
        for m, value in enumerate([1, 'true', None]):
            add(f'control-row-{name}-{m}', row([{'call': name, 'value': value}]),
                invalid('expected bool: value'))
        add(f'control-row-{name}-missing', row([{'call': name}]),
            invalid('unexpected or missing field'))
    add('control-row-default-extra', row([{'call': 'set_ok_default', 'value': True}]),
        invalid('unexpected or missing field'))
    # A malformed later call refuses the whole request before any call runs.
    add('control-row-late-malformed', row([{'call': 'set_ok', 'value': True}, {'call': 'x'}]),
        invalid('unknown call'))

    good = bufs['sym-rows'][0]
    add('control-table-extra', table(good, [], x=1), invalid('unexpected or missing field'))
    add('control-table-missing', {'op': 'table', 'buffer': good, 'scope': 1, 'calls': []},
        invalid('unexpected or missing field'))
    for m, value in enumerate([1, 'true', None]):
        add(f'control-table-clipboard-{m}', table(good, [], from_clipboard=value),
            invalid('expected bool: from_clipboard'))
    add('control-table-buffer-type', table('(sym_lib_table)', []), invalid('expected units: buffer'))
    add('control-table-buffer-long', table([0x20] * (MAX_BUFFER + 1), []),
        invalid('expected units: buffer'))
    add('control-table-buffer-unit', table([0x28, 1.5], []), invalid('integer out of range: buffer'))
    for n, value in enumerate([INT_MAX + 1, INT_MIN - 1, 1.0, '1', None]):
        add(f'control-table-scope-{n}', table(good, [], scope=value), invalid('expected int: scope'))
    add('control-table-calls-type', table(good, {}), invalid('expected calls'))
    add('control-table-calls-many', table(good, [{'call': 'path'}] * (MAX_CALLS + 1)),
        invalid('expected calls'))
    add('control-table-call-not-object', table(good, [1]), invalid('expected object'))
    add('control-table-call-missing', table(good, [{}]), invalid('expected string: call'))
    for n, name in enumerate(['Path', 'has_row', 'save', 'format', 'make_row', 'insert_row',
                              'disk_changed', 'is_read_only', 'set_disabled']):
        add(f'control-table-call-unknown-{n}', table(good, [{'call': name}]),
            invalid('unknown call'))
    add('control-table-call-extra', table(good, [{'call': 'rows', 'index': 0}]),
        invalid('unexpected or missing field'))
    add('control-table-path-type', table(good, [{'call': 'set_path', 'text': None}]),
        invalid('expected units: text'))
    add('control-table-path-unit', table(good, [{'call': 'set_path', 'text': [INT_MIN - 1]}]),
        invalid('integer out of range: text'))
    for n, value in enumerate([INT_MAX + 1, 1.0, None]):
        add(f'control-table-type-{n}', table(good, [{'call': 'set_type', 'type': value}]),
            invalid('expected int: type'))
        add(f'control-table-set-scope-{n}', table(good, [{'call': 'set_scope', 'scope': value}]),
            invalid('expected int: scope'))
    for n, value in enumerate([INT_MAX + 1, INT_MIN - 1, 1.0, '7', False]):
        add(f'control-table-version-{n}', table(good, [{'call': 'set_version', 'version': value}]),
            invalid('expected int: version'))
    add('control-table-version-missing', table(good, [{'call': 'set_version'}]),
        invalid('unexpected or missing field'))
    for n, value in enumerate([-1, MAX_INDEX + 1, 1.0, '0', None]):
        add(f'control-table-index-{n}', table(good, [{'call': 'row', 'index': value,
                                                      'row': {'call': 'uri'}}]),
            invalid('expected index'))
    add('control-table-row-missing', table(good, [{'call': 'row', 'index': 0}]),
        invalid('unexpected or missing field'))
    add('control-table-row-call', table(good, [{'call': 'row', 'index': 0,
                                                'row': {'call': 'rows'}}]), invalid('unknown call'))
    add('control-table-row-not-object', table(good, [{'call': 'row', 'index': 0, 'row': 1}]),
        invalid('expected object'))
    add('control-table-late-malformed', table(good, [{'call': 'rows_pop'}, {'call': 'rows_pop'},
                                                     {'call': 'x'}]), invalid('unknown call'))
    return out


def lines(records):
    return ''.join(json.dumps(r) + '\n' for r in records)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    outputs = {CASES: lines(cases()), CONTROLS: lines(controls())}
    for path, text in outputs.items():
        if args.check:
            if path.read_bytes() != text.encode('utf-8'):
                raise SystemExit(f'{path} differs from generate_cases.py output')
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(text.encode('utf-8'))
    print(f'{sum(t.count(chr(10)) for t in outputs.values())} lines',
          'checked' if args.check else 'written')


if __name__ == '__main__':
    main()
