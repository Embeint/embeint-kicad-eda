#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Exact input refusals, raw JSON controls and immediate successful recovery."""
import argparse
import json
from pathlib import Path
import subprocess
UNIT='pcbnew.exporters.u3d.application.pure.p001'
def requests():
    rows=[]
    def test(case,input,message):
        rows.append((json.dumps(dict(unit=UNIT,case=case,input=input)),dict(unit=UNIT,case=case,error=dict(kind='invalid_input',message=message))))
    test('fields',{},'unexpected fields')
    test('array',dict(kind='writer',steps=False),'expected bounded array')
    test('kind',dict(kind='unknown',steps=[]),'unknown program kind')
    for value in [None,False,12]:
        test('nonstring-block-'+str(value),dict(kind='block',steps=[dict(op=value,value=0)]),'missing operation')
        test('nonstring-context-'+str(value),dict(kind='context',steps=[dict(op=value,context=0,symbol=0)]),'missing operation')
    for name,width in [('u8',8),('u16',16),('u32',32),('u64',64)]:
        for v in [-1,True,0.0,'0']:
            test(f'type-{name}-{str(v)}',dict(kind='writer',steps=[dict(op=name,value=v)]),'expected unsigned integer')
        if width<64:test('limit-'+name,dict(kind='writer',steps=[dict(op=name,value=1<<width)]),f'uint{width} out of range')
    for width in [8,16,32]:test('zero-static-'+str(width),dict(kind='writer',steps=[dict(op='compressed_u'+str(width),context=1024,value=0)]),'zero-frequency static context')
    test('short-block',dict(kind='writer',steps=[dict(op='data_block',value=[dict(op='data_size',value=5),dict(op='data',value=[])])]),'block storage shorter than declared size')
    test('nan-key',dict(kind='mesh',steps=[dict(op='diffuse',color=[0x7fc00001,0,0,0])]),'NaN color key')
    test('mesh-output-budget',dict(kind='mesh',steps=[dict(op='diffuse',color=[i,0,0,0]) for i in range(2048)]),'output word limit exceeded')
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for line in ['', '[', '{"x":1,"x":2}', '{"x":1e1000}', '{"x":'+('9'*400)+'}']:rows.append((line,invalid))
    for token in ['1.0','-0.0','1e0','18446744073709551616','-9223372036854775809']:
        line='{"unit":"'+UNIT+'","case":"raw-number","input":{"kind":"writer","steps":[{"op":"u64","value":'+token+'}]}}'
        rows.append((line,dict(unit=UNIT,case='raw-number',error=dict(kind='invalid_input',message='expected unsigned integer'))))
    line='{"unit":"'+UNIT+'","case":"integer-negative-zero","input":{"kind":"writer","steps":[{"op":"u64","value":-0}]}}'
    rows.append((line,dict(unit=UNIT,case='integer-negative-zero',result=dict(steps=[dict(bits=64,block=None)]))))
    good=dict(unit=UNIT,case='followup',input=dict(kind='writer',steps=[dict(op='u8',value=137)]))
    success=dict(unit=UNIT,case='followup',result=dict(steps=[dict(bits=8,block=None)]))
    return [pair for row in rows for pair in [row,(json.dumps(good),success)]]
def check(values):
    expected=requests();assert len(expected)==len(values)
    for (r,e),v in zip(expected,values):assert e==v,(r,e,v)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');a=p.parse_args();r=requests()
    run=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in r).encode(),capture_output=True,timeout=120,check=True)
    check([json.loads(s) for s in run.stdout.splitlines()]);print(len(r),'exact controls and successful followups')
if __name__=='__main__':main()
