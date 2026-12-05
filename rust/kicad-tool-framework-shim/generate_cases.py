#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed, integer-only public fixtures and separately counted dependency probes."""
import argparse
import copy
import itertools
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.tool.application.ui.p005'
CASES = ROOT / 'port/cases' / (UNIT + '.jsonl')
PROBES = Path(__file__).with_name('diagnostics.jsonl')
CONTROLS = ROOT / 'port/oracle/fixtures/tool-framework-controls.jsonl'


def request(name, value):
    return dict(unit=UNIT, case=name, input=value)


def state():
    return dict(order=[3, 2, 3, 0], registered=[0, 2, 3],
                id_index=[[-1, 6], [7, 8]], types=[[3, 3], [2, 2]], active=[],
                environment=[1, 2, 3, 4, 5, 6],
                cursor=['8000000000000000', '7ff8000000000042'], menu_active=False, warp=True)


def call(name='run_action', parameter='empty', **kw):
    return dict(call=name, parameter=parameter, value=31, commit=9, answer=True,
                fail=False, copy_fail=False, move_fail=False, alloc_fail=False) | kw


def pusher(**kw):
    return dict(op='pusher_probe', event=dict(command='fixture.tool', commit=7, parameter=-13),
                null_holder=False, copy_fail=False, push_fail=False, pop_fail=False,
                body_fail=False, nested=False) | kw


def generate():
    public, probes, controls = [], [], []
    add = lambda name, value: public.append(request(name, value))
    probe = lambda name, value: probes.append(request(name, value))
    steps = [dict(op=x) for x in ['environment', 'current_id', 'current_state', 'tools',
                                 'mutate_copy', 'menu', 'veto', 'veto', 'clear_model', 'environment']]
    steps += [dict(op='registered', pointer=x) for x in [0, 1, 2, 3, 64]]
    steps += [dict(op='get_tool', key=x) for x in [1, 2]]
    seed = 0x51f1ab37

    def rand(n):
        nonlocal seed
        seed = (1664525 * seed + 1013904223) & 0xffffffff
        return seed % n

    for n in range(192):
        s = state()
        if n:
            s['order'] = [rand(65) for _ in range(rand(24))]
            s['registered'] = sorted(set(rand(65) for _ in range(rand(24))))
            ids = sorted(set([rand(31) - 15 for _ in range(rand(12))]))
            s['id_index'] = [[i, rand(65)] for i in ids]
            s['active'] = [rand(31) - 15 for _ in range(rand(8))]
            s['environment'] = [rand(65) for _ in range(6)]
            s['types'] = [[1, [0, 1, 3, 63][rand(4)]], [2, [0, 2, 4, 64][rand(4)]], [3, 1]]
            s['menu_active'], s['warp'] = bool(rand(2)), bool(rand(2))
            words = ['0000000000000000', '8000000000000000', '0000000000000001',
                     '0010000000000000', '7fefffffffffffff', '7ff0000000000000',
                     'fff0000000000000', '7ff0000000000001', 'fff8000000000042']
            s['cursor'] = [words[rand(len(words))] for _ in range(2)]
        add(f'manager-state-{n:03}', dict(op='manager_fixture', state=s, steps=steps))
    for active in [[], [-1], [7], [7, -1]]:
        s = state() | dict(active=active)
        add(f'current-tool-deferral-{len(public)}', dict(op='manager_fixture', state=s,
                                                     steps=[dict(op='current_tool')]))
    for immediate, warp, stack, drag, hover in itertools.product(
            [False, True], [False, True], [[], ['x'], ['x', 'x', 'y', 'z']],
            [-2147483648, -2, -1, 0, 1, 2, 3, 2147483647], [False, True]):
        add(f'holder-{len(public):04}', dict(op='holder_fixture', manager=rand(65), dispatcher=rand(65),
            hover=hover, stack=stack, immediate=immediate, drag=drag, warp=warp,
            steps=[dict(op='get'), dict(op='defaults'), dict(op='get'),
                   dict(op='selection', hover=not hover), dict(op='get')]))
    for owners in [[], [0], [1], [1, 1, 0, 2, 8, 2]]:
        script = [dict(op='get')]
        if owners:
            script += [dict(op='copy_first'), dict(op='get'), dict(op='reverse'), dict(op='get')]
        script += [dict(op='clear'), dict(op='get')]
        add(f'submenus-{len(public)}', dict(op='submenus_fixture', owners=owners, steps=script))
    for cls in ['TOOL_MANAGER', 'TOOLS_HOLDER', 'TOOL_MENU', 'ZOOM_MENU', 'TOOL_EVENT']:
        add('construct-' + cls, dict(op='construct', **{'class': cls}))
    for name in ['run_name', 'post_name', 'run_action', 'post_action', 'sync', 'api']:
        add('forward-empty-' + name, dict(op='actions', calls=[call(name)]))
        if name != 'api':
            add('forward-int-' + name, dict(op='actions', calls=[call(name, 'int')]))
    add('pusher-push-deferral', pusher(op='pusher_fixture'))
    for parent in [0, 1, 64]:
        add('zoom-constructor-deferral-' + str(parent), dict(op='zoom_fixture', parent=parent, allocation_fail=False))
    for name, parameter, answer, fail in itertools.product(
            ['run_name', 'post_name', 'run_action', 'post_action', 'sync', 'api'],
            ['empty', 'int', 'probe', 'reference', 'commit'], [False, True], [False, True]):
        if (name == 'api' and parameter != 'empty') or (parameter == 'reference' and name == 'run_name') or (parameter == 'commit' and name in ['run_action', 'post_action']):
            continue
        value = call(name, parameter, answer=answer, fail=fail)
        probe('action-' + str(len(probes)), dict(op='actions_probe', calls=[value, call('post_action')]))
    for name, parameter, failure in itertools.product(
            ['run_action', 'post_action', 'post_name', 'sync'], ['probe', 'reference'],
            ['copy_fail', 'move_fail', 'alloc_fail']):
        probe('lifecycle-' + str(len(probes)), dict(op='actions_probe', calls=[call(name, parameter, **{failure: True}), call('sync')]))
    # The genuine noexcept destructor is executed in a C++ child when PopTool throws.
    for values in itertools.product([False, True], repeat=6):
        probe('pusher-' + str(len(probes)), pusher(**dict(zip(
            ['null_holder', 'copy_fail', 'push_fail', 'pop_fail', 'body_fail', 'nested'], values))))
    for parent, failure in itertools.product([0, 1, 64], [False, True]):
        probe('zoom-' + str(len(probes)), dict(op='zoom_probe', parent=parent, allocation_fail=failure))

    # Append defined fallback probes without renaming/replacing any original program.
    for answer, fail in itertools.product([False, True], repeat=2):
        probe('fallback-name-reference-' + str(len(probes)), dict(op='actions_probe',
            calls=[call('run_name', 'reference', answer=answer, fail=fail), call('post_action')]))
    # Preserve the former false refusal request unchanged as an ordinary probe.
    probes.append(request('control-name-reference', dict(op='actions_probe', calls=[call('run_name', 'reference')])))
    for failure in ['copy_fail', 'alloc_fail']:
        probe('fallback-' + failure, dict(op='actions_probe', calls=[call('run_name', 'reference', **{failure: True}), call('sync')]))
    probe('action-constructor-failure', dict(op='actions_probe', calls=[call('run_name', 'reference_ctor_fail'), call('sync')]))
    add('forward-reference-name-conversion', dict(op='actions', calls=[call('run_name', 'reference')]))

    def refuse(name, inp, message):
        controls.append(dict(request=request('control-' + name, inp),
                             error=dict(kind='invalid_input', message=message)))
    s = state(); s['types'] = [[1, 2]]
    refuse('static-downcast', dict(op='manager_fixture', state=s, steps=[dict(op='get_tool', key=1)]),
           'undefined: invalid TOOL_BASE static downcast')
    for field in ['registered', 'id_index', 'types']:
        s = state(); s[field] = [s[field][0], s[field][0]]
        refuse('duplicate-' + field, dict(op='manager_fixture', state=s, steps=[]),
               'invalid fixture: duplicate map keys')
    refuse('empty-submenu-front', dict(op='submenus_fixture', owners=[], steps=[dict(op='copy_first')]),
           'undefined: empty submenu front')
    for name in ['run_action', 'post_action']:
        refuse('commit-' + name, dict(op='actions_probe', calls=[call(name, 'commit')]),
               f'ill-formed: {"RunAction" if name == "run_action" else "PostAction"}(action,T) enable_if')
    refuse('name-reference-commit', dict(op='actions_probe', calls=[call('run_name', 'reference_commit')]),
           'ill-formed: RunAction(name,T) overload set')
    refuse('null-pusher', pusher(op='pusher_fixture', null_holder=True),
           'undefined: null SCOPED_TOOL_PUSHER holder')
    refuse('bad-ptr', dict(op='zoom_fixture', parent=65, allocation_fail=False),
           'integer out of range: pointer')
    refuse('bad-bool', dict(op='zoom_fixture', parent=0, allocation_fail=1), 'expected bool')
    refuse('unknown', dict(op='unsupported'), 'unknown operation')
    return public, probes, controls


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    for path, records in zip([CASES, PROBES, CONTROLS], generate()):
        data = ''.join(json.dumps(r, separators=(',', ':'), ensure_ascii=True) + '\n' for r in records).encode()
        if args.check:
            if path.read_bytes() != data:
                raise SystemExit('generator drift: ' + str(path))
        else:
            path.write_bytes(data)
        print(f'{len(records)} {path.name}')


if __name__ == '__main__':
    main()
