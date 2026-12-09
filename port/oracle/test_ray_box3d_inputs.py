#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Strict binary32 protocol controls and a real intersection after every refusal."""
import argparse
import copy
import json
import subprocess
from pathlib import Path
UNIT='3d.viewer.3d_rendering.raytracing.shapes3d.application.pure.p001'

def fixture():
 return dict(box=dict(min=['bf800000']*3,max=['3f800000']*3),ray=dict(origin=['00000000']*3,direction=['3f800000']*3,inverse=['3f800000']*3,classification=7,ray_id=0,negative=[0,0,0],slopes=['3f800000']*6,offsets=['00000000']*6),ops=[dict(op='bounds'),dict(op='intersect'),dict(op='distance',out='7fc00017')])
def request(case,value):return dict(unit=UNIT,case=case,input=value)
def requests():
 good=request('followup',fixture());bad=[]
 def change(case,path,value,message):
  data=fixture();obj=data
  for key in path[:-1]:obj=obj[key]
  obj[path[-1]]=value;bad.append((request(case,data),message))
 change('unknown',['ops'],[dict(op='other')],'unknown operation')
 change('op-fields',['ops'],[dict(op='bounds',extra=0)],'unexpected or missing field')
 change('ops-type',['ops'],{},'expected array')
 change('ops-limit',['ops'],[dict(op='intersect')]*257,'too many operations')
 change('op-object',['ops'],[None],'expected object')
 change('op-type',['ops'],[{}],'expected op string')
 change('null-write',['ops'],[dict(op='distance',out=None)],'undefined ray box operation')
 change('vector-size',['box','min'],['00000000']*2,'expected vector')
 change('vector-type',['box','min'],{},'expected vector')
 change('bits-type',['box','min'],[0]*3,'expected binary32 bits')
 change('bits-short',['box','min'],['0000000']*3,'invalid binary32 bits')
 change('bits-uppercase',['box','min'],['FFFFFFFF']*3,'invalid binary32 bits')
 change('bits-space',['box','min'],[' 0000000']*3,'invalid binary32 bits')
 change('six-size',['ray','slopes'],[],'expected six scalars')
 change('six-type',['ray','offsets'],{},'expected six scalars')
 change('flags-size',['ray','negative'],[0]*4,'expected three flags')
 change('flags-type',['ray','negative'],{},'expected three flags')
 change('flags-negative',['ray','negative'],[-1,0,0],'integer out of range')
 change('id-overflow',['ray','ray_id'],2**32,'integer out of range')
 change('enum-overflow',['ray','classification'],2**31,'integer out of range')
 change('enum-float',['ray','classification'],7.,'integer out of range')
 change('alias-fields',['ops'],[dict(op='distance',out={})],'unexpected or missing field')
 change('alias-type',['ops'],[dict(op='distance',out=dict(field=0))],'expected output field')
 change('alias-integer',['ops'],[dict(op='distance',out=dict(field='ray.ray_id'))],'unknown output field')
 change('alias-extra',['ops'],[dict(op='distance',out=dict(field='box.min.x',extra=0))],'unexpected or missing field')
 rows=[]
 for i,(v,message) in enumerate(bad):
  rows.append((json.dumps(v),('invalid_input',message)));follow=copy.deepcopy(good);follow['case']=f'after-{i}';rows.append((json.dumps(follow),None))
 for line in ['{','{"unit":"a","unit":"b","case":"x","input":{}}']:
  rows.append((line,('invalid_request','invalid JSON or duplicate key')));rows.append((json.dumps(good),None))
 for name,classification,origin in [('null-rejected',7,['40000000']*3),('unknown-class',-1,['00000000']*3)]:
  data=fixture();data['ray']['classification']=classification;data['ray']['origin']=origin;data['ops']=[dict(op='distance',out=None)]
  rows.append((json.dumps(request(name,data)),('result',[{'hit':False,'out':None}])));rows.append((json.dumps(good),None))
 return rows
def check(values):
 rows=requests();assert len(values)==len(rows)
 for (line,expected),v in zip(rows,values):
  if expected and expected[0]=='result':assert v.get('result',{}).get('steps')==expected[1],(line,v)
  elif expected:assert v.get('error')==dict(kind=expected[0],message=expected[1]),(line,v)
  else:assert v.get('result',{}).get('steps',[None,None,None])[1:]==[True,{'hit':True,'out':'bf800000'}],(line,v)
def main():
 p=argparse.ArgumentParser();p.add_argument('binary');a=p.parse_args()
 r=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,timeout=120)
 assert r.returncode==0,r.stderr;check([json.loads(s) for s in r.stdout.splitlines()]);print(f'{len(requests())} malformed controls and successful followups pass')
if __name__=='__main__':main()
