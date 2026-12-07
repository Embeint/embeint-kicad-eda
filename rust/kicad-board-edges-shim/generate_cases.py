#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public fixed-seed box-copy/dispatch cases; all fields use defined integer setters."""
import argparse,itertools,json,random
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='pcbnew.zone_manager.application.thin.replacement.p001'
CASES=ROOT/'port/cases'/f'{UNIT}.jsonl'
def build():
    rows=[]
    def add(box,layer=0,dispose=False):
        rows.append(dict(unit=UNIT,case=f'box-{len(rows)}',input=dict(box=box,layer=layer,dispose=dispose)))
    for layer in (-2147483648,-1,0,25,2147483647):add(None,layer)
    pos=(-2147483648,-1,0,1,2147483647)
    size=(-9223372036854775808,-2147483648,-1,0,1,2147483647,9223372036854775807)
    for x,y,w,h in itertools.product(pos,pos,size,size):add(dict(position=[x,y],size=[w,h]),25)
    rng=random.Random(0x191b0a4d)
    for _ in range(256):add(dict(position=[rng.randrange(-2**31,2**31) for _ in range(2)],size=[rng.randrange(-2**63,2**63) for _ in range(2)]),rng.randrange(-2**31,2**31))
    # The owned derived destructor is empty; production explicitly defers its base dependency.
    for box in (None,dict(position=[0,0],size=[0,0]),dict(position=[-2**31,2**31-1],size=[-2**63,2**63-1])):add(box,25,True)
    return rows
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');a=p.parse_args()
    data=''.join(json.dumps(r,separators=(',',':'))+'\n' for r in build()).encode()
    if a.check:
        if CASES.read_bytes()!=data:raise SystemExit('corpus generator drift')
    else:CASES.write_bytes(data)
    print(len(build()),'public board-edge requests')
