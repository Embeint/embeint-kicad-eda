#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Each refusal is immediately followed by a successful request in the same real process."""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.convex_hull.application.ui.p001'
CONTROLS = ROOT / 'port/oracle/fixtures/convex-hull-controls.jsonl'


def rows(is_rust=False):
    for line in CONTROLS.read_text().splitlines():
        c = json.loads(line)
        yield c['request'], dict(unit=UNIT, case=c['request']['case'], error=c.get('rust_unported',c['error']) if is_rust else c['error'])
        name = c['request']['case'] + '-followup'
        yield dict(unit=UNIT, case=name, input=dict(op='points', points=[[1,2],[3,4]])), dict(unit=UNIT, case=name, result=dict(points=[[1,2],[3,4]]))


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
            compared=deferred=control_deferred=0
            after_host={json.loads(l)['request']['case']:json.loads(l) for l in CONTROLS.read_text().splitlines() if 'rust_unported' in json.loads(l)}
            for r,c in zip(rust,cpp):
                assert r['case']==c['case'] and r['unit']==c['unit']
                if r.get('error',{}).get('kind')=='unported':
                    assert r['error']==dict(kind='unported',unit='libs.kimath.src.math.util.application.ui.p001',upstream='wxOnAssert')
                    if r['case'] in after_host:
                        assert c['error']==after_host[r['case']]['error']
                        control_deferred+=1
                    else:
                        assert 'result' in c and c['result'].get('kimath_log')
                        deferred+=1
                else:
                    assert r==c,(r,c)
                    compared+=1
            report=dict(rows=len(rust),compared=compared,deferred=deferred,after_deferred_host_controls=control_deferred,failures=0,controls=len(controls)//2,successful_followups=len(controls)//2,native_reply_sha256=hashlib.sha256((out/'rust-native.jsonl').read_bytes()).hexdigest())
            (out/'replay.json').write_text(json.dumps(report,indent=2)+'\n')
            print(report)
    earlier=sum('rust_unported' in json.loads(l) for l in CONTROLS.read_text().splitlines())
    print(f'{len(controls)//2} control outcomes and immediate successful followups pass on {len(outputs)} real processes; {earlier} earlier Rust host deferrals recorded separately')


if __name__=='__main__': main()
