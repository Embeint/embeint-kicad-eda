#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Undefined-domain guards and successful immediate followups."""
import argparse
import json
from pathlib import Path
import subprocess
CALC='pcb_calculator.application.thin.replacement.p001'
STACK='pcbnew.board_stackup_manager.application.ui.p003'
def requests():
    rows=[]
    def test(case,input,message,unit=STACK):
        r=dict(unit=unit,case=case,input=input)
        rows.append((json.dumps(r),dict(unit=unit,case=case,error=dict(kind='invalid_input',message=message))))
    for v in [-1,8,2147483647]:test('enum-'+str(v),dict(kind='palette',type=v),'undefined stackup enum conversion')
    for v in [True,0.0,None,'0',2147483648]:test('integer-'+str(v),dict(kind='row',sub_item=v,row=0),'expected int32')
    test('unknown',{},'unknown program kind')
    test('shape',dict(kind='palette',type=0,extra=0),'unexpected fields')
    test('bool',dict(kind='finishes',translate=1),'expected boolean')
    test('wide',dict(kind='normalized',name=[True]),'expected int32')
    test('text-bound',dict(kind='normalized',name=[0]*4097),'expected bounded array')
    test('channels',dict(kind='color',type=4,init=dict(name=[],rgba=[0,0,0])),'expected four channels')
    test('channel',dict(kind='color',type=4,init=dict(name=[],rgba=[-1,0,0,0])),'channel out of range')
    test('default-empty',dict(kind='index',type=0,index=0,op='default'),'stackup color index out of bounds')
    test('invalid-name',dict(kind='index',type=4,index=-1,op='name'),'stackup color index out of bounds')
    test('indeterminate-current',dict(kind='match',list=[[49,32,120]],value=[120]),'indeterminate match value',CALC)
    test('indeterminate-row',dict(kind='match',list=[[120]],value=[49]),'indeterminate list value',CALC)
    test('bad-transline',dict(kind='transline',type=16),'undefined transline enum conversion',CALC)
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for raw in ['', '[', '{"x":0,"x":1}', '{"x":1e1000}']:rows.append((raw,invalid))
    for token in ['1.0','-0.0','1e0','18446744073709551616','-9223372036854775809']:
        raw='{"unit":"'+STACK+'","case":"raw-integer","input":{"kind":"row","sub_item":'+token+',"row":0}}'
        rows.append((raw,dict(unit=STACK,case='raw-integer',error=dict(kind='invalid_input',message='expected int32'))))
    raw='{"unit":"'+STACK+'","case":"raw-minus-zero","input":{"kind":"row","sub_item":-0,"row":0}}'
    rows.append((raw,dict(unit=STACK,case='raw-minus-zero',result=dict(item_null=True,sub_item=0,row=0,enabled=False,controls_null=[True]*13,color=[0,0,0,4607182418800017408]))))
    good=dict(unit=CALC,case='recovery',input=dict(kind='match',list=[[49,32,120]],value=[49,46,48]))
    expected=dict(unit=CALC,case='recovery',result=dict(found=True,index=0))
    return [p for row in rows for p in [row,(json.dumps(good),expected)]]
def check(replies):
    rows=requests();assert len(rows)==len(replies)
    for (request,expected),reply in zip(rows,replies):assert reply==expected,(request,expected,reply)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');a=p.parse_args()
    run=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,timeout=120,check=True)
    check([json.loads(s) for s in run.stdout.splitlines()]);print(len(requests()),'exact input controls and immediate recoveries')
if __name__=='__main__': main()
