#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the library_manager.h header unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/library-manager-controls.jsonl (malformed requests both programs must
refuse, with the refusal). No result is written anywhere.

Every library_manager.h inline body is defined for every decoded input: LOAD_STATUS is a scoped
enumeration (underlying type int, so every int is a value), LIB_STATUS, LIB_SOURCE and LIB_DATA
store, copy and move members, the defaulted LIB_SOURCE::operator== compares them, the
LIBRARY_MANAGER members read a pointer, an atomic counter and lock a recursive mutex on the
calling thread, and the LIBRARY_MANAGER_ADAPTER members return constants or forward to LoadOne.
Requests outside the request language (a missing slot, a ninth slot, a self move assignment,
releasing a lock none holds) are controls. "manager" and "adapter" requests reach the Rust port's
deferred constructors; their "_fixture" twins run the same scripts on the constructor stand-in.
The generator uses integers only, so the output is identical on every host.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.libraries.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/library-manager-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
U64_MAX = 2**64 - 1
MAX_UNITS, MAX_CALLS, MAX_SLOTS = 4096, 64, 8
SEED = 20261201
MANAGER_CTOR = {'upstream': 'LIBRARY_MANAGER::LIBRARY_MANAGER(const PROJECT*)',
                'unit': 'common.libraries.application.ui.p002'}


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
INTS = [0, 1, 2, 3, -1, 4, INT_MIN, INT_MAX]
STAMPS = [0, 1, 2**32, 2**63 - 1, 2**63, U64_MAX]


def source(uri=(), type_=(), options=(), disabled=False):
    return {'uri': list(uri), 'type': list(type_), 'options': list(options), 'disabled': disabled}


def error(rng):
    message = rng.choice(TEXTS)
    return [message] if rng.randrange(2) else [message, rng.choice(TEXTS)]


def status(rng):
    return {'load_status': rng.choice(INTS), 'error': None if rng.randrange(3) == 0 else error(rng)}


def row(rng):
    return {'nickname': rng.choice(TEXTS), 'uri': rng.choice(TEXTS), 'type': rng.choice(TEXTS),
            'options': rng.choice(TEXTS), 'scope': rng.choice(INTS)}


def status_calls(rng, count):
    out = []
    for _ in range(count):
        kind = rng.randrange(5)
        if kind == 0:
            out.append({'call': 'set_load_status', 'value': rng.choice(INTS)})
        elif kind == 1:
            out.append({'call': 'set_error', 'args': error(rng)})
        else:
            out.append({'call': ['reset_error', 'copy', 'move'][kind - 2]})
    return out


def random_source(rng):
    return source(rng.choice(TEXTS), rng.choice(TEXTS), rng.choice(TEXTS), bool(rng.randrange(2)))


def data_calls(rng, count):
    """A script that only names slots it knows exist and never self-assigns."""
    slots, out, plugin = 1, [], 0
    for _ in range(count):
        kind = rng.randrange(14)
        s = rng.randrange(slots)
        if kind == 0 and slots < MAX_SLOTS:
            out.append({'call': 'new'})
            slots += 1
        elif kind == 1 and slots < MAX_SLOTS:
            out.append({'call': 'move_construct', 'slot': s})
            slots += 1
        elif kind == 2 and slots > 1:
            t = rng.randrange(slots - 1)
            out.append({'call': 'move_assign', 'target': t if t < s else t + 1, 'source': s})
        elif kind == 3:
            out.append({'call': 'reset', 'slot': s})
        elif kind == 4:
            plugin += 1
            name = None if rng.randrange(4) == 0 else units(f'plugin{plugin}')
            out.append({'call': 'set_plugin', 'slot': s, 'name': name})
        elif kind == 5:
            out.append({'call': 'set_row', 'slot': s,
                        'row': None if rng.randrange(4) == 0 else rng.randrange(4)})
        elif kind == 6:
            out.append({'call': 'set_owner', 'slot': s,
                        'owner': None if rng.randrange(4) == 0 else rng.randrange(2)})
        elif kind == 7:
            out.append({'call': 'set_status', 'slot': s, 'status': status(rng)})
        elif kind == 8:
            out.append({'call': 'set_uri', 'slot': s, 'text': rng.choice(TEXTS)})
        elif kind == 9:
            out.append({'call': 'set_loaded_from', 'slot': s, 'source': random_source(rng)})
        elif kind == 10:
            out.append({'call': 'set_file_stamp', 'slot': s, 'value': rng.choice(STAMPS)})
        elif kind == 11:
            out.append({'call': 'set_modify_hash', 'slot': s, 'value': rng.choice(INTS)})
        elif kind == 12:
            out.append({'call': 'push_field', 'slot': s, 'text': rng.choice(TEXTS)})
        else:
            out.append({'call': 'clear_fields', 'slot': s})
    return out


def manager_calls(rng, count):
    held, out = 0, []
    for _ in range(count):
        kind = rng.randrange(4)
        if kind == 3 and held:
            out.append({'call': 'unlock'})
            held -= 1
        elif kind == 2:
            out.append({'call': 'lock'})
            held += 1
        else:
            out.append({'call': ['is_project_scoped', 'global_tables_generation'][kind % 2]})
    return out


def adapter_calls(rng, count):
    out = []
    for _ in range(count):
        kind = rng.randrange(3)
        if kind == 0:
            out.append({'call': 'supports_configuration_dialog', 'row': row(rng)})
        elif kind == 1:
            out.append({'call': 'show_configuration_dialog', 'row': row(rng),
                        'scope': rng.choice(INTS)})
        else:
            lib = None if rng.randrange(3) == 0 else {'modify_hash': rng.choice(INTS)}
            reply = None if rng.randrange(3) == 0 else status(rng)
            out.append({'call': 'check_library', 'lib': lib, 'reply': reply})
    return out


def cases():
    rng = random.Random(SEED)
    out = []

    def add(name, data):
        out.append({'unit': UNIT, 'case': name, 'input': data})

    add('load-status', {'op': 'load_status'})

    # LIB_STATUS
    add('status-default', {'op': 'lib_status', 'calls': []})
    add('status-copy-default', {'op': 'lib_status', 'calls': [{'call': 'copy'}, {'call': 'move'}]})
    for n, value in enumerate(INTS):
        add(f'status-load-{n}', {'op': 'lib_status', 'calls': [
            {'call': 'set_load_status', 'value': value}, {'call': 'copy'}]})
    for n, text in enumerate(TEXTS):
        add(f'status-error-{n}', {'op': 'lib_status', 'calls': [
            {'call': 'set_error', 'args': [text]},
            {'call': 'set_error', 'args': [TEXTS[3], text]},
            {'call': 'copy'}, {'call': 'move'}, {'call': 'copy'}, {'call': 'move'}]})
    add('status-reset-moved', {'op': 'lib_status', 'calls': [
        {'call': 'set_error', 'args': [TEXTS[4], TEXTS[5]]}, {'call': 'move'},
        {'call': 'reset_error'}, {'call': 'move'}, {'call': 'set_load_status', 'value': 2},
        {'call': 'move'}]})
    for n in range(24):
        add(f'status-random-{n}', {'op': 'lib_status',
                                   'calls': status_calls(rng, rng.randrange(1, 20))})
    add('status-max-calls', {'op': 'lib_status', 'calls': status_calls(rng, MAX_CALLS)})

    # LIB_SOURCE: equal sources, each member differing, and random pairs.
    base = source(TEXTS[4], TEXTS[3], TEXTS[5], False)
    add('source-default', {'op': 'lib_source', 'a': source(), 'b': source()})
    add('source-equal', {'op': 'lib_source', 'a': base, 'b': base})
    for member in ('uri', 'type', 'options'):
        for n, text in enumerate(TEXTS):
            other = dict(base)
            other[member] = text
            add(f'source-{member}-{n}', {'op': 'lib_source', 'a': base, 'b': other})
    add('source-disabled', {'op': 'lib_source', 'a': base, 'b': {**base, 'disabled': True}})
    add('source-disabled-default', {'op': 'lib_source', 'a': source(disabled=True), 'b': source()})
    add('source-prefix', {'op': 'lib_source', 'a': source([0x41]), 'b': source([0x41, 0])})
    add('source-swapped', {'op': 'lib_source', 'a': source([0x41], [0x42]),
                           'b': source([0x42], [0x41])})
    add('source-long', {'op': 'lib_source', 'a': source([0x61] * MAX_UNITS),
                        'b': source([0x61] * MAX_UNITS)})
    for n in range(24):
        a = random_source(rng)
        add(f'source-random-{n}', {'op': 'lib_source', 'a': a,
                                   'b': a if rng.randrange(3) == 0 else random_source(rng)})

    # LIB_DATA
    add('data-default', {'op': 'lib_data', 'calls': []})
    add('data-every-member', {'op': 'lib_data', 'calls': [
        {'call': 'set_plugin', 'slot': 0, 'name': units('KiCad')},
        {'call': 'set_row', 'slot': 0, 'row': 3},
        {'call': 'set_status', 'slot': 0, 'status': {'load_status': 3,
                                                     'error': [TEXTS[4], TEXTS[6]]}},
        {'call': 'set_owner', 'slot': 0, 'owner': 1},
        {'call': 'set_uri', 'slot': 0, 'text': TEXTS[4]},
        {'call': 'set_loaded_from', 'slot': 0, 'source': base},
        {'call': 'set_file_stamp', 'slot': 0, 'value': U64_MAX},
        {'call': 'set_modify_hash', 'slot': 0, 'value': INT_MIN},
        {'call': 'push_field', 'slot': 0, 'text': TEXTS[3]},
        {'call': 'push_field', 'slot': 0, 'text': TEXTS[6]},
        {'call': 'move_construct', 'slot': 0},
        {'call': 'move_construct', 'slot': 0},
        {'call': 'move_assign', 'target': 0, 'source': 1},
        {'call': 'reset', 'slot': 1},
        {'call': 'reset', 'slot': 0}]})
    add('data-plugin-replace', {'op': 'lib_data', 'calls': [
        {'call': 'set_plugin', 'slot': 0, 'name': units('first')},
        {'call': 'set_plugin', 'slot': 0, 'name': units('second')},
        {'call': 'set_plugin', 'slot': 0, 'name': None},
        {'call': 'set_plugin', 'slot': 0, 'name': None},
        {'call': 'set_plugin', 'slot': 0, 'name': [0, -1, INT_MAX]}]})
    add('data-assign-over-plugin', {'op': 'lib_data', 'calls': [
        {'call': 'new'},
        {'call': 'set_plugin', 'slot': 0, 'name': units('target')},
        {'call': 'set_plugin', 'slot': 1, 'name': units('source')},
        {'call': 'move_assign', 'target': 0, 'source': 1},
        {'call': 'move_assign', 'target': 1, 'source': 0},
        {'call': 'move_assign', 'target': 0, 'source': 1}]})
    add('data-error-engagement', {'op': 'lib_data', 'calls': [
        {'call': 'new'},
        {'call': 'set_status', 'slot': 0, 'status': {'load_status': 1, 'error': [TEXTS[3]]}},
        {'call': 'move_assign', 'target': 1, 'source': 0},
        {'call': 'move_assign', 'target': 0, 'source': 1},
        {'call': 'set_status', 'slot': 1, 'status': {'load_status': 2, 'error': None}},
        {'call': 'move_assign', 'target': 0, 'source': 1}]})
    add('data-eight-slots', {'op': 'lib_data', 'calls': [
        {'call': 'set_plugin', 'slot': 0, 'name': units('p0')}]
        + [{'call': 'new'} for _ in range(MAX_SLOTS - 2)]
        + [{'call': 'move_construct', 'slot': 0}]
        + [{'call': 'set_plugin', 'slot': s, 'name': units(f'q{s}')} for s in range(MAX_SLOTS)]})
    for n, stamp in enumerate(STAMPS):
        add(f'data-stamp-{n}', {'op': 'lib_data', 'calls': [
            {'call': 'set_file_stamp', 'slot': 0, 'value': stamp},
            {'call': 'move_construct', 'slot': 0}]})
    for n, value in enumerate(INTS):
        add(f'data-hash-{n}', {'op': 'lib_data', 'calls': [
            {'call': 'set_modify_hash', 'slot': 0, 'value': value},
            {'call': 'move_construct', 'slot': 0}, {'call': 'reset', 'slot': 1}]})
    for n, text in enumerate(TEXTS):
        add(f'data-text-{n}', {'op': 'lib_data', 'calls': [
            {'call': 'set_uri', 'slot': 0, 'text': text},
            {'call': 'push_field', 'slot': 0, 'text': text},
            {'call': 'set_loaded_from', 'slot': 0, 'source': source(text, text, text, True)},
            {'call': 'move_construct', 'slot': 0},
            {'call': 'clear_fields', 'slot': 1}]})
    add('data-rows-owners', {'op': 'lib_data', 'calls': [
        {'call': 'set_row', 'slot': 0, 'row': r} for r in range(4)]
        + [{'call': 'set_owner', 'slot': 0, 'owner': o} for o in range(2)]
        + [{'call': 'move_construct', 'slot': 0}, {'call': 'set_row', 'slot': 0, 'row': None},
           {'call': 'set_owner', 'slot': 1, 'owner': None}]})
    add('data-owner-null-only', {'op': 'lib_data', 'calls': [
        {'call': 'set_owner', 'slot': 0, 'owner': None}]})
    for n in range(40):
        add(f'data-random-{n}', {'op': 'lib_data', 'calls': data_calls(rng, rng.randrange(1, 30))})
    add('data-max-calls', {'op': 'lib_data', 'calls': data_calls(rng, MAX_CALLS)})

    # LIBRARY_MANAGER, through the production constructor and the stand-in.
    scripts = [
        ('empty', []),
        ('getters', [{'call': 'is_project_scoped'}, {'call': 'global_tables_generation'}]),
        ('lock', [{'call': 'lock'}, {'call': 'unlock'}]),
        ('nested', [{'call': 'lock'}] * 5 + [{'call': 'unlock'}] * 3 + [{'call': 'lock'}]),
        ('held-at-end', [{'call': 'lock'}, {'call': 'lock'}, {'call': 'is_project_scoped'}]),
        ('max-locks', [{'call': 'lock'}] * MAX_CALLS),
    ] + [(f'random-{n}', manager_calls(rng, rng.randrange(1, 24))) for n in range(8)]
    for op in ('manager', 'manager_fixture'):
        for name, script in scripts:
            for project in (False, True):
                add(f'{op}-{name}-{"project" if project else "global"}',
                    {'op': op, 'project': project, 'calls': script})

    # LIBRARY_MANAGER_ADAPTER, through the production constructors and the stand-ins.
    blank = {'nickname': [], 'uri': [], 'type': [], 'options': [], 'scope': 0}
    scripts = [
        ('empty', []),
        ('dialogs', [{'call': 'supports_configuration_dialog', 'row': blank}]
         + [{'call': 'show_configuration_dialog', 'row': blank, 'scope': s} for s in INTS]),
        ('check-null', [{'call': 'check_library', 'lib': None, 'reply': None}]),
        ('check-status', [{'call': 'check_library', 'lib': {'modify_hash': h},
                           'reply': {'load_status': s, 'error': None}}
                          for h, s in zip(INTS, reversed(INTS))]),
        ('check-error', [{'call': 'check_library', 'lib': {'modify_hash': -1},
                          'reply': {'load_status': 3, 'error': [TEXTS[4], TEXTS[6]]}},
                         {'call': 'check_library', 'lib': None,
                          'reply': {'load_status': 3, 'error': [TEXTS[12]]}}]),
    ] + [(f'random-{n}', adapter_calls(rng, rng.randrange(1, 16))) for n in range(10)]
    for op in ('adapter', 'adapter_fixture'):
        for name, script in scripts:
            add(f'{op}-{name}', {'op': op, 'calls': script})
    return out


def controls():
    out = []

    def add(name, data, refusal, rust_unported=None):
        record = {'request': {'unit': UNIT, 'case': name, 'input': data}, 'error': refusal}
        if rust_unported:
            record['rust_unported'] = rust_unported
        out.append(record)

    def invalid(message):
        return {'kind': 'invalid_input', 'message': message}

    add('control-op-missing', {}, invalid('expected string: op'))
    add('control-op-type', {'op': 1}, invalid('expected string: op'))
    add('control-op-unknown', {'op': 'LoadOne'}, invalid('unknown operation'))
    add('control-load-status-extra', {'op': 'load_status', 'x': 1},
        invalid('unexpected or missing field'))

    # LIB_STATUS
    def st(calls, **extra):
        return {'op': 'lib_status', 'calls': calls, **extra}

    add('control-status-extra', st([], x=1), invalid('unexpected or missing field'))
    add('control-status-calls-type', st({}), invalid('expected calls'))
    add('control-status-calls-many', st([{'call': 'copy'}] * (MAX_CALLS + 1)),
        invalid('expected calls'))
    add('control-status-call-not-object', st([{'call': 'x'}, 1]), invalid('expected object'))
    add('control-status-call-missing', st([{}]), invalid('expected string: call'))
    add('control-status-call-unknown', st([{'call': 'set_status'}]), invalid('unknown call'))
    add('control-status-call-extra', st([{'call': 'copy', 'value': 1}]),
        invalid('unexpected or missing field'))
    for n, value in enumerate([INT_MAX + 1, INT_MIN - 1, 1.0, '1', None, True]):
        add(f'control-status-value-{n}', st([{'call': 'set_load_status', 'value': value}]),
            invalid('expected int: value'))
    for n, args in enumerate([[], [[], [], []], None, 'x', {}]):
        add(f'control-status-error-args-{n}', st([{'call': 'set_error', 'args': args}]),
            invalid('expected 1 or 2 error arguments'))
    add('control-status-error-message', st([{'call': 'set_error', 'args': ['x']}]),
        invalid('expected units: message'))
    add('control-status-error-details', st([{'call': 'set_error', 'args': [[], [1.5]]}]),
        invalid('integer out of range: details'))
    add('control-status-error-long', st([{'call': 'set_error', 'args': [[0] * (MAX_UNITS + 1)]}]),
        invalid('expected units: message'))
    add('control-status-late-malformed', st([{'call': 'copy'}, {'call': 'x'}]),
        invalid('unknown call'))

    # LIB_SOURCE
    good = source()
    add('control-source-missing', {'op': 'lib_source', 'a': good}, invalid('unexpected or missing field'))
    add('control-source-a-type', {'op': 'lib_source', 'a': [], 'b': good}, invalid('expected object'))
    add('control-source-b-field', {'op': 'lib_source', 'a': good,
                                   'b': {**good, 'extra': 1}}, invalid('unexpected or missing field'))
    for member in ('uri', 'type', 'options'):
        add(f'control-source-{member}', {'op': 'lib_source', 'a': {**good, member: None},
                                         'b': good}, invalid(f'expected units: {member}'))
    add('control-source-disabled', {'op': 'lib_source', 'a': {**good, 'disabled': 0}, 'b': good},
        invalid('expected bool: disabled'))
    add('control-source-order', {'op': 'lib_source', 'a': {**good, 'disabled': 0},
                                 'b': {**good, 'uri': None}}, invalid('expected bool: disabled'))

    # LIB_DATA
    def data(calls):
        return {'op': 'lib_data', 'calls': calls}

    add('control-data-calls-many', data([{'call': 'new'}] * (MAX_CALLS + 1)),
        invalid('expected calls'))
    add('control-data-call-unknown', data([{'call': 'set_global_owner', 'slot': 0}]),
        invalid('unknown call'))
    add('control-data-new-extra', data([{'call': 'new', 'slot': 0}]),
        invalid('unexpected or missing field'))
    for n, value in enumerate([-1, MAX_SLOTS, 1.0, None, '0']):
        add(f'control-data-slot-{n}', data([{'call': 'reset', 'slot': value}]),
            invalid('expected slot'))
    add('control-data-slot-absent', data([{'call': 'reset', 'slot': 1}]), invalid('invalid slot'))
    add('control-data-slot-late', data([{'call': 'new'}, {'call': 'reset', 'slot': 2}]),
        invalid('invalid slot'))
    add('control-data-move-source-absent', data([{'call': 'move_construct', 'slot': 3}]),
        invalid('invalid slot'))
    add('control-data-ninth-new', data([{'call': 'new'}] * MAX_SLOTS), invalid('too many slots'))
    add('control-data-ninth-move', data([{'call': 'new'}] * (MAX_SLOTS - 1)
                                        + [{'call': 'move_construct', 'slot': 0}]),
        invalid('too many slots'))
    add('control-data-ninth-move-last', data([{'call': 'new'}] * (MAX_SLOTS - 1)
                                             + [{'call': 'move_construct', 'slot': 7}]),
        invalid('too many slots'))
    add('control-data-self-assign', data([{'call': 'move_assign', 'target': 0, 'source': 0}]),
        invalid('self move assignment is outside the request language'))
    add('control-data-assign-target-absent', data([{'call': 'move_assign', 'target': 1,
                                                    'source': 0}]), invalid('invalid slot'))
    add('control-data-assign-source-absent', data([{'call': 'move_assign', 'target': 0,
                                                    'source': 1}]), invalid('invalid slot'))
    add('control-data-assign-missing', data([{'call': 'move_assign', 'target': 0}]),
        invalid('unexpected or missing field'))
    for n, value in enumerate([-1, 4, 1.0, '0']):
        add(f'control-data-row-{n}', data([{'call': 'set_row', 'slot': 0, 'row': value}]),
            invalid('expected row'))
    for n, value in enumerate([-1, 2, True]):
        add(f'control-data-owner-{n}', data([{'call': 'set_owner', 'slot': 0, 'owner': value}]),
            invalid('expected owner'))
    add('control-data-plugin-name', data([{'call': 'set_plugin', 'slot': 0, 'name': 'x'}]),
        invalid('expected units: name'))
    add('control-data-status-shape', data([{'call': 'set_status', 'slot': 0,
                                            'status': {'load_status': 1}}]),
        invalid('unexpected or missing field'))
    add('control-data-status-error', data([{'call': 'set_status', 'slot': 0,
                                            'status': {'load_status': 1, 'error': []}}]),
        invalid('expected 1 or 2 error arguments'))
    for n, value in enumerate([-1, U64_MAX + 1, 1.0, '0', None]):
        add(f'control-data-stamp-{n}', data([{'call': 'set_file_stamp', 'slot': 0,
                                              'value': value}]), invalid('expected uint64: value'))
    add('control-data-hash', data([{'call': 'set_modify_hash', 'slot': 0, 'value': INT_MAX + 1}]),
        invalid('expected int: value'))
    add('control-data-field-text', data([{'call': 'push_field', 'slot': 0, 'text': [INT_MIN - 1]}]),
        invalid('integer out of range: text'))
    add('control-data-loaded-from', data([{'call': 'set_loaded_from', 'slot': 0, 'source': {}}]),
        invalid('unexpected or missing field'))
    add('control-data-runtime-after-calls', data([
        {'call': 'set_plugin', 'slot': 0, 'name': units('kept')},
        {'call': 'move_assign', 'target': 0, 'source': 0}]),
        invalid('self move assignment is outside the request language'))

    # LIBRARY_MANAGER: decoding precedes the constructor, so both programs refuse malformed
    # requests alike; a refusal at a call follows the Rust production constructor's deferral.
    for op in ('manager', 'manager_fixture'):
        def mgr(calls, **extra):
            return {'op': op, 'project': False, 'calls': calls, **extra}

        add(f'control-{op}-missing', {'op': op, 'calls': []}, invalid('unexpected or missing field'))
        add(f'control-{op}-project', {'op': op, 'project': 1, 'calls': []},
            invalid('expected bool: project'))
        add(f'control-{op}-calls', mgr(None), invalid('expected calls'))
        add(f'control-{op}-call-unknown', mgr([{'call': 'LockGlobalTables'}]),
            invalid('unknown call'))
        add(f'control-{op}-call-extra', mgr([{'call': 'lock', 'depth': 2}]),
            invalid('unexpected or missing field'))
        add(f'control-{op}-call-type', mgr([{'call': None}]), invalid('expected string: call'))
        unported = MANAGER_CTOR if op == 'manager' else None
        add(f'control-{op}-unlock-none', mgr([{'call': 'unlock'}]), invalid('no lock is held'),
            unported)
        add(f'control-{op}-unlock-extra', mgr([{'call': 'lock'}, {'call': 'unlock'},
                                               {'call': 'unlock'}]),
            invalid('no lock is held'), unported)

    # LIBRARY_MANAGER_ADAPTER
    blank = {'nickname': [], 'uri': [], 'type': [], 'options': [], 'scope': 0}
    for op in ('adapter', 'adapter_fixture'):
        def ad(calls, **extra):
            return {'op': op, 'calls': calls, **extra}

        add(f'control-{op}-extra', ad([], project=False), invalid('unexpected or missing field'))
        add(f'control-{op}-call-unknown', ad([{'call': 'LoadOne'}]), invalid('unknown call'))
        add(f'control-{op}-row-missing', ad([{'call': 'supports_configuration_dialog'}]),
            invalid('unexpected or missing field'))
        add(f'control-{op}-row-field', ad([{'call': 'supports_configuration_dialog',
                                            'row': {**blank, 'scope': None}}]),
            invalid('expected int: scope'))
        add(f'control-{op}-row-units', ad([{'call': 'supports_configuration_dialog',
                                            'row': {**blank, 'nickname': [1.5]}}]),
            invalid('integer out of range: nickname'))
        add(f'control-{op}-show-scope', ad([{'call': 'show_configuration_dialog', 'row': blank,
                                             'scope': '1'}]), invalid('expected int: scope'))
        add(f'control-{op}-show-parent', ad([{'call': 'show_configuration_dialog', 'row': blank,
                                              'scope': 1, 'parent': None}]),
            invalid('unexpected or missing field'))
        add(f'control-{op}-check-lib', ad([{'call': 'check_library', 'lib': {}, 'reply': None}]),
            invalid('unexpected or missing field'))
        add(f'control-{op}-check-hash', ad([{'call': 'check_library',
                                             'lib': {'modify_hash': 1.0}, 'reply': None}]),
            invalid('expected int: modify_hash'))
        add(f'control-{op}-check-reply', ad([{'call': 'check_library', 'lib': None,
                                              'reply': {'load_status': 'x', 'error': None}}]),
            invalid('expected int: load_status'))
        add(f'control-{op}-check-missing', ad([{'call': 'check_library', 'lib': None}]),
            invalid('unexpected or missing field'))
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
