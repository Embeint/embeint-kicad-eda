#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""EasyEDA Pro value/default/mutation corpus and explicit undefined-cast controls."""
import argparse
import copy
import json
from pathlib import Path
import random
import struct

ROOT=Path(__file__).resolve().parents[2]
UNIT='common.io.easyedapro.application.thin.replacement.p001'
HEADER='common.io.easyedapro.application.pure.p001'


def wire(value):
    if value is None:return ['null']
    if isinstance(value,bool):return ['bool',value]
    if isinstance(value,int):return ['i64' if value<0 else 'u64',value]
    if isinstance(value,float):return ['f64',struct.pack('>d',value).hex()]
    if isinstance(value,bytes):return ['str',list(value)]
    if isinstance(value,str):return wire(value.encode('utf-8'))
    if isinstance(value,list):return ['array',[wire(v) for v in value]]
    return ['object',[[list(k.encode('utf-8')),wire(v)] for k,v in value.items()]]


def seeds():
    return {
        'sch_attr':['ATTR','id','parent','key','value',1,False,1.,2.,45.,'font'],
        'pcb_attr':['ATTR','id',None,'parent',3,1.,2.,'key','value',1,False,'font',1.25,.5,None,None,0,45.,2],
        'sch_component':['COMP','id','name',1.,2.,90.,2,{'key':'value'},3],
        'sch_wire':['WIRE','id',[[1.,2.],[3.,4.]],'style'],
        'sym_pin':['PIN','id',None,None,1.,2.,10.,45.,None,2],
        'sym_head':['HEAD',{'originX':1,'originY':2,'maxId':3,'version':'version','symbolType':18}],
        'prj_sheet':{'name':'name','uuid':'uuid','id':3},
        'prj_schematic':{'name':'name','sheets':[{'name':'sheet','uuid':'uuid','id':3}]},
        'prj_board':{'schematic':'sch','pcb':'pcb'},
        'prj_symbol':{'source':'source','desc':'desc','display_title':'title','version':'v','type':18,'tags':{'a':'b'},'custom_tags':{'c':'d'}},
        'prj_footprint':{'source':'source','desc':'desc','display_title':'title','version':'v','type':4,'tags':{'a':'b'},'custom_tags':{'c':'d'}},
        'prj_device':{'source':'source','desc':'desc','display_title':'title','version':'v','tags':{'a':'b'},'custom_tags':{'c':'d'}},
        'blob':['BLOB','id',None,'url'],
        'poured':['POURED','id','parent',3,True,{'poly':[[1,2],[3,4]]}],
    }


def outputs():
    cases=[];headers=[];controls=[]
    def add(name,kind,program,unit=UNIT,target=cases):
        target.append({'unit':unit,'case':name,'input':{'kind':kind,'program':[wire(v) for v in program]}})
    headers.append({'unit':HEADER,'case':'enums','input':{'kind':'enums','program':[]}})
    atoms=[None,False,True,0,-1,2,2147483647,-2147483648,18446744073709551615,1.5,-0.,'',b'A\0B',b'\xff',b'\xc3\xa9',[],{},[1,'bad']]
    rng=random.Random(0xEAE0A)
    for kind,seed in seeds().items():
        add(kind+'-defaults',kind,[None],HEADER,headers)
        add(kind+'-seed',kind,[seed,{},seed])
        for i,atom in enumerate(atoms):add(f'{kind}-shape-{i}',kind,[seed,atom,seed])
        if isinstance(seed,list):
            for size in range(len(seed)+1):add(f'{kind}-prefix-{size}',kind,[seed,seed[:size],seed])
            for field in range(len(seed)):
                for n,value in enumerate(atoms):
                    changed=copy.deepcopy(seed);changed[field]=value
                    add(f'{kind}-field-{field}-{n}',kind,[seed,changed,seed])
        else:
            for field in seed:
                changed=copy.deepcopy(seed);del changed[field];add(f'{kind}-missing-{field}',kind,[seed,changed,seed])
                for n,value in enumerate(atoms):
                    changed=copy.deepcopy(seed);changed[field]=value
                    add(f'{kind}-field-{field}-{n}',kind,[seed,changed,seed])
            for n in range(70):
                changed={k:rng.choice(atoms) for k in rng.sample(list(seed),rng.randrange(len(seed)+1))}
                add(f'{kind}-seeded-{n}',kind,[seed,changed,seed])
    # Nested arrays/objects establish complete conversion before assignment and
    # preservation of earlier field mutations when a later nested element fails.
    for n,value in enumerate(atoms):
        a=copy.deepcopy(seeds()['prj_schematic']);a['sheets']=[{'name':'new','uuid':'u','id':1},value]
        add(f'nested-sheet-{n}','prj_schematic',[seeds()['prj_schematic'],a])
        a=copy.deepcopy(seeds()['sym_head']);a[1]={'originX':7,'originY':value,'maxId':8,'version':'v','symbolType':2}
        add(f'head-mutation-{n}','sym_head',[seeds()['sym_head'],a])
        a=copy.deepcopy(seeds()['sch_wire']);a[2]=[[1,2],value]
        add(f'wire-mutation-{n}','sch_wire',[seeds()['sch_wire'],a])
    for name,d in [('empty',{}),('strings',{'a':'text'}),('numbers',{'a':1,'b':.5}),('ignored',{'a':True,'b':None})]:
        add('device-map-'+name,'prj_device',[{**seeds()['prj_device'],'attributes':d}])
    cases.append({'unit':UNIT,'case':'v3-getters-owner','input':{'kind':'v3','program':[]}})
    # Explicit undefined domains stay outside public corpora. Reached casts are
    # guarded, but earlier JSON exceptions must retain their defined outcomes.
    for kind,field in [('sch_attr',5),('pcb_attr',4),('sch_component',6),('sym_pin',9),('poured',3)]:
        for n,value in enumerate([float('nan'),float('inf'),float('-inf'),2147483648.,-2147483649.]):
            v=copy.deepcopy(seeds()[kind]);v[field]=value
            add(f'undefined-{kind}-{n}',kind,[v],target=controls)
            v[1]=None
            add(f'earlier-exception-{kind}-{n}',kind,[v])
    for n,value in enumerate([float('nan'),2147483648.,-2147483649.]):
        for kind,key in [('prj_sheet','id'),('prj_symbol','type'),('prj_footprint','type')]:
            v={**seeds()[kind],key:value};add(f'undefined-{kind}-{n}',kind,[v],target=controls)
            v['name' if kind=='prj_sheet' else 'desc']=None;add(f'earlier-exception-{kind}-{n}',kind,[v])
        for key in ['originX','originY','maxId','symbolType']:
            v=copy.deepcopy(seeds()['sym_head']);v[1][key]=value
            add(f'undefined-head-{key}-{n}','sym_head',[v],target=controls)
        v=copy.deepcopy(seeds()['prj_schematic']);v['sheets'][0]['id']=value
        add(f'undefined-nested-sheet-{n}','prj_schematic',[v],target=controls)
    for n,value in enumerate(atoms):
        for key in ['originX','originY','maxId','version','symbolType']:
            v=copy.deepcopy(seeds()['sym_head']);v[1][key]=value
            add(f'head-config-{key}-{n}','sym_head',[seeds()['sym_head'],v])
    return {ROOT/f'port/cases/{UNIT}.jsonl':cases,ROOT/f'port/cases/{HEADER}.jsonl':headers,ROOT/'port/controls/easyedapro.jsonl':controls}


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    for path,rows in outputs().items():
        data=''.join(json.dumps(r,separators=(',',':'),allow_nan=False)+'\n' for r in rows).encode()
        if a.check:
            if path.read_bytes()!=data:raise SystemExit(f'generated drift: {path}')
        else:path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
if __name__=='__main__':main()
