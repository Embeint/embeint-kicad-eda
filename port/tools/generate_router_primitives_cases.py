#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed ranges, tolerance intervals and scripted timer programs."""
import argparse
import json
from pathlib import Path
import random
ROOT=Path(__file__).resolve().parents[2]
PURE='pcbnew.router.application.pure.p001'
TIMER='pcbnew.router.application.ui.p030'

def outputs():
    pure=[];timers=[];controls=[];rng=random.Random(0x1972026)
    def req(unit,case,input):return dict(unit=unit,case=case,input=input)
    def add(case,input,unit=PURE):
        (pure if unit==PURE else timers).append(req(unit,case,input))
    def op(name,**kw):return dict(op=name,**kw)
    layers=[None,-2147483648,-1,0,1,2,31,32,255,256,257,2147483647,[-1,2],[3,1],[31,2]]
    for i,initial in enumerate(layers):
        steps=[]
        for value in layers:
            for name in ['equal','not_equal','overlaps','copy','assign','merge','intersection']:steps.append(op(name,range=value))
            steps.extend(op('contains',value=v) for v in [-1,0,1,2,256,2147483647])
        steps+=[op('all')];add(f'layers-exhaustive-{i:02}',dict(kind='layer',init=initial,steps=steps))
    for i in range(300):
        steps=[]
        for _ in range(25):
            name=rng.choice(['merge','intersection','overlaps','equal','not_equal','copy','assign','contains','all'])
            steps.append(op(name) if name=='all' else op(name,value=rng.randrange(-3,300)) if name=='contains' else op(name,range=[rng.randrange(-3,300),rng.randrange(-3,300)]))
        add(f'layers-random-{i:04}',dict(kind='layer',init=rng.choice(layers),steps=steps))
    for type,bits in [('i32',32),('i64',64),('u32',32),('u64',64),('f32',32),('f64',64)]:
        if type.startswith('f'):
            values=([0,0x80000000,1,0x7fffff,0x800000,0x3f000000,0x3f800000,0xbf800000,0x7f800000,0xff800000,0x7fc00001,0x7f800001] if bits==32 else [0,0x8000000000000000,1,0xfffffffffffff,0x10000000000000,0x3fe0000000000000,0x3ff0000000000000,0xbff0000000000000,0x7ff0000000000000,0xfff0000000000000,0x7ff8000000000001,0x7ff0000000000001])
        elif type.startswith('i'):values=[-(1<<(bits-1)),-1,0,1,(1<<(bits-1))-1]
        else:values=[0,1,2,(1<<bits)-1]
        for i,a in enumerate(values):
            for j,b in enumerate(values):
                steps=[op('defined'),op('overlaps',range=None)]
                for value in values:steps += [op('inside',value=value),op('grow',value=value),op('min'),op('max')]
                add(f'range-{type}-{i:02}-{j:02}',dict(kind='range',type=type,init=[a,b],steps=steps))
        add('range-default-'+type,dict(kind='range',type=type,init=None,steps=[op('defined')]+[op('inside',value=v) for v in values]+[op('overlaps',range=[values[-1],values[0]]),op('grow',value=values[0]),op('min'),op('max')]))
        for initial_index,initial in enumerate([None,*[[v] for v in values]]):
            add(f'number-defaults-{type}-{initial_index:02}',dict(kind='number',type=type,init=initial,steps=[op('value'),op('convert')]+[op('matches',value=v) for v in values]+[op('assign',value=values[0]),op('matches',value=values[0])]))
        for i in range(150):
            if type.startswith('f'):
                initial=[rng.choice(values) for _ in range(3)];matches=[rng.choice(values) for _ in range(10)]
            elif type.startswith('i'):
                initial=[rng.randrange(-100000,100001),rng.randrange(-1000,1001),rng.randrange(-1000,1001)];matches=[rng.randrange(-100001,100002) for _ in range(10)]
            else:initial=[rng.getrandbits(bits),rng.getrandbits(bits),rng.getrandbits(bits)];matches=[rng.getrandbits(bits) for _ in range(10)]
            add(f'number-{type}-{i:04}',dict(kind='number',type=type,init=initial,steps=[op('matches',value=v) for v in matches]+[op('assign',value=matches[0]),op('value'),op('matches',value=matches[-1])]))
    for bits in [32,64]:
        maxv=(1<<(bits-1))-1
        add(f'upper-overflow-short-circuited-{bits}',dict(kind='number',type='i'+str(bits),init=[maxv,1,0],steps=[op('matches',value=maxv-1)]))
    add('mouse-real-construction',dict(kind='mouse',steps=[op('manual'),op('tolerance',value=-2147483648),op('directions',initial=2147483647,last=-2147483648),op('disable_default'),op('disable',value=False),op('manual')]))
    for unit in [PURE,TIMER]:
        add('timer-get-default',dict(kind='timer',limit=None,clock=[0],steps=[op('get'),op('set',value=-1),op('get')]),unit)
    ticks=[-9223372036854775808,-1000,-1,0,1,1000,9223372036854775807]
    for i,clock in enumerate(ticks):
        # Equal clocks keep signed subtraction defined even at the endpoints.
        for limit in [None,-2147483648,-1,0,1,2147483647]:
            add(f'timer-boundary-{i}-{limit}',dict(kind='timer',limit=limit,clock=[clock]*4,steps=[op('expired'),op('set',value=0),op('expired'),op('restart'),op('get')]),TIMER)
    for i in range(400):
        clock=[rng.randrange(-1000000,1000001) for _ in range(61)];steps=[]
        for _ in range(60):
            name=rng.choice(['get','set','expired','restart']);steps.append(op(name,value=rng.randrange(-1000000,1000001)) if name=='set' else op(name))
        add(f'timer-sequence-{i:04}',dict(kind='timer',limit=rng.randrange(-10000,10001),clock=clock,steps=steps),TIMER)
    malformed=[
        ('range-indeterminate',dict(kind='range',type='i32',init=None,steps=[op('min')])),
        ('lower-overflow',dict(kind='number',type='i64',init=[-9223372036854775808,0,1],steps=[op('matches',value=0)])),
        ('upper-overflow',dict(kind='number',type='i32',init=[2147483647,1,0],steps=[op('matches',value=2147483647)])),
        ('clock-positive-overflow',dict(kind='timer',limit=0,clock=[-9223372036854775808,9223372036854775807],steps=[op('expired')])),
        ('clock-negative-overflow',dict(kind='timer',limit=0,clock=[9223372036854775807,-9223372036854775808],steps=[op('expired')])),
        ('clock-exhausted',dict(kind='timer',limit=0,clock=[],steps=[])),
    ]
    for case,input in malformed:controls.append(req(TIMER if input['kind']=='timer' else PURE,case,input))
    return {ROOT/f'port/cases/{PURE}.jsonl':pure,ROOT/f'port/cases/{TIMER}.jsonl':timers,ROOT/'port/controls/router-primitives.jsonl':controls}

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    for path,rows in outputs().items():
        data=''.join(json.dumps(r,separators=(',',':'),allow_nan=False)+'\n' for r in rows).encode()
        if a.check:
            if not path.exists() or path.read_bytes()!=data:raise SystemExit(f'fixture drift: {path}')
        else:path.parent.mkdir(exist_ok=True);path.write_bytes(data)
        print(path.name,len(rows))
if __name__=='__main__':main()
