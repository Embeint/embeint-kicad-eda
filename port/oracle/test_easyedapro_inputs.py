#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Protocol and successful-recovery probes, without substituting source outcomes."""
import argparse
import json
from pathlib import Path
import subprocess
UNIT='common.io.easyedapro.application.thin.replacement.p001'


def requests():
    good={'unit':UNIT,'case':'good','input':{'kind':'prj_sheet','program':[['object',[[[110,97,109,101],['str',[65]]]]]]}}
    probes=[('{','invalid_request'),('{"unit":"x","unit":"y","case":"c","input":{}}','invalid_request')]
    for value in [{},[],None,{**good,'extra':0},{**good,'input':False}]:probes.append((json.dumps(value),'invalid_request'))
    probes.append((json.dumps({**good,'unit':'unknown-easyedapro-unit'}),'unknown_unit'))
    for i,input in enumerate([{}, {'kind':2,'program':[]},{'kind':'bad','program':[]}, {'kind':'prj_sheet','program':False},{'kind':'prj_sheet','program':[[]]},{'kind':'prj_sheet','program':[['f64','no']]},{'kind':'prj_sheet','program':[['object',[[[],['bool',2]]]]]},{'kind':'prj_sheet','program':[['null']]*65}]):
        probes.append((json.dumps({**good,'case':f'bad-{i}','input':input}),'invalid_input'))
    rows=[]
    for i,(line,kind) in enumerate(probes):
        rows.append((line,kind));rows.append((json.dumps({**good,'case':f'followup-{i}'}),'result'))
    return rows


def check(values):
    rows=requests();assert len(values)==len(rows),'missing or extra replies'
    for (line,kind),reply in zip(rows,values):
        assert reply.get('error',{}).get('kind','result')==kind,(line,kind,reply)
        if kind=='result':
            assert reply['result']['steps'][0]['exception'] is None
            assert reply['result']['steps'][0]['state']['name']==[65]


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary',type=Path);a=p.parse_args()
    run=subprocess.run([str(a.binary.resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,timeout=60)
    assert run.returncode==0,run.stderr;check([json.loads(s) for s in run.stdout.splitlines()]);print(f'{len(requests())} protocol and successful-recovery probes pass')
if __name__=='__main__':main()
