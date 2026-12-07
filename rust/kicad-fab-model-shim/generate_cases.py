#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public fixed-seed section-set programs and authored backdrill layer sequences."""
import argparse,json,random
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='pcbnew.exporters.fab_model.application.pure.p001'
CASE=ROOT/'port/cases'/f'{UNIT}.jsonl'
def op(tag,**kw):return dict(op=tag,**kw)
def cases():
    rows=[]
    def add(name,ctor,ops):rows.append(dict(unit=UNIT,case=name,input=dict(constructor=ctor,ops=ops)))
    default=dict(kind='default')
    add('default',default,[op('bits'),op('saved')])
    add('all-sections',default,[*[op('set',section=i) for i in range(18)],op('save'),*[op('set',section=i,on=False) for i in range(18)],op('saved'),*[op('contains',section=i) for i in range(18)]])
    rng=random.Random(0x186FAB)
    masks=[0,1,(1<<18)-1,1<<18,(1<<64)-1,1<<63,*[1<<i for i in range(64)],*[rng.getrandbits(64) for _ in range(256)]]
    for i,mask in enumerate(masks):
        add(f'base-{i}',dict(kind='bits',value=mask),[op('save'),*[op('contains',section=j) for j in range(18)],op('set',section=i%18,on=False),op('saved')])
    for size in range(65):
        add(f'list-size-{size}',dict(kind='list',sections=[(i*7)%18 for i in range(size)]),[op('save'),op('set',section=size%18),op('saved')])
    for bad in (-2147483648,-1,18,19,2147483647):
        for n in (0,1,17,18,31,63):add(f'list-exception-{bad}-{n}',dict(kind='list',sections=[i%18 for i in range(n)]+[bad]),[op('bits')])
    add('list-first-exception',dict(kind='list',sections=[18,-1]),[])
    add('list-reverse-exception',dict(kind='list',sections=[-1,18]),[])
    for bad in (-2147483648,-1,18,19,2147483647):
        add(f'bounds-{bad}',dict(kind='list',sections=[0,17]),[op('contains',section=bad),op('set',section=bad),op('bits'),op('set',section=bad,on=False),op('set',section=4),op('contains',section=4)])
    authored=[[],[0],[2],[4],[0,2],[2,0],[0,4,2],[0,4,4,2],[0,-1,2],[-2,0,2147483647,2],[-2147483648,0,2]]
    for i,stack in enumerate(authored):
        add(f'drill-authored-{i}',default,[op('drill',layers=stack,start=start,must_cut=cut) for start in (0,2,4,-1,2147483647) for cut in (stack+[-1,0,2,17])])
    for i in range(1000):
        stack=[rng.choice([0,2,4,6,8,-1,-2,128,-2147483648,2147483647]) for _ in range(rng.randrange(40))]
        cuts=([stack[rng.randrange(len(stack))]] if stack else [])+[0,2,4,-2,17]
        add(f'drill-generated-{i}',default,[op('drill',layers=stack,start=start,must_cut=cut) for start in (0,2,7) for cut in cuts])
    for i in range(200):
        ops=[]
        for _ in range(rng.randrange(4,60)):
            tag=rng.choice(['set','set','contains','save','saved','bits'])
            if tag=='set':ops.append(op(tag,section=rng.choice(list(range(20))+[-1,-2147483648,2147483647]),**({'on':bool(rng.randrange(2))} if rng.randrange(2) else {})))
            elif tag=='contains':ops.append(op(tag,section=rng.randrange(-2,22)))
            else:ops.append(op(tag))
        add(f'state-generated-{i}',dict(kind='bits',value=rng.getrandbits(64)),ops)
    add('max-stack',default,[op('drill',layers=[0]+[4]*4094+[2],start=0,must_cut=4),op('drill',layers=[0]+[4]*4094+[2],start=2,must_cut=4)])
    add('max-operations',default,[op('set',section=i%18,on=bool(i%2)) for i in range(2048)])
    return ''.join(json.dumps(row,separators=(',',':'))+'\n' for row in rows)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args();data=cases().encode()
    if a.check:
        if CASE.read_bytes()!=data:raise SystemExit('fabrication corpus differs from generator')
    else:CASE.write_bytes(data)
    print(len(data.splitlines()),'fixed-seed public programs')
if __name__=='__main__':main()
