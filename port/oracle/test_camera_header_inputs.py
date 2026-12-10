#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Malformed/header-domain requests, each followed by a real camera continuation."""
import argparse
import copy
import json
import subprocess
from pathlib import Path
UNIT='include.gal.3d.application.thin.replacement.p001'
INVALID=('invalid_input','invalid camera input')

def fixture():
    return dict(action='camera',init=dict(distance='41200000'),ops=[dict(op='window',xy=[3,4]),dict(op='clear_changed'),dict(op='lookat_t1',xyz=['80000000','7f812345','3f800000']),dict(op='update'),dict(op='query')])

def requests():
    rows=[]
    def add(value):
        rows.append((json.dumps(dict(unit=UNIT,case=f'bad-{len(rows):03}',input=value),separators=(',',':')),INVALID))
    for value in [{},{'action':'no'},dict(fixture(),extra=0),dict(fixture(),init={}),dict(fixture(),init=dict(distance=0)),dict(fixture(),ops=None),dict(fixture(),ops=[dict(op='query')]*65),dict(action='frustum',extra=1)]:add(value)
    for name in ['query','update','clear_changed','focal']:
        add(dict(fixture(),ops=[dict(op=name,extra=0)]))
    for value in [True,None,1.0,2147483648,-2147483649,'0']:
        for name in ['projection','mode']:add(dict(fixture(),ops=[dict(op=name,value=value)]))
    for value in [None,False,1,[], '0','7FC12345','gggggggg','000000000']:
        add(dict(fixture(),ops=[dict(op='min_zoom',x=value)]))
    for xy in [[],[0],[0,0,0],[True,0],[0.0,0],[2147483648,0],[513,0],[0,513]]:
        add(dict(fixture(),ops=[dict(op='window',xy=xy)]))
    for value in [None,[],['00000000']*2,['00000000']*4,['00000000',0,'00000000']]:
        add(dict(fixture(),ops=[dict(op='lookat_t1',xyz=value)]))
    for value in [None,[],[[]]*4,[[0]*4]*4]:add(dict(fixture(),ops=[dict(op='view',matrix=value)]))
    add(dict(fixture(),ops=[dict(op='seed',field='missing',xyz=['00000000']*3)]))
    add(dict(fixture(),ops=[dict(op='focal')]))
    for count,order in [(-1,[]),(33,[]),(True,[]),(1.0,[]),(1,None),(1,[-1]),(1,[1]),(1,[True]),(1,[0.0]),(0,[0]),(1,[0]*65)]:
        add(dict(action='lifetime',count=count,order=order))
    out=[]
    follow=json.dumps(dict(unit=UNIT,case='follow',input=fixture()),separators=(',',':'))
    for i,row in enumerate(rows):out.extend([row,(follow.replace('"follow"',f'"after-{i:03}"'),None)])
    for raw in ['{','{"unit":"a","unit":"b","case":"c","input":{}}','{"unit":"'+UNIT+'","case":"duplicate","input":{"action":"frustum","action":"frustum"}}']:
        out.extend([(raw,('invalid_request','invalid JSON or duplicate key')),(follow,None)])
    for value in [None,[],{},dict(unit=UNIT,input=fixture()),dict(unit=UNIT,case='',input=fixture()),dict(unit=UNIT,case='x',input=None),dict(unit=False,case='x',input=fixture()),dict(unit=UNIT,case='x',input=fixture(),extra=1)]:
        out.extend([(json.dumps(value,separators=(',',':')),('invalid_request','expected unit, case, input object')),(follow,None)])
    # Literal -0 must reach the parsers unmodified on every integer path.
    for field in ['projection','mode']:
        value=dict(unit=UNIT,case=f'negative-zero-{field}',input=dict(fixture(),ops=[dict(op=field,value=0)]))
        out.append((json.dumps(value,separators=(',',':')).replace('"value":0','"value":-0'),'zero'))
    for value in [dict(action='lifetime',count=0,order=[]),dict(action='lifetime',count=1,order=[0,0])]:
        out.append((json.dumps(dict(unit=UNIT,case='lifetime-zero',input=value),separators=(',',':')).replace(':0',':-0').replace('[0','[-0'),'lifetime'))
    return out

def check(values):
    rows=requests();assert len(values)==len(rows)
    for (line,expected),value in zip(rows,values):
        if isinstance(expected,tuple) and expected[1]=='invalid JSON or duplicate key':identity=(None,None)
        else:
            request=json.loads(line);request=request if isinstance(request,dict) else {}
            identity=tuple(request.get(k) if isinstance(request.get(k),str) else None for k in ['unit','case'])
        assert (value.get('unit'),value.get('case'))==identity,(line,value)
        if isinstance(expected,tuple):assert value.get('error')==dict(kind=expected[0],message=expected[1]),(line,value)
        elif expected=='lifetime':
            count=json.loads(line)['input']['count'];assert value.get('result')==([['derived',0],['member',0]] if count else []),(line,value)
        elif expected=='zero':assert 'result'in value and value['result']['steps'][-1]['members'] is True,(line,value)
        else:
            steps=value.get('result',{}).get('steps',[]);assert len(steps)==6,(line,value)
            assert steps[-1]['value'] is False and steps[-1]['changed'] is False
            assert steps[-1]['vectors'][-1]==['80000000','7f812345','3f800000']
            assert all(s['members'] is True and s['changed']==s['query_again'] for s in steps)

def main():
    p=argparse.ArgumentParser();p.add_argument('binary');a=p.parse_args()
    r=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,timeout=180)
    assert r.returncode==0,r.stderr
    check([json.loads(s) for s in r.stdout.splitlines()]);print(f'{len(requests())} header controls/followups passed')
if __name__=='__main__':main()
