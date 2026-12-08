#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Independent protocol, domain-guard and continuation controls for both actual runners."""
import argparse
import itertools
import json
from pathlib import Path
import struct
import subprocess

UNIT='common.application.pure.p034'


def requests():
    good={'unit':UNIT,'case':'good','input':{'op':'solve','ratio':'3ff0000000000000',
          'impedance':'409f400000000000','mode':0,'target':0,
          'resistors':['4059000000000000','408f400000000000','40c3880000000000']}}
    probes=[('not-json','{','invalid_request'),
            ('duplicate','{"unit":"x","unit":"y","case":"c","input":{}}','invalid_request')]
    for i,value in enumerate([{},[],None,{'unit':UNIT,'case':'x','input':[]},
                              {**good,'extra':0},{**good,'unit':''},{**good,'case':2}]):
        probes.append((f'envelope-{i}',json.dumps(value),'invalid_request'))
    probes.append(('unknown-unit',json.dumps({**good,'unit':'common.application.pure.p999'}),'unknown_unit'))
    probes.append(('alias-unit',json.dumps({**good,'unit':'common.application.pure.p34'}),'unknown_unit'))
    for name,input,kind in [
        ('zero-font',{'op':'font','start':0,'count':1},'result'),
        ('all-int-values',{**good['input'],'mode':-2147483648,'target':2147483647},'result'),
        ('native-early-return',{**good['input'],'ratio':'0000000000000000','resistors':['7ff8000000000001']},'result'),
        ('reached-nan',{**good['input'],'resistors':['7ff8000000000001','3ff0000000000000','40c3880000000000']},'invalid_input')]:
        probes.append((name,json.dumps({**good,'case':name,'input':input}),kind))
    probes.append(('integer-minus-zero',json.dumps({**good,'case':'integer-minus-zero'}).replace('"mode": 0','"mode": -0'),'result'))
    # Independently enumerate each binary-search predicate, rather than using
    # global sortedness/NaN heuristics. Native executes only partitioned ranges.
    # These requests detect the former broad guard and preserve early returns.
    for i,values in enumerate(itertools.product([float('nan'),0.,1.,19.,1000.,10000.],repeat=3)):
        early=1000.<values[0] or 1000.>values[-1]
        partitioned=all(not any(not left and right for left,right in zip(row,row[1:]))
                        for j,a in enumerate(values) for row in [[b<a/19. for b in values[:j]]])
        kind='result' if early or partitioned else 'invalid_input'
        request={**good,'case':f'partition-{i}','input':{**good['input'],'resistors':[struct.pack('>d',v).hex() for v in values]}}
        probes.append((request['case'],json.dumps(request),kind))
    rows=[]
    for i,(_,line,kind) in enumerate(probes):
        parsed=None
        if kind!='invalid_request':parsed=json.loads(line)
        rows.append((line,kind, None if parsed is None else (parsed['unit'],parsed['case'])))
        follow={**good,'case':f'protocol-followup-{i}'}
        rows.append((json.dumps(follow),'result',(UNIT,follow['case'])))
    return rows


def check(values):
    rows=requests()
    assert len(values)==len(rows),'missing or extra control replies'
    for (line,kind,identity),reply in zip(rows,values):
        actual=reply.get('error',{}).get('kind','result')
        assert actual==kind,(line,kind,reply)
        if identity is not None:assert (reply.get('unit'),reply.get('case'))==identity,(line,reply)
        if 'followup' in str(reply.get('case')):
            assert reply.get('result',{}).get('dividers'),('lost successful continuation',reply)


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary',type=Path);a=p.parse_args()
    run=subprocess.run([str(a.binary.resolve())],input=''.join(r+'\n' for r,_,_ in requests()).encode(),capture_output=True,timeout=60)
    assert run.returncode==0,run.stderr
    check([json.loads(line) for line in run.stdout.splitlines()])
    print(f'{len(requests())} protocol/domain requests and successful followups pass')


if __name__=='__main__':main()
