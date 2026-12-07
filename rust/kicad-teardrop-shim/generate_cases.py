#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public parameter, enum, exception and live-reference cases."""
import argparse
import json
from pathlib import Path
import random
import struct
UNIT='pcbnew.teardrop.application.pure.p001'
PATH=Path(__file__).resolve().parents[2]/'port/cases'/(UNIT+'.jsonl')
def bits(v): return struct.pack('>d',v).hex()
FLOATS=[bits(v) for v in [0.,-0.,.5,1.,.9,-1.,1e-300,-1e-300,1e300,-1e300,float('inf'),float('-inf')]]+[
    '0000000000000001','8000000000000001','000fffffffffffff','0010000000000000',
    '7fefffffffffffff','ffefffffffffffff','7ff0000000000001','fff0000000000001',
    '7ff8000000000000','fff8000000000000','7ff8123456789abc','fff8123456789abc']
INTS=[-2147483648,-2147483647,-1,0,1,1000000,2147483646,2147483647]
BOOLS=['curved_edges','enabled','allow_use_two_tracks','on_pads_in_zones']
FLAGS=['target_vias','target_pth_pads','target_smd_pads','target_track_to_track','use_round_shapes_only']

def requests():
    rows=[]
    def add(name,**value): rows.append(dict(unit=UNIT,case=name,input=value))
    for t in range(-4,4): add(f'target-name-{t}',op='target_name',target=t)
    for t in INTS+[-4,-3,-2,2,3,4]: add(f'type-{len(rows)}',op='type',value=t)
    names=[b'',b'td_round_shape',b'td_rect_shape',b'td_track_end']+[bytes([n]) for n in range(256)]
    for name in names[1:4]:
        names += [b' '+name,name+b' ',name+b'\0',b'\0'+name,name.upper()]
        for i in range(len(name)): names.append(name[:i]+bytes([name[i]^1])+name[i+1:])
    names += [bytes(range(256))*16]
    rng=random.Random(0x7EA2D20F)
    names += [rng.randbytes(rng.randrange(33)) for _ in range(512)]
    for i,name in enumerate(names): add(f'name-bytes-{i}',op='target_type',name_bytes=list(name))
    add('default-parameters',op='parameters')
    add('default-list',op='list')
    for field in ['best_length_ratio','best_width_ratio','width_to_size_filter_ratio']:
        for i,v in enumerate(FLOATS):
            add(f'field-{field}-{i}',op='parameters',initial={field:v},other={field:v})
            add(f'field-default-{field}-{i}',op='parameters',initial={field:v})
    for x in INTS:
        for y in INTS: add(f'size-{x}-{y}',op='parameters',calls=[dict(op='set_size',length=x,height=y)])
    add('ratio-defaults',op='parameters',initial=dict(best_length_ratio=bits(7.),best_width_ratio=bits(-9.)),calls=[dict(op='set_ratio',args=[])])
    for i,a in enumerate(FLOATS):
        add(f'ratio-one-{i}',op='parameters',initial=dict(best_width_ratio=bits(-7.)),calls=[dict(op='set_ratio',args=[a])])
        for j,b in enumerate(FLOATS):
            add(f'ratio-two-{i}-{j}',op='parameters',calls=[dict(op='set_ratio',args=[a,b])],other=dict(best_length_ratio=a,best_width_ratio=b))
    for mask in range(16):
        fields={f:bool(mask&(1<<i)) for i,f in enumerate(BOOLS)}
        add(f'boolean-equality-{mask}',op='parameters',initial=fields,other=fields)
        add(f'boolean-default-{mask}',op='parameters',initial=fields)
    for mask in range(32): add(f'list-flags-{mask}',op='list',flags={f:bool(mask&(1<<i)) for i,f in enumerate(FLAGS)})
    add('all-getters-and-exception-followups',op='list',calls=[dict(target=t,action=dict(op='get')) for t in [-4,0,-3,1,-2,2,-1,0,3,2]])
    add('live-parameters-and-default-ratio',op='list',calls=[
        dict(target=0,action=dict(op='set_size',length=-1,height=0)),
        dict(target=1,action=dict(op='set_size',length=11,height=22)),
        dict(target=2,action=dict(op='fields',values=dict(enabled=True,best_length_ratio='7ff0000000000001'))),
        dict(target=0,action=dict(op='set_ratio',args=[])),
        dict(target=1,action=dict(op='get')),dict(target=2,action=dict(op='get'))])
    add('maximum-call-count',op='list',calls=[dict(target=i%3,action=dict(op='set_size',length=i,height=-i)) for i in range(64)])
    for i in range(800):
        fields=dict(max_len=rng.choice(INTS),max_width=rng.choice(INTS),
                    best_length_ratio=f'{rng.getrandbits(64):016x}',best_width_ratio=f'{rng.getrandbits(64):016x}',
                    width_to_size_filter_ratio=f'{rng.getrandbits(64):016x}',**{f:bool(rng.getrandbits(1)) for f in BOOLS})
        add(f'seeded-fields-{i}',op='parameters',initial=fields,other=fields if i%2 else {},
            calls=[dict(op='fields',values={})])
    for i in range(100):
        calls=[]
        for j in range(rng.randrange(1,21)):
            t=rng.randrange(-4,4)
            if j%3==0: a=dict(op='set_ratio',args=rng.sample(FLOATS,rng.randrange(3)))
            elif j%3==1:a=dict(op='set_size',length=rng.choice(INTS),height=rng.choice(INTS))
            else:a=dict(op='fields',values={rng.choice(BOOLS):bool(rng.getrandbits(1))})
            calls.append(dict(target=t,action=a))
        add(f'seeded-live-list-{i}',op='list',calls=calls)
    return rows

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    rows=requests();data=''.join(json.dumps(r,separators=(',',':'))+'\n' for r in rows).encode()
    if a.check:
        if PATH.read_bytes()!=data:raise SystemExit('teardrop corpus differs from generator')
    else:PATH.write_bytes(data)
    print(len(rows),'public teardrop requests')
if __name__=='__main__':main()
