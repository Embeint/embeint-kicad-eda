#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Conserve source programs, exact source refusals, raw controls, and accepted header callers."""
import argparse
import collections
import hashlib
import json
import subprocess
import sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'port/oracle'))
import test_idf_common_inputs as controls
UNIT=controls.UNIT
CALLER='common.io.idf.application.pure.p001'
def main():
 p=argparse.ArgumentParser();p.add_argument('--oracle',required=True);p.add_argument('--rust',required=True);p.add_argument('--output',required=True,type=Path);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
 public=(ROOT/f'port/cases/{UNIT}.jsonl').read_text().splitlines()
 refused=(ROOT/'port/controls/idf-common.jsonl').read_text().splitlines();raw=[s for s,_ in controls.requests()]
 callers=(ROOT/f'port/cases/{CALLER}.jsonl').read_text().splitlines()
 caller_controls=[json.loads(s) for s in (ROOT/'port/oracle/fixtures/io-idf-p001-controls.jsonl').read_text().splitlines()]
 requests=public+refused+raw+callers+[json.dumps(c['request']) for c in caller_controls]
 data=''.join(s+'\n' for s in requests).encode();(a.output/'requests.jsonl').write_bytes(data);streams={};bindings={}
 for name,exe in [('cpp',a.oracle),('rust-native',a.rust)]:
  exe=Path(exe).resolve();before=hashlib.sha256(exe.read_bytes()).hexdigest();r=subprocess.run([str(exe)],input=data,capture_output=True,timeout=300)
  (a.output/(name+'.jsonl')).write_bytes(r.stdout);(a.output/(name+'.stderr')).write_bytes(r.stderr)
  assert r.returncode==0,(name,r.stderr[-1000:]);assert hashlib.sha256(exe.read_bytes()).hexdigest()==before
  values=[json.loads(s) for s in r.stdout.splitlines()];assert len(values)==len(requests)
  for index,(line,value) in enumerate(zip(requests,values)):
   if len(public)+len(refused) <= index < len(public)+len(refused)+len(raw):continue
   try:request=json.loads(line)
   except ValueError:continue
   if isinstance(request,dict) and isinstance(request.get('unit'),str):assert value.get('unit')==request['unit'] and value.get('case')==request['case']
  assert all('result' in v for v in values[:len(public)]),(name,'public source program refused')
  for v in values[len(public):len(public)+len(refused)]:assert v.get('error')==dict(kind='invalid_input',message='undefined IDF source operation'),(name,v)
  controls.check(values[len(public)+len(refused):len(public)+len(refused)+len(raw)])
  for c,v in zip(caller_controls,values[-len(caller_controls):]):assert v==dict(unit=CALLER,case=c['request']['case'],error=c['error']),(name,v)
  streams[name]=values;bindings[name]={'sha256':before,'path':str(exe)}
 counts=collections.Counter();failures=[];exceptions=0;deferrals=[]
 for line,cpp,rust in zip(requests,streams['cpp'],streams['rust-native']):
  if rust.get('error',{}).get('kind')=='unported':
   assert rust['error']['unit']=='common.io.idf.application.ui.p001' and rust['error']['upstream']=='BOARD_OUTLINE::BOARD_OUTLINE' and cpp['unit']==CALLER and 'result' in cpp,(line,cpp,rust)
   counts['declared_caller_deferral']+=1;deferrals.append(rust['case']);continue
  if cpp!=rust:failures.append(dict(request=line,cpp=cpp,rust=rust));continue
  counts['exact_result' if 'result'in cpp else 'exact_refusal']+=1
  for step in cpp.get('result',{}).get('steps',[]):
   value=step.get('value',{});exceptions+=isinstance(value,dict) and ('exception'in value or isinstance(value.get('return'),dict) and 'exception'in value['return'])
 summary={'public':len(public),'undefined_controls':len(refused),'raw_controls':len(raw),'caller_requests':len(callers)+len(caller_controls),'requests':len(requests),'counts':counts,'source_exception_steps':exceptions,'deferral_ids':deferrals,'binary_bindings':bindings,'failures':failures}
 (a.output/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps({k:v for k,v in summary.items() if k not in ('binary_bindings','failures','deferral_ids')}));assert not failures,('parity failures',len(failures))
if __name__=='__main__':main()
