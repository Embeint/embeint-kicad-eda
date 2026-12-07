#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Run every source-domain refusal followed by a genuine successful grid call."""
import argparse
import json
import subprocess
from pathlib import Path
UNIT='libs.kimath.src.geometry.vector_utils.application.pure.p001'
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--oracle',required=True);a=p.parse_args()
 requests=[];expected=[]
 for line in (Path(__file__).parent/'fixtures/vector-utils-controls.jsonl').read_text().splitlines():
  c=json.loads(line);r=c['request'];requests.append(r);expected.append(dict(unit=UNIT,case=r['case'],error=c['error']))
  r=dict(unit=UNIT,case=r['case']+'-followup',input=dict(op='round_grid',point=[3,-3],grid=2));requests.append(r);expected.append(dict(unit=UNIT,case=r['case'],result=dict(point=[4,-4])))
 for case,value,result in [
  ('nan',dict(op='length_ratio',segment=[[0,0],[0,0]],point=[0,0]),dict(bits='fff8000000000000')),
  ('infinity',dict(op='length_ratio',segment=[[0,0],[0,0]],point=[1,0]),dict(bits='7ff0000000000000')),
  ('short-circuit',dict(op='projected_ratio',segment=[[-2147483648,0],[-1,0]],point=[2147483647,0]),dict(bits='3ff0000000000000')),
  ('same-identity',dict(op='nearest_endpoint',segment=[[1,1],[1,1]],point=[0,0]),dict(point=[1,1],endpoint='a')),
  ('tie-identity',dict(op='nearest_endpoint',segment=[[-10,0],[10,0]],point=[0,4]),dict(point=[-10,0],endpoint='a')),
 ]:
  requests.append(dict(unit=UNIT,case=case,input=value));expected.append(dict(unit=UNIT,case=case,result=result))
 r=subprocess.run([a.oracle],input=''.join(json.dumps(x)+'\n' for x in requests),text=True,capture_output=True,check=True,timeout=60)
 actual=[json.loads(x) for x in r.stdout.splitlines()];assert actual==expected,[(a,b) for a,b in zip(actual,expected) if a!=b][:5]
 print(len(actual),'genuine vector utility refusal/continuation/defined probes pass')
if __name__=='__main__': main()
