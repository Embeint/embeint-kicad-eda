#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Raw refusal contracts and immediate source-operation recovery."""
import argparse
import json
from pathlib import Path
import subprocess
UNIT='common.application.ui.p035'
def requests():
    rows=[]
    def reject(case,step,message):
        req=dict(unit=UNIT,case=case,input=dict(steps=[step]))
        rows.append((json.dumps(req),dict(unit=UNIT,case=case,error=dict(kind='invalid_input',message=message))))
    reject('missing',{},'missing operation')
    reject('unknown',dict(op='unknown'),'unknown string operation')
    reject('extra',dict(op='overbar',text=[],extra=0),'unexpected fields')
    reject('text-array',dict(op='overbar',text=None),'expected bounded array')
    for x in [True,0.0,'0',None,2147483648,-2147483649]:reject('wide-'+str(x),dict(op='overbar',text=[x]),'expected int32')
    for x in [-1,16,2147483647]:reject('enum-'+str(x),dict(op='escape',text=[],context=x),'escape enum domain')
    for x in [True,0.0,'0',None,-1]:reject('bits-'+str(x),dict(op='format',bits=x,kind='ui',precision=0),'expected uint64')
    for date in [[1969,1,1,0,0,0],[2024,2,30,0,0,0],[2024,13,1,0,0,0],[2024,1,1,24,0,0]]:reject('clock-'+str(date),dict(op='clock_script',date=date),'clock date domain')
    reject('precision',dict(op='format',bits=0,kind='trimmed',precision=101),'decimal precision limit')
    reject('zero-count',dict(op='strip_zeros',text=[],allowed=4294967296),'expected uint32')
    reject('byte',dict(op='from_utf8',bytes=[256],length=True),'expected byte')
    reject('bool',dict(op='wildcard',first=[],second=[],sensitive=1),'expected boolean')
    reject('line-size-one',dict(op='lines',bytes=[65],size=1,number=0,count=1),'non-advancing fgets size')
    reject('line-counter',dict(op='lines',bytes=[65],size=8,number=2147483647,count=1),'line number overflow')
    reject('line-count',dict(op='lines',bytes=[],size=8,number=None,count=1001),'line request limit')
    reject('line-alias-size',dict(op='lines_alias',bytes=[],size=1,word=0,number=7,count=1),'aliased line capacity')
    reject('line-alias-word',dict(op='lines_alias',bytes=[],size=8,word=16,number=7,count=1),'line counter bounds')
    reject('line-alias-overflow',dict(op='lines_alias',bytes=[65],size=8,word=15,number=2147483647,count=1),'line number overflow')
    reject('line-alias-terminator',dict(op='lines_alias',bytes=[65,66,67,68],size=5,word=1,number=-1,count=1),'unterminated line buffer')
    reject('delimiter-capacity',dict(op='delimited',bytes=[],wide=False,size=65537),'delimiter capacity limit')
    reject('alias-dest',dict(op='delimited_alias',buffer=[0],source=0,destination=1,size=1),'delimiter destination bounds')
    reject('alias-source',dict(op='delimited_alias',buffer=[0],source=1,destination=0,size=1),'unterminated delimited source')
    reject('purge-before',dict(op='purge',buffer=[0],offset=0,null=False),'purge before allocation')
    reject('integer-overflow',dict(op='compare',first=[97,48],second=[97]+list(map(ord,'2147483600')),ignore=False),'numeric comparison overflow')
    reject('trailing-overflow',dict(op='trailing',text=list(map(ord,'0000000000'))),'trailing integer overflow')
    reject('pin-limit',dict(op='expand_pins',text=list(map(ord,'[0-16384]')),valid=False,output=True),'pin expansion limit')
    reject('pin-overflow',dict(op='expand_pins',text=list(map(ord,'[9223372036854775807-9223372036854775807]')),valid=False,output=True),'pin range increment overflow')
    reject('recursive-unescape',dict(op='unescape',text=[123]*260),'unescape recursion limit')
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for raw in ['', '[', '{"x":0,"x":1}', '{"x":1e1000}']:rows.append((raw,invalid))
    for token in ['1.0','1e0','18446744073709551616','-9223372036854775809']:
        req='{"unit":"'+UNIT+'","case":"raw-bits","input":{"steps":[{"op":"format","bits":'+token+',"kind":"ui","precision":0}]}}'
        rows.append((req,dict(unit=UNIT,case='raw-bits',error=dict(kind='invalid_input',message='expected uint64'))))
    rows.append(('{"unit":"'+UNIT+'","case":"minus-zero","input":{"steps":[{"op":"format","bits":-0,"kind":"ui","precision":0}]}}',dict(unit=UNIT,case='minus-zero',result=dict(steps=[dict(bytes=[48])]))))
    good=dict(unit=UNIT,case='recovery',input=dict(steps=[dict(op='overbar',text=[126,120])]))
    expected=dict(unit=UNIT,case='recovery',result=dict(steps=[dict(text=[126,123,120,125])]))
    return [p for row in rows for p in [row,(json.dumps(good),expected)]]
def check(replies):
    wanted=requests();assert len(replies)==len(wanted)
    for (request,expected),actual in zip(wanted,replies):assert actual==expected,(request,expected,actual)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');a=p.parse_args()
    r=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,timeout=120,check=True)
    check([json.loads(s) for s in r.stdout.splitlines()]);print(len(requests()),'exact raw controls and source recoveries')
if __name__=='__main__':main()
