#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Exact malformed/undefined refusal controls, each followed by a genuine success."""
import argparse
import json
from pathlib import Path
import subprocess
UNIT='libs.kimath.src.geometry.oval.application.ui.p001'

def requests():
    rows=[]
    def add(value,message):
        request=dict(unit=UNIT,case='control-'+str(len(rows)),input=value)
        rows.append((json.dumps(request),dict(unit=UNIT,case=request['case'],error=dict(kind='invalid_input',message=message))))
    good=dict(op='key_points',a=[0,0],b=[100,0],width=10,flags=1)
    add({},'expected string: op')
    add(dict(good,op=5),'expected string: op')
    add(dict(good,op='unknown'),'unknown operation')
    for name in ['a','b','width','flags']:
        v=good.copy();del v[name];add(v,'unexpected or missing field')
    add(dict(good,extra=1),'unexpected or missing field')
    for point in [None,True,[1],[0,0,0],'0,0']:
        add(dict(good,a=point),'expected point')
    for value in [True,None,1.0,2147483648,-2147483649]:
        add(dict(good,width=value),'integer out of range')
        add(dict(good,b=[value,0]),'integer out of range')
    for value in [True,None,1.0,-1,4294967296]:
        add(dict(good,flags=value),'flags outside uint32')
    add(dict(good,diagnostic_host=1),'expected bool: diagnostic_host')
    for fields in [dict(a=[-2147483648,0],b=[2147483647,0]),
                   dict(a=[0,0],b=[1,0],width=2147483647),
                   dict(a=[2147483647,2147483647],b=[2147483647,2147483647],width=10,flags=8)]:
        add(dict(good,**fields),'undefined oval operation')
    chain=dict(op='chain',a=[0,0],b=[-2147483648,0],width=0)
    add(chain,'undefined oval operation')
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for line in ['', '[', '{"x":1,"x":2}', '{"x":1e1000}', '{"x":'+('9'*400)+'}']:
        rows.append((line,invalid))
    # Retain every prior row. SEG::Length subtracts A-B, whereas GetAngle subtracts
    # B-A; a representable INT_MIN in one direction does not validate its reverse.
    for a,b in [([0,0],[-2147483648,0]), ([0,0],[0,-2147483648]),
                ([0,0],[-2147483648,-2147483648]),
                ([2147483647,17],[-1,17]), ([17,2147483647],[17,-1]),
                ([-2147483648,0],[0,0]), ([0,-2147483648],[0,0])]:
        add(dict(good,a=a,b=b,width=0,flags=0),'undefined oval operation')
    for b in [[-2147483647,0],[2147483647,0],[0,-2147483647],[0,2147483647]]:
        request=dict(unit=UNIT,case='defined-difference-'+str(len(rows)),
                     input=dict(good,b=b,width=0,flags=0))
        rows.append((json.dumps(request),dict(unit=UNIT,case=request['case'],result=dict(points=[]))))
    followup=json.dumps(dict(unit=UNIT,case='followup',input=good))
    expected=dict(unit=UNIT,case='followup',result=dict(points=[dict(point=[50,0],types=1)]))
    return [pair for row in rows for pair in (row,(followup,expected))]

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');p.add_argument('--dump-requests',type=Path);a=p.parse_args()
    rows=requests();text=''.join(line+'\n' for line,_ in rows)
    if a.dump_requests: a.dump_requests.write_text(text,encoding='utf8',newline='\n')
    proc=subprocess.run([str(Path(a.binary).resolve())],input=text,capture_output=True,text=True,check=True,timeout=120)
    replies=[json.loads(line) for line in proc.stdout.splitlines()]
    assert len(rows)==len(replies),(len(rows),len(replies))
    for (request,expected),actual in zip(rows,replies): assert expected==actual,(request,expected,actual)
    print(len(rows),'exact refusal/control and successful followup replies')
if __name__=='__main__':main()
