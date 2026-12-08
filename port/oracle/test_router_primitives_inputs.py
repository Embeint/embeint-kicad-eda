#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Raw protocol refusals and immediate successful router timer followups."""
import argparse
import json
from pathlib import Path
import subprocess
PURE='pcbnew.router.application.pure.p001'
TIMER='pcbnew.router.application.ui.p030'
def requests():
    rows=[]
    def test(case,input,message,unit=PURE):rows.append((json.dumps(dict(unit=unit,case=case,input=input)),dict(unit=unit,case=case,error=dict(kind='invalid_input',message=message))))
    test('missing-kind',{},'unknown program kind')
    test('unknown-type',dict(kind='range',type='other',init=None,steps=[]),'unknown scalar type')
    test('range-min-indeterminate',dict(kind='range',type='i32',init=None,steps=[dict(op='min')]),'indeterminate range bound')
    test('range-max-indeterminate',dict(kind='range',type='f64',init=None,steps=[dict(op='max')]),'indeterminate range bound')
    for n in [None,True,7]:
        test('op-'+str(n),dict(kind='layer',init=None,steps=[dict(op=n)]),'missing operation')
    for v in [True,1.0,'0',None]:test('int-'+str(v),dict(kind='layer',init=v if v is not None else [None,0],steps=[]),'expected int64')
    test('layer-upper',dict(kind='layer',init=2147483648,steps=[]),'expected int32')
    for initial,message in [([2147483648,True],'expected int32'),([True,2147483648],'expected int64')]:
        test('double-invalid-layer-'+str(initial[0]),dict(kind='layer',init=initial,steps=[]),message)
    for type,initial,message in [('i32',[2147483648,True],'scalar out of range'),('i32',[True,2147483648],'expected int64'),('f32',[4294967296,True],'scalar out of range'),('f32',[True,4294967296],'expected uint64')]:
        test('double-invalid-range-'+type+'-'+str(initial[0]),dict(kind='range',type=type,init=initial,steps=[]),message)
    test('signed-upper-reached',dict(kind='number',type='i32',init=[2147483647,1,0],steps=[dict(op='matches',value=2147483647)]),'signed tolerance overflow')
    test('clock-empty',dict(kind='timer',limit=None,clock=[],steps=[]),'clock exhausted',TIMER)
    test('clock-overflow',dict(kind='timer',limit=0,clock=[-9223372036854775808,9223372036854775807],steps=[dict(op='expired')]),'signed clock difference overflow',TIMER)
    test('clock-type',dict(kind='timer',limit=0,clock=[True],steps=[]),'expected int64',TIMER)
    test('mouse-invalid-args',dict(kind='mouse',steps=[dict(op='disable',value=1)]),'expected boolean')
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for s in ['', '[','{"x":1,"x":2}','{"x":1e1000}','{"x":'+('9'*400)+'}']:rows.append((s,invalid))
    for token in ['1.0','-0.0','1e0','18446744073709551616','-9223372036854775809']:
        s='{"unit":"'+PURE+'","case":"raw-int","input":{"kind":"layer","init":'+token+',"steps":[]}}'
        rows.append((s,dict(unit=PURE,case='raw-int',error=dict(kind='invalid_input',message='expected int64'))))
    s='{"unit":"'+PURE+'","case":"raw-minus-zero","input":{"kind":"layer","init":-0,"steps":[]}}'
    rows.append((s,dict(unit=PURE,case='raw-minus-zero',result=dict(steps=[]))))
    good=dict(unit=TIMER,case='followup',input=dict(kind='timer',limit=7,clock=[100,106,107],steps=[dict(op='get'),dict(op='expired'),dict(op='expired')]))
    expected=dict(unit=TIMER,case='followup',result=dict(limit=7,clock_used=3,steps=[dict(limit=7,clock_used=1,value=7),dict(limit=7,clock_used=2,value=False),dict(limit=7,clock_used=3,value=True)]))
    return [p for row in rows for p in [row,(json.dumps(good),expected)]]
def check(replies):
    rows=requests();assert len(rows)==len(replies)
    for (request,expected),reply in zip(rows,replies):assert reply==expected,(request,expected,reply)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');a=p.parse_args()
    run=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,timeout=120,check=True)
    check([json.loads(s) for s in run.stdout.splitlines()]);print(len(requests()),'exact refusals/protocol probes and successful timer followups')
if __name__=='__main__':main()
