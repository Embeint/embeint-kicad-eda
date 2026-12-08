#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Native-domain guards and raw protocol refusals, each followed by a live expression."""
import argparse
import json
from pathlib import Path
import subprocess
SOURCE='common.libeval.application.ui.p001'
HEADER='include.libeval.application.thin.replacement.p001'
PARSER='build.common.libeval.generated.thin.replacement.p001'
CONSTANTS='build.common.libeval.generated.pure.p001'
def requests():
    rows=[]
    def reject(case,input,message,unit=SOURCE):
        rows.append((json.dumps(dict(unit=unit,case=case,input=input)),dict(unit=unit,case=case,error=dict(kind='invalid_input',message=message))))
    def program(steps,kind='program'):return dict(kind=kind,units=1,steps=steps)
    reject('unknown',{},'unknown program kind')
    reject('fields',dict(kind='constants',extra=0),'unexpected fields')
    for value in [True,None,0.0,'1',2147483648]:reject('integer-'+str(value),dict(kind='program',units=value,steps=[]),'expected int32')
    reject('operator',program([dict(op=None)]),'missing operation')
    reject('dead',program([dict(op='destroy'),dict(op='clear')]),'destroyed evaluator')
    reject('negative-ctype',program([dict(op='process',text=[233])]),'negative character passed to ctype')
    reject('read-generated-value',program([dict(op='process',text=[49,47,48])]),'indeterminate parser value')
    reject('null-buffer',program([dict(op='process',text=[]),dict(op='clear'),dict(op='result',bits=0)]),'null evaluator output buffer')
    reject('not-raw',program([dict(op='feed',major=10,bits=0,valid=True,text=[])]),'raw parser not selected')
    reject('bad-major',program([dict(op='feed',major=13,bits=0,valid=True,text=[])],'parser'),'nonterminal parser input',PARSER)
    reject('null-target',program([dict(op='feed',major=12,bits=0,valid=True,text=[],target=False)],'parser'),'null evaluator callback',PARSER)
    reject('raw-text-bound',program([dict(op='feed',major=1,bits=0,valid=True,text=[120]*32)],'parser'),'expected bounded array',PARSER)
    reject('byte',dict(kind='helpers',byte=256,wide=0,scaler=0,separator=46,allow=True),'expected byte')
    reject('wide',dict(kind='helpers',byte=0,wide=4294967296,scaler=0,separator=46,allow=True),'expected uint32')
    reject('allocation-bool',dict(kind='allocation',success=1,finalize=False),'expected boolean',PARSER)
    for value in [True,-1,0.0,'0',None]:reject('bits-'+str(value),dict(kind='format',bits=value),'expected uint64')
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for raw in ['', '[', '{"x":0,"x":1}', '{"x":1e1000}']:rows.append((raw,invalid))
    for token in ['1.0','1e0','18446744073709551616','-9223372036854775809']:
        raw='{"unit":"'+SOURCE+'","case":"raw-bits","input":{"kind":"format","bits":'+token+'}}'
        rows.append((raw,dict(unit=SOURCE,case='raw-bits',error=dict(kind='invalid_input',message='expected uint64'))))
    rows.append(('{"unit":"'+SOURCE+'","case":"minus-zero","input":{"kind":"format","bits":-0}}',dict(unit=SOURCE,case='minus-zero',result=dict(bytes=[48]))))
    good=dict(unit=SOURCE,case='recovery',input=program([dict(op='process',text=[50,43,51])]))
    expected=dict(unit=SOURCE,case='recovery',result=dict(steps=[dict(valid=True,original=[50,43,51],result=[53],value=True)]))
    return [p for row in rows for p in [row,(json.dumps(good),expected)]]
def check(replies):
    expected=requests();assert len(replies)==len(expected)
    for (request,wanted),actual in zip(expected,replies):assert wanted==actual,(request,wanted,actual)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');a=p.parse_args()
    r=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,check=True,timeout=120)
    check([json.loads(s) for s in r.stdout.splitlines()]);print(len(requests()),'exact controls and expression recoveries')
if __name__=='__main__':main()
