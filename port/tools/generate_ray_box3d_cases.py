#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public deterministic fully initialized ray/bound states; no projected replies."""
import argparse
import copy
import itertools
import json
import math
from pathlib import Path
import random
import struct
import generate_ray_box3d as source
ROOT=Path(__file__).resolve().parents[2]
UNIT='3d.viewer.3d_rendering.raytracing.shapes3d.application.pure.p001'
WORDS=[0,0x80000000,1,0x80000001,0x007fffff,0x00800000,0x3f800000,0xbf800000,0x7f7fffff,0xff7fffff,0x7f800000,0xff800000,0x7fc00001,0xffc12345,0x7f800001,0xff812345]
ALIAS_FIELDS=[f'box.{n}.{a}' for n in ['min','max'] for a in 'xyz']+[f'ray.{n}.{a}' for n in ['origin','direction','inverse'] for a in 'xyz']+['ray.slopes.'+s for s in ['ibyj','jbyi','kbyj','jbyk','ibyk','kbyi']]+['ray.offsets.c_'+s for s in ['xy','xz','yx','yz','zx','zy']]
def hx(value):return f'{value:08x}'
def bits(value):
 try:return struct.pack('>f',value).hex()
 except OverflowError:return hx(0xff800000 if value<0 else 0x7f800000)
def f32(value):return struct.unpack('>f',bytes.fromhex(bits(value)))[0]
def vector(values):return [bits(v) for v in values]
def state(label,classification,origin=(0.,0.,0.),direction=None):
 d=direction or tuple({'M':-1.,'P':1.,'O':0.}[s] for s in label)
 inv=tuple(1./v if v else math.copysign(math.inf,v) for v in d)
 x,y,z=origin;i,j,k=d;iv,jv,kv=inv
 slopes=[f32(i*jv),f32(j*iv),f32(k*jv),f32(j*kv),f32(i*kv),f32(k*iv)]
 ibyj,jbyi,kbyj,jbyk,ibyk,kbyi=slopes
 offsets=[f32(y-f32(jbyi*x)),f32(z-f32(kbyi*x)),f32(x-f32(ibyj*y)),f32(z-f32(kbyj*y)),f32(x-f32(ibyk*z)),f32(y-f32(jbyk*z))]
 return dict(origin=vector(origin),direction=vector(d),inverse=vector(inv),classification=classification,ray_id=0,negative=[int(v<0) for v in d],slopes=[bits(v) for v in slopes],offsets=[bits(v) for v in offsets])
def fixture(ray,lo=(-1.,-1.,-1.),hi=(1.,1.,1.),out='7fcabcde'):
 return {'box':{'min':vector(lo),'max':vector(hi)},'ray':ray,'ops':[{'op':'bounds'},{'op':'intersect'},{'op':'distance','out':out}]}
def programs():
 _,labels,groups=source.branches();rng=random.Random(0x3DB0204);public=[];controls=[]
 def add(name,value,undefined=False):(controls if undefined else public).append(dict(unit=UNIT,case=name,input=value))
 for idx,label in enumerate(labels):
  baseline=fixture(state(label,idx));add('class-'+label,copy.deepcopy(baseline))
  absent=copy.deepcopy(baseline);absent['ops']=[dict(op='distance',out=None)];add('null-write-'+label,absent,True)
  absent=copy.deepcopy(baseline);axis=next(i for i,c in enumerate(label) if c!='O');absent['ray']['origin'][axis]=bits(-3. if label[axis]=='M' else 3.);absent['ops']=[dict(op='distance',out=None),dict(op='intersect')];add('null-rejected-'+label,absent)
  for i in range(100):
   origin=[f32(rng.uniform(-6,6)) for _ in range(3)];d=[0. if c=='O' else (-1. if c=='M' else 1.)*rng.choice([.25,.5,1.,2.,4.]) for c in label]
   lo=[f32(rng.uniform(-4,0)) for _ in range(3)];hi=[f32(rng.uniform(0,4)) for _ in range(3)]
   if i%7==0:lo,hi=hi,lo
   add(f'coherent-{label}-{i:03}',fixture(state(label,idx,origin,d),lo,hi,hx(rng.getrandbits(32))))
  paths=[('box',n,a) for n in ['min','max'] for a in range(3)]+[('ray',n,a) for n in ['origin','direction','inverse','slopes','offsets'] for a in range(len(baseline['ray'][n]))]
  for field,(owner,key,axis) in enumerate(paths):
   for word in WORDS:
    value=copy.deepcopy(baseline);value[owner][key][axis]=hx(word);add(f'bits-{label}-{field:02}-{word:08x}',value)
  for axis,a,b in itertools.product(range(3),[0x7fc00001,0x7f800002,0xffc00003],[0xffc00004,0xff800005,0x7fc00006]):
   value=copy.deepcopy(baseline);value['box']['min'][axis]=value['box']['max'][axis]=hx(a);value['ray']['origin'][axis]=hx(b);value['ray']['inverse'][axis]=hx(a^0x100);add(f'nan-operands-{label}-{axis}-{a:08x}-{b:08x}',value)
 for i in range(1200):
  idx=rng.randrange(26);value=fixture(state(labels[idx],idx))
  for owner,key in [('box','min'),('box','max')]+[('ray',n) for n in ['origin','direction','inverse','slopes','offsets']]:value[owner][key]=[hx(rng.getrandbits(32)) for _ in value[owner][key]]
  value['ray']['ray_id']=rng.getrandbits(32);value['ray']['negative']=[rng.getrandbits(32) for _ in range(3)];add(f'raw-{i:04}',value)
 for idx in [-2**31,-1,26,27,100,2**31-1]:
  value=fixture(state('PPP',idx));value['ops']+=[dict(op='distance',out=None)];add(f'unknown-class-{idx}',value)
 for count in [0,1,256]:
  value=fixture(state('PPP',7));value['ops']=[dict(op='intersect')]*count;add(f'operation-count-{count}',value)
 # One input forces each individual source guard while every earlier guard
 # retains its baseline state. Include the defined null no-write call and an
 # SNaN output slot whose bits must survive the rejected call unchanged.
 offset_names=['c_xy','c_xz','c_yx','c_yz','c_zx','c_zy']
 for idx,label in enumerate(labels):
  for number,check in enumerate(groups[label][0]):
   value=fixture(state(label,idx),out='7f801234')
   if check[0]=='origin':
    _,axis,comparison,_=check;value['ray']['origin']['xyz'.index(axis)]=bits(3. if comparison=='>' else -3.)
   else:
    *_,offset,comparison=check;value['ray']['offsets'][offset_names.index(offset)]=bits(100. if comparison=='>' else -100.)
   value['ops'].insert(2,dict(op='distance',out=None));add(f'guard-witness-{label}-{number}',value)
 # A legal float output pointer can alias a field of the mutable actual box or
 # ray. First and conditional writes then change the later source expressions.
 for idx,label in enumerate(labels):
  for field_no,field in enumerate(ALIAS_FIELDS):
   for word in [None,0x7fc00123,0xff800321,0x80000000,0x7f800000]:
    value=fixture(state(label,idx),lo=(-5.,-2.,-10.),hi=(1.,2.,3.))
    if word is not None:
     owner,part,member=field.split('.')
     key={'slopes':['ibyj','jbyi','kbyj','jbyk','ibyk','kbyi'],'offsets':['c_xy','c_xz','c_yx','c_yz','c_zx','c_zy']}.get(part,list('xyz')).index(member)
     value[owner][part][key]=hx(word)
    value['ops']=[dict(op='distance',out=dict(field=field)),dict(op='bounds'),dict(op='ray'),dict(op='intersect')]
    add(f'alias-{label}-{field_no:02}-'+('baseline' if word is None else hx(word)),value)
 for i in range(300):
  idx=rng.randrange(26);value=fixture(state(labels[idx],idx),lo=(-5.,-2.,-10.),hi=(1.,2.,3.));value['ops']=[]
  for _ in range(rng.randrange(1,10)):
   field=rng.choice(ALIAS_FIELDS);value['ops'] += [dict(op='distance',out=dict(field=field)),dict(op='bounds'),dict(op='ray'),dict(op='intersect')]
  add(f'alias-sequence-{i:04}',value)
 return public,controls
def main():
 p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');a=p.parse_args();public,controls=programs()
 for name,values in [(f'port/cases/{UNIT}.jsonl',public),('port/controls/ray-box3d.jsonl',controls)]:
  data=''.join(json.dumps(v,separators=(',',':'))+'\n' for v in values).encode();path=ROOT/name
  if a.check:
   if path.read_bytes()!=data:raise SystemExit('ray box corpus drift: '+name)
  else:path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
 print(f'{len(public)} public programs; {len(controls)} precise null-write controls')
if __name__=='__main__':main()
