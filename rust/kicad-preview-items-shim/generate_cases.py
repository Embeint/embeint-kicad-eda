#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the include/preview_items header unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/preview-items-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined pinned evaluation or a malformed input). No result is written anywhere,
and the split never consults either program.

The only evaluation that is not defined for some decodable input is MULTISTEP_GEOM_MANAGER's
performStep clamp, std::clamp( m_step, 0, getMaxStep() ), when getMaxStep() is negative. The
split classifies a multistep request from the request alone: it walks the steps with the
scripted acceptPoint replies and marks the request undefined when a step reaches performStep
(RemoveLastPoint, or AddPoint locked in and accepted or rejected by a manager whose rejected
points regress) while max_step is negative. A negative max_step is otherwise defined
(IsComplete only compares it). No arithmetic is evaluated: the output is identical on every host.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.preview_items.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/preview-items-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
LIMIT = 4096
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined multistep operation'}
SEED = 20261201
EDGE_INTS = [0, 1, -1, 2, 3, 5, 6, 7, -7, 100, INT_MIN, INT_MIN + 1, INT_MAX, INT_MAX - 1]
SIMPLE_STEPS = ['remove_last_point', 'reset', 'is_reset', 'is_complete', 'get_last_point',
                'has_geometry_changed', 'clear_geometry_changed', 'set_geometry_changed',
                'get_step']


def add_point(x, y, lock_in):
    return {'op': 'add_point', 'x': x, 'y': y, 'lock_in': lock_in}


def simple(op):
    return {'op': op}


def reaches_clamp(inp):
    """True when a step of the request reaches performStep (and so std::clamp)."""
    replies = iter(inp['accept'])
    reject = inp['reject_regresses']
    for step in inp['steps']:
        if step['op'] == 'add_point':
            accepted = next(replies)
            if step['lock_in'] and (accepted or reject is None or reject):
                return True
        elif step['op'] == 'remove_last_point':
            next(replies)
            return True
    return False


def multistep(max_step, reject, steps, accept=None):
    """A multistep request; accept defaults to one reply per acceptPoint call, all true."""
    calls = sum(s['op'] in ('add_point', 'remove_last_point') for s in steps)
    if accept is None:
        accept = [True] * calls
    assert len(accept) == calls
    return {'op': 'multistep', 'max_step': max_step, 'reject_regresses': reject,
            'accept': accept, 'steps': steps}


def build():
    rng = random.Random(SEED)
    cases, controls = [], []

    def add(name, inp):
        cases.append({'unit': UNIT, 'case': name, 'input': inp})

    def control(name, inp, error):
        controls.append({'request': {'unit': UNIT, 'case': name, 'input': inp}, 'error': error})

    def malformed(name, inp, message):
        control(f'control-{name}', inp, {'kind': 'invalid_input', 'message': message})

    def program(name, inp):
        if inp['max_step'] < 0 and reaches_clamp(inp):
            control(f'control-{name}', inp, UNDEFINED)
        else:
            add(name, inp)

    def rand_int():
        return rng.choice(EDGE_INTS) if rng.randrange(3) == 0 else rng.randrange(INT_MIN, INT_MAX + 1)

    def rand_point():
        if rng.randrange(4) == 0:
            return rand_int(), rand_int()
        return rng.randrange(-1000, 1001), rng.randrange(-1000, 1001)

    # constants
    add('constants', {'op': 'constants'})

    # geom_shape: every enumerator, neighbours, limits and random ints (every int is a value).
    values = list(range(6)) + [-1, 6, 7] + EDGE_INTS
    values += [rng.randrange(INT_MIN, INT_MAX + 1) for _ in range(8)]
    seen = set()
    for value in values:
        if value in seen:
            continue
        seen.add(value)
        add(f'geom-shape-{value}', {'op': 'geom_shape', 'value': value})

    # multistep: hand-written programs covering each branch.
    add('multistep-empty', multistep(3, None, []))
    add('multistep-initial-queries', multistep(3, None, [simple(s) for s in [
        'is_reset', 'is_complete', 'get_last_point', 'has_geometry_changed', 'get_step']]))
    arc = [add_point(10, 20, False), add_point(10, 20, True), simple('is_complete'),
           add_point(30, 40, True), add_point(50, 60, True), simple('is_complete'),
           add_point(70, 80, True), simple('get_step'), simple('is_complete')]
    add('multistep-advance-and-clamp', multistep(3, None, arc))
    add('multistep-max-zero', multistep(0, None, [
        simple('is_complete'), add_point(1, 1, True), simple('get_step'),
        simple('remove_last_point'), simple('is_complete')]))
    regress = [add_point(1, 2, True), add_point(3, 4, True), add_point(5, 6, True),
               add_point(7, 8, True), simple('get_step')]
    for reject in (None, True, False):
        label = {None: 'default', True: 'true', False: 'false'}[reject]
        add(f'multistep-rejected-regress-{label}',
            multistep(4, reject, regress, [True, True, False, False]))
        add(f'multistep-rejected-unlocked-{label}',
            multistep(4, reject, [add_point(1, 2, True), add_point(9, 9, False)], [True, False]))
    add('multistep-remove-at-zero', multistep(2, None, [
        simple('remove_last_point'), simple('get_step'), simple('is_reset')], [False]))
    add('multistep-remove-sequence', multistep(2, False, [
        add_point(5, 5, True), add_point(6, 6, True), simple('remove_last_point'),
        simple('remove_last_point'), simple('remove_last_point'), simple('get_last_point')],
        [True, True, True, False, True]))
    add('multistep-reset-midway', multistep(5, None, [
        add_point(-4, 9, True), add_point(7, -3, True), simple('clear_geometry_changed'),
        simple('has_geometry_changed'), simple('reset'), simple('is_reset'),
        simple('get_last_point'), simple('has_geometry_changed'), add_point(1, 1, True)]))
    add('multistep-changed-flag', multistep(1, None, [
        simple('has_geometry_changed'), simple('set_geometry_changed'),
        simple('has_geometry_changed'), simple('clear_geometry_changed'),
        simple('clear_geometry_changed'), simple('has_geometry_changed'),
        add_point(0, 0, False), simple('has_geometry_changed')]))
    add('multistep-extreme-points', multistep(INT_MAX, True, [
        add_point(INT_MIN, INT_MAX, True), add_point(INT_MAX, INT_MIN, False),
        add_point(INT_MIN, INT_MIN, True), simple('remove_last_point'), simple('get_step'),
        simple('is_complete')], [True, False, True, False]))
    # A negative maximum is defined until a step reaches the clamp.
    add('multistep-negative-max-unlocked', multistep(-1, None, [
        simple('is_complete'), add_point(3, 3, False), add_point(4, 4, False),
        simple('reset'), simple('is_reset'), simple('get_last_point')], [True, False]))
    add('multistep-negative-max-kept', multistep(INT_MIN, False, [
        add_point(3, 3, True), add_point(4, 4, True), simple('is_complete')], [False, False]))
    for name, inp in [
            ('negative-max-locked', multistep(-1, None, [add_point(1, 1, True)])),
            ('negative-max-remove', multistep(-5, False, [simple('remove_last_point')],
                                              [False])),
            ('negative-max-regress', multistep(INT_MIN, None, [
                simple('is_complete'), add_point(2, 2, True)], [False])),
            ('negative-max-regress-true', multistep(-2, True, [add_point(2, 2, True)],
                                                    [False])),
            ('negative-max-later', multistep(-1, False, [
                add_point(1, 1, False), add_point(2, 2, True), add_point(3, 3, True)],
                [True, False, True]))]:
        assert reaches_clamp(inp)
        control(f'control-multistep-{name}', inp, UNDEFINED)

    # multistep: fixed-seed random programs.
    for index in range(160):
        max_step = rng.choice([0, 1, 2, 3, 4, 5, 8, INT_MAX, -1, rng.randrange(0, 40),
                               rng.randrange(INT_MIN, 0)])
        reject = rng.choice([None, True, False])
        steps, accept = [], []
        for _ in range(rng.randrange(1, 41)):
            kind = rng.randrange(10)
            if kind < 5:
                x, y = rand_point()
                steps.append(add_point(x, y, rng.randrange(4) != 0))
                accept.append(rng.randrange(4) != 0)
            else:
                op = rng.choice(SIMPLE_STEPS)
                steps.append(simple(op))
                if op == 'remove_last_point':
                    accept.append(rng.randrange(2) == 0)
        program(f'multistep-random-{index:03d}', multistep(max_step, reject, steps, accept))

    # The step limit, reached by a long program.
    long_steps = [add_point(i, -i, True) if i % 3 else simple('remove_last_point')
                  for i in range(LIMIT)]
    add('multistep-limit', multistep(17, None, long_steps,
                                     [i % 5 != 0 for i in range(LIMIT)]))

    # Malformed requests.
    base = multistep(2, None, [add_point(1, 2, True)])
    malformed('op-type', {'op': 1}, 'expected op string')
    malformed('op-unknown', {'op': 'ruler'}, 'unknown operation')
    malformed('constants-extra', {'op': 'constants', 'x': 1}, 'unexpected or missing field')
    malformed('geom-shape-missing', {'op': 'geom_shape'}, 'unexpected or missing field')
    malformed('geom-shape-string', {'op': 'geom_shape', 'value': '1'}, 'integer out of range')
    malformed('geom-shape-float', {'op': 'geom_shape', 'value': 1.5}, 'integer out of range')
    malformed('geom-shape-above', {'op': 'geom_shape', 'value': INT_MAX + 1},
              'integer out of range')
    malformed('geom-shape-below', {'op': 'geom_shape', 'value': INT_MIN - 1},
              'integer out of range')
    malformed('geom-shape-huge', {'op': 'geom_shape', 'value': 2**64 - 1},
              'integer out of range')
    malformed('multistep-missing', {k: v for k, v in base.items() if k != 'accept'},
              'unexpected or missing field')
    malformed('multistep-extra', dict(base, extra=0), 'unexpected or missing field')
    malformed('multistep-max-type', dict(base, max_step=2.0), 'integer out of range')
    malformed('multistep-max-range', dict(base, max_step=INT_MAX + 1), 'integer out of range')
    malformed('multistep-reject-type', dict(base, reject_regresses=0), 'expected bool')
    malformed('multistep-accept-type', dict(base, accept={}), 'expected array')
    malformed('multistep-accept-element', dict(base, accept=[1]), 'expected bool')
    malformed('multistep-accept-limit', dict(base, accept=[True] * (LIMIT + 1)),
              'too many accept replies')
    malformed('multistep-steps-type', dict(base, steps=None), 'expected array')
    malformed('multistep-steps-limit', dict(base, steps=[simple('is_reset')] * (LIMIT + 1),
                                            accept=[]), 'too many steps')
    malformed('multistep-step-type', dict(base, steps=[[1]]), 'expected object')
    malformed('multistep-step-op-type', dict(base, steps=[{'op': None}]), 'expected op string')
    malformed('multistep-step-unknown', dict(base, steps=[simple('accept_point')]),
              'unknown step')
    malformed('multistep-step-extra', dict(base, steps=[{'op': 'reset', 'x': 1}]),
              'unexpected or missing field')
    malformed('multistep-add-missing', dict(base, steps=[{'op': 'add_point', 'x': 1, 'y': 2}]),
              'unexpected or missing field')
    malformed('multistep-add-x', dict(base, steps=[add_point(INT_MIN - 1, 0, True)]),
              'integer out of range')
    malformed('multistep-add-y', dict(base, steps=[add_point(0, 'y', True)]),
              'integer out of range')
    malformed('multistep-add-lock', dict(base, steps=[add_point(0, 0, 1)]), 'expected bool')
    malformed('multistep-accept-short', dict(base, accept=[]),
              'accept replies do not match the acceptPoint calls')
    malformed('multistep-accept-long', dict(base, accept=[True, False]),
              'accept replies do not match the acceptPoint calls')
    # A malformed later step is refused before any step runs, even after an undefined one.
    malformed('multistep-undefined-then-malformed',
              multistep(-1, None, [add_point(1, 1, True), add_point(2, 2, True)])
              | {'steps': [add_point(1, 1, True), {'op': 'bogus'}]},
              'unknown step')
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
