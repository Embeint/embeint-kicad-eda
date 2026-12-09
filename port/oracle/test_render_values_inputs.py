#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Strict shape/limit/domain checks and isolated followups through real state."""
import argparse,json,subprocess
from pathlib import Path
UNIT='3d.viewer.3d_rendering.application.pure.p001'
INVALID=('invalid_input','invalid render values input')
def fixture():return dict(action='orphan',ops=[dict(op='open',slot=0),dict(op='active',slot=None),dict(op='close',slot=0)])
def requests():
 rows=[]
 def bad(v):rows.append((json.dumps(dict(unit=UNIT,case=f'bad-{len(rows):03}',input=v),separators=(',',':')),INVALID))
 for v in [{},dict(action='bad'),dict(fixture(),extra=0),dict(action='image',size=[65,65]),dict(action='image',size=[-1,0]),dict(action='image',size=[True,0]),dict(action='image',size=[1.0,0]),dict(action='image',size=[4294967296,0]),dict(action='math',memory=['0000000000000000']*1025,ops=[]),dict(action='math',memory=[],ops=[dict(op='x')]*4097),dict(action='orphan',ops=[dict(op='active',slot=None)]*4097)]:bad(v)
 for word in [None,0,True,'0','7FF0000000000000','gggggggggggggggg','00000000000000000']:
  bad(dict(action='math',memory=[word],ops=[]))
 for n in ['zero','normal','normalize_quat','length','matrix','copy','cross','add_quats','scale','axis','trackball','project']:
  bad(dict(action='math',memory=[],ops=[dict(op=n)]))
 for i in [-1,1.0,True,None,4294967296,32]:
  bad(dict(action='orphan',ops=[dict(op='open',slot=i)]))
 for ops in [[dict(op='close',slot=0)],[dict(op='open',slot=0)]*2,[dict(op='active',slot=0)],[dict(op='open',slot=0,extra=1)]]:bad(dict(action='orphan',ops=ops))
 for n in ['zero','bytes3','bytes4','float3','float4','blend']:
  bad(dict(action='color',kind=n,value=[],alpha=None))
 for x in [-1,256,True,0.0,4294967296]:bad(dict(action='color',kind='bytes4',value=[x]*4,alpha=None))
 for n in ['add','sub','cross','add_quats','copy','dot','axis']:
  o=dict(op=n,a=0,b=0,d=0,x='0000000000000000');bad(dict(action='math',memory=[],ops=[o]))
 # Correctly shaped requests must reach range guards before any source call.
 for o in [dict(op=n,a=14)for n in ['zero','normal','length','normalize_quat','matrix']]+[
  dict(op='set',a=14,xyz=['0000000000000000']*3),dict(op='scale',a=14,x='3ff0000000000000'),
  dict(op='copy',a=0,d=14),dict(op='cross',a=0,b=0,d=14),dict(op='dot',a=14,b=0),
  dict(op='axis',a=0,x='0000000000000000',d=13),dict(op='add_quats',a=13,b=0,d=4),
  dict(op='trackball',d=13,xy=['0000000000000000']*4)]:
  bad(dict(action='math',memory=['0000000000000000']*16,ops=[o]))
 out=[]
 for i,row in enumerate(rows):out.extend([row,(json.dumps(dict(unit=UNIT,case=f'after-{i:03}',input=fixture()),separators=(',',':')),None)])
 for i,raw in enumerate(['{','{"unit":"a","unit":"b","case":"c","input":{}}','{"unit":"'+UNIT+'","case":"dup","input":{"action":"orphan","action":"orphan","ops":[]}}']):out.extend([(raw,('invalid_request','invalid JSON or duplicate key')),(json.dumps(dict(unit=UNIT,case=f'after-raw-{i}',input=fixture()),separators=(',',':')),None)])
 for i,v in enumerate([None,[],{},dict(unit=UNIT,input=fixture()),dict(unit=UNIT,case='',input=fixture()),dict(unit=UNIT,case='x',input=None),dict(unit=0,case='x',input=fixture()),dict(unit=UNIT,case='x',input=fixture(),extra=0)]):out.extend([(json.dumps(v,separators=(',',':')),('invalid_request','expected unit, case, input object')),(json.dumps(dict(unit=UNIT,case=f'after-envelope-{i}',input=fixture()),separators=(',',':')),None)])
 # Preserve literal integer negative zero instead of serializing it away.
 req=json.dumps(dict(unit=UNIT,case='negative-zero-slot',input=fixture()),separators=(',',':')).replace('"slot":0','"slot":-0');out.append((req,None))
 req=json.dumps(dict(unit=UNIT,case='maximum-valid-slot',input=fixture()),separators=(',',':')).replace('"slot":0','"slot":31');out.append((req,None))
 return out

def check(values):
 rows=requests();assert len(values)==len(rows)
 for (line,expected),v in zip(rows,values):
  if expected and expected[1]=='invalid JSON or duplicate key':identity=(None,None)
  else:
   q=json.loads(line);q=q if isinstance(q,dict)else {};identity=tuple(q.get(k)if isinstance(q.get(k),str)else None for k in ['unit','case'])
  assert (v.get('unit'),v.get('case'))==identity,(line,v)
  if expected:assert v.get('error')==dict(kind=expected[0],message=expected[1]),(line,v)
  else:assert v.get('result')==dict(active=[False,True,True,False]),(line,v)
def main():
 p=argparse.ArgumentParser();p.add_argument('binary',type=Path);a=p.parse_args();r=subprocess.run([str(a.binary.resolve())],input=''.join(s+'\n'for s,_ in requests()).encode(),capture_output=True,timeout=180);assert r.returncode==0,r.stderr;check(list(map(json.loads,r.stdout.splitlines())));print(len(requests()),'render value raw controls/followups pass')
if __name__=='__main__':main()
