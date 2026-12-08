#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Strict boundary contracts and immediate successful followups across adapters."""
import argparse
import json
from pathlib import Path
import subprocess

COMMON='common.application.thin.replacement.p001'
GIT='include.git.application.pure.p001'
EASY='common.io.easyeda.application.thin.replacement.p001'
PADS='common.io.pads.application.thin.replacement.p001'
GOOD={'unit':PADS,'case':'followup','input':{'pcb':[0],'schematic':[]}}
SUCCESS={'unit':PADS,'case':'followup','result':{'pcb':True,'schematic':False,'both':False}}

def requests():
    rows=[]
    def bad(unit, data, message):
        rows.append((json.dumps({'unit':unit,'case':'bad','input':data}),{'unit':unit,'case':'bad','error':{'kind':'invalid_input','message':message}}))
    bad(COMMON,{'op':'axis','steps':[{'do':'type','value':4}]},'undefined axis enum')
    bad(COMMON,{'op':'axis','steps':[{'do':'step','value':2**31-1},{'do':'item','value':2}]},'undefined axis arithmetic')
    bad(COMMON,{'op':'axis','steps':[{'do':'name','value':[57]*32}]},'undefined axis arithmetic')
    for kind in (-1,12,2**31-1): bad(COMMON,{'op':'pin','type':kind},'undefined pin name index')
    for value in (None,False,1.0,'1',2**31):
        bad(COMMON,{'op':'axis','steps':[{'do':'type','value':value}]},'expected int32')
    for unit,data in [(PADS,{}),(GIT,{}),(EASY,{}),(COMMON,{'op':'axis','steps':[],'extra':0})]: bad(unit,data,'unexpected fields')
    for value in (None,False,{},[],[0],['1',0],[0.0,0],[2**63,0]):
        message='expected bounded array' if not isinstance(value,list) or len(value)>2 else ('expected stamp pair' if len(value)!=2 else 'expected int64')
        bad(GIT,{'a':value,'b':[0,0]},message)
    for value in [[],[0],[0]*6,False]:
        data={'op':'classify','bundled_present':True,'foreign_owner':False,'same_module':True,'observations':value,'bundled_version':[],'registered_version':[],'requirement_id':[]}
        bad(COMMON,data,'expected five observations' if isinstance(value,list) and len(value)<=5 else 'expected bounded array')
    for value in ([0]*129,[0.0],[2**31],[-2**31-1]):
        bad(PADS,{'pcb':value,'schematic':[]},'expected at most 128 wide units' if len(value)>128 else 'wide unit outside int32')
    for raw in ('','[','{"x":1,"x":2}','{"x":1e1000}'):
        rows.append((raw,{'unit':None,'case':None,'error':{'kind':'invalid_request','message':'invalid JSON or duplicate key'}}))
    return [p for row in rows for p in (row,(json.dumps(GOOD),SUCCESS))]

def main():
    p=argparse.ArgumentParser();p.add_argument('binary');p.add_argument('--dump-requests',type=Path);a=p.parse_args()
    rows=requests();text=''.join(req+'\n' for req,_ in rows)
    if a.dump_requests: a.dump_requests.write_text(text,encoding='utf8',newline='\n')
    run=subprocess.run([str(Path(a.binary).resolve())],input=text,text=True,capture_output=True,check=True,timeout=120)
    replies=[json.loads(s) for s in run.stdout.splitlines()];assert len(replies)==len(rows)
    for (req,expected),actual in zip(rows,replies): assert json.dumps(expected,sort_keys=True)==json.dumps(actual,sort_keys=True),(req,expected,actual)
    print(len(rows),'exact boundary controls and successful followups')
if __name__=='__main__': main()
