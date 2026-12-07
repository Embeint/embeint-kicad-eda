#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Each refusal is immediately followed by a successful request in the same real process."""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'common.preview_items.application.pure.p001'
CONTROLS = ROOT / 'port/oracle/fixtures/bezier-manager-controls.jsonl'


def rows(is_rust=False):
    for line in CONTROLS.read_text().splitlines():
        c = json.loads(line)
        yield c['request'], dict(unit=UNIT, case=c['request']['case'], error=c.get('rust_unported',c['error']) if is_rust else c['error'])
        name = c['request']['case'] + '-followup'
        yield dict(unit=UNIT, case=name, input=dict(steps=[])), dict(unit=UNIT, case=name, result=dict(initial=dict(step=0,changed=False,last=[0,0],points=[[0,0]]*4,complete=False,reset=True),states=[]))


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--oracle');p.add_argument('--rust',required=True);p.add_argument('--replay-dir');args=p.parse_args()
    args.rust=str(Path(args.rust).resolve())
    if args.oracle: args.oracle=str(Path(args.oracle).resolve())
    controls=list(rows());payload=''.join(json.dumps(r)+'\n' for r,_ in controls)
    outputs={}
    for name,binary in [('rust',args.rust),('cpp',args.oracle)]:
        if not binary: continue
        run=subprocess.run([binary],input=payload,text=True,capture_output=True,check=True,timeout=120)
        actual=[json.loads(l) for l in run.stdout.splitlines()]
        assert len(actual)==len(controls),(name,'reply count',len(actual),len(controls))
        for (request,expected),reply in zip(rows(name=='rust'),actual):
            assert reply==expected,(name,request,reply,expected)
        outputs[name]=actual
    if args.replay_dir:
        out=Path(args.replay_dir);out.mkdir(parents=True,exist_ok=True)
        public=(ROOT/'port/cases'/(UNIT+'.jsonl')).read_text()
        requests=public+payload
        (out/'requests.jsonl').write_text(requests,newline='\n')
        for name,binary in [('rust',args.rust),('cpp',args.oracle)]:
            if not binary: continue
            r=subprocess.run([binary],input=requests,text=True,capture_output=True,check=True,timeout=120)
            lines=r.stdout.splitlines();assert len(lines)==len(requests.splitlines())
            (out/(name+'-native.jsonl')).write_text(r.stdout,newline='\n')
        if args.oracle:
            rust=[json.loads(l) for l in (out/'rust-native.jsonl').read_text().splitlines()]
            cpp=[json.loads(l) for l in (out/'cpp-native.jsonl').read_text().splitlines()]
            for r,c in zip(rust,cpp):
                assert r==c,(r,c)
            public_count=len(public.splitlines())
            assert all('result' in r for r in rust[:public_count]), 'public operation failed'
            report=dict(rows=len(rust),compared=len(rust),public=public_count,deferred=0,failures=0,controls=len(controls)//2,successful_followups=len(controls)//2,native_reply_sha256=hashlib.sha256((out/'rust-native.jsonl').read_bytes()).hexdigest())
            (out/'replay.json').write_text(json.dumps(report,indent=2)+'\n')
            print(report)
    earlier=sum('rust_unported' in json.loads(l) for l in CONTROLS.read_text().splitlines())
    print(f'{len(controls)//2} control outcomes and immediate successful followups pass on {len(outputs)} real processes; {earlier} earlier Rust host deferrals recorded separately')


if __name__=='__main__': main()
