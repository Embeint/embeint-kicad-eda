#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public full-state PNS settings cases, without project/customer data."""
import argparse
import json
from pathlib import Path
import random
UNIT='pcbnew.router.application.thin.replacement.p001'
PATH=Path(__file__).resolve().parents[2]/'port/cases'/(UNIT+'.jsonl')
INTS=[-2147483648,-2147483647,-1000000,-3,-2,-1,0,1,2,3,1000000,2147483646,2147483647]
NUMS=['clearance','min_clearance','track_width','board_min_track_width','via_type','via_diameter','via_drill',
      'diff_pair_width','diff_pair_gap','diff_pair_via_gap','hole_to_hole','diff_pair_hole_to_hole','diff_pair_copper_to_hole']
FLAGS=['track_width_is_explicit','diff_pair_via_gap_same_as_trace_gap']
STRINGS=['clearance_source','width_source','diff_pair_width_source','diff_pair_gap_source']
def set_(name,value):return dict(call='set_'+name,value=value)
def gap(diameter,drill,holes,copper,gap,same=True):
    return [set_('via_diameter',diameter),set_('via_drill',drill),set_('diff_pair_hole_to_hole',holes),
            set_('diff_pair_copper_to_hole',copper),set_('diff_pair_gap',gap),set_('diff_pair_via_gap',gap),
            set_('diff_pair_via_gap_same_as_trace_gap',same),dict(call='effective_gap')]
def requests():
    rows=[]
    def add(name,calls=None,**extra):
        v=dict(op='run',calls=calls or [],**extra);rows.append(dict(unit=UNIT,case=name,input=v))
    add('defaults')
    rows.append(dict(unit=UNIT,case='coport-constants',input=dict(op='constants')))
    for name in NUMS:
        for n in INTS:add(f'{name}-{n}',[set_(name,n),dict(call=name)])
    for name in FLAGS:
        for b in [True,False]:add(f'{name}-{b}',[set_(name,b),dict(call=name)])
    values=[[],[0],[97,0,98],[0xd800,0xdfff],[0x10ffff,0x110000],[-2147483648,-1,2147483647],
            [0x43,0x6c,0x65,0x61,0x72,0x61,0x6e,0x63,0x65],list(range(256)),[0]*4096]
    for name in STRINGS:
        for i,v in enumerate(values):add(f'{name}-{i}',[set_(name,v),dict(call=name),set_(name,[]),dict(call=name)])
    for a in INTS:
        for b in INTS:
            add(f'pair-{a}-{b}',[dict(call='add_layer_pair',a=a,b=b),dict(call='paired_layer',value=a),
                                dict(call='paired_layer',value=b),dict(call='layer_top'),dict(call='layer_bottom')])
    add('overlap-stale-partners-first-entry',[dict(call='add_layer_pair',a=5,b=2),dict(call='add_layer_pair',a=2,b=9),
        dict(call='add_layer_pair',a=5,b=12),dict(call='paired_layer',value=2),dict(call='clear_layer_pairs'),
        dict(call='paired_layer',value=12),dict(call='add_layer_pair',a=-1,b=-1)])
    add('missing-lookups-do-not-insert',[dict(call='paired_layer',value=-2147483648),dict(call='add_layer_pair',a=20,b=30),
        dict(call='paired_layer',value=-1),dict(call='paired_layer',value=2147483647)],queries=INTS)
    add('latent-via-gap-and-explicit-width',[set_('diff_pair_gap',11),set_('diff_pair_via_gap',33),dict(call='diff_pair_via_gap'),
        set_('diff_pair_via_gap_same_as_trace_gap',False),dict(call='diff_pair_via_gap'),set_('diff_pair_via_gap_same_as_trace_gap',True),
        dict(call='diff_pair_via_gap'),set_('track_width_is_explicit',False),set_('track_width',321),dict(call='track_width_is_explicit')])
    for d in [-3,-1,0,1,3]:
        for r in [-3,-1,0,1,3]:
            for h in [0,7]:
                for c in [-1,5]:
                    for g in [-2,9]:
                        for same in [False,True]:add(f'gap-{d}-{r}-{h}-{c}-{g}-{same}',gap(d,r,h,c,g,same))
    for i,args in enumerate([
        (-2147483648,-2147483648,-2147483648,-2147483648,0),
        (2147483647,0,2147483647,2147483647,0),
        (-2147483647,0,-2147483648,-2147483648,0),
        (2147483647,2147483647,2147483647,-2147483648,-2147483648),
        (-2147483648,0,-2147483648,-2147483648,0)]):add(f'gap-defined-int-limit-{i}',gap(*args))
    rng=random.Random(0x18451AE5)
    for i in range(400):
        args=[rng.randint(-1000000,1000000) for _ in range(5)];add(f'gap-seeded-{i}',gap(*args,same=bool(rng.getrandbits(1))))
    for i in range(150):
        calls=[]
        for j in range(rng.randrange(1,25)):
            category=rng.randrange(5)
            if category==0:calls.append(set_(rng.choice(NUMS),rng.choice(INTS)))
            elif category==1:calls.append(set_(rng.choice(FLAGS),bool(rng.getrandbits(1))))
            elif category==2:calls.append(dict(call='add_layer_pair',a=rng.choice(INTS),b=rng.choice(INTS)))
            elif category==3:calls.append(dict(call='clear_layer_pairs'))
            else:calls.append(set_(rng.choice(STRINGS),[rng.choice(INTS) for _ in range(rng.randrange(17))]))
        add(f'full-state-seeded-{i}',calls,queries=INTS)
    add('maximum-call-count',[dict(call='track_width') for _ in range(128)])
    add('maximum-query-count',[],queries=list(range(-128,128)))
    return rows
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args();rows=requests();data=''.join(json.dumps(v,separators=(',',':'))+'\n' for v in rows).encode()
    if a.check:
        if PATH.read_bytes()!=data:raise SystemExit('router-size corpus differs from generator')
    else:PATH.write_bytes(data)
    print(len(rows),'public router-size requests')
if __name__=='__main__':main()
