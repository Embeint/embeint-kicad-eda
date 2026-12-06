#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public routing geometry, with undefined/malformed inputs in separate controls."""
import argparse,itertools,json,random
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='libs.kimath.src.geometry.direction_45.application.ui.p001'
CASES=ROOT/'port/cases'/(UNIT+'.jsonl')
CONTROLS=ROOT/'port/oracle/fixtures/direction45-controls.jsonl'
LO,HI=-(1<<31),(1<<31)-1

def generate():
    cases=[];controls=[]
    def add(name,data):cases.append(dict(unit=UNIT,case=name,input=data))
    def refuse(name,data,message='undefined initial trace operation'):
        controls.append(dict(request=dict(unit=UNIT,case=name,input=data),error=dict(kind='invalid_input',message=message)))
    for i,(p0,p1) in enumerate([([0,0],[0,0]),([7,-11],[7,-11]),([0,0],[100,0]),([0,0],[0,-100]),([0,0],[30,-30]),([0,0],[20,10])]):
        add(f'default-{i}',dict(p0=p0,p1=p1))
        add(f'bool-default-{i}',dict(p0=p0,p1=p1,start_diagonal=True))
    dirs=[-1,0,1,2,3,4,5,6,7,8,-3,LO,HI]
    modes=[LO,-7,-1,0,1,2,3,4,HI]
    # Every mode/direction, all quadrants, positive/negative tangents, and square 90-degree arcs.
    for i,(direction,start,mode,dims,signs) in enumerate(itertools.product(dirs,[False,True],modes,[(0,0),(10,0),(0,10),(10,10),(17,5),(9,5),(5,17),(5,9)],[(1,1),(-1,1),(1,-1),(-1,-1)])):
        x,y=dims;sx,sy=signs
        add(f'matrix-{i}',dict(direction=direction,start_diagonal=start,mode=mode,p0=[7,-11],p1=[7+sx*x,-11+sy*y]))
    rng=random.Random(0xD1744517)
    for i in range(500):
        p0=[rng.randrange(-100000,100001),rng.randrange(-100000,100001)]
        p1=[p0[0]+rng.randrange(-1000000,1000001),p0[1]+rng.randrange(-1000000,1000001)]
        add(f'random-{i}',dict(direction=rng.choice(dirs),start_diagonal=bool(rng.getrandbits(1)),mode=rng.randrange(4),p0=p0,p1=p1))
    # Pinpoint integer rounding and endpoint tangency changes near small fillets.
    for i in range(400):
        w=rng.randrange(1,200);h=rng.randrange(1,200)
        add(f'tangency-{i}',dict(p0=[rng.randrange(-20,21),rng.randrange(-20,21)],p1=[w,h],mode=rng.choice([1,3]),start_diagonal=bool(rng.getrandbits(1))))
    # Full signed range is accepted wherever the reached source operations are defined.
    pairs=[([LO,LO],[-1,-1]),([0,0],[HI,HI]),([HI,HI],[0,0]),([LO,10],[-1,10]),([HI,-10],[0,-10])]
    for i,(p0,p1) in enumerate(pairs):
        for mode in [0,1,2,3,4,LO,HI]:
            # Rounded90 on a full-range square can overflow in dependency construction;
            # that domain is exercised separately after genuine preflight classification.
            if mode==3 and p0[0]!=p1[0] and p0[1]!=p1[1]:continue
            add(f'int-boundary-{i}-{mode}',dict(p0=p0,p1=p1,mode=mode))
    for i,(p0,p1) in enumerate([([LO,0],[HI,0]),([0,0],[LO,0]),([0,LO],[0,HI]),([0,0],[0,LO]),([LO,LO],[HI,HI]),([HI,HI],[LO,LO])]):
        for mode in [0,1,2,3,HI]:
            refuse(f'int-overflow-{i}-{mode}',dict(p0=p0,p1=p1,mode=mode))
    invalid=[({},'unexpected or missing field'),({'p0':[],'p1':[0,0]},'expected point'),({'p0':[True,0],'p1':[0,0]},'integer out of range'),
             ({'p0':[HI+1,0],'p1':[0,0]},'integer out of range'),({'p0':[0,0],'p1':[1,2],'mode':1.0},'integer out of range'),
             ({'p0':[0,0],'p1':[1,2],'direction':True},'integer out of range'),({'p0':[0,0],'p1':[1,2],'start_diagonal':1},'expected bool: start_diagonal'),
             ({'p0':[0,0],'p1':[1,2],'diagnostic_host':0},'expected bool: diagnostic_host'),({'p0':[0,0],'p1':[1,2],'extra':0},'unexpected or missing field')]
    for i,(data,error) in enumerate(invalid):refuse(f'malformed-{i}',data,error)
    assert len({c['case'] for c in cases})==len(cases)
    assert len({c['request']['case'] for c in controls})==len(controls)
    return cases,controls

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    cases,controls=generate()
    for path,rows in [(CASES,cases),(CONTROLS,controls)]:
        data=''.join(json.dumps(r,separators=(',',':'))+'\n' for r in rows).encode()
        if a.check:assert path.read_bytes()==data,path
        else:path.write_bytes(data)
    print(f'{len(cases)} public cases, {len(controls)} separate controls')
if __name__=='__main__':main()
