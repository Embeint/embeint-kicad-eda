#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the io_base.h header unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/include-io-controls.jsonl (requests both programs must refuse, with the
refusal: a call through a null IO_BASE*, or a malformed input). No result is written anywhere.

Every io_base.h inline body is defined for every decoded input: the IO_FILE_DESC
constructors copy their arguments, operator bool tests the description, and the IO_BASE
members store, return or ignore their arguments. The only undefined operation is a member call
through a null IO_BASE*. The generator uses integers only, so the output is identical on every
host.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.io.generated.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/include-io-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
MAX_UNITS, MAX_STRINGS, MAX_BYTES, MAX_CALLS, HANDLES = 4096, 64, 256, 64, 4
SEED = 20261129
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined io operation'}

PLAIN_CALLS = ['get_name', 'is_pcb_io', 'get_library_file_desc', 'cancel_load', 'resume_load',
               'uses_other_libraries', 'leak_cache_at_exit', 'stop_background_refresh',
               'supports_configuration_dialog']

TEXTS = [
    [],
    [0],
    [0x41],
    [ord(c) for c in 'KiCad'],
    [ord(c) for c in 'Eagle XML schematic file'],
    [0x41, 0, 0x42],
    [-1],
    [INT_MIN],
    [INT_MAX],
    [0xD800, 0xDFFF],
    [0x10FFFF, 0x110000],
    [0xE9, 0x4E2D, 0x1F600],
    [0x20] * 7,
]

EXTENSIONS = [
    [],
    [''],
    ['kicad_sch'.encode().hex()],
    ['sch'.encode().hex(), 'SCH'.encode().hex()],
    ['kicad_mod'.encode().hex(), 'pretty'.encode().hex(), 'lib'.encode().hex()],
    ['00', 'ff', '00ff7f80'],
    ['ab' * MAX_BYTES],
]


def text_cases(rng):
    texts = list(TEXTS)
    texts.append([rng.randint(INT_MIN, INT_MAX) for _ in range(MAX_UNITS)])
    texts.append([rng.randint(0, 0x10FFFF) for _ in range(37)])
    return texts


def extension_cases(rng):
    exts = list(EXTENSIONS)
    exts.append([bytes(rng.randrange(256) for _ in range(rng.randint(0, 12))).hex()
                 for _ in range(MAX_STRINGS)])
    return exts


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


def random_strings(rng):
    return [bytes(rng.randrange(256) for _ in range(rng.randint(0, 6))).hex()
            for _ in range(rng.randint(0, 4))]


def random_args(rng):
    count = rng.randint(2, 6)
    args = [random_text(rng), random_strings(rng)]
    if count > 2:
        args.append(random_strings(rng))
    args += [rng.randrange(2) == 1 for _ in range(count - 3)] if count > 3 else []
    return args


def random_call(rng):
    kind = rng.randrange(len(PLAIN_CALLS) + 3)
    if kind < len(PLAIN_CALLS):
        return {'call': PLAIN_CALLS[kind]}
    handle = None if rng.randrange(4) == 0 else rng.randrange(HANDLES)
    if kind == len(PLAIN_CALLS):
        return {'call': 'set_reporter', 'reporter': handle}
    if kind == len(PLAIN_CALLS) + 1:
        return {'call': 'set_progress_reporter', 'reporter': handle}
    return {'call': 'create_configuration_dialog', 'parent': handle,
            'library_path': random_text(rng)}


def cases():
    rng = random.Random(SEED)
    out = []

    def add(case, value):
        out.append({'unit': UNIT, 'case': case, 'input': value})

    texts = text_cases(rng)
    exts = extension_cases(rng)
    # Every argument count with every flag combination it can express.
    for count in range(2, 7):
        flag_count = max(0, count - 3)
        for mask in range(1 << flag_count):
            flags = [bool(mask >> i & 1) for i in range(flag_count)]
            for t, text in enumerate(texts):
                ext = exts[(t + mask) % len(exts)]
                args = [text, ext]
                if count > 2:
                    args.append(exts[(t + mask + 3) % len(exts)])
                add(f'file-desc-{count}-flags{mask}-text{t}', {'op': 'file_desc',
                                                              'args': args + flags})
    # Every extension list in both positions.
    for e, ext in enumerate(exts):
        add(f'file-desc-ext{e}', {'op': 'file_desc', 'args': [[0x41], ext]})
        add(f'file-desc-dir{e}', {'op': 'file_desc', 'args': [[], [], ext, False]})
    add('file-desc-default', {'op': 'file_desc_default'})
    for i in range(200):
        add(f'file-desc-random-{i}', {'op': 'file_desc', 'args': random_args(rng)})

    # Plugins: each call alone on every descriptor shape, then scripted sequences.
    shapes = [[[], []], [[0x41], ['6131']], [[0x42], [], ['62'], False],
              [[0], [''], [], True, False], [TEXTS[4], EXTENSIONS[4], ['78'], False, True, False]]
    singles = [{'call': c} for c in PLAIN_CALLS]
    singles += [{'call': name, 'reporter': h} for name in ('set_reporter', 'set_progress_reporter')
                for h in [None] + list(range(HANDLES))]
    singles += [{'call': 'create_configuration_dialog', 'parent': h, 'library_path': p}
                for h in (None, 0, 3) for p in ([], [0x2F, 0x6C, 0x69, 0x62], [INT_MIN])]
    for s, shape in enumerate(shapes):
        for c, call in enumerate(singles):
            name = texts[(s + c) % len(texts)] if c % 5 else []
            add(f'plugin-shape{s}-call{c}', {'op': 'plugin', 'name': name, 'library_desc': shape,
                                             'calls': [call]})
        add(f'plugin-shape{s}-none', {'op': 'plugin', 'name': TEXTS[3], 'library_desc': shape,
                                      'calls': []})
    # Reporter pointers replaced, cleared and kept independently.
    add('plugin-reporters', {'op': 'plugin', 'name': TEXTS[3], 'library_desc': shapes[1], 'calls': [
        {'call': 'set_reporter', 'reporter': 1}, {'call': 'set_progress_reporter', 'reporter': 2},
        {'call': 'set_reporter', 'reporter': 3}, {'call': 'set_reporter', 'reporter': 3},
        {'call': 'set_progress_reporter', 'reporter': None}, {'call': 'get_name'},
        {'call': 'set_reporter', 'reporter': None}, {'call': 'set_progress_reporter', 'reporter': 0},
        {'call': 'cancel_load'}, {'call': 'resume_load'}, {'call': 'leak_cache_at_exit'},
        {'call': 'stop_background_refresh'}, {'call': 'get_library_file_desc'}]})
    add('plugin-max-name', {'op': 'plugin', 'name': texts[len(TEXTS)], 'library_desc': shapes[0],
                            'calls': [{'call': 'get_name'}]})
    add('plugin-max-calls', {'op': 'plugin', 'name': [0x5A], 'library_desc': shapes[2],
                             'calls': [random_call(rng) for _ in range(MAX_CALLS)]})
    for i in range(150):
        add(f'plugin-random-{i}', {'op': 'plugin', 'name': random_text(rng),
                                   'library_desc': random_args(rng),
                                   'calls': [random_call(rng) for _ in range(rng.randint(0, 12))]})
    return out


def invalid(message):
    return {'kind': 'invalid_input', 'message': message}


def controls():
    out = []

    def add(case, value, error):
        out.append({'request': {'unit': UNIT, 'case': case, 'input': value}, 'error': error})

    every_call = [{'call': c} for c in PLAIN_CALLS] + [
        {'call': 'set_reporter', 'reporter': None}, {'call': 'set_reporter', 'reporter': 1},
        {'call': 'set_progress_reporter', 'reporter': 2},
        {'call': 'create_configuration_dialog', 'parent': None, 'library_path': []}]
    for c, call in enumerate(every_call):
        add(f'control-null-plugin-{c}', {'op': 'null_plugin', 'call': call}, UNDEFINED)
    add('control-null-plugin-bad-call', {'op': 'null_plugin', 'call': {'call': 'report'}},
        invalid('unknown call'))

    good = [[0x41], ['6131']]
    def desc(args):
        return {'op': 'file_desc', 'args': args}
    for n, args in enumerate([[], [[]], good + [[], True, True, True, True], 'x', None]):
        add(f'control-args-count-{n}', desc(args), invalid('expected 2 to 6 constructor arguments'))
    add('control-description-not-array', desc([0x41, []]), invalid('expected units: description'))
    add('control-description-too-long', desc([[0x41] * (MAX_UNITS + 1), []]),
        invalid('expected units: description'))
    for n, unit in enumerate([INT_MAX + 1, INT_MIN - 1, 2**64, 1.5, 'A', True, None]):
        add(f'control-description-unit-{n}', desc([[0x41, unit], []]),
            invalid('integer out of range: description'))
    add('control-extensions-not-array', desc([[], 'ab']), invalid('expected strings: file_extensions'))
    add('control-extensions-too-many', desc([[], ['61'] * (MAX_STRINGS + 1)]),
        invalid('expected strings: file_extensions'))
    for n, item in enumerate(['6', 'AB', '0g', 'ab' * (MAX_BYTES + 1), 97, None, ['61']]):
        add(f'control-extension-hex-{n}', desc([[], [item]]), invalid('invalid hex: file_extensions'))
        add(f'control-dir-hex-{n}', desc([[], [], [item]]), invalid('invalid hex: extensions_in_dir'))
    add('control-dir-not-array', desc([[], [], {}]), invalid('expected strings: extensions_in_dir'))
    for n, (index, name) in enumerate([(3, 'is_file'), (4, 'can_read'), (5, 'can_write')]):
        for m, value in enumerate([1, 'true', None]):
            args = [[], [], [], True, True, True][:index + 1]
            args[index] = value
            add(f'control-flag-{n}-{m}', desc(args), invalid(f'expected bool: {name}'))
    add('control-file-desc-extra', {'op': 'file_desc', 'args': good, 'x': 1},
        invalid('unexpected or missing field'))
    add('control-file-desc-missing', {'op': 'file_desc'}, invalid('unexpected or missing field'))
    add('control-default-extra', {'op': 'file_desc_default', 'args': good},
        invalid('unexpected or missing field'))
    add('control-op-missing', {}, invalid('expected string: op'))
    add('control-op-type', {'op': 3}, invalid('expected string: op'))
    add('control-op-unknown', {'op': 'can_read_library'}, invalid('unknown operation'))

    def plugin(calls, **extra):
        return {'op': 'plugin', 'name': [0x41], 'library_desc': good, 'calls': calls, **extra}
    add('control-plugin-extra', plugin([], x=1), invalid('unexpected or missing field'))
    add('control-plugin-name', {'op': 'plugin', 'name': [1.0], 'library_desc': good, 'calls': []},
        invalid('integer out of range: name'))
    add('control-plugin-desc', {'op': 'plugin', 'name': [], 'library_desc': [[]], 'calls': []},
        invalid('expected 2 to 6 constructor arguments'))
    add('control-plugin-calls-type', plugin({}), invalid('expected calls'))
    add('control-plugin-calls-many', plugin([{'call': 'get_name'}] * (MAX_CALLS + 1)),
        invalid('expected calls'))
    add('control-call-not-object', plugin([['get_name']]), invalid('expected object'))
    add('control-call-missing', plugin([{}]), invalid('expected string: call'))
    add('control-call-type', plugin([{'call': 1}]), invalid('expected string: call'))
    add('control-call-unknown', plugin([{'call': 'GetName'}]), invalid('unknown call'))
    add('control-call-deferred', plugin([{'call': 'report'}]), invalid('unknown call'))
    add('control-call-extra', plugin([{'call': 'get_name', 'x': 0}]),
        invalid('unexpected or missing field'))
    add('control-call-reporter-missing', plugin([{'call': 'set_reporter'}]),
        invalid('unexpected or missing field'))
    for n, value in enumerate([HANDLES, -1, 1.0, '0', False, 2**63]):
        add(f'control-reporter-{n}', plugin([{'call': 'set_reporter', 'reporter': value}]),
            invalid('expected handle: reporter'))
        add(f'control-progress-{n}', plugin([{'call': 'set_progress_reporter', 'reporter': value}]),
            invalid('expected handle: reporter'))
        add(f'control-parent-{n}', plugin([{'call': 'create_configuration_dialog', 'parent': value,
                                            'library_path': []}]), invalid('expected handle: parent'))
    add('control-library-path', plugin([{'call': 'create_configuration_dialog', 'parent': None,
                                         'library_path': [INT_MAX + 1]}]),
        invalid('integer out of range: library_path'))
    # A malformed later call refuses the whole request before any call runs.
    add('control-late-malformed', plugin([{'call': 'set_reporter', 'reporter': 0}, {'call': 'x'}]),
        invalid('unknown call'))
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
