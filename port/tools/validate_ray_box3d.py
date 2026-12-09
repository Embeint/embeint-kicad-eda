#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Conserve every generated program and raw control with exact native agreement."""
import argparse
import collections
import hashlib
import json
import subprocess
import sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'port/oracle'))
import test_ray_box3d_inputs as controls
UNIT=controls.UNIT

def main():
 p=argparse.ArgumentParser()
 for name in ['oracle','rust']:p.add_argument('--'+name,required=True,type=Path)
 p.add_argument('--output',required=True,type=Path);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
 public=(ROOT/f'port/cases/{UNIT}.jsonl').read_text().splitlines()
 refused=(ROOT/'port/controls/ray-box3d.jsonl').read_text().splitlines()
 raw=[s for s,_ in controls.requests()];requests=public+refused+raw
 data=''.join(s+'\n' for s in requests).encode();(a.output/'requests.jsonl').write_bytes(data);streams={};bindings={}
 for name,exe in [('cpp',a.oracle),('rust-native',a.rust)]:
  exe=exe.resolve();before=hashlib.sha256(exe.read_bytes()).hexdigest()
  r=subprocess.run([str(exe)],input=data,capture_output=True,timeout=300)
  (a.output/(name+'.jsonl')).write_bytes(r.stdout);(a.output/(name+'.stderr')).write_bytes(r.stderr)
  assert r.returncode==0,(name,r.stderr[-1000:]);assert hashlib.sha256(exe.read_bytes()).hexdigest()==before
  values=[json.loads(s) for s in r.stdout.splitlines()];assert len(values)==len(requests)
  for line,value in zip(public+refused,values):
   req=json.loads(line);assert (value['unit'],value['case'])==(req['unit'],req['case'])
  assert all('result'in v for v in values[:len(public)]),(name,'public program refused')
  assert all(v.get('error')==dict(kind='invalid_input',message='undefined ray box operation') for v in values[len(public):len(public)+len(refused)])
  controls.check(values[len(public)+len(refused):])
  for request,value in zip(public,values):
   if json.loads(request)['case'].startswith('guard-witness-'):
    assert value['result']['steps'][1:]==[False,{'hit':False,'out':None},{'hit':False,'out':'7f801234'}],(name,request,value)
  streams[name]=values;bindings[name]={'path':str(exe),'sha256':before}
 failures=[dict(request=line,cpp=c,rust=r) for line,c,r in zip(requests,streams['cpp'],streams['rust-native']) if c!=r]
 counts=collections.Counter('exact_result' if 'result'in v else 'exact_refusal' for v in streams['cpp'])
 summary=dict(public=len(public),undefined_controls=len(refused),raw_controls=len(raw),requests=len(requests),counts=counts,deferrals=0,binary_bindings=bindings,failures=failures)
 (a.output/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps({k:v for k,v in summary.items() if k not in ['failures','binary_bindings']}));assert not failures,len(failures)
if __name__=='__main__':main()
