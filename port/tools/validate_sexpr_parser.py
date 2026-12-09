#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Conserve every parser input and source result/refusal, including both accepted callers."""
import argparse,collections,hashlib,json,subprocess,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'port/oracle'))
import test_sexpr_parser_inputs as controls
UNIT=controls.UNIT
CALLERS=['libs.sexpr.include.sexpr.application.pure.p001','libs.sexpr.application.pure.p001']
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--oracle',required=True);p.add_argument('--rust',required=True);p.add_argument('--output',required=True,type=Path);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
 public=(ROOT/f'port/cases/{UNIT}.jsonl').read_text().splitlines();refused=(ROOT/'port/controls/sexpr-parser.jsonl').read_text().splitlines();raw=[s for s,_ in controls.requests()]
 callers=[s for u in CALLERS for s in (ROOT/f'port/cases/{u}.jsonl').read_text().splitlines()];caller_controls=[json.dumps(json.loads(s)['request']) for s in (ROOT/'port/oracle/fixtures/sexpr-controls.jsonl').read_text().splitlines()]
 requests=public+refused+raw+callers+caller_controls;data=''.join(s+'\n' for s in requests).encode();(a.output/'requests.jsonl').write_bytes(data);streams={};bindings={}
 for name,exe in [('cpp',a.oracle),('rust-native',a.rust)]:
  exe=Path(exe).resolve();before=hashlib.sha256(exe.read_bytes()).hexdigest();r=subprocess.run([str(exe)],input=data,capture_output=True,timeout=240);(a.output/(name+'.jsonl')).write_bytes(r.stdout);(a.output/(name+'.stderr')).write_bytes(r.stderr);assert r.returncode==0,(name,r.stderr[-1000:]);assert hashlib.sha256(exe.read_bytes()).hexdigest()==before
  values=[json.loads(s) for s in r.stdout.splitlines()];assert len(values)==len(requests)
  for line,v in zip(requests,values):
   try:request=json.loads(line)
   except ValueError:continue
   if isinstance(request,dict) and 'unit' in request and 'case' in request:assert (v.get('unit'),v.get('case'))==(request['unit'],request['case'])
  assert all('result' in v for v in values[:len(public)]),(name,'public reference refusal')
  assert all(v.get('error',{}).get('kind')=='invalid_input' for v in values[len(public):len(public)+len(refused)]),(name,'fixture not refused')
  controls.check(values[len(public)+len(refused):len(public)+len(refused)+len(raw)]);streams[name]=values;bindings[name]={'sha256':before,'path':str(exe)}
 failures=[];counts=collections.Counter();source_exceptions=0
 for line,cpp,rust in zip(requests,streams['cpp'],streams['rust-native']):
  if cpp!=rust:failures.append({'request':line,'cpp':cpp,'rust':rust});continue
  assert cpp.get('error',{}).get('kind')!='unported','unexpected native/host deferral'
  counts['exact_result' if 'result' in cpp else 'exact_refusal']+=1
  if cpp.get('unit')==UNIT:source_exceptions+=sum('exception' in s for s in cpp.get('result',{}).get('steps',[]))
 summary={'public':len(public),'refusal_fixtures':len(refused),'raw_controls':len(raw),'caller_requests':len(callers)+len(caller_controls),'requests':len(requests),'counts':counts,'source_exception_steps':source_exceptions,'binary_bindings':bindings,'failures':failures}
 (a.output/'summary.json').write_text(json.dumps(summary,indent=2)+'\n');print(json.dumps({k:v for k,v in summary.items() if k not in ('binary_bindings','failures')}));assert not failures,('parity failures',len(failures))
if __name__=='__main__':main()
