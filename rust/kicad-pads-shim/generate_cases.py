#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public PADS mapping and unit-state programs, with raw bytes/double bits."""
import argparse,json,random,struct
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='common.io.pads.application.pure.p001'
CASE=ROOT/'port/cases'/f'{UNIT}.jsonl'
def bits(n): return struct.pack('>d',n).hex()
def text(s): return list(s.encode('ascii'))
def op(tag,**kw): return dict(op=tag,**kw)
def convert(n): return op('convert',bits=bits(n))
def cases():
    rows=[]
    def add(name,ops): rows.append(dict(unit=UNIT,case=name,input=dict(ops=ops)))
    add('default', [op('state'),op('mappings'),convert(1),convert(-1)])
    aliases=['ref.des.','ref des','ref-des','refdes','reference','part type','part-type','parttype','value','part_type','pcb decal','pcb_decal','decal','footprint','pattern','datasheet','data sheet','spec','specification','part number','part_number','partnumber','pn','mpn','mfr part number','mfr_part_number','manufacturer','mfr','mfg','vendor']
    for i,s in enumerate(aliases+['','Reference','Value','Footprint','Datasheet','MPN','Manufacturer',' REF DES ','refdes\0',' x ']):
        for j,t in enumerate((s,s.upper(),s.title())):
            add(f'alias-{i}-{j}',[op('map',name=text(t)),op('mappings')])
    # Every byte, including high bytes/NUL, is legal std::string content.
    add('all-bytes',[op('map',name=list(range(256))),op('add',name=list(range(256)),field=list(reversed(range(256)))),op('map',name=list(range(256))),op('mappings')])
    for name in ('refdes','zz','a','\0',''):
        add('custom-'+str(len(rows)),[op('add',name=text(name),field=text('Reference')),op('map',name=text(name.upper())),op('add',name=text(name.upper()),field=[]),op('map',name=text(name)),op('mappings')])
    add('custom-order',[*[op('add',name=[b],field=[b]) for b in (255,0,128,65,97,90,122,32)],op('mappings')])
    codes=['M','m','D','d','MILS','mils','MIL','mil','MM','mm','METRIC','metric','I','i','INCHES','inches','INCH','inch','N','n','','Mm','Mil','Metric','Inches',' M','M ','MM\0','n\0']
    for i,code in enumerate(codes):
        add(f'code-{i}',[op('code',text=text(code)),op('push',text=text(code)),convert(1),op('pop'),op('pop')])
    headers=['BASIC','basic','MILS','mils','METRIC','metric','INCHES','inches','Basic','Mils','Metric','Inches','','basic METRIC','METRIC MILS BASIC','inches metric mils','\0MILS\0','-BASIC-test']
    for i,header in enumerate(headers):
        add(f'header-{i}',[op('push',text=text('MM')),op('scale',bits=bits(3.5)),op('header',text=text(header)),convert(-1.5),op('pop'),convert(1.5)])
    for unit in (-2147483648,-1,0,1,2,3,2147483647):
        add(f'unit-{unit}',[op('base',unit=unit),convert(1),op('basic',enabled=True),op('scale',bits=bits(7)),op('basic',enabled=False),convert(1),op('push',text=text('I')),op('base',unit=unit),op('pop'),convert(-1)])
    for i,scale in enumerate((0.0,-0.0,1.0,-1.0,0.5,2/3,25400.0,1e-300,1e300)):
        values=[0.0,-0.0,0.5,-0.5,1.5,-1.5,0.49999999999999994,-0.49999999999999994,123.25,-123.25]
        if abs(scale)<1e100:
            add(f'scale-round-{i}',[op('scale',bits=bits(scale)),op('basic',enabled=True),*[convert(n) for n in values],op('push',text=text('MM')),convert(1),op('basic',enabled=False),convert(1),op('basic',enabled=True),convert(1)])
        else: add(f'scale-store-{i}',[op('scale',bits=bits(scale)),op('basic',enabled=True),op('state'),op('basic',enabled=False),convert(1)])
    for h in ('7ff0000000000000','fff0000000000000','7ff80000000000aa','fff00000000000bb','0000000000000001','8000000000000001'):
        add('scale-bits-'+h,[op('scale',bits=h),op('state'),convert(1),op('basic',enabled=True),op('state'),op('basic',enabled=False),convert(1)])
    for n in (-9223372036854775808.0,9223372036854774784.0,-9223372036854774784.0):
        add('int64-'+bits(n),[op('scale',bits=bits(1)),op('basic',enabled=True),convert(n)])
    rng=random.Random(0x50414453)
    for i in range(1000):
        ops=[]
        for _ in range(rng.randrange(4,26)):
            kind=rng.randrange(11)
            if kind==0: ops.append(op('base',unit=rng.choice([-1,0,1,2,3])))
            elif kind==1: ops.append(op('basic',enabled=bool(rng.randrange(2))))
            elif kind==2: ops.append(op('scale',bits=bits(rng.choice([0.0,-0.0,2/3,0.1,-1.0,25400.0,1e-100]))))
            elif kind==3: ops.append(op('header',text=text(rng.choice(headers))))
            elif kind==4: ops.append(op('push',text=text(rng.choice(codes))))
            elif kind==5: ops.append(op('pop'))
            elif kind==6: ops.append(convert(rng.uniform(-1e6,1e6)))
            elif kind==7: ops.append(op('map',name=text(rng.choice(aliases+['unknown','REFDES','\0']))))
            elif kind==8: ops.append(op('add',name=text(rng.choice(aliases)),field=text(rng.choice(['Reference','Value','Footprint','new','']))))
            elif kind==9: ops.append(op('code',text=text(rng.choice(codes))))
            else: ops.append(op('mappings'))
        add(f'random-{i:04}',ops)
    add('deep-overrides',[*[op('push',text=text(codes[i%18])) for i in range(256)],op('basic',enabled=True),*[op('pop') for _ in range(257)],op('basic',enabled=False),convert(1)])
    add('long-strings',[op('add',name=[65]*16384,field=list(range(256))*64),op('map',name=[97]*16384)])
    return ''.join(json.dumps(row,separators=(',',':'))+'\n' for row in rows)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args();data=cases().encode()
    if a.check:
        if CASE.read_bytes()!=data: raise SystemExit('PADS corpus differs from generator')
    else: CASE.write_bytes(data)
    print(len(data.splitlines()),'fixed-seed public programs')
if __name__=='__main__': main()
