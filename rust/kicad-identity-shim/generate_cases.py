#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public descriptor snapshots, exact scores and reconciliation programs."""
import argparse,copy,json,random,struct
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='common.diff_merge.application.thin.replacement.p001'
CASE=ROOT/'port/cases'/f'{UNIT}.jsonl'
def bits(n):return struct.pack('>d',n).hex()
def uid(n):return list(n.to_bytes(16,'little'))
def config(threshold=0.85,similarity=True,duplicates=True,tolerance=0):return dict(threshold=bits(threshold),similarity=similarity,duplicates=duplicates,tolerance=tolerance)
def item(n=1,ty=None,pos=None,box=None,props=None,path=None):
    return dict(id=[uid(n)] if path is None else path,type=[65] if ty is None else ty,position=[0,0] if pos is None else pos,bbox=box,props=[] if props is None else props)
def prop(name=None,value=None):return dict(name=[] if name is None else name,value=[] if value is None else value)
def box(x=0,y=0,w=0,h=0):return dict(origin=[x,y],size=[w,h])
def cases():
    rows=[]
    def add(name,a,b,op='reconcile',cfg=None,updates=None):rows.append(dict(unit=UNIT,case=name,input=dict(op=op,config=cfg,updates=[] if updates is None else updates,a=copy.deepcopy(a),b=copy.deepcopy(b))))
    add('empty',[],[]);add('one-sided-a',[item()],[]);add('one-sided-b',[],[item()])
    add('direct-ignores-properties',[item(1)],[item(1,ty=[66],pos=[123,456],props=[prop([77],[255])])])
    add('empty-path-direct',[item(path=[])],[item(path=[])])
    add('path-length-order',[item(path=[uid(255)]),item(path=[uid(0),uid(0)]),item(path=[])],[],cfg=config(similarity=False))
    add('tie-input-order',[item(9),item(1)],[item(8),item(2)],cfg=config(threshold=0.6))
    add('tie-reversed-input',[item(1),item(9)],[item(8),item(2)],cfg=config(threshold=0.6))
    for detect in (False,True):
        add('duplicates-'+str(detect),[item(4),item(2),item(4,ty=[66]),item(2),item(4)],[item(4),item(3),item(3)],cfg=config(threshold=0.0,duplicates=detect))
    for pa,pb in (([],[]),([prop()],[prop()]),([prop(),prop()],[prop()]),([prop()],[prop(),prop()]),([prop([1],[0,255])],[prop([1],[0,255])]),([prop([1],[0])],[prop([1],[0,0])])):
        for samepos in (False,True):
            for samebox in (False,True):
                add('score-properties-'+str(len(rows)),[item(props=pa)],[item(2,pos=[0,0] if samepos else [10,20],box=None if samebox else box(100,100,5,6),props=pb)],op='score')
    for tolerance in (0,1,2,2147483647,4294967295):
        for x,y in ((0,0),(1,-1),(2,2),(-2147483648,2147483647),(2147483647,-2147483648)):
            add('tolerance-'+str(len(rows)),[item(pos=[-2147483648,2147483647],box=box(x,y,-7,9))],[item(2,pos=[2147483647,-2147483648],box=box(0,0,-7,9))],op='score',cfg=config(tolerance=tolerance))
    for length in range(1,16):
        for matches in range(length+1):
            pa=[prop([i%4],[i%256]) for i in range(length)]
            pb=pa[:matches]+[prop([99],[255])]
            add(f'ratio-{length}-{matches}',[item(props=pa)],[item(2,props=pb)],op='score')
    for threshold in (-float('inf'),-1.0,-0.0,0.0,0.4,0.6,0.6000000000000001,0.85,1.0,1.0000000000000002,float('inf')):
        add('threshold-'+bits(threshold),[item(1),item(2,ty=[66])],[item(3),item(4,ty=[67])],cfg=config(threshold=threshold))
    for h in ('7ff80000000000aa','fff80000000000bb','7ff0000000000001','fff0000000000001'):
        c=config();c['threshold']=h;add('nan-threshold-'+h,[item(1),item(2)],[item(3),item(4)],cfg=c)
    add('config-history',[],[],updates=[config(-0.0,False,False,4294967295),config(float('inf')),config(0.6)])
    bad=box(0,0,-9223372036854775808,0)
    add('unconsumed-bbox-type',[item(1,box=bad)],[item(2,ty=[66])],op='score')
    add('unconsumed-bbox-direct',[item(1,box=bad)],[item(1)])
    add('unconsumed-bbox-disabled',[item(1,box=bad)],[item(2)],cfg=config(similarity=False))
    add('unconsumed-bbox-duplicate',[item(1,box=bad),item(1)],[item(2)])
    add('unconsumed-bbox-one-sided',[item(1,box=bad)],[])
    add('unconsumed-bbox-later-duplicate',[item(1),item(1,box=bad)],[item(2)],cfg=config(duplicates=False))
    add('unconsumed-end-origin',[item(1,box=box(2147483647,0,9223372036854775807,0))],[item(2)],op='score',cfg=config(tolerance=1))
    add('unconsumed-end-zero-tolerance',[item(1,box=box(2147483647,0,9223372036854775807,0))],[item(2)],op='score')
    for ty in ([],[0],[0,65],[-1,0],[2147483647,-2147483648],[0xd800,0x110000]):
        add('wide-type-'+str(len(rows)),[item(1,ty=ty)],[item(2,ty=ty)],cfg=config(threshold=0.6))
    rng=random.Random(0x1871DE17)
    for i in range(1000):
        def snapshot():
            out=[]
            for _ in range(rng.randrange(10)):
                path=[uid(rng.randrange(12)) for _ in range(rng.randrange(4))]
                props=[prop([rng.choice([-1,0,65,66])], [rng.randrange(4)]) for _ in range(rng.randrange(6))]
                bbox=None if rng.randrange(4)==0 else box(rng.randrange(-4,5),rng.randrange(-4,5),rng.randrange(-4,5),rng.randrange(-4,5))
                out.append(item(path=path,ty=rng.choice([[],[65],[66],[0,65],[-1]]),pos=[rng.randrange(-3,4),rng.randrange(-3,4)],box=bbox,props=props))
            return out
        c=config(rng.choice([-1.0,0.0,0.2,0.4,0.6,0.6000000000000001,0.85,1.0]),bool(rng.randrange(2)),bool(rng.randrange(2)),rng.choice([0,1,2,4294967295]))
        add(f'reconcile-generated-{i:04}',snapshot(),snapshot(),cfg=c)
    for i in range(500):
        pa=[prop([rng.randrange(5)],[rng.randrange(6),0,255]) for _ in range(rng.randrange(25))]
        pb=[prop([rng.randrange(5)],[rng.randrange(6),0,255]) for _ in range(rng.randrange(25))]
        add(f'score-generated-{i:04}',[item(1,props=pa,box=box(5,-9,-10,7))],[item(2,props=pb,box=box(-5,-9,10,7))],op='score',cfg=config(tolerance=rng.choice([0,1,10])))
    add('max-descriptors-direct',[item(i) for i in range(256)],[item(i,ty=[66]) for i in reversed(range(256))])
    add('max-descriptors-similarity',[item(i) for i in range(256)],[item(i+1000) for i in range(256)],cfg=config(threshold=0.6))
    add('max-path',[item(path=[uid(i) for i in range(64)])],[item(path=[uid(i) for i in range(64)])])
    add('max-properties',[item(1,props=[prop([i],[i%256]) for i in range(128)])],[item(2,props=[prop([i],[i%256]) for i in reversed(range(128))])],op='score')
    add('max-config-updates',[],[],updates=[config(i/16, bool(i%2),bool((i//2)%2),i) for i in range(16)])
    add('all-wide-and-byte-values',[item(1,ty=list(range(-128,128)),props=[prop(list(range(-128,128)),list(range(256)))])],[item(2,ty=list(range(-128,128)),props=[prop(list(range(-128,128)),list(range(256)))])],op='score')
    add('uuid-byte-order',[item(path=[uid(1<<bit)]) for bit in range(128)],[],cfg=config(similarity=False))
    return ''.join(json.dumps(row,separators=(',',':'))+'\n' for row in rows)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args();data=cases().encode()
    if a.check:
        if CASE.read_bytes()!=data:raise SystemExit('identity corpus differs from generator')
    else:CASE.write_bytes(data)
    print(len(data.splitlines()),'fixed-seed public programs')
if __name__=='__main__':main()
