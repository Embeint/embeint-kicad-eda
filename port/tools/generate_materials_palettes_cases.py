#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed calculator matching and fabrication palette requests."""
import argparse
import json
from pathlib import Path
import random
ROOT = Path(__file__).resolve().parents[2]
CALC = 'pcb_calculator.application.thin.replacement.p001'
STACK = 'pcbnew.board_stackup_manager.application.ui.p003'
def text(s): return [ord(c) for c in s]
def outputs():
    data = {CALC: [], STACK: []}; controls = []; constructors = []; rng = random.Random(0x1982026)
    def add(unit, case, input): data[unit].append(dict(unit=unit, case=case, input=input))
    def match(case, values, value): add(CALC, case, dict(kind='match', list=list(map(text, values)), value=text(value)))
    add(CALC, 'all-five-catalogs', dict(kind='catalogs'))
    for i, (values, value) in enumerate([
        ([], 'not-a-number'), (['', 'bad'], 'bad'), (['junk label'], 'junk'),
        (['1 label', 'junk'], '1.000'), (['1 label', ''], '2'),
        (['1,5 first', '1.50 second'], '1.500'), (['01 label'], '1'),
        (['1.5 label'], '1,5'), (['1.5 label'], '1.500'),
        (['1.500 label'], '1e0'), (['0 foo'], '-0.0'), (['0 foo'], '+0.000e90'),
        (['1junk'], '1.0tail'), (['2 label'], '1.0\x00junk'),
        (['NaN label'], 'nan'), (['infinity label'], 'inf'),
        (['-inf label'], '-infinity'), (['1e+ label'], '1'),
        (['1\tlabel'], '1.000'), (['bad\x00suffix'], 'bad\x00suffix'),
        (['0x1p0 label'], '1.0'), (['0x1p-1022 label'], '0x1p-1022'),
    ]): match(f'match-boundary-{i:03}', values, value)
    # First-pass whole strings may safely match values that cannot be parsed.
    for i, s in enumerate(['garbage', '1e500', '-1e-500', '2.2250738585072012e-308', 'é', '蓝', 'NaN(17)', '1\x00suffix']):
        match(f'string-before-numeric-{i:03}', [s + ' label'], s)
    match('leading-numeric-whitespace', ['1 label'], ' \t1')
    for i in range(800):
        n = rng.randrange(-1000000, 1000001); values = []
        for _ in range(rng.randrange(0, 25)):
            m = rng.choice([n, rng.randrange(-1000000, 1000001)])
            values.append(rng.choice([str(m), f'{m}.0', f'{m}e0', f'{m}.00']) + ' \tgenerated')
        if rng.randrange(4) == 0: values.insert(rng.randrange(len(values)+1), '')
        match(f'match-fixed-seed-{i:04}', values, rng.choice([str(n), f'{n}.00', f'{n}e0', f'{n},0']))
    for n in [0, 1, 8, 9, 15]: constructors.append(dict(unit=CALC, case=f'transline-constructor-{n}', input=dict(kind='transline', type=n)))
    for translate in [False, True]: add(STACK, f'copper-finishes-{translate}', dict(kind='finishes', translate=translate))
    for k in range(8):
        add(STACK, f'palette-{k}', dict(kind='palette', type=k))
        add(STACK, f'default-color-{k}', dict(kind='color', type=k, init=None))
        for index in [-2147483648, -1, 0, 1, 6, 7, 8, 9, 2147483647]:
            add(STACK, f'custom-{k}-{index}', dict(kind='index', type=k, index=index, op='custom'))
        size = 7 if k == 2 else 9 if k in (4,5) else 0
        if size: add(STACK, f'user-color-{k}', dict(kind='index', type=k, index=-2147483648, op='default'))
        for index in range(size):
            for op in ['name','color']: add(STACK, f'index-{op}-{k}-{index}', dict(kind='index', type=k, index=index, op=op))
        for index in [-1, size, 2147483647]:
            controls.append(dict(unit=STACK, case=f'invalid-index-{k}-{index}', input=dict(kind='index', type=k, index=index, op='color')))
    names = ['', 'Green', 'gReEn', 'RED', 'blue', 'Black', 'white', 'Yellow', 'Purple', 'purple', 'User defined', 'Not specified', ' Green', 'Green ', 'Green\x00suffix', 'Gre\x00en', 'GRÉEN', '蓝', '#abcd', 'grəən']
    for i, name in enumerate(names):
        add(STACK, f'normalize-{i:03}', dict(kind='normalized', name=text(name)))
        for k in [2,4,5,7]:
            add(STACK, f'fab-name-{i:03}-{k}', dict(kind='color', type=k, init=dict(name=text(name), rgba=[60,150,80,212])))
    for i in range(1000):
        rgba=[rng.randrange(256) for _ in range(4)]
        add(STACK, f'fab-fixed-seed-{i:04}', dict(kind='color', type=rng.randrange(8), init=dict(name=text(rng.choice(names)), rgba=rgba)))
    for n in [0, 1, -1, -2147483648, 2147483647]:
        for m in [0,-1,2147483647]: add(STACK, f'row-{n}-{m}', dict(kind='row', sub_item=n, row=m))
    for i, name in enumerate([[71,114,101,101,110,0,-1], [-1], [2147483647], [-2147483648], [0,71], [71,114,101,101,110,0,0]]):
        add(STACK, f'wide-name-{i}', dict(kind='normalized', name=name))
    constructors.append(dict(unit=STACK, case='panel-constructor', input=dict(kind='panel')))
    for left in range(8):
        for right in range(8): add(STACK, f'palette-alias-{left}-{right}', dict(kind='palette_identity',left=left,right=right))
    for i, (values, value) in enumerate([(['1 label'],'bad'), (['bad label'],'1.0'), (['1 label'],'1e500'), (['1 label'],'-1e-500'), (['bad label','1 label'],'1.00')]):
        controls.append(dict(unit=CALC, case=f'indeterminate-{i}', input=dict(kind='match', list=list(map(text,values)), value=text(value))))
    return {**{ROOT/f'port/cases/{u}.jsonl':v for u,v in data.items()},ROOT/'port/controls/materials-palettes.jsonl':controls,
            ROOT/'port/controls/materials-palettes-constructors.jsonl':constructors}
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    for path,rows in outputs().items():
        data=''.join(json.dumps(r,separators=(',',':'),allow_nan=False)+'\n' for r in rows).encode()
        if a.check:
            if not path.exists() or path.read_bytes()!=data:raise SystemExit(f'fixture drift: {path}')
        else:path.parent.mkdir(exist_ok=True);path.write_bytes(data)
        print(path.name,len(rows))
if __name__=='__main__': main()
