#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Compare controls/long diagnostics and retain every reply and successful continuation."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.geometry_utils.application.ui.p001'
CONTROLS = ROOT / 'port/oracle/fixtures/geometry-utils-controls.jsonl'
DIAGNOSTICS = ROOT / 'port/oracle/fixtures/geometry-utils-long-clip-diagnostics.jsonl'


def followup(case):
    return dict(unit=UNIT,case=case+'-followup',input=dict(op='arc_count',radius=1000,error=1,angle='4076800000000000'))


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--oracle',required=True)
    p.add_argument('--rust',required=True)
    p.add_argument('--replay-dir',required=True,type=Path)
    args=p.parse_args()
    public=[json.loads(x) for x in (ROOT/'port/cases'/(UNIT+'.jsonl')).read_text().splitlines()]
    controls=[json.loads(x) for x in CONTROLS.read_text().splitlines()]
    diagnostics=[json.loads(x) for x in DIAGNOSTICS.read_text().splitlines()]
    requests=public.copy()
    expected={}
    for request in diagnostics:
        requests.extend([request,followup(request['case'])])
        expected[request['case']+'-followup']=dict(result=dict(value=70))
    for control in controls:
        request=control['request']
        requests.extend([request,followup(request['case'])])
        expected[request['case']]=dict(error=control['error'])
        expected[request['case']+'-followup']=dict(result=dict(value=70))
    out=args.replay_dir;out.mkdir(parents=True,exist_ok=True)
    payload=''.join(json.dumps(r,separators=(',',':'))+'\n' for r in requests)
    (out/'requests.jsonl').write_text(payload,newline='\n')
    outputs={}
    for name,binary in [('cpp',args.oracle),('rust',args.rust)]:
        run=subprocess.run([str(Path(binary).resolve())],input=payload.encode(),capture_output=True,timeout=900)
        (out/(name+'-native.jsonl')).write_bytes(run.stdout)
        (out/(name+'-stderr.txt')).write_bytes(run.stderr)
        if run.returncode: raise AssertionError((name,'process failed',run.returncode))
        replies=[json.loads(x) for x in run.stdout.splitlines()]
        if len(replies)!=len(requests): raise AssertionError((name,'reply count',len(replies),len(requests)))
        for request,reply in zip(requests,replies):
            if reply.get('unit')!=UNIT or reply.get('case')!=request['case']:
                raise AssertionError((name,'reply identity',request,reply))
            if request['case'] in expected:
                want=dict(unit=UNIT,case=request['case'],**expected[request['case']])
                if reply!=want: raise AssertionError((name,'control/continuation',reply,want))
        outputs[name]=replies
    compared=deferred=0
    owners=Counter()
    for cpp,rust in zip(outputs['cpp'],outputs['rust']):
        if rust.get('error',{}).get('kind')=='unported':
            error=rust['error']
            if error.get('unit') not in {
                'libs.kimath.src.math.util.application.ui.p001',
                'libs.kimath.src.geometry.shape_collisions.application.ui.p001',
                'libs.kimath.src.geometry.shape_compound.application.ui.p001',
                'libs.kimath.src.geometry.shape_rect.application.ui.p001',
            } or not error.get('upstream'):
                raise AssertionError(('unexpected dependency boundary',rust))
            if 'result' not in cpp:
                raise AssertionError(('native failure before deferred dependency',cpp,rust))
            owners[error['unit']+' :: '+error['upstream']]+=1
            deferred+=1
        else:
            if rust!=cpp: raise AssertionError(('mismatch',cpp,rust))
            compared+=1
    summary=dict(public=len(public),controls=len(controls),long_diagnostics=len(diagnostics),successful_followups=len(controls)+len(diagnostics),rows=len(requests),compared=compared,deferred=deferred,failures=0,deferred_owners=dict(owners),
        reply_sha256={name:hashlib.sha256((out/(name+'-native.jsonl')).read_bytes()).hexdigest() for name in outputs})
    (out/'replay.json').write_text(json.dumps(summary,indent=2)+'\n')
    print(json.dumps(summary,indent=2))


if __name__=='__main__':
    main()
