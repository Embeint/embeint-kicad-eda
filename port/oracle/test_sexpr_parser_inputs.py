#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Strict raw parser inputs and immediate valid source recovery."""
import argparse,json,subprocess
from pathlib import Path
UNIT='libs.sexpr.application.ui.p001'
def requests():
 rows=[]
 def reject(case,value,message):
  req={'unit':UNIT,'case':case,'input':value};rows.append((json.dumps(req),{'unit':UNIT,'case':case,'error':{'kind':'invalid_input','message':message}}))
 def program(steps=(),files=()):return {'op':'program','files':list(files),'steps':list(steps)}
 reject('missing',{},'missing: op')
 reject('op-type',{'op':0},'expected string: op')
 reject('unknown',{'op':'unknown'},'unknown parser operation')
 reject('shape',{'op':'program'},'unexpected or missing field')
 reject('files',program(files=[{}]*9),'expected bounded files')
 reject('file-shape',program(files=[{}]),'unexpected or missing field')
 reject('file-object',program(files=[None]),'expected object')
 for name in ['', '2e','2e2e','612f62','615c62']:
  reject('filename-'+name,program(files=[{'name':name,'bytes':''}]),'fixture filename')
 for name in [b'a'*256,bytes([0xc3,0xa9])*128]:
  reject('filename-capacity-'+str(len(rows)),program(files=[{'name':name.hex(),'bytes':''}]),'fixture filename')
 reject('duplicate',program(files=[{'name':'61','bytes':''}]*2),'duplicate fixture filename')
 for kind in ['get_file','parse_file']:
  for name in [b'./file',b'../file',b'/tmp/file',b'.',b'..',b'a\\b']:
   reject(kind+'-path-'+name.hex(),program(steps=[{'kind':kind,'name':name.hex()}],files=[{'name':b'file'.hex(),'bytes':b'(a)'.hex()}]),'unowned fixture path')
 reject('steps',program(steps=[{}]*257),'expected bounded steps')
 reject('step-object',program(steps=[False]),'expected object')
 reject('step-missing',program(steps=[{}]),'missing: kind')
 reject('step-type',program(steps=[{'kind':3}]),'expected string: kind')
 reject('step-unknown',program(steps=[{'kind':'unknown'}]),'unknown parser step')
 reject('step-fields',program(steps=[{'kind':'parse'}]),'unexpected or missing field')
 for value in ['g0','A0','0','00'*65537,None,False,0,[]]:
  reject('hex-'+str(len(rows)),program(steps=[{'kind':'parse','bytes':value}]),'invalid hex')
 reject('uninitialized',program(steps=[{'kind':'parse','bytes':b'. '.hex()}]),'undefined sexpr operation')
 reject('depth',program(steps=[{'kind':'parse','bytes':(b'('*130+b')'*130).hex()}]),'parser recursion limit')
 bad={'unit':None,'case':None,'error':{'kind':'invalid_request','message':'invalid JSON or duplicate key'}}
 for raw in ['', '[','{"x":0,"x":1}','{"x":1e1000}']:rows.append((raw,bad))
 good={'unit':UNIT,'case':'recovery','input':program(steps=[{'kind':'parse','bytes':b'(ok 010)'.hex()}])}
 expected={'unit':UNIT,'case':'recovery','result':{'steps':[{'tree':[['list',1,2],['symbol','6f6b',1],['integer',8,1]]}]}}
 return [item for row in rows for item in [row,(json.dumps(good),expected)]]
def check(replies):
 wanted=requests();assert len(replies)==len(wanted)
 for (request,expected),actual in zip(wanted,replies):assert actual==expected,(request[:400],expected,actual)
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');a=p.parse_args()
 r=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,check=True,timeout=120)
 check([json.loads(s) for s in r.stdout.splitlines()]);print(len(requests()),'exact parser controls and fresh-source recoveries')
if __name__=='__main__':main()
