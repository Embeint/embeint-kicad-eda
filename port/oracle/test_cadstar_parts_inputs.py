#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Input validation and a successful stateful parse after each refusal."""
import argparse
import copy
import json
import subprocess
from pathlib import Path
UNIT='common.io.cadstar.application.pure.p001'

def request(case,ops):return dict(unit=UNIT,case=case,input=dict(ops=ops))

def requests():
 good=request('followup',[dict(op='parse',bytes=b'.P\nPCB\n.END\n'.hex())])
 bad=[(request('unknown',[dict(op='other')]),'unknown operation'),
      (request('fields',[dict(op='reset',extra=1)]),'unexpected or missing field'),
      (request('ops',{}),'expected array'),
      (request('ops-limit',[dict(op='reset')]*129),'too many operations'),
      (request('object',[None]),'expected object'),
      (request('op',[{}]),'expected op string'),
      (request('hex',[dict(op='parse',bytes='aaBB')]),'invalid bytes'),
      (request('odd',[dict(op='parse',bytes='a')]),'invalid bytes'),
      (request('bytes-type',[dict(op='parse',bytes=0)]),'expected bytes'),
      (request('bytes-limit',[dict(op='parse',bytes='aa'*65537)]),'too many bytes'),
      (request('unknown-rule',[dict(op='rule',name='other',bytes='',actions=True)]),'unknown rule'),
      (request('action-type',[dict(op='rule',name='PINNUM',bytes='31',actions=1)]),'expected boolean'),
      (request('long-undefined',[dict(op='long',bytes='200a09')]),'undefined CADSTAR operation'),
      (request('pin-range',[dict(op='pin',value=dict(id=2**63,position=0,kind=0,loading=None))]),'integer out of range'),
      (request('enum-range',[dict(op='pin',value=dict(id=0,position=2**31,kind=0,loading=None))]),'integer out of range'),
      (request('enum-float',[dict(op='pin',value=dict(id=0,position=0.,kind=0,loading=None))]),'integer out of range'),
      (request('file-mode',[dict(op='file',bytes='',mode='other',method='read_path')]),'unknown file mode'),
      (request('file-method',[dict(op='file',bytes='',mode='data',method='other')]),'unknown file method'),
      (request('symbol-limit',[dict(op='symbol',name='',alternate=None,pins=[dict(id=0,position=0,kind=0,loading=None)]*1025)]),'too many pins')]
 rows=[]
 for i,(v,message) in enumerate(bad):
  rows.append((json.dumps(v),('invalid_input',message)))
  follow=copy.deepcopy(good);follow['case']=f'after-{i}';rows.append((json.dumps(follow),None))
 for line in ['{','{"unit":"x","unit":"y","case":"z","input":{}}']:
  rows.append((line,('invalid_request','invalid JSON or duplicate key')));rows.append((json.dumps(good),None))
 return rows

def check(values):
 rows=requests();assert len(rows)==len(values)
 for (line,expected),v in zip(rows,values):
  if expected:assert v.get('error')==dict(kind=expected[0],message=expected[1]),(line,v,expected)
  else:
   assert 'result'in v,(line,v)
   model=v['result']['steps'][0]['value']['model']
   assert len(model['parts'])==1 and model['parts'][0]['name']=='50',(line,v)

def main():
 p=argparse.ArgumentParser();p.add_argument('binary');a=p.parse_args()
 r=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,timeout=120)
 assert r.returncode==0,r.stderr;check([json.loads(s) for s in r.stdout.splitlines()]);print(f'{len(requests())} controls/followups pass')
if __name__=='__main__':main()
