#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public fixed-seed header/identity fixtures; refusals are a separate control stream."""
import argparse,copy,itertools,json,random,struct
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='libs.kimath.include.geometry.application.pure.p002'
CASES=ROOT/'port/cases'/(UNIT+'.jsonl')
CONTROLS=ROOT/'port/oracle/fixtures/geometry-pure-p002-controls.jsonl'
LO,HI=-(1<<31),(1<<31)-1
def f(x):return struct.pack('>d',x).hex()
def ring(points,**extra):
    n=len(points);return [dict(i=i,x=f(x),y=f(y),prev=(i+n-1)%n,next=(i+1)%n,z=i+1,**extra) for i,(x,y) in enumerate(points)]
def followup(name):return dict(unit=UNIT,case=name+'-followup',input=dict(op='typed',point=[1,2],types=3,other_point=[1,2],other_types=3))
def generate():
    cases=[];controls=[]
    def add(name,data):cases.append(dict(unit=UNIT,case=name,input=data))
    def refuse(name,data,message='undefined geometry header operation',rust_unported=None):
        c=dict(request=dict(unit=UNIT,case=name,input=data),error=dict(kind='invalid_input',message=message))
        if rust_unported:c['rust_unported']=rust_unported
        controls.append(c)
    rng=random.Random(0x175002)
    for i,t in enumerate([LO,-1,0,1,2,3,4,8,16,32,64,127,128,HI]):
        for same in [True,False]:add(f'typed-{i}-{int(same)}',dict(op='typed',point=[LO,HI],types=t,other_point=[LO,HI],other_types=t if same else t^1))
    for i,(a,b,base,same) in enumerate(itertools.product([[0,0],[10,0],[0,-10],[9,9],[-7,5]],[[0,0],[1,0],[0,-1],[-1,1]],[[0,0],[3,-2]],[False,True])):
        add(f'direction-{i}',dict(op='direction',scalar='i32',a=a,b=b,**{'from':base},same=same))
    special=[f(0.),f(-0.),f(1.),f(-1.),f(float('inf')),f(-float('inf')),'7ff80000000000aa','fff00000000000bb',f(1e300),f(1e-300)]
    for i in range(200):
        p=lambda:[rng.choice(special),rng.choice(special)]
        add(f'double-direction-{i}',dict(op='direction',scalar='f64',a=p(),b=p(),**{'from':p()},same=bool(i%2)))
    add('roundrect-default',dict(op='roundrect'))
    for i in range(40):
        add(f'roundrect-source-constructor-{i}',dict(op='roundrect',rect=[rng.randrange(-100,101),rng.randrange(-100,101),rng.randrange(-50,51),rng.randrange(-50,51)],radius=rng.randrange(-100,101),normalize=bool(i%2)))
    for i in range(100):
        add(f'null-{i}',dict(op='null',move=[rng.choice([LO,HI,0]),rng.choice([LO,HI,0])],angle=rng.choice(special),center=[LO,HI],clearance=rng.choice([LO,-1,0,HI]),segment=[[LO,HI],[HI,LO]],actual=rng.randrange(LO,HI+1),location=[rng.randrange(LO,HI+1),rng.randrange(LO,HI+1)],polygon=[[0,0],[10,0],[0,10]][:i%4],error_loc=i%2))
    for i in range(250):
        add(f'transform-setters-{i}',dict(op='transform',translate=[rng.randrange(-100,101),rng.randrange(-100,101)],rotate=rng.choice(special),scales=[rng.choice(special),rng.choice(special)],set_translate=[rng.choice([LO,0,HI]),rng.choice([LO,0,HI])],set_rotate=rng.choice(special),set_scales=[rng.choice(special),rng.choice(special)],point=[rng.randrange(-100,101),rng.randrange(-100,101)]))
    for i in range(100):
        segments=[[[rng.randrange(-100,101),rng.randrange(-100,101)],[rng.randrange(-100,101),rng.randrange(-100,101)]] for _ in range(rng.choice([0,1,2,15,16,17,32,65,128,256]))]
        if i%10==0:segments += [[[LO,HI],[HI,LO]]][:256-len(segments)]
        queries=[dict(segment=[[rng.randrange(-100,101),rng.randrange(-100,101)],[rng.randrange(-100,101),rng.randrange(-100,101)]],padding=rng.choice([LO,-1,0,1,50,HI]),stop=rng.choice([0,1,3,1000])) for _ in range(8)]
        add(f'segment-snapshot-{i}',dict(op='segments',segments=segments,queries=queries,lookup=rng.randrange(len(segments)) if segments else None))
    for i in range(40):
        data=dict(op='write',points=[[rng.randrange(-100,101),rng.randrange(-100,101)] for _ in range(i%8)],closed=bool(i%2))
        if i%3:data['name']=['','route','n\0suffix'][i%3]
        if i%4:data['group']=['','test','g\0x','<noname>'][i%4]
        add(f'write-reference-{i}',data)
    for n in [1,2,3,4,16,17,32,64,128]:
        points=[(rng.randrange(-10,11),rng.randrange(-10,11)) for _ in range(n)]
        for action in ['construct','equal','triangle','remove','z_sort','area','update_list']:
            data=dict(op='vertices',vertices=ring(points,parent=0,user=0),action=action,start=0,level=rng.choice([LO,-7,0,3,HI]))
            if action=='equal':data['other']=n-1
            if action=='triangle':data['triangle']=[0,n//2,n-1]
            add(f'vertex-{action}-{n}',data)
        data=dict(op='vertices',vertices=ring(points,parent=1),action='area',start=n-1,end=n//2)
        add(f'vertex-partial-area-{n}',data)
    # Enough comparator ties to cross GNU introsort's threshold; identity order is observed.
    for n in [16,17,32,64,128]:
        vertices=ring([(0,0)]*n,parent=1,user=42)
        for row in vertices:row.update(i=0,z=0,blocker=0,reflex=True)
        add(f'vertex-sort-ties-{n}',dict(op='vertices',vertices=vertices,action='z_sort',start=n-1))
    for i in range(100):
        n=rng.randrange(1,20);points=[(rng.randrange(-50,51),rng.randrange(-50,51)) for _ in range(n)];vertices=ring(points,parent=i%2)
        if n>2 and i%2:vertices[1]['x']=vertices[2]['x'];vertices[1]['y']=vertices[2]['y']
        for row in vertices:row['z']=0 if i%3 else rng.randrange(5)
        add(f'vertex-update-{i}',dict(op='vertices',vertices=vertices,action='update_list',start=i%n))
    for i,(x,y) in enumerate(itertools.product(special,special)):
        vertices=ring([(0,0),(3,0),(0,3)],parent=0);vertices[1].update(x=x,y=y)
        add(f'vertex-fp-area-{i}',dict(op='vertices',vertices=vertices,action='area',start=0))
        add(f'vertex-fp-equality-{i}',dict(op='vertices',vertices=vertices,action='equal',start=1,other=1))
    for n in [1,3,17]:
        vertices=ring([(0,i) for i in range(n)],parent=None)
        for row in vertices:row.update(x='7ff80000000000aa',z=0)
        add(f'vertex-defined-nan-sort-{n}',dict(op='vertices',vertices=vertices,action='z_sort',start=0))
    # Defined self/neighbor alias combinations, independent of reciprocal polygon
    # links: remove only requires the two written neighbor objects to exist.
    for i in range(200):
        n=rng.randrange(1,9);vertices=ring([(j%3,j//3) for j in range(n)],parent=None,user=(1<<64)-1)
        for row in vertices:
            row.update(prev=rng.randrange(n),next=rng.randrange(n),prev_z=rng.choice([None,*range(n)]),next_z=rng.choice([None,*range(n)]),blocker=rng.choice([None,*range(n)]),reflex=bool(rng.getrandbits(1)))
        add(f'vertex-remove-alias-{i}',dict(op='vertices',vertices=vertices,action='remove',start=rng.randrange(n)))
    # zSort accepts null-terminated next lists; prev links are not read by it.
    for i in range(100):
        n=rng.randrange(1,40);vertices=ring([(rng.randrange(4),rng.randrange(4)) for _ in range(n)],parent=None)
        for j,row in enumerate(vertices):row.update(i=rng.randrange(4),z=rng.randrange(4),prev=rng.choice([None,*range(n)]),next=j+1 if j+1<n else None,prev_z=rng.choice([None,*range(n)]),next_z=rng.choice([None,*range(n)]),blocker=rng.choice([None,*range(n)]))
        add(f'vertex-sort-null-tail-{i}',dict(op='vertices',vertices=vertices,action='z_sort',start=rng.randrange(n)))
    for i in range(50):
        n=rng.randrange(1,16);vertices=ring([(rng.randrange(-100,101),rng.randrange(-100,101)) for _ in range(n)],parent=None)
        for row in vertices:row['prev']=rng.choice([None,*range(n)])
        add(f'vertex-area-unused-prev-{i}',dict(op='vertices',vertices=vertices,action='area',start=rng.randrange(n),end=rng.randrange(n)))
    for i,name in enumerate(['µ-route','α\0suffix','測定', 'x'*64]):
        add(f'write-reference-name-{i}',dict(op='write',points=[[0,0],[10,10]],closed=False,name=name,group=name))
    for value in [0,1,2,4,8,16,32,64,65,127]:
        add(f'point-enum-carrier-{value}',dict(op='typed',point=[0,0],types=HI,other_point=[0,0],other_types=HI,point_type=value))
    # Source wiring: retain every old request and add continuation-specific cases.
    for parent in [0,1]:
        vertices=ring([(-10,-20),(0,0),(10,20)],parent=parent)
        for row in vertices:row['z']=0;row['blocker']=1
        add(f'vertex-source-order-parent-{parent}',dict(op='vertices',vertices=vertices,action='update_list',start=1))
    vertices=ring([(float('inf'),-float('inf'))],parent=0)
    vertices[0]['z']=0
    add('vertex-source-order-infinity-clamp',dict(op='vertices',vertices=vertices,action='update_list',start=0))
    vertices=ring([(float('nan'),0)],parent=None)
    vertices[0]['z']=7
    add('vertex-source-cached-order-null-parent',dict(op='vertices',vertices=vertices,action='update_list',start=0))
    # Separate exact UB, liveness and malformed controls, each with a successful followup.
    refuse('direction-overflow',dict(op='direction',scalar='i32',a=[HI,0],b=[0,0],**{'from':[LO,0]},same=False))
    refuse('direction-dot-overflow',dict(op='direction',scalar='i32',a=[LO,LO],b=[LO,LO],**{'from':[0,0]},same=False))
    refuse('segment-bad-lookup',dict(op='segments',segments=[],queries=[],lookup=0))
    for action in ['area','remove']:
        refuse(f'vertex-null-{action}',dict(op='vertices',vertices=[dict(i=0,x=f(0),y=f(0))],action=action,start=0))
    vertices=ring([(0,0),(1,0),(2,0)]);vertices[0]['x']='7ff80000000000aa'
    refuse('vertex-invalid-nan-sort',dict(op='vertices',vertices=vertices,action='z_sort',start=0))
    # The z groups must match for NaN equivalence to violate transitivity.
    for row in controls[-1]['request']['input']['vertices']:row['z']=0
    vertices=ring([(0,0),(1,1),(2,2)]);vertices[0]['next']=1;vertices[1]['next']=2;vertices[2]['next']=1
    for action in ['area','z_sort']:refuse('vertex-loop-'+action,dict(op='vertices',vertices=copy.deepcopy(vertices),action=action,start=0),'nonterminating vertex traversal')
    vertices=ring([(0,0)],parent=None);vertices[0]['z']=0
    refuse('vertex-update-null-parent',dict(op='vertices',vertices=vertices,action='update_list',start=0))
    refuse('unknown-op',dict(op='bad'),'unknown operation')
    refuse('typed-extra',dict(op='typed',point=[0,0],types=0,other_point=[0,0],other_types=0,extra=0),'unexpected or missing field')
    refuse('invalid-hex-sign',dict(op='transform',translate=[0,0],rotate='+'+'0'*15,scales=[f(1),f(1)],set_translate=[0,0],set_rotate=f(0),set_scales=[f(1),f(1)],point=[0,0]),'expected binary64 hex')
    for value in [-1,128]:refuse(f'point-enum-outside-{value}',dict(op='typed',point=[0,0],types=HI,other_point=[0,0],other_types=HI,point_type=value))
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
    print(f'{len(cases)} public cases; {len(controls)} separate controls')
if __name__=='__main__':main()
