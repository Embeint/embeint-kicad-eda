#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for unit include.settings.application.ui.p001.

Writes port/cases/<unit>.jsonl (requests for the include/settings header bodies, fixtures and
value initialisations) and port/oracle/fixtures/include-settings-p001-controls.jsonl (requests
both programs must refuse, with the refusal). No result is written anywhere.

Every request is generated in a fixed order from fixed lists and random.Random(SEED), then
classified. A request is a control when its C++ evaluation is undefined (CsInternals() with a
null m_csInternals; COLOR_MAP_PARAM::SetDefault or Store through a null m_map; Store through a
null JSON_SETTINGS*), when it exceeds a harness limit (a JSON pointer token of three or more
digits, which the library would grow an array to) or when it is malformed. Every other request
is a public case. The output is byte-identical on every host; --check verifies the committed
files equal it.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.settings.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/include-settings-p001-controls.jsonl'
SEED = 20261201
INT32_MIN, INT32_MAX = -2**31, 2**31 - 1

NULL_MAP = 'undefined: dereference of a null m_map'
NULL_SETTINGS = 'undefined: member call through a null JSON_SETTINGS*'
NULL_INTERNALS = 'undefined: dereference of a null m_csInternals'
LIMIT_TOKEN = 'limit: array index token'


def units(text):
    return [ord(c) for c in text]


TEXTS = [[], units('v'), units('KICAD9_SYMBOL_DIR'), units('/usr/share/kicad/symbols'),
         [0], [-1], [0x10FFFF], [0x110000], [INT32_MAX], [INT32_MIN], units('aé中'),
         [0xD800, 0xDC00], units('x' * 100)]

BITS = ['0000000000000000', '3ff0000000000000', '3fe0000000000000', '8000000000000000',
        '7ff0000000000000', 'fff0000000000000', '7ff8000000000000', '7ff4000000000001',
        '0000000000000001', '3fd5555555555555', 'bff0000000000000', '7fefffffffffffff']


def color(rng=None, index=None, text=None):
    if rng is None:
        pick = BITS[index % len(BITS)]
        return {'r': pick, 'g': BITS[(index + 1) % len(BITS)], 'b': BITS[(index + 2) % len(BITS)],
                'a': BITS[(index + 3) % len(BITS)], 'text': text}
    return {'r': rng.choice(BITS), 'g': rng.choice(BITS), 'b': rng.choice(BITS),
            'a': rng.choice(BITS), 'text': rng.choice([None, None, units('#ff0000'), [0x263A]])}


def call(name, *args):
    return {'call': name, 'args': list(args)}


def settings(rng, **overrides):
    s = {'filename': rng.choice(TEXTS), 'legacy_filename': rng.choice(TEXTS),
         'location': rng.choice([0, 1, 2, 3, 4, 5, -1, 6, INT32_MAX, INT32_MIN]),
         'create_if_missing': rng.random() < 0.5, 'create_if_default': rng.random() < 0.5,
         'write_file': rng.random() < 0.5, 'modified': rng.random() < 0.5,
         'file_synced': rng.random() < 0.5, 'last_save_failed': rng.random() < 0.5,
         'delete_legacy_after_migration': rng.random() < 0.5,
         'write_implicitly': rng.random() < 0.5, 'reset_params_if_missing': rng.random() < 0.5,
         'schema_version': rng.choice([0, 1, 7, -3, INT32_MAX]),
         'is_future_format': rng.random() < 0.5, 'manager': rng.choice([None, 0, 1, 2, 3])}
    s.update(overrides)
    return s


# ---------------------------------------------------------------------------------------------
# Generation: (case id, input, refusal or None).

def env_cases(rng):
    ctors = [('value0', {'kind': 'value', 'args': []})]
    for i, text in enumerate(TEXTS):
        ctors.append((f'value1-{i:02d}', {'kind': 'value', 'args': [text]}))
        ctors.append((f'value2-{i:02d}', {'kind': 'value', 'args': [text, i % 2 == 0]}))
        ctors.append((f'key2-{i:02d}', {'kind': 'key', 'args': [units('K'), text]}))
        ctors.append((f'key3-{i:02d}', {'kind': 'key',
                                         'args': [rng.choice(TEXTS), text, rng.choice(TEXTS)]}))
        ctors.append((f'key3-same-{i:02d}', {'kind': 'key', 'args': [units('K'), text, text]}))
    getters = ['get_defined_externally', 'get_defined_in_settings', 'get_key', 'get_value',
               'get_default', 'get_settings_value', 'get_builtin', 'is_default']
    for name, ctor in ctors:
        yield f'env-{name}-getters', {'op': 'env_var_item', 'ctor': ctor,
                                      'calls': [call(g) for g in getters]}, None
    scripts = []
    for n in range(80):
        script = []
        for _ in range(rng.randint(1, 15)):
            kind = rng.randrange(9)
            if kind == 0:
                script.append(call('set_value', rng.choice(TEXTS)))
            elif kind == 1:
                script.append(call('set_settings_value', rng.choice(TEXTS)))
            elif kind == 2:
                script.append(call('set_defined_externally', *([rng.random() < 0.5]
                                                                if rng.random() < 0.6 else [])))
            elif kind == 3:
                script.append(call('set_defined_in_settings', *([rng.random() < 0.5]
                                                                 if rng.random() < 0.6 else [])))
            elif kind == 4:
                script.append(call('copy'))
            else:
                script.append(call(rng.choice(getters)))
        if rng.random() < 0.3:
            script.append(call('destroy'))
        name, ctor = rng.choice(ctors)
        scripts.append((f'env-script-{n:03d}-{name}', ctor, script))
    for case, ctor, script in scripts:
        yield case, {'op': 'env_var_item', 'ctor': ctor, 'calls': script}, None
    yield 'env-default-args', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                               'calls': [call('set_defined_externally'),
                                         call('set_defined_in_settings'),
                                         call('set_defined_externally', False),
                                         call('set_defined_in_settings', False),
                                         call('set_defined_externally')]}, None
    yield 'env-destroy', {'op': 'env_var_item', 'ctor': {'kind': 'key', 'args': [[1], [2]]},
                          'calls': [call('destroy')]}, None


JSON_CALLS = ['get_filename', 'get_location', 'get_owning_project', 'is_read_only',
              'resets_params_if_missing', 'is_file_synced', 'last_save_failed',
              'is_future_format', 'get_file_ext', 'get_legacy_file_ext']


def json_settings_cases(rng):
    for n in range(40):
        yield (f'json-getters-{n:03d}',
               {'op': 'json_settings', 'settings': settings(rng),
                'calls': [call(c) for c in JSON_CALLS]}, None)
    for n in range(80):
        script = []
        for _ in range(rng.randint(1, 16)):
            kind = rng.randrange(8)
            if kind == 0:
                script.append(call('set_filename', rng.choice(TEXTS)))
            elif kind == 1:
                script.append(call('set_location', rng.choice([0, 3, 5, -7, INT32_MAX])))
            elif kind == 2:
                script.append(call('set_legacy_filename', rng.choice(TEXTS)))
            elif kind == 3:
                script.append(call('set_read_only', rng.random() < 0.5))
            elif kind == 4:
                script.append(call('set_manager', rng.choice([None, 0, 1, 2, 3])))
            else:
                script.append(call(rng.choice(JSON_CALLS)))
        if len(script) < 16 and rng.random() < 0.25:
            script.append(call('destroy'))
        yield (f'json-script-{n:03d}', {'op': 'json_settings', 'settings': settings(rng),
                                        'calls': script}, None)
    yield 'json-destroy', {'op': 'json_settings', 'settings': settings(rng),
                           'calls': [call('get_filename'), call('destroy')]}, None
    for n, (text, location, version) in enumerate(
            [([], 0, 0), (units('kicad_common'), 0, 3), (units('x.json'), 5, -1),
             ([0x1F600], 4, INT32_MAX), (units('colors/user'), 2, 7), ([-5], -1, INT32_MIN)]):
        yield (f'json-construct-{n}', {'op': 'json_settings_construct', 'filename': text,
                                       'location': location, 'schema_version': version}, None)


DOCS = [None, True, 0, -3, 18446744073709551615, '', 'text', [], [1, 2, 3], {},
        {'a': 1}, {'a': {'b': [None, {'c': 'd'}]}}, {'x': [], 'y': {}}, [[[]]],
        {'': 0, '/': 1, '~': 2, 'a/b': 3}, ['-', {'-': 4}], {'k': [0, [1, [2]]]}]

POINTERS = ['', '/', '/a', '/a/b', '/a/b/1', '/a/b/1/c', '/0', '/1', '/2', '/3', '/-', '/-/-',
            '/01', '/00', '/1a', '/+1', '/ 1', '/a', '/x/y/z', '/~0', '/~1', '/a~1b', '/~01',
            '/k/1/1/0', '/k/1/5', '/k/-', '/k/0/x', '//', '/a//b', '/99', '/12/3', '/c/0/-',
            '/9', '/-1', '/0/0/0', '/x/01']


def internals_cases(rng):
    yield 'internals-construct', {'op': 'internals', 'call': 'construct'}, None
    for i, doc in enumerate(DOCS):
        for j in range(3):
            other = rng.choice(DOCS)
            original = rng.choice(DOCS)
            yield (f'internals-clone-{i:02d}-{j}',
                   {'op': 'internals', 'call': 'clone_from', 'json': doc,
                    'original': rng.choice(DOCS),
                    'other': {'json': other, 'original': original}}, None)
        yield (f'internals-clone-self-{i:02d}',
               {'op': 'internals', 'call': 'clone_from', 'json': doc, 'original': doc,
                'other': 'self'}, None)
    for i, doc in enumerate(DOCS):
        for j, pointer in enumerate(POINTERS):
            assign = None if (i + j) % 3 else {'value': rng.choice(DOCS)}
            yield (f'internals-pointer-{i:02d}-{j:02d}',
                   {'op': 'internals', 'call': 'index_pointer', 'json': doc,
                    'original': {'o': i}, 'pointer': pointer, 'assign': assign}, None)
    paths = ['', 'a', 'a.b', 'a.b.c', 'x.0', '.', 'a..b']
    for call_name in ('at', 'index_string', 'get_int', 'get_bool', 'get_string'):
        for k, path in enumerate(paths):
            yield (f'internals-{call_name}-{k}',
                   {'op': 'internals', 'call': call_name, 'json': rng.choice(DOCS),
                    'original': None, 'path': path}, None)
    for call_name, values in (('set_int', [0, -1, INT32_MAX, INT32_MIN]),
                              ('set_bool', [True, False]),
                              ('set_string', ['', 'v', 'é'])):
        for k, value in enumerate(values):
            yield (f'internals-{call_name}-{k}',
                   {'op': 'internals', 'call': call_name, 'json': rng.choice(DOCS),
                    'original': {}, 'path': rng.choice(paths), 'value': value}, None)


PARAM_CALLS = ['get_key', 'get_default']


def param_ctor(rng, read_only=None, map_entries=True, map_null=False):
    entries = None
    if not map_null:
        entries = [[rng.choice([0, 1, 7, -1, 255, INT32_MAX, INT32_MIN]), color(rng)]
                   for _ in range(rng.randint(0, 5) if map_entries else 0)]
    ctor = {'path': rng.choice(['', 'board.copper', 'schematic.wire', 'a.b.c', 'é']),
            'key': rng.choice([0, 1, 7, -1, 255, INT32_MAX, INT32_MIN]),
            'default': color(rng), 'map': entries}
    if read_only is not None:
        ctor['read_only'] = read_only
    return ctor


def param_cases(rng):
    for n in range(60):
        read_only = rng.choice([None, False, True])
        map_null = rng.random() < 0.15
        ctor = param_ctor(rng, read_only=read_only, map_null=map_null)
        script = []
        for _ in range(rng.randint(0, 6)):
            options = ['get_key', 'get_default']
            if not map_null:
                options.append('set_default')
            script.append(call(rng.choice(options)))
        if rng.random() < 0.2:
            script.append(call('destroy'))
        yield (f'param-{n:03d}', {'op': 'color_map_param', 'ctor': ctor,
                                  'settings': settings(rng) if rng.random() < 0.5 else None,
                                  'calls': script}, None)
    for n in range(24):
        read_only = [None, False, True][n % 3]
        map_null = n % 4 == 3
        ctor = param_ctor(rng, read_only=read_only, map_null=map_null)
        load_args = [[], [True], [False]][n % 3]
        yield (f'param-load-{n:03d}',
               {'op': 'color_map_param', 'ctor': ctor,
                'settings': settings(rng, reset_params_if_missing=n % 2 == 0),
                'calls': [call('get_key'), call('load', *load_args), call('get_default')]}, None)
    for n in range(12):
        ctor = param_ctor(rng, read_only=[None, False, True][n % 3])
        yield (f'param-store-{n:03d}',
               {'op': 'color_map_param', 'ctor': ctor, 'settings': settings(rng),
                'calls': [call('store')]}, None)
        ctor = param_ctor(rng, read_only=[None, False, True][n % 3], map_null=n % 4 == 0)
        yield (f'param-matches-{n:03d}',
               {'op': 'color_map_param', 'ctor': ctor,
                'settings': settings(rng, reset_params_if_missing=n % 2 == 0),
                'calls': [call('set_default') if ctor['map'] is not None else call('get_key'),
                          call('matches_file')]}, None)


def app_cases(rng):
    for kind in ('app_base', 'cvpcb', 'kicad'):
        yield (f'app-{kind}-frame', {'op': 'app_settings', 'kind': kind,
                                     'calls': [call('get_legacy_frame_name'),
                                               call('get_legacy_frame_name_virtual')]}, None)
        yield (f'app-{kind}-empty', {'op': 'app_settings', 'kind': kind, 'calls': []}, None)
        yield (f'app-{kind}-destroy', {'op': 'app_settings', 'kind': kind,
                                       'calls': [call('get_legacy_frame_name_virtual'),
                                                 call('destroy')]}, None)


def color_settings_cases(rng):
    for n in range(24):
        script = []
        for _ in range(rng.randint(0, 8)):
            kind = rng.randrange(4)
            if kind == 0:
                script.append(call('set_name', rng.choice(TEXTS)))
            elif kind == 1:
                script.append(call('set_override_sch_item_colors', rng.random() < 0.5))
            else:
                script.append(call(rng.choice(['get_name', 'get_override_sch_item_colors'])))
        if rng.random() < 0.25:
            script.append(call('destroy'))
        yield (f'colors-{n:03d}', {'op': 'color_settings', 'name': rng.choice(TEXTS),
                                   'override': rng.random() < 0.5, 'calls': script}, None)


def common_cases(rng):
    for enabled in (False, True):
        for fmt in (0, 1, 2, -1, INT32_MAX, INT32_MIN):
            for internals in (False, True):
                script = [call('autosave_uses_local_history')]
                if internals:
                    script += [call('cs_internals'), call('cs_internals_const')]
                yield (f'common-{int(enabled)}-{fmt}-{int(internals)}',
                       {'op': 'common_settings', 'enabled': enabled, 'format': fmt,
                        'cs_internals': internals, 'calls': script}, None)
    yield ('common-destroy', {'op': 'common_settings', 'enabled': True, 'format': 0,
                              'cs_internals': True,
                              'calls': [call('autosave_uses_local_history'), call('destroy')]},
           None)
    yield ('common-destroy-null', {'op': 'common_settings', 'enabled': False, 'format': 1,
                                   'cs_internals': False, 'calls': [call('destroy')]}, None)


def nested_cases(rng):
    for parent in (None, 0, 1, 2, 3):
        yield (f'nested-{parent}', {'op': 'nested_settings', 'parent': parent,
                                    'calls': [call('get_parent'), call('get_parent')]}, None)
    yield ('nested-destroy', {'op': 'nested_settings', 'parent': 2,
                              'calls': [call('get_parent'), call('destroy')]}, None)


VALUE_INIT_TYPES = ['CROSS_PROBING_SETTINGS', 'CURSOR_SETTINGS', 'WINDOW_STATE',
                    'WINDOW_SETTINGS', 'FIELDS_TABLE_SETTINGS', 'FIND_REPLACE', 'SEARCH_PANE',
                    'APP_GRAPHICS', 'COLOR_PICKER', 'LIB_TREE', 'PANEL_DESIGN_BLOCK_CHOOSER',
                    'PRINTING', 'APP_SYSTEM', 'PLUGINS', 'APPEARANCE', 'AUTO_BACKUP',
                    'ENVIRONMENT', 'INPUT', 'SPACEMOUSE', 'COMMON_GRAPHICS', 'SESSION',
                    'COMMON_SYSTEM', 'DO_NOT_SHOW_AGAIN', 'EMBED_FILE_DEFAULTS',
                    'RELATIVE_PATH_DEFAULTS', 'PACKAGE_MANAGER', 'GIT_REPOSITORY', 'GIT', 'API',
                    'LIB_OVERRIDE']


def constant_cases(rng):
    yield 'constants', {'op': 'constants'}, None
    for kind in VALUE_INIT_TYPES:
        yield f'value-init-{kind.lower()}', {'op': 'value_init', 'type': kind}, None


# ---------------------------------------------------------------------------------------------
# Controls: undefined, limit and malformed requests with the refusal both programs give.

def control_cases(rng):
    s = settings(rng)
    yield ('ctl-undefined-cs-internals', {'op': 'common_settings', 'enabled': True, 'format': 0,
                                          'cs_internals': False,
                                          'calls': [call('autosave_uses_local_history'),
                                                    call('cs_internals')]}, NULL_INTERNALS)
    yield ('ctl-undefined-cs-internals-const',
           {'op': 'common_settings', 'enabled': False, 'format': 1, 'cs_internals': False,
            'calls': [call('cs_internals_const')]}, NULL_INTERNALS)
    yield ('ctl-undefined-set-default', {'op': 'color_map_param',
                                         'ctor': param_ctor(rng, map_null=True), 'settings': None,
                                         'calls': [call('get_key'), call('set_default')]},
           NULL_MAP)
    yield ('ctl-undefined-store-map', {'op': 'color_map_param',
                                       'ctor': param_ctor(rng, map_null=True), 'settings': s,
                                       'calls': [call('store')]}, NULL_MAP)
    yield ('ctl-undefined-store-settings', {'op': 'color_map_param', 'ctor': param_ctor(rng),
                                            'settings': None, 'calls': [call('store')]},
           NULL_SETTINGS)
    yield ('ctl-undefined-store-both', {'op': 'color_map_param',
                                        'ctor': param_ctor(rng, map_null=True, read_only=True),
                                        'settings': None, 'calls': [call('store')]},
           NULL_SETTINGS)
    for k, pointer in enumerate(['/100', '/a/999', '/0000', '/123/a', '/-/100']):
        yield (f'ctl-limit-pointer-{k}', {'op': 'internals', 'call': 'index_pointer',
                                          'json': None, 'original': None, 'pointer': pointer,
                                          'assign': None}, LIMIT_TOKEN)
    malformed = [
        ('no-op', {'call': 'x'}, 'expected string: op'),
        ('unknown-op', {'op': 'nothing'}, 'unknown operation'),
        ('constants-extra', {'op': 'constants', 'x': 1}, 'unexpected or missing field'),
        ('value-init-unknown', {'op': 'value_init', 'type': 'GRID_SETTINGS'}, 'unknown type'),
        ('value-init-type', {'op': 'value_init', 'type': 3}, 'expected string: type'),
        ('env-kind', {'op': 'env_var_item', 'ctor': {'kind': 'other', 'args': []}, 'calls': []},
         'unknown ctor'),
        ('env-kind-type', {'op': 'env_var_item', 'ctor': {'kind': 1, 'args': []}, 'calls': []},
         'expected string: kind'),
        ('env-args', {'op': 'env_var_item', 'ctor': {'kind': 'key', 'args': [[1]]}, 'calls': []},
         'expected args: ctor'),
        ('env-args-many', {'op': 'env_var_item',
                           'ctor': {'kind': 'value', 'args': [[], True, 1]}, 'calls': []},
         'expected args: ctor'),
        ('env-unit', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': [[2**31]]},
                      'calls': []}, 'expected integer: value'),
        ('env-unit-float', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': [[1.5]]},
                            'calls': []}, 'expected integer: value'),
        ('env-units', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': ['v']},
                       'calls': []}, 'expected units: value'),
        ('env-external', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': [[], 1]},
                          'calls': []}, 'expected bool: external'),
        ('env-call-unknown', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                              'calls': [call('get_value'), call('nothing')]}, 'unknown call'),
        ('env-call-args', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                           'calls': [call('get_value', 1)]}, 'expected args: get_value'),
        ('env-call-setter-args', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                                  'calls': [call('set_value')]}, 'expected args: set_value'),
        ('env-call-bool', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                           'calls': [call('set_defined_externally', 'yes')]},
         'expected bool: arg'),
        ('env-destroy-args', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                              'calls': [call('destroy', 1)]}, 'expected args: destroy'),
        ('calls-destroy-last', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                                'calls': [call('destroy'), call('get_value')]},
         'destroy must be the last call'),
        ('calls-many', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                        'calls': [call('get_value')] * 17}, 'expected 0 to 16 calls'),
        ('calls-shape', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                         'calls': [{'call': 'get_value'}]}, 'unexpected or missing field'),
        ('calls-name', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                        'calls': [{'call': 3, 'args': []}]}, 'expected string: call'),
        ('calls-args-type', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                             'calls': [{'call': 'get_value', 'args': {}}]},
         'expected args: get_value'),
        ('calls-object', {'op': 'env_var_item', 'ctor': {'kind': 'value', 'args': []},
                          'calls': [[]]}, 'expected object'),
        ('json-settings-missing', {'op': 'json_settings',
                                   'settings': {k: v for k, v in s.items() if k != 'manager'},
                                   'calls': []}, 'unexpected or missing field'),
        ('json-settings-location', {'op': 'json_settings', 'settings': dict(s, location=2**31),
                                    'calls': []}, 'expected integer: location'),
        ('json-settings-bool', {'op': 'json_settings', 'settings': dict(s, modified=0),
                                'calls': []}, 'expected bool: modified'),
        ('json-settings-manager', {'op': 'json_settings', 'settings': dict(s, manager=4),
                                   'calls': []}, 'expected integer: manager'),
        ('json-settings-filename', {'op': 'json_settings', 'settings': dict(s, filename=None),
                                    'calls': []}, 'expected units: filename'),
        ('json-set-manager', {'op': 'json_settings', 'settings': s,
                              'calls': [call('set_manager', -1)]}, 'expected integer: arg'),
        ('json-set-location', {'op': 'json_settings', 'settings': s,
                               'calls': [call('set_location', 1.0)]}, 'expected integer: arg'),
        ('json-call-unknown', {'op': 'json_settings', 'settings': s,
                               'calls': [call('load')]}, 'unknown call'),
        ('json-construct-missing', {'op': 'json_settings_construct', 'filename': [],
                                    'location': 0}, 'unexpected or missing field'),
        ('internals-no-call', {'op': 'internals'}, 'expected string: call'),
        ('internals-unknown', {'op': 'internals', 'call': 'flatten'}, 'unknown call'),
        ('internals-construct-extra', {'op': 'internals', 'call': 'construct', 'json': None},
         'unexpected or missing field'),
        ('internals-float', {'op': 'internals', 'call': 'clone_from', 'json': 1.5,
                             'original': None, 'other': 'self'}, 'expected json'),
        ('internals-float-nested', {'op': 'internals', 'call': 'clone_from', 'json': None,
                                    'original': {'a': [0.5]}, 'other': 'self'}, 'expected json'),
        ('internals-deep', {'op': 'internals', 'call': 'clone_from',
                            'json': [[[[[[[[[1]]]]]]]]], 'original': None, 'other': 'self'},
         'expected json'),
        ('internals-many', {'op': 'internals', 'call': 'clone_from', 'json': list(range(64)),
                            'original': None, 'other': 'self'}, 'expected json'),
        ('internals-text', {'op': 'internals', 'call': 'clone_from', 'json': 'x' * 65,
                            'original': None, 'other': 'self'}, 'expected json'),
        ('internals-key', {'op': 'internals', 'call': 'clone_from', 'json': {'k' * 65: 0},
                           'original': None, 'other': 'self'}, 'expected json'),
        ('internals-other', {'op': 'internals', 'call': 'clone_from', 'json': None,
                             'original': None, 'other': 'that'}, 'expected object'),
        ('internals-other-keys', {'op': 'internals', 'call': 'clone_from', 'json': None,
                                  'original': None, 'other': {'json': None}},
         'unexpected or missing field'),
        ('pointer-no-slash', {'op': 'internals', 'call': 'index_pointer', 'json': None,
                              'original': None, 'pointer': 'a', 'assign': None},
         'expected pointer: pointer'),
        ('pointer-escape', {'op': 'internals', 'call': 'index_pointer', 'json': None,
                            'original': None, 'pointer': '/~2', 'assign': None},
         'expected pointer: pointer'),
        ('pointer-escape-end', {'op': 'internals', 'call': 'index_pointer', 'json': None,
                                'original': None, 'pointer': '/a~', 'assign': None},
         'expected pointer: pointer'),
        ('pointer-tokens', {'op': 'internals', 'call': 'index_pointer', 'json': None,
                            'original': None, 'pointer': '/a' * 17, 'assign': None},
         'expected pointer: pointer'),
        ('pointer-type', {'op': 'internals', 'call': 'index_pointer', 'json': None,
                          'original': None, 'pointer': 3, 'assign': None},
         'expected string: pointer'),
        ('pointer-assign', {'op': 'internals', 'call': 'index_pointer', 'json': None,
                            'original': None, 'pointer': '/a', 'assign': {'v': 1}},
         'unexpected or missing field'),
        ('internals-path', {'op': 'internals', 'call': 'at', 'json': None, 'original': None,
                            'path': 1}, 'expected string: path'),
        ('internals-set-value', {'op': 'internals', 'call': 'set_int', 'json': None,
                                 'original': None, 'path': 'a', 'value': True},
         'expected integer: value'),
        ('internals-set-missing', {'op': 'internals', 'call': 'set_bool', 'json': None,
                                   'original': None, 'path': 'a'},
         'unexpected or missing field'),
        ('param-ctor-type', {'op': 'color_map_param', 'ctor': [], 'settings': None,
                             'calls': []}, 'expected object'),
        ('param-ctor-extra', {'op': 'color_map_param',
                              'ctor': dict(param_ctor(rng), extra=1), 'settings': None,
                              'calls': []}, 'unexpected or missing field'),
        ('param-color', {'op': 'color_map_param',
                         'ctor': dict(param_ctor(rng), default=[0, 0, 0, 1]), 'settings': None,
                         'calls': []}, 'expected color: default'),
        ('param-bits', {'op': 'color_map_param',
                        'ctor': dict(param_ctor(rng), default=dict(color(rng), g='3FF0000000000000')),
                        'settings': None, 'calls': []}, 'expected bits: default'),
        ('param-map', {'op': 'color_map_param', 'ctor': dict(param_ctor(rng), map=[[1]]),
                       'settings': None, 'calls': []}, 'expected map'),
        ('param-map-size', {'op': 'color_map_param',
                            'ctor': dict(param_ctor(rng),
                                         map=[[k, color(index=k)] for k in range(17)]),
                            'settings': None, 'calls': []}, 'expected map'),
        ('param-map-key', {'op': 'color_map_param',
                           'ctor': dict(param_ctor(rng), map=[['a', color(index=1)]]),
                           'settings': None, 'calls': []}, 'expected integer: map'),
        ('param-read-only', {'op': 'color_map_param',
                             'ctor': dict(param_ctor(rng), read_only=None), 'settings': None,
                             'calls': []}, 'expected bool: read_only'),
        ('param-load-settings', {'op': 'color_map_param', 'ctor': param_ctor(rng),
                                 'settings': None, 'calls': [call('load')]},
         'expected settings: load'),
        ('param-matches-settings', {'op': 'color_map_param', 'ctor': param_ctor(rng),
                                    'settings': None, 'calls': [call('matches_file')]},
         'expected settings: matches_file'),
        ('param-load-arg', {'op': 'color_map_param', 'ctor': param_ctor(rng), 'settings': s,
                            'calls': [call('load', 1)]}, 'expected bool: arg'),
        ('app-kind', {'op': 'app_settings', 'kind': 'eeschema', 'calls': []}, 'unknown kind'),
        ('app-call', {'op': 'app_settings', 'kind': 'kicad', 'calls': [call('load')]},
         'unknown call'),
        ('colors-name', {'op': 'color_settings', 'name': 'user', 'override': False,
                         'calls': []}, 'expected units: name'),
        ('colors-set-name', {'op': 'color_settings', 'name': [], 'override': False,
                             'calls': [call('set_name')]}, 'expected args: set_name'),
        ('common-format', {'op': 'common_settings', 'enabled': True, 'format': 'zip',
                           'cs_internals': True, 'calls': []}, 'expected integer: format'),
        ('nested-parent', {'op': 'nested_settings', 'parent': 7, 'calls': []},
         'expected integer: parent'),
        ('nested-call', {'op': 'nested_settings', 'parent': None,
                         'calls': [call('set_parent', 1)]}, 'unknown call'),
    ]
    for name, inp, refusal in malformed:
        yield f'ctl-malformed-{name}', inp, refusal


def generate(rng):
    for family in (env_cases, json_settings_cases, internals_cases, param_cases, app_cases,
                   color_settings_cases, common_cases, nested_cases, constant_cases,
                   control_cases):
        yield from family(rng)


def request(case, inp):
    return {'unit': UNIT, 'case': case, 'input': inp}


def build():
    cases, controls = [], []
    for case, inp, refusal in generate(random.Random(SEED)):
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
