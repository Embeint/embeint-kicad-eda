#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Stateful fixed-seed construction programs and precise separate source-domain controls."""
import argparse
import copy
import json
import random
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='common.preview_items.application.pure.p001'
MIN,MAX=-2**31,2**31-1


def initial(step=0,points=None):
    return dict(step=step,changed=True,last=[7,-9],points=points or [[1,2],[3,4],[5,6],[7,8]])


def undefined(v):
    """Only classify reached UB; never generate expected numerical/state replies."""
    f=copy.deepcopy(v.get('initial',dict(step=0,changed=False,last=[0,0],points=[[0,0]]*4)))
    step=f['step'];last=f['last'];points=f['points']

    def accept(p):
        nonlocal points
        if step==0: points=[p[:],p[:],p[:],p[:]];return True
        if step==1: points[1:]=[p[:],p[:],p[:]];return True
        if step==2: points[2:]=[p[:],p[:]];return points[2]!=points[0]
        if step==3: points[3]=p[:];return True
        return False

    for s in v['steps']:
        op=s['op']
        if op=='add':
            last=s['point'][:];accepted=accept(last)
            if s['lock']:
                if step==MIN and not accepted:return True
                step=max(0,min(4,step+(1 if accepted else -1)))
        elif op=='accept':accept(s['point'])
        elif op=='remove':
            if step==MIN:return True
            step=max(0,min(4,step-1));accept(last)
        elif op=='reset':step=0;last=[0,0]
        elif op=='step' and not 0<=step<=7:return True
        elif op=='control_c2':
            d=[points[3][i]-points[2][i] for i in range(2)]
            r=[points[2][i]-d[i] for i in range(2)]
            if any(not MIN<=x<=MAX for x in d+r):return True
    return False


def generate():
    cases=[];controls=[]
    def add(value):
        error='undefined bezier manager operation' if undefined(value) else None
        name=('control-' if error else 'bezier-')+str(len(controls) if error else len(cases))
        request=dict(unit=UNIT,case=name,input=value)
        if error:controls.append(dict(request=request,error=dict(kind='invalid_input',message=error)))
        else:cases.append(request)
    def program(steps,f=None):return dict(steps=steps,**({'initial':f} if f is not None else {}))
    add(program([]))
    add(program([dict(op='add',point=p,lock=True) for p in [[1,2],[3,4],[5,6],[7,8],[9,10]]]
                +[dict(op=x) for x in ['start','control_c1','end','control_c2','step','remove','clear_changed','reset','state']]))
    add(program([dict(op='add',point=p,lock=True) for p in [[1,2],[3,4],[1,2],[5,6],[7,8]]]))
    steps=[MIN,MIN+1,-1,0,1,2,3,4,5,6,7,8,MAX]
    points=[[MIN,MIN],[MIN,MAX],[-1,0],[0,0],[1,-1],[MAX,MIN],[MAX,MAX]]
    for step in steps:
        for p in points:
            for op in ['accept','add']:
                for lock in [False,True]:
                    s=dict(op=op,point=p,**({'lock':lock} if op=='add' else {}))
                    add(program([s,dict(op='state')],initial(step)))
            for op in ['remove','reset','step','clear_changed']:
                add(program([dict(op=op),dict(op='state')],initial(step)))
    for end in points:
        for c2 in points:
            add(program([dict(op='control_c2')],initial(3,[[0,0],[1,1],end,c2])))
            # Raw state/acceptance remains defined even if a subsequent getter would overflow.
            add(program([dict(op='accept',point=c2),dict(op='state')],initial(3,[[0,0],[1,1],end,[0,0]])))
    rng=random.Random(0x17920261207)
    for i in range(500):
        f=initial(rng.choice(steps),[rng.choice(points)[:] for _ in range(4)]) if i%3 else None
        commands=[]
        for _ in range(rng.randint(1,40)):
            op=rng.choice(['add','add','accept','remove','reset','clear_changed','state','step','start','control_c1','end','control_c2'])
            s=dict(op=op)
            if op in ['add','accept']:s['point']=[rng.randint(-1000,1000) for _ in range(2)] if rng.randrange(2) else rng.choice(points)[:]
            if op=='add':s['lock']=bool(rng.randrange(2))
            commands.append(s)
        add(program(commands,f))
    add(program([dict(op='add',point=[i,-i],lock=bool(i%2)) for i in range(256)]))
    bad=[({},'unexpected or missing field'),({'steps':None},'expected steps'),
         ({'steps':[dict(op='state')]*257},'too many steps'),
         ({'steps':[None]},'expected string: op'),({'steps':[dict(op='unknown')]},'unknown operation'),
         ({'steps':[dict(op='add',point=[0,0])]},'unexpected or missing field'),
         ({'steps':[dict(op='add',point=[0],lock=True)]},'expected point'),
         ({'steps':[dict(op='add',point=[0,0],lock=1)]},'expected bool'),
         ({'steps':[dict(op='accept',point=[MAX+1,0])]},'integer out of range'),
         ({'steps':[],'initial':{}},'unexpected or missing field'),
         ({'steps':[],'initial':initial()|{'points':[]}},'expected four points')]
    for value,message in bad:
        controls.append(dict(request=dict(unit=UNIT,case='malformed-'+str(len(controls)),input=value),error=dict(kind='invalid_input',message=message)))
    return cases,controls


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    for path,rows in zip([ROOT/'port/cases'/(UNIT+'.jsonl'),ROOT/'port/oracle/fixtures/bezier-manager-controls.jsonl'],generate()):
        raw=''.join(json.dumps(r,separators=(',',':'))+'\n' for r in rows)
        if a.check:assert path.read_bytes()==raw.encode(),path
        else:path.write_text(raw,newline='\n')
        print(path.name,len(rows))


if __name__=='__main__':main()
