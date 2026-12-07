#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Deterministic input-only generation for all 40 pure preview header bodies.

No oracle output, host libm, corpus exclusions or goldens. Integer source-domain checks
classify exactly the SetEnd/inner mirror subtraction UB, plus explicit enum/index controls.
Each control names a successful public continuation, compared on both programs.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.preview_items.application.pure.p001'
CASES = ROOT / 'port/cases' / (UNIT + '.jsonl')
CONTROLS = ROOT / 'port/oracle/fixtures/preview-items-pure-controls.jsonl'
MIN, MAX = -2**31, 2**31 - 1
Z, ONE = '0000000000000000', '3ff0000000000000'
FLOATS = [Z, '8000000000000000', ONE, 'bff0000000000000', '7fefffffffffffff',
          '0000000000000001', '7ff0000000000000', 'fff0000000000000',
          '7ff80000000000ab', 'fff80000000000cd', '7ff00000000000ab']


def request(name, inp):
    return {'unit': UNIT, 'case': name, 'input': inp}


def two(steps, mirror=False):
    return {'op': 'two_point', 'steps': steps, 'mirror': mirror}


def step(op, value=None):
    return {'op': op, **({'value': value} if value is not None else {})}


def undefined_two(inp):
    """Walk only integer operations for source-domain classification, never result generation."""
    origin, end, mode = [0, 0], [0, 0], 0
    for s in [None] + inp['steps']:
        if s:
            if s['op'] == 'origin':
                origin = s['value'][:]
            elif s['op'] == 'snap':
                mode = s['value']
            elif s['op'] == 'end':
                end = s['value'][:]
                if mode in (1, 2):
                    d = [end[i] - origin[i] for i in range(2)]
                    if any(v <= MIN or v > MAX for v in d):
                        return True
                    x, y = map(abs, d)
                    if mode == 2:
                        d[1 if x >= y else 0] = 0
                    elif x > y * 2:
                        d[1] = 0
                    elif y > x * 2:
                        d[0] = 0
                    elif x > y:
                        d[1] = x * (-1 if d[1] < 0 else 1)
                    else:
                        d[0] = y * (-1 if d[0] < 0 else 1)
                    end = [d[i] + origin[i] for i in range(2)]
                    if any(v < MIN or v > MAX for v in end):
                        return True
        if inp['mirror'] and any(not MIN <= end[i] - origin[i] <= MAX for i in range(2)):
            return True
    return False


def arc_fixture(mode=0, seed=False, stage=0, floating=Z):
    return {'step': stage, 'mode': mode, 'seed': seed,
            'points': [[1, 2], [-3, 4], [MIN, MAX]], 'direction': [floating, ONE],
            'solution': {'valid': True, 'start': [11, -12], 'mid': [13, -14], 'end': [15, -16],
                         'center': [floating, ONE], 'radius': floating}}


def arc(fixture=None, snap=False, index=0, action='none'):
    return {'op': 'arc', 'fixture': fixture, 'snap': snap, 'index': index, 'action': action}


def ellipse(fixture=None, action='none'):
    return {'op': 'ellipse', 'fixture': fixture, 'action': action}


def build():
    cases, controls = [], []
    rng = random.Random(202612050172)

    def add(name, inp):
        cases.append(request(name, inp))

    def control(name, inp, message='undefined preview header operation', continuation='two-origin-end-reset'):
        controls.append({'request': request('control-' + name, inp),
                         'error': {'kind': 'invalid_input', 'message': message},
                         'continuation': continuation})

    add('two-origin-end-reset', two([step('end', [20, -10]), step('origin', [3, 4]),
        step('end', [-7, 24]), step('reset'), step('origin', [-7, 24]), step('end', [-7, 24])], True))
    add('bezier-constructor', {'op': 'bezier', 'fixture': None, 'action': 'none'})
    add('ellipse-constructor', ellipse())
    for snap in (False, True):
        for index in range(3):
            add(f'arc-constructor-{snap}-{index}', arc(snap=snap, index=index))
    for kind in ('arc', 'bezier', 'ellipse'):
        for action in ('accept', 'remove', 'reset'):
            inp = arc(action=action) if kind == 'arc' else {'op': kind, 'fixture': None, 'action': action}
            add(f'{kind}-source-transition-{action}', inp)
    for mode in (MIN, -1, 0, 1, 2, 3, 4, 5, MAX):
        for seed in (False, True):
            for stage in range(4):
                for index in range(3):
                    add(f'arc-fixture-{mode}-{seed}-{stage}-{index}',
                        arc(arc_fixture(mode, seed, stage, rng.choice(FLOATS)),bool(stage % 2),index))
    for stage in range(8):
        add(f'bezier-fixture-{stage}', {'op': 'bezier', 'fixture': {'step': stage}, 'action': 'none'})
        for i, floating in enumerate(FLOATS):
            add(f'ellipse-fixture-{stage}-{i}', ellipse({'step': stage, 'c1': [MIN, MAX],
                'c2': [MAX, MIN], 'start': floating, 'end': FLOATS[-i - 1]}))
    for mode in (MIN, -1, 0, 1, 2, 3, MAX):
        for allowed in (False, True):
            for enable in (False, True):
                add(f'polygon-fixture-{mode}-{allowed}-{enable}', {'op': 'polygon', 'mode': mode,
                    'allowed': allowed, 'enable': enable, 'locked': [[1, 2], [1, 2], [MIN, MAX]],
                    'leader': [[-3, 4], [0, 0]], 'loop': [[MAX, MIN], [-5, -6]]})
    add('polygon-empty', {'op': 'polygon', 'mode': 0, 'allowed': False, 'enable': False,
                         'locked': [], 'leader': [], 'loop': []})
    endpoints = [[0, 0], [1, 2], [2, 1], [2, 2], [3, 6], [6, 3], [7, 3], [3, 7],
                 [MIN, 0], [MAX, MAX], [MIN + 1, MIN + 1], [MAX, MIN]]
    for mode in (MIN, -1, 0, 1, 2, 3, MAX):
        for i, end in enumerate(endpoints):
            for mirror in (False, True):
                inp = two([step('snap', mode), step('origin', [0, 0]), step('end', end),
                    step('reset'), step('origin', [1, -1]), step('end', [-v if v != MIN else MAX for v in end])], mirror)
                name = f'two-boundary-{mode}-{i}-{mirror}'
                (control if undefined_two(inp) else add)(name, inp)
    for i in range(512):
        mode = rng.choice([0, 1, 2, -1, MAX])
        origin = [rng.randint(-1000000,1000000) for _ in range(2)]
        steps = [step('snap', mode),step('origin', origin)]
        for j in range(8):
            steps.append(step('end', [rng.randint(-1000000,1000000) for _ in range(2)]))
            if j % 3 == 0:
                steps += [step('reset'),step('origin', [rng.randint(-1000000,1000000) for _ in range(2)])]
        add(f'two-program-{i}',two(steps,bool(i % 2)))
    # Pinpoint post-snap addition overflow, subtraction overflow and abs(INT_MIN), with
    # adjacent defined continuations already in the successful public corpus.
    for name, origin, end, mode in [('sub', [MAX,0],[MIN,0],1), ('abs', [0,0],[MIN,0],2),
                                   ('add', [MAX-1,0],[MAX,2],1)]:
        inp=two([step('origin',origin),step('snap',mode),step('end',end)])
        assert undefined_two(inp)
        control('two-' + name,inp)
    for stage in (-1,4,MAX):
        control(f'arc-enum-{stage}',arc(arc_fixture(stage=stage)),continuation='arc-fixture-0-False-0-0')
    for index in (-1,3,MIN,MAX):
        control(f'arc-index-{index}',arc(index=index),continuation='arc-constructor-False-0')
    for kind in ('bezier','ellipse'):
        for stage in (-1,8,MIN,MAX):
            inp={'op':kind,'fixture':{'step':stage},'action':'none'} if kind=='bezier' else ellipse(
                {'step':stage,'c1':[0,0],'c2':[0,0],'start':Z,'end':Z})
            control(f'{kind}-enum-{stage}',inp,continuation=f'{kind}-constructor')
    malformed = [{}, {'op': 'unknown'}, {'op': 7}, two([],False) | {'extra': 1},
        two([{'op':'end','value':[1]}]),two([{'op':'snap','value':MAX+1}]),
        two([{'op':'reset','value':None}]), two([{'op':'end','value':['x',1]}]),
        two([{'op':'end','value':[0,0]}], 'yes'),arc(fixture={}), arc(index=True),
        arc(arc_fixture(),action='accept'),{'op':'bezier','fixture':{'step':0},'action':'reset'},
        ellipse({'step':0,'c1':[0,0],'c2':[0,0],'start':'g'*16,'end':Z}),
        two([{'op':'reset'}]*4097)]
    for i, inp in enumerate(malformed):
        control(f'malformed-{i}',inp,'invalid preview input')
    for action in ('source_full','source_reject','source_remove'):
        add('bezier-continuation-'+action,dict(op='bezier',fixture=None,action=action))
    assert len({c['case'] for c in cases})==len(cases)
    assert len({c['request']['case'] for c in controls})==len(controls)
    assert all(c['continuation'] in {r['case'] for r in cases} for c in controls)
    return cases,controls


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check',action='store_true')
    args=parser.parse_args()
    for path, rows in zip((CASES,CONTROLS),build()):
        data=''.join(json.dumps(row,separators=(',',':'),ensure_ascii=True)+'\n' for row in rows)
        if args.check:
            if path.read_bytes()!=data.encode():
                raise SystemExit(f'generated input drift: {path}')
        else:
            path.write_bytes(data.encode())
        print(f'{len(rows)} rows: {path.relative_to(ROOT)}')


if __name__=='__main__': main()
