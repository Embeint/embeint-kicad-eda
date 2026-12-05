#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Exact live comparison, plus every control and its successful continuation.

Fresh replies, identities, state and ordered events are compared; no stored
golden, tolerance, ignored case or successful classification of a refusal.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

ROOT=Path(__file__).resolve().parents[2]
UNIT='common.io.application.ui.p001'
CASES=ROOT/'port/cases'/f'{UNIT}.jsonl'
CONTROLS=ROOT/'port/oracle/fixtures/common-io-p001-controls.jsonl'
def records(path):
    return [json.loads(l) for l in path.read_text().splitlines()]
def replay(controls):
    return [v for c in controls for v in (c['request'],c['followup'])]
def execute(binary,requests):
    data=''.join(json.dumps(v,separators=(',',':'))+'\n' for v in requests)
    run=subprocess.run([binary],input=data,text=True,capture_output=True,timeout=60,check=True)
    out=[json.loads(l) for l in run.stdout.splitlines()]
    assert len(out)==len(requests),(binary,len(out),len(requests))
    for q,r in zip(requests,out):
        assert q['unit']==r['unit'] and q['case']==r['case'],(q,r)
    return out,run.stderr
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--unit',choices=[UNIT],default=UNIT,
                   help='explicit owning unit for workflow admission and replay')
    p.add_argument('--oracle',required=True)
    p.add_argument('--rust',required=True)
    p.add_argument('--out',required=True,type=Path)
    args=p.parse_args()
    cases=records(CASES);controls=records(CONTROLS);requests=cases+replay(controls)
    assert len({r['case'] for r in requests})==len(requests)
    args.out.mkdir(parents=True,exist_ok=True)
    replies={}
    for name,binary in [('cpp',args.oracle),('rust',args.rust)]:
        out,stderr=execute(binary,requests)
        replies[name]=out
        (args.out/f'{name}.jsonl').write_text(''.join(json.dumps(v,separators=(',',':'),sort_keys=True)+'\n' for v in out))
        (args.out/f'{name}.stderr').write_text(stderr)
        for q,r in zip(cases,out):
            assert 'result' in r,('public request did not succeed',name,q['case'],r)
        for i,c in enumerate(controls):
            r=out[len(cases)+2*i];follow=out[len(cases)+2*i+1]
            assert r=={'unit':UNIT,'case':c['request']['case'],'error':c['error']},(name,c,r)
            assert 'result' in follow,(name,c,follow)
    mismatches=[{'request':q,'cpp':a,'rust':b} for q,a,b in zip(requests,replies['cpp'],replies['rust']) if a!=b]
    report={'unit':UNIT,'public_cases':len(cases),'controls':len(controls),'successful_followups':len(controls),
            'requests':len(requests),'compared':len(requests)-len(mismatches),'mismatches':len(mismatches),
            'deferrals':sum(r.get('error',{}).get('kind')=='unported' for r in replies['rust']),
            'cpp_replies_sha256':hashlib.sha256((args.out/'cpp.jsonl').read_bytes()).hexdigest(),
            'case_sha256':hashlib.sha256(CASES.read_bytes()).hexdigest(),
            'control_sha256':hashlib.sha256(CONTROLS.read_bytes()).hexdigest()}
    (args.out/'comparison.json').write_text(json.dumps(report,indent=2)+'\n')
    (args.out/'mismatches.json').write_text(json.dumps(mismatches,indent=2)+'\n')
    print(json.dumps(report))
    assert not mismatches,(len(mismatches),mismatches[:1])
if __name__=='__main__':
    main()
