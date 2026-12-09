#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed camera programs, state/alias controls and target binary32 boundaries."""
import argparse
import json
import random
import struct
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='common.gal.3d.application.ui.p001'
def corpora():
 r=random.Random(2072026)
 def f(x):return struct.pack('>f',x).hex()
 z=[f(0)]*3
 def op(n,**kwargs):return dict(op=n,**kwargs)
 def run(ops,init=None,custom=False):return dict(action='camera',init=init or dict(distance=f(10)),custom=custom,external=[z,[f(1),f(2),f(3)],[f(-1),f(-2),f(-3)]],ops=ops)
 rows=[]
 def add(x):rows.append(dict(unit='common.gal.3d.application.ui.p001',case=f'probe-{len(rows):05}',input=x))
 basic=['changed','reset_t1','reset_xy','reset_xy_t1','update_view','update_rotation','update_frustum','rebuild_projection','zoom_changed','toggle_projection','zoom_reset','set_t0_t1','reset']
 add(run([op(n) for n in basic]))
 for custom in [False,True]:
  for projection in [0,1,-1,2147483647]:
   for d in [0,0.0001,10,10000,-10]:
    init=dict(position=[f(1),f(2),f(-d)],lookat=[f(3),f(-4),f(5)],projection=projection)
    ops=[op('window',xy=[5,7])]
    for i in [-1,0,1,2,3,4,5,6,7]:
     ops+=[op('view_command',value=i),op('interpolate',x=f(.3))]
    ops+=[op('ray',xy=[2,4],origin=0,direction=1),op('ray_float',xy=[f(2.25),f(4.125)],origin=0,direction=1)]+[op(n) for n in basic]
    add(run(ops,init,custom))
 for i in range(200):
  ops=[op('window',xy=[r.randrange(1,15),r.randrange(1,15)])]
  for j in range(20):
   n=r.choice(basic+['zoom','zoom_t1','min_zoom','max_zoom','rotate_screen','rotate_x','rotate_y','rotate_z','rotate_x_t1','rotate_y_t1','rotate_z_t1','interpolate','board_lookat','lookat_t1','view_command','mode','projection','mouse'])
   if n in basic:o=op(n)
   elif n in ['board_lookat','lookat_t1']:o=op(n,xyz=[f(r.uniform(-10,10)) for _ in range(3)])
   elif n in ['view_command','mode','projection']:o=op(n,value=r.randrange(-1,8))
   elif n=='mouse':o=op(n,xy=[r.randrange(-5,20),r.randrange(-5,20)])
   else:o=op(n,x=f(r.uniform(0,1) if n=='interpolate' else r.uniform(-5,5)))
   ops.append(o)
  add(run(ops,custom=bool(i%2)))
 fields=['right','up','dir','pos','camera_init','camera_pos','camera_t0','camera_t1','lookat','lookat_t0','lookat_t1','board_lookat_init','rotate_aux','rotate_t0','rotate_t1','nc','fc','ntl','ntr','nbl','nbr','ftl','ftr','fbl','fbr',0,1,2,['right',0],['up',0]]
 for a in fields:
  for b in [a,0,'pos','dir']:
   for proj in [0,1]:
    for ray in ['ray','ray_float']:
     ops=[op('projection',value=proj),op('window',xy=[5,7]),op(ray,xy=[2,4] if ray=='ray' else [f(2.25),f(4.125)],origin=a,direction=b)]
     add(run(ops))
 for word in ['00000000','80000000','00000001','7f7fffff','ff7fffff','7f800000','ff800000','7fc12345','ffc54321','7f812345']:
  for n in ['distance','zoom','zoom_t1','min_zoom','max_zoom','rotate_screen','rotate_x','rotate_y','rotate_z','rotate_x_t1','interpolate']:
   add(run([op('window',xy=[5,7])]+([] if n=='distance' else [op(n,x=word)]),dict(distance=word) if n=='distance' else None))
 r=random.Random(207300)
 special=['00000000','80000000','7f800000','ff800000','7fc12345','ffc54321','7f812345','ff854321','3f800000','00000001','7f7fffff']
 for i in range(500):
  m=[[f(r.uniform(-4,4)) for _ in range(4)] for _ in range(4)]
  if i>=300:
   for j in range(r.randrange(1,8)):m[r.randrange(4)][r.randrange(4)]=r.choice(special)
  n=r.choice(['view_matrix','rotation_matrix'])
  add(run([op('window',xy=[3,4]),op(n,matrix=m),op('update_frustum')]))
 for i in range(250):
  xyz=[r.choice(special) if r.randrange(3)==0 else f(r.uniform(-10,10)) for _ in range(6)]
  add(run([op('window',xy=[3,4]),op('toggle_projection')],dict(position=xyz[:3],lookat=xyz[3:],projection=r.choice([0,1]))))
 for n in ['board_lookat','lookat_t1']:
  for i in range(80):
   xyz=[r.choice(special) for _ in range(3)]
   add(run([op('window',xy=[3,4]),op(n,xyz=xyz),op('interpolate',x=f(.5))]))
 for i in range(500):
  ops=[op('window',xy=[3,4])]
  init=dict(position=[r.choice(special) if r.randrange(3)==0 else f(r.uniform(-10,10)) for _ in range(3)],lookat=[r.choice(special) if r.randrange(3)==0 else f(r.uniform(-10,10)) for _ in range(3)],projection=i%2)
  for j in range(10):
   n=r.choice(['rotate_screen','rotate_x','rotate_y','rotate_z','view_matrix','board_lookat','zoom','zoom_t1','min_zoom','max_zoom','interpolate','ray','ray_float','set_t0_t1','lookat_t1'])
   if n in ['rotate_screen','rotate_x','rotate_y','rotate_z','zoom','zoom_t1','min_zoom','max_zoom']:o=op(n,x=r.choice(special) if r.randrange(3)==0 else f(r.uniform(-5,5)))
   elif n=='interpolate':o=op(n,x=f(r.uniform(0,1)))
   elif n in ['board_lookat','lookat_t1']:o=op(n,xyz=[r.choice(special) if r.randrange(3)==0 else f(r.uniform(-10,10)) for _ in range(3)])
   elif n=='view_matrix':o=op(n,matrix=[[r.choice(special) if r.randrange(3)==0 else f(r.uniform(-2,2)) for _ in range(4)] for _ in range(4)])
   elif n=='ray':o=op(n,xy=[1,2],origin=0,direction=1)
   elif n=='ray_float':o=op(n,xy=[f(1.25),f(2.5)],origin=0,direction=1)
   else:o=op(n)
   ops.append(o)
  add(run(ops,init,custom=bool(i%2)))

 # Preserve negative/zero window behavior, retained caches/focal state and all
 # defined ray edges; non-positive dimensions skip cache rebuilding in C++.
 for projection in [0,1,-2147483648,2147483647]:
  for xy in [[0,0],[0,5],[5,0],[-1,5],[5,-1],[-2147483648,-2147483648]]:
   add(run([op('projection',value=projection),op('window',xy=xy),op('rebuild_projection'),op('reset'),op('window',xy=[5,7]),op('window',xy=xy),op('update_frustum'),op('toggle_projection')]))
 for x,y in [(0,0),(4,6)]:
  add(run([op('window',xy=[5,7]),op('ray',xy=[x,y],origin=0,direction=1)]))
 for xy in [['80000000','80000000'],['409fffff','40dfffff']]:
  add(run([op('window',xy=[5,7]),op('ray_float',xy=xy,origin=0,direction=1)]))
 for xy in [[0,0],[0,7],[5,7],[5,0],[1,1],[4,6]]:
  add(run([op('window',xy=[5,7]),op('mouse',xy=xy),op('mouse_ray',origin=0,direction=1)]))
 # Keep primitive exponent coverage in the same genuine source/native/wasm stream.
 for sign in [0,0x80000000]:
  for exponent in range(256):
   for mantissa in [0,1,0x7fffff]:
    add(dict(action='math',x=f'{sign|(exponent<<23)|mantissa:08x}'))
 for x in [0,-0.0,1e-45,-1e-45,1e-20,-1e-20,0.1,-0.1,6.283185307,-6.283185307,1000,-1000,100000,-100000]:
  add(dict(action='normalize',x=f(x)))
 for x in ['7fc12345','ff854321']:
  add(dict(action='normalize',x=x))
 # A legitimate derived host can seed its protected pixel caches. Retain
 # floor(-0) before index conversion: the four interpolation weights must
 # produce the same -0 origin for either signed zero input coordinate.
 ops=[op('projection',value=0),op('window',xy=[1,1])]
 for target in ['nc',['up',0],['up',1],['right',0]]:
  ops.append(op('seed',slot=target,xyz=['80000000']*3))
 ops.append(op('seed',slot=['right',1],xyz=['bf800000']*3))
 for xy in [['80000000']*2,['00000000']*2]:
  ops.append(op('ray_float',xy=xy,origin=0,direction=1))
 add(run(ops))
 # Both packed X/Y lanes prefer the next-up product when its 0*infinity
 # generates real indefinite alongside a distinct existing NaN payload.
 for payload in ['7fc12345','ffc54321','7f812345','ff854321']:
  for infinity in ['7f800000','ff800000']:
   ops=[op('projection',value=0),op('window',xy=[1,1])]
   for target,xyz in [('nc',['00000000']*3),(['up',0],[payload]*3),(['up',1],[infinity]*3),(['right',0],['00000000']*3),(['right',1],['00000000']*3)]:
    ops.append(op('seed',slot=target,xyz=xyz))
   ops.append(op('ray_float',xy=['80000000']*2,origin=0,direction=1))
   add(run(ops))
 # Reduced separately compiled-adapter regressions: nonfinite view inverses
 # distinguish the up-axis and near/far corner SSE2 destinations.
 for projection in [0,1]:
  ops=[op('projection',value=projection),op('window',xy=[3,4])]
  rays=[op('ray',xy=[1,2],origin=0,direction=1),op('ray_float',xy=[f(1.25),f(2.5)],origin=0,direction=1)]
  add(run(ops+[op('zoom',x='80000000')]+rays))
  for distance in ['80000000','7f800000','ff800000','7fc12345','ffc54321','7f812345','ff854321']:
   add(run(ops+rays,dict(distance=distance)))
 public=[];refused=[]
 for row in rows:
  row['case']=row['case'].replace('probe-','camera-')
  # These five explicit interpolation assertion controls are not public success
  # cases. Partition from the source assertion, never from observed replies.
  bad=any(o['op']=='interpolate' and not(struct.unpack('>f',bytes.fromhex(o['x']))[0]>=0) for o in row['input'].get('ops',[]))
  (refused if bad else public).append(row)
 return public,refused

def contents(rows):
 return ''.join(json.dumps(x,separators=(',',':'),ensure_ascii=True)+'\n' for x in rows).encode('ascii')
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');args=p.parse_args()
 public,refused=corpora()
 for path,rows in [(ROOT/f'port/cases/{UNIT}.jsonl',public),(ROOT/'port/fixtures/camera_source/refused.jsonl',refused)]:
  data=contents(rows)
  if args.check:assert path.read_bytes()==data,('camera corpus drift',str(path))
  else:path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
 print(f'{len(public)} camera programs; {len(refused)} explicit assertion controls')
if __name__=='__main__':main()
