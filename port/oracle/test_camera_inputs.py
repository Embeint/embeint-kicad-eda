#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Strict camera request controls followed by genuine fresh-camera ray programs."""
import argparse
import copy
import json
import subprocess
from pathlib import Path
UNIT='common.gal.3d.application.ui.p001'
INVALID=('invalid_input','invalid camera input')
def fixture():
 return dict(action='camera',init=dict(distance='41200000'),custom=False,external=[['00000000']*3]*3,ops=[dict(op='window',xy=[2,2]),dict(op='changed'),dict(op='ray',xy=[0,0],origin=0,direction=1)])
def requests():
 rows=[]
 def add(v):rows.append((json.dumps(dict(unit=UNIT,case=f'bad-{len(rows):03}',input=v),separators=(',',':')),INVALID))
 for v in [{},{'action':'no'},dict(fixture(),extra=0),dict(fixture(),custom=0),dict(fixture(),init={}),dict(fixture(),init=dict(distance=0)),dict(fixture(),external=[]),dict(fixture(),ops=[{'op':'bad'}]),dict(fixture(),ops=[{'op':'changed'}]*65)]:add(v)
 for scalar in [0,True,None,'0','4120000A','gggggggg','000000000']:
  for n in ['zoom','interpolate','rotate_x']:
   v=fixture();v['ops'].append(dict(op=n,x=scalar));add(v)
 for xy in [[True,0],[2.0,2],[2147483648,2],[513,2],[2,2147483647],[],[2,2,2]]:
  v=fixture();v['ops'][0]['xy']=xy;add(v)
 for n,xy in [('ray',[-1,0]),('ray',[2,0]),('ray',[0,2]),('ray',[True,0]),('ray',[0.0,0]),('ray_float',['bf000000','00000000']),('ray_float',['40000000','00000000']),('ray_float',['7f800000','00000000']),('ray_float',['7fc12345','00000000'])]:
  v=fixture();v['ops'][-1]=dict(op=n,xy=xy,origin=0,direction=1);add(v)
 for handle in [-1,3,True,0.0,'bad',['up',-1],['right',3],['bad',0],{},['up',0,1]]:
  for key in ['origin','direction']:
   v=fixture();v['ops'][-1][key]=handle;add(v)
 for x in ['7f800000','ff800000','7f7fffff','4b800000']:
  add(dict(action='normalize',x=x))
 for x in ['bf800000','ffc12345','7fc12345']:
  v=fixture();v['ops'].append(dict(op='interpolate',x=x));add(v)
 # Signed subtraction overflows before the source mouse interior predicate.
 v=fixture();v['ops']+=[dict(op='mouse',xy=[0,-2147483648]),dict(op='mouse_ray',origin=0,direction=1)];add(v)
 for key,value in [('op',None),('extra',0)]:
  v=fixture();v['ops'][-1][key]=value;add(v)
 out=[]
 for i,row in enumerate(rows):out += [row,(json.dumps(dict(unit=UNIT,case=f'after-{i:03}',input=fixture()),separators=(',',':')),None)]
 for i,raw in enumerate(['{','{"unit":"a","unit":"b","case":"c","input":{}}','{"unit":"'+UNIT+'","case":"duplicate","input":{"action":"math","action":"math","x":"00000000"}}']):
  out += [(raw,('invalid_request','invalid JSON or duplicate key')),(json.dumps(dict(unit=UNIT,case=f'after-raw-{i}',input=fixture()),separators=(',',':')),None)]
 for i,v in enumerate([None,[],{},dict(unit=UNIT,input=fixture()),dict(unit=UNIT,case='',input=fixture()),dict(unit=UNIT,case='x',input=None),dict(unit=0,case='x',input=fixture()),dict(unit=UNIT,case='x',input=fixture(),extra=0)]):
  out += [(json.dumps(v,separators=(',',':')),('invalid_request','expected unit, case, input object')),(json.dumps(dict(unit=UNIT,case=f'after-envelope-{i}',input=fixture()),separators=(',',':')),None)]
 # JSON integer -0 is accepted by nlohmann's signed integer path. Keep the
 # literal bytes: json.dumps would canonicalize it to 0 before either parser.
 for key in ['origin','direction']:
  req=json.dumps(dict(unit=UNIT,case='negative-zero-'+key,input=fixture()),separators=(',',':'))
  req=req.replace('"'+key+'":'+('0' if key=='origin' else '1'),'"'+key+'":-0')
  out.append((req,None))
 return out
def check(values):
 rows=requests();assert len(values)==len(rows),(len(values),len(rows))
 for (line,expected),value in zip(rows,values):
  if expected and expected[1]=='invalid JSON or duplicate key':identity=(None,None)
  else:
   req=json.loads(line);req=req if isinstance(req,dict) else {};identity=tuple(req.get(k) if isinstance(req.get(k),str) else None for k in ['unit','case'])
  assert (value.get('unit'),value.get('case'))==identity,(line,value)
  if expected:assert value.get('error')==dict(kind=expected[0],message=expected[1]),(line,value)
  else:
   steps=value.get('result',{}).get('steps',[]);assert len(steps)==4,value
   assert steps[2]['value'] is True and steps[-1]['changed'] is False,value
   assert steps[-1]['window']==[2,2] and len(steps[-1]['right_x'])==3 and len(steps[-1]['up_y'])==3,value
   assert steps[-1]['external'][0]!=['00000000']*3,value
def main():
 p=argparse.ArgumentParser();p.add_argument('binary');a=p.parse_args()
 r=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,timeout=180)
 assert r.returncode==0,r.stderr;check([json.loads(s) for s in r.stdout.splitlines()]);print(f'{len(requests())} camera controls/followups passed')
if __name__=='__main__':main()
