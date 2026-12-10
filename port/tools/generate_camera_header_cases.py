#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed camera.h programs: live members, exact bits and continuations."""
import argparse
import json
import random
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.gal.3d.application.thin.replacement.p001'

def f(x):
    return struct.pack('>f', x).hex()

def camera(ops=(), init=None):
    return dict(action='camera', init=init or dict(distance=f(10)), ops=list(ops))

def corpora():
    rows = []
    def add(name, value):
        rows.append(dict(unit=UNIT, case=name, input=value))
    add('frustum-default', dict(action='frustum'))
    add('initial-getters', camera())
    add('query-does-not-reset', camera([dict(op='query'),dict(op='query'),dict(op='clear_changed'),dict(op='query'),dict(op='query')]))
    fields=['right','up','dir','pos','camera_init','camera_pos','lookat','lookat_t1']
    words=['00000000','80000000','00000001','007fffff','00800000','3f800000','bf800000','7f7fffff','ff7fffff','7f800000','ff800000','7fc12345','ffc54321','7f812345','ff854321']
    for name in fields:
        for i,word in enumerate(words):
            xyz=[word,words[(i+1)%len(words)],words[(i+2)%len(words)]]
            add(f'member-{name}-{i:02}',camera([dict(op='seed',field=name,xyz=xyz),dict(op='query')]))
    for i,word in enumerate(words):
        for n in ['min_zoom','max_zoom']:
            add(f'{n}-word-{i:02}',camera([dict(op='window',xy=[3,4]),dict(op='clear_changed'),dict(op=n,x=word),dict(op='query'),dict(op='update')]))
        add(f'target-word-{i:02}',camera([dict(op='clear_changed'),dict(op='lookat_t1',xyz=[word]*3),dict(op='query')]))
        add(f'initial-word-{i:02}',camera([dict(op='window',xy=[3,4]),dict(op='update')],dict(distance=word)))
    enums=[-2147483648,-1,0,1,2,3,2147483647]
    for n in enums:
        add(f'projection-{n}',camera([dict(op='clear_changed'),dict(op='projection',value=n),dict(op='update'),dict(op='window',xy=[3,4]),dict(op='projection',value=0),dict(op='update')]))
        add(f'mode-{n}',camera([dict(op='clear_changed'),dict(op='mode',value=n),dict(op='query')]))
    for xy in [[0,0],[0,5],[5,0],[-1,5],[5,-1],[-2147483648,-2147483648],[1,1],[3,4],[512,2]]:
        add(f'window-{xy[0]}-{xy[1]}',camera([dict(op='projection',value=0),dict(op='window',xy=xy),dict(op='update'),dict(op='projection',value=1),dict(op='window',xy=[5,6]),dict(op='focal'),dict(op='window',xy=xy),dict(op='projection',value=0),dict(op='update'),dict(op='focal')]))
    for xy in [[0,0],[-2147483648,2147483647],[2147483647,-2147483648],[-1,-1],[123,-456]]:
        add(f'mouse-{xy[0]}-{xy[1]}',camera([dict(op='clear_changed'),dict(op='mouse',xy=xy),dict(op='query')]))
    identity=[[f(int(c==r)) for r in range(4)] for c in range(4)]
    m=[c[:] for c in identity];m[3]=[f(3),f(-4),f(-10),f(1)]
    add('update-stale-inverse',camera([dict(op='window',xy=[3,4]),dict(op='clear_changed'),dict(op='view',matrix=m),dict(op='update'),dict(op='query')]))
    # SetProjection does no rebuilding; a same-size window also does no work.
    add('projection-stale-focal',camera([dict(op='window',xy=[3,4]),dict(op='projection',value=0),dict(op='window',xy=[3,4]),dict(op='focal'),dict(op='max_zoom',x=f(3)),dict(op='focal')]))
    r=random.Random(2092026)
    for i in range(120):
        count=r.randrange(0,33)
        order=list(range(count));r.shuffle(order)
        order=order[:r.randrange(count+1)]
        if order and i%3==0:order.insert(0,order[0])
        add(f'lifetime-{i:03}',dict(action='lifetime',count=count,order=order))
    for i in range(500):
        ops=[dict(op='window',xy=[3,4]),dict(op='clear_changed')]
        for j in range(12):
            n=r.choice(['seed','min_zoom','max_zoom','lookat_t1','projection','mode','update','query','clear_changed','window','mouse','view'])
            if n=='seed':op=dict(op=n,field=r.choice(fields),xyz=[r.choice(words) for _ in range(3)])
            elif n in ['min_zoom','max_zoom']:op=dict(op=n,x=r.choice(words) if i%3==0 else f(r.uniform(-5,5)))
            elif n=='lookat_t1':op=dict(op=n,xyz=[r.choice(words) if i%3==0 else f(r.uniform(-10,10)) for _ in range(3)])
            elif n in ['projection','mode']:op=dict(op=n,value=r.choice(enums))
            elif n=='window':op=dict(op=n,xy=r.choice([[0,0],[-1,5],[3,4],[4,3],[1,1]]))
            elif n=='mouse':op=dict(op=n,xy=[r.randrange(-2147483648,2147483648) for _ in range(2)])
            elif n=='view':
                matrix=[[f(r.uniform(-4,4)) for _ in range(4)] for _ in range(4)]
                if i%3==0:matrix[r.randrange(4)][r.randrange(4)]=r.choice(words)
                op=dict(op=n,matrix=matrix)
            else:op=dict(op=n)
            ops.append(op)
        add(f'program-{i:04}',camera(ops))
    refused=[]
    for i,ops in enumerate([[dict(op='focal')],[dict(op='projection',value=0),dict(op='window',xy=[3,4]),dict(op='focal')],[dict(op='window',xy=[0,5]),dict(op='focal')],[dict(op='projection',value=0),dict(op='window',xy=[3,4]),dict(op='projection',value=1),dict(op='window',xy=[3,4]),dict(op='focal')]]):
        refused.append(dict(unit=UNIT,case=f'undefined-focal-{i}',input=camera(ops)))
    return rows,refused

def encoded(rows):
    return ''.join(json.dumps(v,separators=(',',':'),ensure_ascii=True)+'\n' for v in rows).encode()

def main():
    p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');a=p.parse_args()
    public,refused=corpora()
    for path,rows in [(ROOT/f'port/cases/{UNIT}.jsonl',public),(ROOT/'port/fixtures/camera_header/refused.jsonl',refused)]:
        data=encoded(rows)
        if a.check:
            if path.read_bytes()!=data:raise SystemExit(f'corpus drift: {path}')
        else:path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
    print(f'{len(public)} public programs, {len(refused)} undefined focal controls')
if __name__=='__main__':main()
