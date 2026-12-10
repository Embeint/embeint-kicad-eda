#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Strict enum/shape/domain controls, each followed by a genuine default reset."""
import argparse,json,subprocess
from pathlib import Path
UNIT='gerbview.application.pure.p001'
INVALID=('invalid_input','invalid gerber value input')
def fixture():return dict(action='defaults',dirty=[True,False,-1,-2147483648,2147483647,0])
def requests():
    bad=[]
    def add(value):bad.append((json.dumps(dict(unit=UNIT,case=f'bad-{len(bad):03}',input=value),separators=(',',':')),INVALID))
    for value in [{},{'action':'missing'},dict(fixture(),extra=0),dict(action='diff',extra=0),dict(fixture(),dirty=[]),dict(fixture(),dirty=[1,False,0,0,0,0]),dict(fixture(),dirty=[True,False,0.0,0,0,0])]:add(value)
    for value in [True,None,[],{},'0',0.0,2147483648,-2147483649,-1,16]:add(dict(action='eval_type',type=value))
    for value in [True,None,[],0,1.0,'000000000000000','00000000000000000','7FF123456789ABCD','gggggggggggggggg']:add(dict(action='eval_value',value=value))
    for value in [[],[True],[0.0],[2147483648],[0]*129,None]:
        if value!=[]:add(dict(action='param',indices=value))
    for constructor in ['missing',None,False]:add(dict(action='item',constructor=constructor,type=0,value=0,set=[]))
    for value in [True,0.0,2147483648,-2147483649]:add(dict(action='item',constructor='int',type=2,value=value,set=[]))
    for value in [0,False,None,'0',['0000000000000000']*129]:add(dict(action='item',constructor='double',type=0,value='0000000000000000',set=value))
    for ident in [-33,32,True,0.0,'0']:
        add(dict(action='primitive',metric=False,id=ident,indices=[],level=0))
    add(dict(action='primitive',metric=0,id=None,indices=[],level=0))
    add(dict(action='primitive',metric=False,id=None,indices=[],level=True))
    follow=json.dumps(dict(unit=UNIT,case='follow',input=fixture()),separators=(',',':'))
    rows=[]
    for i,row in enumerate(bad):rows += [row,(follow.replace('"follow"',f'"after-{i:03}"'),None)]
    for raw in ['{','{"unit":"a","unit":"b","case":"c","input":{}}','{"unit":"'+UNIT+'","case":"x","input":{"action":"diff","action":"diff"}}']:
        rows += [(raw,('invalid_request','invalid JSON or duplicate key')),(follow,None)]
    for v in [None,[],{},dict(unit=UNIT,case='',input=fixture()),dict(unit=0,case='x',input=fixture()),dict(unit=UNIT,case='x',input=[]),dict(unit=UNIT,case='x',input=fixture(),extra=0)]:
        rows += [(json.dumps(v,separators=(',',':')),('invalid_request','expected unit, case, input object')),(follow,None)]
    for i,value in enumerate([dict(action='eval_type',type=0),dict(action='item',constructor='int',type=0,value=0,set=[]),dict(action='param',indices=[0]),dict(action='primitive',metric=False,id=0,indices=[0],level=0)]):
        s=json.dumps(dict(unit=UNIT,case=f'negative-zero-{i}',input=value),separators=(',',':')).replace(':0',':-0').replace('[0','[-0')
        rows.append((s,'zero'))
    return rows
def check(values):
    rows=requests();assert len(rows)==len(values)
    for (line,expected),value in zip(rows,values):
        if isinstance(expected,tuple) and expected[1]=='invalid JSON or duplicate key':identity=(None,None)
        else:
            req=json.loads(line);req=req if isinstance(req,dict) else {}
            identity=tuple(req.get(k) if isinstance(req.get(k),str) else None for k in ['unit','case'])
        assert (value.get('unit'),value.get('case'))==identity,(line,value)
        if isinstance(expected,tuple):assert value.get('error')==dict(kind=expected[0],message=expected[1]),(line,value)
        elif expected=='zero':assert 'result'in value,(line,value)
        else:
            result=value.get('result',{});assert result.get('initial')==[False,True,3,3,2,4],value
            assert result['dirty']==fixture()['dirty'] and result['reset']==result['initial']==result['again'],value
def main():
    p=argparse.ArgumentParser();p.add_argument('binary');a=p.parse_args()
    r=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,timeout=180)
    assert r.returncode==0,r.stderr;check([json.loads(s) for s in r.stdout.splitlines()]);print(f'{len(requests())} GerbView controls/followups passed')
if __name__=='__main__':main()
