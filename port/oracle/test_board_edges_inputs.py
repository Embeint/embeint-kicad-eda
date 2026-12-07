#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Malformed requests, integer-token boundaries and immediate successful continuations."""
import argparse,copy,json,subprocess
from pathlib import Path
UNIT='pcbnew.zone_manager.application.thin.replacement.p001'
GOOD=dict(unit=UNIT,case='followup',input=dict(box=None,layer=0,dispose=False))
SUCCESS=dict(unit=UNIT,case='followup',result=dict(direct=dict(position=[0,0],size=[0,0],valid=False),base=dict(position=[0,0],size=[0,0],valid=False),**{'class':list(b'BOARD_EDGES_BOUNDING_ITEM')},layers=[25],lod_bits='0000000000000000',sch=False,board=False,private_null=True,transparency_bits='0000000000000000'))
def requests():
    rows=[]
    def add(inp):
        req=dict(unit=UNIT,case='bad',input=inp)
        rows.append((json.dumps(req),dict(unit=UNIT,case='bad',error=dict(kind='invalid_input',message='invalid board edge input'))))
    add({});add(dict(box=None,layer=0,dispose=False,extra=0))
    for field in ('layer','dispose'):
        for value in (None,[],{},'0',0.0,False if field=='layer' else 0):
            inp=copy.deepcopy(GOOD['input']);inp[field]=value;add(inp)
    for layer in (-2**31-1,2**31,2**64-1):add(dict(box=None,layer=layer,dispose=False))
    for box in (False,0,[],{},dict(position=[0,0]),dict(position=[0,0],size=[0,0],extra=0)):
        add(dict(box=box,layer=0,dispose=False))
    for name in ('position','size'):
        for value in (None,True,[],[0],[0,0,0],['0',0],[0.0,0],[False,0],[{},0],[2**64-1,0],[-2**63-1,0]):
            box=dict(position=[0,0],size=[0,0]);box[name]=value;add(dict(box=box,layer=0,dispose=False))
    for pos in ([2**31,0],[-2**31-1,0],[0,2**31],[0,-2**31-1]):add(dict(box=dict(position=pos,size=[0,0]),layer=0,dispose=False))
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for raw in ('','[','{"x":1,"x":2}','{"x":1e1000}'):
        rows.append((raw,invalid))
    for token in ('1.0','-0.0','1e0','18446744073709551616','-9223372036854775809'):
        raw=json.dumps(GOOD).replace('"layer": 0','"layer": '+token)
        expected=dict(unit=UNIT,case='followup',error=dict(kind='invalid_input',message='invalid board edge input'))
        rows.append((raw,expected))
    raw=json.dumps(GOOD).replace('"layer": 0','"layer": -0');rows.append((raw,SUCCESS))
    return [p for row in rows for p in (row,(json.dumps(GOOD),SUCCESS))]
def main():
    p=argparse.ArgumentParser();p.add_argument('binary');p.add_argument('--dump-requests',type=Path);a=p.parse_args();rows=requests()
    text=''.join(req+'\n' for req,_ in rows)
    if a.dump_requests:a.dump_requests.write_text(text,encoding='utf8',newline='\n')
    result=subprocess.run([str(Path(a.binary).resolve())],input=text,text=True,capture_output=True,check=True,timeout=120)
    replies=[json.loads(s) for s in result.stdout.splitlines()];assert len(replies)==len(rows)
    for (req,expected),actual in zip(rows,replies):assert expected==actual,(req,expected,actual)
    print(len(rows),'exact controls and immediate successful followups')
if __name__=='__main__':main()
