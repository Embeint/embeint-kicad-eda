#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the include/api header unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/include-api-controls.jsonl (requests both programs must refuse, with the
refusal: a call through an empty slot, or a malformed input). No result is written anywhere.

What the pinned headers define and the requests reach: PLUGIN_ACTION_SCOPE's enumerators and
every int cast through the enumeration (an enum class with the implicit int underlying type
holds every int), the built-in comparisons of two such values and the std::sort / std::set order
of a list of them (they compare the underlying ints), API_TASK_SCHEDULER::MAX_FINISHED_TASKS, and the defaulted virtual destructors
of API_TASK and SERIALIZABLE through std::shared_ptr and raw base-pointer owners, with
API_TASK::Run dispatched through the base. The only undefined operation is a call through an
empty slot (a null API_TASK*). The fork-only API_OPERATION_LOG is absent from the pinned oracle
and has no request. The generator uses integers only, so the output is identical on every host.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.api.application.pure.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/include-api-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
MAX_STEPS, MAX_SLOTS, MAX_TAG = 64, 64, 999
MAX_VALUES = 64
SEED = 20261201
# The comparison cases came after the first corpus; their own seed keeps the earlier cases'
# random draws, and so every earlier line, unchanged.
ORDER_SEED = 20261202
# Both ends of int, the values either side of zero, each enumerator (0 to 6) and its neighbours.
ORDER_VALUES = [INT_MIN, INT_MIN + 1, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, INT_MAX - 1, INT_MAX]
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined task operation'}


def request(case, value):
    return {'unit': UNIT, 'case': case, 'input': value}


def scope_values(rng):
    values = list(range(-3, 10)) + [INT_MIN, INT_MIN + 1, INT_MAX - 1, INT_MAX]
    values += [sign * 2**bit for bit in range(3, 31) for sign in (1, -1)]
    values += [rng.randint(INT_MIN, INT_MAX) for _ in range(24)]
    unique = []
    for value in values:
        if value not in unique:
            unique.append(value)
    return unique


def random_script(rng, base, length):
    """A defined script: run only on live slots, copy only shared slots."""
    can_run = base == 'API_TASK'
    slots = []  # (raw, live)
    script = []
    for _ in range(length):
        choices = ['make']
        if any(not raw for raw, _ in slots) and len(slots) < MAX_SLOTS:
            choices.append('copy')
        if can_run and any(live for _, live in slots):
            choices += ['run', 'run']
        if slots:
            choices.append('release')
        step = rng.choice(choices)
        if step == 'make':
            owner = rng.choice(['shared', 'raw'])
            script.append({'step': 'make', 'tag': rng.randint(0, MAX_TAG), 'owner': owner})
            slots.append((owner == 'raw', True))
        elif step == 'copy':
            source = rng.choice([i for i, (raw, _) in enumerate(slots) if not raw])
            script.append({'step': 'copy', 'slot': source})
            slots.append((False, slots[source][1]))
        elif step == 'run':
            slot = rng.choice([i for i, (_, live) in enumerate(slots) if live])
            script.append({'step': 'run', 'slot': slot})
        else:
            slot = rng.randrange(len(slots))
            script.append({'step': 'release', 'slot': slot})
            slots[slot] = (slots[slot][0], False)
    return script


def lifetime(base, script):
    return {'op': 'lifetime', 'base': base, 'script': script}


def make(tag, owner):
    return {'step': 'make', 'tag': tag, 'owner': owner}


def step(kind, slot):
    return {'step': kind, 'slot': slot}


def cases():
    rng = random.Random(SEED)
    out = [request('scope-enumerators', {'op': 'plugin_action_scope_enumerators'}),
           request('max-finished-tasks', {'op': 'max_finished_tasks'})]
    for index, value in enumerate(scope_values(rng)):
        out.append(request(f'scope-value-{index}', {'op': 'plugin_action_scope', 'value': value}))
    fixed = {
        'empty': [],
        'shared-one': [make(1, 'shared')],
        'raw-one': [make(2, 'raw')],
        'tag-bounds': [make(0, 'shared'), make(MAX_TAG, 'raw')],
        'shared-copies-last-owner': [make(3, 'shared'), step('copy', 0), step('copy', 1),
                                     step('release', 0), step('release', 2), step('release', 1)],
        'release-twice': [make(4, 'raw'), step('release', 0), step('release', 0),
                          make(5, 'shared'), step('release', 1), step('release', 1)],
        'copy-of-released': [make(6, 'shared'), step('release', 0), step('copy', 0)],
        'end-order': [make(7, 'raw'), make(8, 'shared'), step('copy', 1), make(9, 'raw')],
        'max-slots': [make(i % (MAX_TAG + 1), 'raw' if i % 2 else 'shared')
                      for i in range(MAX_SLOTS)],
    }
    for base in ('API_TASK', 'SERIALIZABLE'):
        for name, script in fixed.items():
            out.append(request(f'{base.lower()}-{name}', lifetime(base, script)))
    task_runs = {
        'run-shared': [make(10, 'shared'), step('run', 0), step('run', 0)],
        'run-raw-then-release': [make(11, 'raw'), step('run', 0), step('release', 0)],
        'run-through-copy': [make(12, 'shared'), step('copy', 0), step('release', 0),
                             step('run', 1)],
        'max-steps': [make(13, 'shared')] + [step('run', 0)] * (MAX_STEPS - 1),
    }
    for name, script in task_runs.items():
        out.append(request(f'api_task-{name}', lifetime('API_TASK', script)))
    for base, count in (('API_TASK', 160), ('SERIALIZABLE', 100)):
        for index in range(count):
            length = MAX_STEPS if index % 16 == 0 else rng.randint(1, MAX_STEPS)
            out.append(request(f'{base.lower()}-random-{index}',
                               lifetime(base, random_script(rng, base, length))))
    out += order_cases()
    return out


def compare(left, right):
    return {'op': 'plugin_action_scope_compare', 'left': left, 'right': right}


def sort(values):
    return {'op': 'plugin_action_scope_sort', 'values': values}


def order_cases():
    """Every ordered pair of ORDER_VALUES, random pairs, and sorted lists."""
    rng = random.Random(ORDER_SEED)
    pairs = [(left, right) for left in ORDER_VALUES for right in ORDER_VALUES]
    pairs += [(rng.randint(INT_MIN, INT_MAX), rng.randint(INT_MIN, INT_MAX)) for _ in range(16)]
    pairs += [(rng.randint(-8, 8), rng.randint(-8, 8)) for _ in range(16)]
    out = [request(f'scope-compare-{index}', compare(left, right))
           for index, (left, right) in enumerate(pairs)]
    lists = {
        'empty': [],
        'one': [-1],
        'boundaries-reversed': ORDER_VALUES[::-1],
        'boundaries-shuffled': rng.sample(ORDER_VALUES, len(ORDER_VALUES)),
        'duplicates': [0, -1, 0, 6, -1, 7, 6, INT_MIN, INT_MAX, INT_MIN],
        'max-values': [rng.choice(ORDER_VALUES) for _ in range(MAX_VALUES)],
    }
    for index in range(8):
        length = rng.randint(1, MAX_VALUES)
        lists[f'random-{index}'] = [rng.choice(ORDER_VALUES) if rng.random() < 0.5
                                    else rng.randint(INT_MIN, INT_MAX) for _ in range(length)]
    out += [request(f'scope-sort-{name}', sort(values)) for name, values in lists.items()]
    return out


def invalid(message):
    return {'kind': 'invalid_input', 'message': message}


def controls():
    out = []

    def add(name, value, error):
        out.append({'request': request(f'control-{name}', value), 'error': error})

    undefined = {
        'run-released-shared': [make(1, 'shared'), step('release', 0), step('run', 0)],
        'run-released-raw': [make(2, 'raw'), step('release', 0), step('run', 0)],
        'run-copy-of-released': [make(3, 'shared'), step('release', 0), step('copy', 0),
                                 step('run', 1)],
        'run-after-valid-run': [make(4, 'shared'), step('run', 0), step('release', 0),
                                step('run', 0)],
    }
    for name, script in undefined.items():
        add(name, lifetime('API_TASK', script), UNDEFINED)
    add('missing-op', {}, invalid('expected string: op'))
    add('op-not-string', {'op': 1}, invalid('expected string: op'))
    add('unknown-op', {'op': 'contains'}, invalid('unknown operation'))
    add('enumerators-extra', {'op': 'plugin_action_scope_enumerators', 'x': 1},
        invalid('unexpected or missing field'))
    add('max-extra', {'op': 'max_finished_tasks', 'value': 1},
        invalid('unexpected or missing field'))
    add('scope-missing-value', {'op': 'plugin_action_scope'},
        invalid('unexpected or missing field'))
    for index, value in enumerate([INT_MAX + 1, INT_MIN - 1, 2**63, 1.5, 100.0, '0', None,
                                   True, [0]]):
        add(f'scope-value-{index}', {'op': 'plugin_action_scope', 'value': value},
            invalid('integer out of range: value'))
    add('lifetime-missing-script', {'op': 'lifetime', 'base': 'API_TASK'},
        invalid('unexpected or missing field'))
    add('lifetime-base-not-string', {'op': 'lifetime', 'base': 0, 'script': []},
        invalid('expected string: base'))
    add('lifetime-unknown-base', {'op': 'lifetime', 'base': 'API_TASK_SCHEDULER', 'script': []},
        invalid('unknown base'))
    add('lifetime-unknown-base-bad-script', {'op': 'lifetime', 'base': 'x', 'script': 7},
        invalid('unknown base'))
    for base in ('API_TASK', 'SERIALIZABLE'):
        b = base.lower()
        add(f'{b}-script-object', lifetime(base, {}), invalid('expected script'))
        add(f'{b}-script-too-long', lifetime(base, [make(0, 'raw')] * (MAX_STEPS + 1)),
            invalid('expected script'))
        add(f'{b}-step-not-object', lifetime(base, [1]), invalid('expected object'))
        add(f'{b}-step-missing', lifetime(base, [{'tag': 1}]), invalid('expected string: step'))
        add(f'{b}-step-unknown', lifetime(base, [{'step': 'delete', 'slot': 0}]),
            invalid('unknown step'))
        add(f'{b}-make-extra', lifetime(base, [{'step': 'make', 'tag': 1, 'owner': 'raw',
                                                'slot': 0}]),
            invalid('unexpected or missing field'))
        add(f'{b}-make-missing-owner', lifetime(base, [{'step': 'make', 'tag': 1}]),
            invalid('unexpected or missing field'))
        for index, tag in enumerate([-1, MAX_TAG + 1, 1.5, '1', None]):
            add(f'{b}-make-tag-{index}', lifetime(base, [{'step': 'make', 'tag': tag,
                                                          'owner': 'raw'}]),
                invalid('integer out of range: tag'))
        add(f'{b}-make-owner-not-string', lifetime(base, [{'step': 'make', 'tag': 1,
                                                           'owner': 1}]),
            invalid('expected string: owner'))
        add(f'{b}-make-owner-unknown', lifetime(base, [{'step': 'make', 'tag': 1,
                                                        'owner': 'unique'}]),
            invalid('unknown owner'))
        add(f'{b}-release-missing-slot', lifetime(base, [make(1, 'raw'), {'step': 'release'}]),
            invalid('unexpected or missing field'))
        for index, slot in enumerate([-1, MAX_SLOTS, 0.0, '0']):
            add(f'{b}-release-slot-{index}', lifetime(base, [make(1, 'raw'),
                                                             step('release', slot)]),
                invalid('integer out of range: slot'))
        add(f'{b}-release-unknown-slot', lifetime(base, [make(1, 'raw'), step('release', 1)]),
            invalid('unknown slot'))
        add(f'{b}-copy-raw', lifetime(base, [make(1, 'raw'), step('copy', 0)]),
            invalid('raw slots cannot be copied'))
        add(f'{b}-copy-unknown-slot', lifetime(base, [step('copy', 0)]), invalid('unknown slot'))
        # A malformed later step is refused before any object is constructed.
        add(f'{b}-late-malformed', lifetime(base, [make(1, 'shared'), make(2, 'raw'),
                                                   {'step': 'make', 'tag': 3}]),
            invalid('unexpected or missing field'))
    add('serializable-run', lifetime('SERIALIZABLE', [make(1, 'raw'), step('run', 0)]),
        invalid('unknown step'))
    add('serializable-run-unknown-slot', lifetime('SERIALIZABLE', [step('run', 5)]),
        invalid('unknown step'))
    add('api_task-run-unknown-slot', lifetime('API_TASK', [step('run', 0)]),
        invalid('unknown slot'))
    # The undefined run is found only after the whole script decodes: a later malformed step
    # wins over an earlier undefined call.
    add('api_task-undefined-then-malformed',
        lifetime('API_TASK', [make(1, 'raw'), step('release', 0), step('run', 0),
                              {'step': 'run'}]),
        invalid('unexpected or missing field'))
    out += order_controls()
    return out


def order_controls():
    out = []

    def add(name, value, error):
        out.append({'request': request(f'control-{name}', value), 'error': error})

    add('compare-missing-right', {'op': 'plugin_action_scope_compare', 'left': 0},
        invalid('unexpected or missing field'))
    add('compare-extra', {'op': 'plugin_action_scope_compare', 'left': 0, 'right': 0, 'x': 0},
        invalid('unexpected or missing field'))
    for index, value in enumerate([INT_MAX + 1, INT_MIN - 1, 2**63, 1.5, 0.0, '0', None, True]):
        add(f'compare-left-{index}', compare(value, 0), invalid('integer out of range: left'))
        add(f'compare-right-{index}', compare(0, value), invalid('integer out of range: right'))
    # The left operand is decoded first.
    add('compare-both-bad', compare(1.5, INT_MAX + 1), invalid('integer out of range: left'))
    add('sort-missing-values', {'op': 'plugin_action_scope_sort'},
        invalid('unexpected or missing field'))
    add('sort-extra', {'op': 'plugin_action_scope_sort', 'values': [], 'x': 0},
        invalid('unexpected or missing field'))
    for index, values in enumerate([{}, 0, '[]', None, [0] * (MAX_VALUES + 1)]):
        add(f'sort-values-{index}', sort(values), invalid('expected values'))
    for index, value in enumerate([INT_MAX + 1, INT_MIN - 1, 1.5, '0', None, [0], {}]):
        add(f'sort-element-{index}', sort([0, -1, value]), invalid('integer out of range: values'))
    return out


def lines(items):
    return ''.join(json.dumps(item) + '\n' for item in items)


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
