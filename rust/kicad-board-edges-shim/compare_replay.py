#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Retain and compare every row, with exact-owner base-destruction deferrals."""
import argparse,json,subprocess,hashlib
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='pcbnew.zone_manager.application.thin.replacement.p001'
def main():
    p=argparse.ArgumentParser();p.add_argument('--oracle',required=True);p.add_argument('--rust',required=True);p.add_argument('--controls',type=Path,required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();a.output.mkdir(exist_ok=True,parents=True)
    text=(ROOT/'port/cases'/f'{UNIT}.jsonl').read_bytes()+a.controls.read_bytes();(a.output/'requests.jsonl').write_bytes(text)
    streams=[]
    for name,binary in [('cpp',a.oracle),('rust',a.rust)]:
        r=subprocess.run([str(Path(binary).resolve())],input=text,capture_output=True,check=True,timeout=120);(a.output/(name+'-native.jsonl')).write_bytes(r.stdout)
        rows=[json.loads(s) for s in r.stdout.splitlines()];assert len(rows)==len(text.splitlines());streams.append(rows)
    compared=deferred=0
    expected={'kind':'unported','upstream':'KIGFX::VIEW_ITEM::~VIEW_ITEM','unit':'common.view.application.ui.p002'}
    for req,c,r in zip(text.splitlines(),*streams):
        if r.get('error')==expected:
            q=json.loads(req)
            assert q and q.get('input',{}).get('dispose') is True and 'result' in c,(q,c,r)
            assert c['unit']==r['unit'] and c['case']==r['case'];deferred+=1
        else:assert c==r,(req,c,r);compared+=1
    result=dict(rows=len(streams[0]),compared=compared,deferred=deferred,failures=0,rust_reply_sha256=hashlib.sha256((a.output/'rust-native.jsonl').read_bytes()).hexdigest())
    (a.output/'replay.json').write_text(json.dumps(result,indent=2)+'\n',newline='\n');print(result)
if __name__=='__main__':main()
