#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Run every separate refusal through the real process, each followed by clean success."""
import json,subprocess,sys
from pathlib import Path
UNIT='libs.kimath.include.geometry.application.pure.p002'
def main():
    controls=[json.loads(l) for l in (Path(__file__).parent/'fixtures/geometry-pure-p002-controls.jsonl').read_text().splitlines()]
    requests=[]
    for c in controls:
        requests.append(c['request']);requests.append(dict(unit=UNIT,case=c['request']['case']+'-followup',input=dict(op='typed',point=[1,2],types=3,other_point=[1,2],other_types=3)))
    p=subprocess.run([sys.argv[1]],input=''.join(json.dumps(q)+'\n' for q in requests),text=True,capture_output=True,check=True,timeout=30)
    replies=[json.loads(l) for l in p.stdout.splitlines()];assert len(replies)==len(requests)
    for i,c in enumerate(controls):
        assert replies[2*i]==dict(unit=UNIT,case=c['request']['case'],error=c['error']),(c,replies[2*i])
        assert replies[2*i+1]==dict(unit=UNIT,case=requests[2*i+1]['case'],result=dict(point=[1,2],types=3,equal=True,constants=[0,1,2,4,8,16,32,64]))
    print(f'{len(controls)} genuine undefined/liveness/parser refusals and immediate successful followups pass')
if __name__=='__main__':main()
