#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed complete 3D rendering value programs and defined-domain controls."""
import argparse,json,random,struct
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='3d.viewer.3d_rendering.application.pure.p001'
def f(x):return struct.pack('>d',x).hex()
def f32(x):return struct.pack('>f',x).hex()
def op(n,**kw):return dict(op=n,**kw)
def math(memory,ops):return dict(action='math',memory=memory,ops=ops)
def corpora():
 rows=[];refused=[]
 def add(v):rows.append(dict(unit=UNIT,case=f'render-values-{len(rows):05}',input=v))
 def bad(v):refused.append(dict(unit=UNIT,case=f'render-undefined-{len(refused):04}',input=v))
 seed=[f(x) for x in [1,2,3,4,5,6,7,8,0,0,0,0,9,10,11,12]]
 # Partial overlap preserves each source loop's actual sequence points.
 for n in ['add','sub','cross','copy']:
  for a,b,d in [(0,4,8),(0,0,0),(0,1,1),(1,0,0),(0,4,2),(2,0,1)]:
   add(math(seed,[op(n,a=a,d=d,**({}if n=='copy' else dict(b=b)))]))
 for n in ['zero','normal','normalize_quat','length','matrix']:
  add(math(seed,[op(n,a=0)]))
 add(math(seed,[op('set',a=0,xyz=[f(-1),f(2),f(0)]),op('scale',a=0,x=f(-2)),op('dot',a=0,b=4)]))
 for a,b,d in [(0,4,8),(0,4,0),(0,4,4),(0,0,0),(0,1,2)]:
  add(math(seed,[op('add_quats',a=a,b=b,d=d)]*200))
 for d in [0,1,2,4,8]:add(math(seed,[op('axis',a=0,x=f(.7),d=d)]))
 specials=[f(0),f(-0.),f(1),f(-1),f(1e-300),f(-1e-300),'0000000000000001','8000000000000001','7fefffffffffffff','ffefffffffffffff','7ff0000000000000','fff0000000000000','7ff8000000001234','fff8000000005678','7ff0000000001234','fff0000000005678']
 for w in specials:
  m=[w,f(1),f(-1),f(.2)]+[f(0)]*12
  for n in ['length','normal','normalize_quat']:
   add(math(m,[op(n,a=0)]))
  for n in ['scale','axis']:
   add(math(seed,[op(n,a=0,x=w,**(dict(d=8)if n=='axis'else {}))]))
  add(math(seed,[op('trackball',d=8,xy=[w,f(0),f(.5),f(.7)])]))
 for xy in [[f(0)]*4,[f(-0.)]*4,[f(-1),f(0),f(1),f(0)],[f(.1),f(.2),f(.3),f(.4)]]:
  add(math(seed,[op('trackball',d=8,xy=xy),op('matrix',a=8)]))
 for x in [0,.2,.5656854,.5656855,1,100,-1]:
  add(math(seed,[op('project',r=f(.8),x=f(x),y=f(0))]))
 r=random.Random(0x3d208)
 for i in range(900):
  m=[r.choice(specials) if i>=300 and r.randrange(3)==0 else f(r.uniform(-4,4)) for _ in range(16)]
  n=r.choice(['add','sub','cross','copy','dot','normal','length','scale','axis','add_quats','trackball','normalize_quat'])
  a=r.randrange(10);b=r.randrange(10);d=r.randrange(10)
  if n in ['add','sub','cross','add_quats']:o=op(n,a=a,b=b,d=d)
  elif n=='copy':o=op(n,a=a,d=d)
  elif n=='dot':o=op(n,a=a,b=b)
  elif n in ['scale','axis']:o=op(n,a=a,x=r.choice(specials)if i>=300 else f(r.uniform(-10,10)),**(dict(d=d)if n=='axis'else {}))
  elif n=='trackball':o=op(n,d=d,xy=[r.choice(specials)if i>=300 and r.randrange(3)==0 else f(r.uniform(-2,2)) for _ in range(4)])
  else:o=op(n,a=a)
  add(math(m,[o]))
 for i in range(200):
  m=[r.choice(specials[-6:])if r.randrange(3)==0 else f(r.uniform(-2,2))for _ in range(4)]+[f(0)]*12
  add(math(m,[op('matrix',a=0)]))
 for n,value in [('zero',None),('bytes3',[1,127,255]),('bytes4',[0,127,254,255])]:
  for alpha in [None,0,255]:add(dict(action='color',kind=n,value=value,alpha=alpha))
 for n in [2,3,4]:
  for i in range(80):add(dict(action='color',kind='blend',value=[[r.randrange(256)for _ in range(4)]for _ in range(n)],alpha=None))
 for i in range(256):
  for n in [3,4]:
   add(dict(action='color',kind=f'float{n}',value=[f32(x)for x in [i/255,(i-.5)/255,(i+.5)/255,1]][:n],alpha=None))
 for x in [0.,-0.,-65536,65536,1e-38,-1e-38]:
  add(dict(action='color',kind='float4',value=[f32(x)]*4,alpha=None))
 for x in ['7fc12345','ffc54321','7f800000','ff800000','7f7fffff','ff7fffff']:
  for n in [3,4]:bad(dict(action='color',kind=f'float{n}',value=[x]*n,alpha=None))
 # Finite binary64 -> binary32 conversion outside float's range is undefined.
 bad(math([f(1e30)]*16,[op('matrix',a=0)]))
 for size in [[0,0],[0,0xffffffff],[0xffffffff,0],[1,1],[1,4096],[4096,1],[64,64],[0x10000,0x10000],[0x80000000,2],[0x80000001,2]]:
  add(dict(action='image',size=size))
 for operations in [[],[op('active',slot=None)],[op('open',slot=0),op('open',slot=1),op('close',slot=1),op('close',slot=0)],[op('open',slot=0),op('open',slot=1),op('close',slot=0),op('close',slot=1)]]:
  add(dict(action='orphan',ops=operations))
 for _ in range(100):
  used=set();ops=[]
  for i in range(30):
   slot=r.randrange(8)
   if slot in used:ops.append(op('close',slot=slot));used.remove(slot)
   else:ops.append(op('open',slot=slot));used.add(slot)
  add(dict(action='orphan',ops=ops))
 # Retain distinct NaN payloads at the compiled reduction/axis sequence points.
 payloads=['7ff8000000001234','fff8000000005678','7ff0000000001234','fff0000000005678']
 for a in payloads:
  for b in payloads:
   for n in ['normal','normalize_quat']:
    add(math([a,b,f(1),f(2)]+[f(0)]*12,[op(n,a=0)]))
   for xy in [[a,b,f(1),f(0)],[f(0),f(1),a,b],[a,f(0),b,f(0)]]:
    add(math(seed,[op('trackball',d=8,xy=xy)]))
   add(math([a,b,f(1),f(2),b,a,f(3),f(4)]+[f(0)]*8,[op('add_quats',a=0,b=4,d=8)]*98))
 # Independent vadd reduction: inlined X prefers input two; Y/Z prefer input one.
 for a,b in [('fff8123456789abc','7ff123456789abcd'),('7ff80000ffffffff','fff0000000000001'),('7ff123456789abcd','fff8123456789abc'),('fff0000000000001','7ff80000ffffffff')]:
  for x,y,d in [(0,3,6),(0,1,2),(1,0,1),(3,0,0),(0,3,0),(0,3,3)]:
   add(math([a]*3+[b]*3+[a]*4,[op('add',a=x,b=y,d=d)]))
 return rows,refused

def contents(rows):return ''.join(json.dumps(x,separators=(',',':'),ensure_ascii=True)+'\n'for x in rows).encode('ascii')
def main():
 p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');a=p.parse_args();rows,refused=corpora()
 for p,rows in [(ROOT/f'port/cases/{UNIT}.jsonl',rows),(ROOT/'port/fixtures/render_values/refused.jsonl',refused)]:
  data=contents(rows)
  if a.check:assert p.read_bytes()==data,p
  else:p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
 print(len(corpora()[0]),'render values successes;',len(refused),'undefined-domain controls')
if __name__=='__main__':main()
