#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check controls and genuine successful continuations, rerun accepted UI callers, and
optionally record newly executed Rust replies for the import-free wasm replay.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.preview_items.application.pure.p001'
UI = 'include.preview_items.application.ui.p001'


def read(path):
    return [json.loads(line) for line in (ROOT / path).read_text(encoding='utf-8').splitlines()]


def execute(binary, requests):
    data=''.join(json.dumps(r,separators=(',',':'))+'\n' for r in requests)
    run=subprocess.run([str(binary)],input=data,text=True,capture_output=True,check=True,timeout=180)
    rows=[json.loads(line) for line in run.stdout.splitlines()]
    assert len(rows)==len(requests),(str(binary),len(rows),len(requests),run.stderr)
    assert [(r['unit'],r['case']) for r in rows]==[(r['unit'],r['case']) for r in requests]
    return rows


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--rust',type=Path,required=True)
    p.add_argument('--oracle',type=Path)
    p.add_argument('--native-output',type=Path)
    p.add_argument('--report',type=Path)
    args=p.parse_args()
    cases=read(f'port/cases/{UNIT}.jsonl')
    callers=read(f'port/cases/{UI}.jsonl')
    controls=read('port/oracle/fixtures/preview-items-pure-controls.jsonl')
    ui_controls=read('port/oracle/fixtures/preview-items-controls.jsonl')
    by_name={r['case']:r for r in cases}
    continuations=[by_name[c['continuation']] for c in controls]
    requests=cases+callers+[c['request'] for c in controls+ui_controls]+continuations
    rust=execute(args.rust,requests)
    compared=deferred=0
    for request, reply in zip(cases,rust):
        if 'result' in reply:
            compared+=1
        else:
            assert '-source-transition-' in request['case'],reply
            assert reply['error']['kind']=='unported',reply
            kind=request['input']['op']
            owner='common.preview_items.application.pure.p001' if kind=='bezier' else 'common.preview_items.application.ui.p001'
            assert reply['error']['unit']==owner,reply
            deferred+=1
    assert all('result' in r for r in rust[len(cases):len(cases)+len(callers)])
    first=len(cases)+len(callers)
    for c,r in zip(controls+ui_controls,rust[first:]):
        assert r=={'unit':c['request']['unit'],'case':c['request']['case'],'error':c['error']},r
    assert all('result' in r for r in rust[-len(continuations):])
    if args.oracle:
        native=execute(args.oracle,requests)
        for a,b in zip(rust,native):
            if a.get('error',{}).get('kind')=='unported':
                assert 'result' in b, b
            else:
                assert a==b,(a,b)
    data=''.join(json.dumps(r,separators=(',',':'),sort_keys=True)+'\n' for r in rust)
    if args.native_output:
        args.native_output.write_bytes(data.encode())
    report={'unit':UNIT,'cases':len(cases),'compared' if args.oracle else 'rust_successful':compared,
            'deferred':deferred,'failures':0,'caller_cases':len(callers),
            'pure_controls':len(controls),'caller_controls':len(ui_controls),
            'successful_continuations':len(continuations),'replay_rows':len(requests),
            'native_reply_sha256':hashlib.sha256(data.encode()).hexdigest(),
            'oracle_executed':bool(args.oracle)}
    if args.report:
        args.report.write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
    print(json.dumps(report,indent=2))


if __name__=='__main__':main()
