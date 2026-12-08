#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed U3D programs: public defined results and separate harness controls."""
import argparse
import json
from pathlib import Path
import random
ROOT=Path(__file__).resolve().parents[2]
UNIT='pcbnew.exporters.u3d.application.pure.p001'

def request(case,kind,steps):return dict(unit=UNIT,case=case,input=dict(kind=kind,steps=steps))
def op(name,value):return dict(op=name,value=value)

def outputs():
    rows=[];controls=[];rng=random.Random(0x553344)
    def add(case,kind,steps):rows.append(request(case,kind,steps))
    add('empty-writer','writer',[dict(op='count'),dict(op='block'),dict(op='block')])
    add('writer-source-constructor','writer_init',[])
    for kind,width in [('u8',8),('u16',16),('u32',32),('u64',64),('f32',32),('f64',64)]:
        values=[0,1,(1<<width)-1,1<<(width-1),(1<<(width-1))-1]
        if kind.startswith('f'):values += ([0x7f800000,0xff800000,0x7fc00001,0x7f800001,1,0x7fffff,0x800000] if width==32 else [0x7ff0000000000000,0xfff0000000000000,0x7ff8000000000001,0x7ff0000000000001,1,0xfffffffffffff,0x10000000000000])
        add('scalar-'+kind,'writer',[op(kind,v) for v in values]+[dict(op='block')])
    add('signed','writer',[op('i32',v) for v in [0,-1,1,-2147483648,2147483647]]+[dict(op='block')])
    for size in [0,1,2,3,4,31,32,33,65535,65536,65537,131072]:
        add(f'string-length-{size}','writer',[op('string',[(i*17)&255 for i in range(size)]),dict(op='block')])
    for context in [0,1,2,31,255,1023,1025,1026,1279,1280,17406,17407,17408,4294967295]:
        for width in [8,16,32]:
            maximum=(1<<width)-1
            values=[0,1,2,0,1,maximum,maximum,0]
            # Static intervals with values outside their alphabet still use the
            # genuine unsigned C++ operations; do not infer a format restriction.
            add(f'compressed-{context}-{width}','writer',[dict(op=f'compressed_u{width}',context=context,value=n) for n in values]+[dict(op='count'),dict(op='block'),dict(op='block'),op('u8',93),dict(op='block')])
    for index in range(350):
        steps=[]
        for _ in range(rng.randrange(1,50)):
            name=rng.choice(['u8','u16','u32','u64','i32','f32','f64','compressed_u8','compressed_u16','compressed_u32','align_byte','align_4byte','count'])
            if name.startswith('compressed_'):
                c=rng.choice([0,1,2,4,1023,1280,17406,17407,0xffffffff]);width=int(name[12:])
                n=rng.getrandbits(width) if c<1024 or c>=17407 else rng.randrange(min(c-1024,1<<width))
                steps.append(dict(op=name,context=c,value=n))
            elif name in ['align_byte','align_4byte','count']:steps.append(dict(op=name))
            elif name=='i32':steps.append(op(name,rng.randrange(-2147483648,2147483648)))
            else:steps.append(op(name,rng.getrandbits(int(name[1:]))))
        steps+=[dict(op='block')];add(f'mixed-{index:04}','writer',steps)
    # Boundary of the writer's 9208-word allocation and its exact resize branch.
    for n in [36820,36824,36828,36832,36836,36840]:add(f'growth-{n}','writer',[op('string',[i&255 for i in range(n)]),dict(op='block')])
    add('compressed-histogram-elephant','writer',[dict(op='compressed_u8',context=7,value=i%3) for i in range(9000)]+[dict(op='block')])
    for index in range(100):
        steps=[]
        for _ in range(20):
            name=rng.choice(['type','priority','data_size','metadata_size','data','metadata'])
            value=rng.getrandbits(32) if name in ['type','priority'] else rng.randrange(45) if name.endswith('_size') else [rng.getrandbits(32) for _ in range(rng.randrange(12))]
            steps.append(op(name,value))
        add(f'block-{index:04}','block',steps)
    for n in range(12):
        block=[op('type',0xffffff31),op('priority',0xffffffff),op('data_size',n),op('metadata_size',11-n),op('data',[0x01020304,0x8899aabb,0xffeeddcc]),op('metadata',[1,2,3])]
        add(f'embedded-{n}','writer',[op('u8',0xaf),op('data_block',block),dict(op='block')])
    contexts=[0,1,2,1023,1024,1025,17406,17407,0xffffffff]
    symbols=[0,1,2,31,32,33,255,65533,65534,65535,0xffffffff]
    for context in contexts:
        steps=[]
        for symbol in symbols:
            steps += [dict(op=name,context=context,symbol=symbol) for name in ['frequency','cumulative','total','from_frequency','add','frequency','cumulative','total','from_frequency']]
        add(f'context-{context}','context',steps)
    steps=[dict(op='add',context=1,symbol=(i%7)) for i in range(9000)]
    steps += [dict(op=name,context=1,symbol=s) for s in range(40) for name in ['frequency','cumulative','total','from_frequency']]
    add('histogram-elephant-rescale','context',steps)
    palette=[[0,0,0,0],[0x80000000,0,0,0],[0x3f800000]*4,[0x7f800000,0xff800000,1,0x800000],[0xbf800000,0x3f000000,0,1]]
    for index in range(100):
        steps=[dict(op='coords',count=1),dict(op='indices',count=1)]
        for _ in range(30):steps.append(dict(op=rng.choice(['diffuse','specular','hash']),color=rng.choice(palette)))
        steps += [dict(op='coords',count=0),dict(op='coords',count=2),dict(op='indices',count=0)]
        add(f'mesh-{index:04}','mesh',steps)
    add('hash-nan-payloads','mesh',[dict(op='hash',color=[n,n,n,n]) for n in [0x7fc00001,0x7fffffff,0xffc00000,0x7f800001]])
    # Append successful non-growing symbol values near the aggregate histogram cap.
    for value in [65502,65503,65517,65518,65532,65533]:
        add(f'histogram-cap-no-resize-{value}','writer',
            [dict(op='compressed_u32',context=i,value=65502) for i in range(1,17)]
            +[dict(op='compressed_u32',context=i,value=value) for i in [1,2]]+[dict(op='count')])
    for case,kind,steps in [
        ('zero-static','writer',[dict(op='compressed_u32',context=1024,value=0)]),
        ('short-block','writer',[op('data_block',[op('data_size',9),op('data',[])])]),
        ('nan-key','mesh',[dict(op='diffuse',color=[0x7fc00001,0,0,0])]),
        ('oversize-block','block',[op('data_size',0xffffffff)]),
        ('histogram-budget','context',[dict(op='add',context=i,symbol=65534) for i in range(1,18)]),
        ('mesh-output-budget','mesh',[dict(op='diffuse',color=[i,0,0,0]) for i in range(2048)]),
    ]:controls.append(request(case,kind,steps))
    return {ROOT/f'port/cases/{UNIT}.jsonl':rows,ROOT/'port/controls/u3d.jsonl':controls}

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    for path,rows in outputs().items():
        data=''.join(json.dumps(v,separators=(',',':'),allow_nan=False)+'\n' for v in rows).encode()
        if a.check:
            if not path.exists() or path.read_bytes()!=data:raise SystemExit(f'fixture drift: {path}')
        else:path.parent.mkdir(exist_ok=True);path.write_bytes(data)
        print(path.name,len(rows))
if __name__=='__main__':main()
