#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Malformed source-program controls always retain a successful constructor followup."""
import argparse
import copy
import json
import subprocess
from pathlib import Path
UNIT='common.io.idf.application.thin.replacement.p001'
def request(case,steps):return {'unit':UNIT,'case':case,'input':{'op':'program','steps':steps}}
def requests():
 good=request('followup',[{'op':'note_new'},{'op':'drill_new','args':None}])
 bad=[(request('unknown',[{'op':'missing'}]),'unknown operation'),
      (request('fields',[{'op':'note_new','extra':1}]),'unexpected or missing field'),
      (request('steps',{}),'expected array'),
      (request('step-object',[None]),'expected object'),
      (request('step-op',[{}]),'expected op string'),
      (request('constructor',[{'op':'segment','value':{}}]),'unexpected or missing field'),
      (request('ctor-object',[{'op':'segment','value':None}]),'expected object'),
      (request('ctor-name',[{'op':'segment','value':{'ctor':17}}]),'expected constructor'),
      (request('ctor-unknown',[{'op':'segment','value':{'ctor':'other'}}]),'unknown constructor'),
      (request('steps-limit',[{'op':'note_new'}]*4097),'too many steps')]
 data=[]
 for i,(value,message) in enumerate(bad):
  data.append((json.dumps(value),('invalid_input',message)))
  follow=copy.deepcopy(good);follow['case']=f'after-{i}';data.append((json.dumps(follow),None))
 data += [('{',('invalid_request','invalid JSON or duplicate key')),
          ('{"unit":"x","unit":"y","case":"c","input":{}}',('invalid_request','invalid JSON or duplicate key')),
          (json.dumps(good),None)]
 return data
def check(values):
 rows=requests();assert len(values)==len(rows)
 for (line,expected),value in zip(rows,values):
  if expected:
   assert value.get('error')==dict(kind=expected[0],message=expected[1]),(line,value,expected)
  else:assert 'result' in value,(line,value)
def main():
 p=argparse.ArgumentParser();p.add_argument('binary');a=p.parse_args();rows=requests()
 result=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in rows).encode(),capture_output=True,timeout=120)
 assert result.returncode==0,result.stderr[-1000:];check([json.loads(s) for s in result.stdout.splitlines()]);print(f'{len(rows)} malformed controls and successful followups pass')
if __name__=='__main__':main()
