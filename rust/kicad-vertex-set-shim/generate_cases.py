#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public vertex identity, topology, Morton and ear predicate inputs."""
import argparse,copy,itertools,json,random,struct
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='libs.kimath.src.geometry.vertex_set.application.pure.p001'
CASES=ROOT/'port/cases'/(UNIT+'.jsonl')
CONTROLS=ROOT/'port/oracle/fixtures/vertex-set-source-controls.jsonl'
def f(x):return struct.pack('>d',x).hex()
def ring(points,parent=0):
 n=len(points)
 return [dict(i=i,x=f(x),y=f(y),parent=parent,prev=(i+n-1)%n,next=(i+1)%n) for i,(x,y) in enumerate(points)]
def graph(vertices=(),steps=(),parents=None):
 return dict(parents=parents if parents is not None else [dict(level=0,bbox=[-100,-100,200,200]),dict(level=2,bbox=[-10,-20,20,40])],vertices=copy.deepcopy(vertices),steps=copy.deepcopy(steps))
def followup(name):return dict(unit=UNIT,case=name+'-followup',input=graph([], [dict(op='z_order',x=f(0),y=f(0))]))
def generate():
 rng=random.Random(0x18020261207);cases=[];controls=[]
 def add(name,inp):cases.append(dict(unit=UNIT,case=name,input=inp))
 def refuse(name,inp,message='undefined vertex source operation'):
  controls.append(dict(request=dict(unit=UNIT,case=name,input=inp),error=dict(kind='invalid_input',message=message)))
 add('default-invalid-bbox',graph([], [dict(op='z_order',x=f(1),y=f(-1))],[dict(level=0,bbox=None)]))
 add('copy-invalid-bbox',graph([], [dict(op='bbox',box=None),dict(op='z_order',x=f(1),y=f(-1))]))
 add('empty',graph())
 for n in [0,1,2,3,4,16,17,32,64]:
  for level in [0,-1,1,2,2147483647,-2147483648]:
   points=[[i%4,i//4] for i in range(n)]
   for rev in [False,True]:
    add(f'create-{n}-{level}-{rev}',graph([], [dict(op='create',points=points[::-1] if rev else points,tail=None,user=(1<<64)-1)], [dict(level=level,bbox=[-5,-6,10,12])]))
 for i in range(120):
  n=rng.randrange(1,25);vertices=ring([(rng.randrange(-80,81),rng.randrange(-80,81)) for _ in range(n)],i%2)
  for j,v in enumerate(vertices):v.update(user=rng.randrange(3),z=rng.choice([0,0,j+1]))
  add(f'update-{i}',graph(vertices,[dict(op='update_list',v=i%n)]))
  # Every query starts from the original complete fixture; mutation snapshots
  # expose the cache and index after every reached body, including equal-z ties.
  add(f'index-{i}',graph(vertices,[dict(op='build_reflex',parent=i%2,v=i%n),dict(op='is_ear',v=i%n),dict(op='is_ear',v=i%n)]))
  for op in ['next','prev','locally_inside','middle_inside','is_ear']:
   steps=[dict(op='update_list',v=0)] if op=='is_ear' else []
   # No duplicate deletion when checking the later ear on the original ID.
   if op=='is_ear':steps=[dict(op='z_sort',v=0)]
   steps += [dict(op=op,**({'v':i%n,'matching':bool(i%2)} if op=='is_ear' else {'v':i%n} if op in ['next','prev'] else {'a':i%n,'b':(i+1)%n}))]
   add(f'{op}-{i}',graph(vertices,steps))
  add(f'split-{i}',graph(vertices,[dict(op='split',a=i%n,b=rng.randrange(n))]))
 for i in range(200):
  n=rng.randrange(1,9);vertices=ring([(rng.uniform(-10,10),rng.uniform(-10,10)) for _ in range(n)])
  for v in vertices:v.update(prev=rng.randrange(n),next=rng.randrange(n),user=rng.choice([0,1,(1<<64)-1]))
  add(f'split-alias-{i}',graph(vertices,[dict(op='split',a=rng.randrange(n),b=rng.randrange(n))]))
  add(f'insert-alias-{i}',graph(vertices,[dict(op='insert',i=-i,point=[i,-i],last=rng.randrange(n),parent=1,user=0)]))
 special=[f(0.),f(-0.),f(1.),f(-1.),f(float('inf')),f(-float('inf')),f(1e300),f(1e-300),'7ff80000000000aa','fff00000000000bb']
 for n in [1,2,16,17,32,64,128]:
  vs=ring([(1000+i,1000+i) for i in range(n)])
  add(f'reflex-equal-z-{n}',graph(vs,[dict(op='build_reflex',v=n-1)]))
 # Multiple distinct NaNs in one expression are owned results, not deferrals.
 for i in range(1000):
  vs=ring([(0,0),(1,0),(0,1)])
  for v in vs:v.update(x=rng.choice(special),y=rng.choice(special))
  add(f'area-bits-{i}',graph(vs,[dict(op='area',a=0,b=1,c=2)]))
 for width,height in itertools.product([-2147483648,-1,0,1,2147483647],repeat=2):
  for x,y in [(-1,-1),(1,1),(1,-1),(float('inf'),-float('inf'))]:
   add(f'raw-bbox-{width}-{height}-{x}-{y}',graph([], [dict(op='z_order',x=f(x),y=f(y)),dict(op='bbox',box=[2,3,width,height])],[dict(level=0,bbox=[0,0,width,height])]))
 for width,height in itertools.product([-(1<<63),-9007199254740993,9007199254740993,(1<<63)-1],repeat=2):
  for x,y in [(0,0),(1e300,-1e300),(-1e300,1e300),(float('inf'),-float('inf'))]:
   add(f'wide-bbox-{width}-{height}-{x}-{y}',graph([], [dict(op='z_order',x=f(x),y=f(y)),dict(op='bbox',box=[-2147483648,2147483647,width,height])],[dict(level=0,bbox=[0,0,width,height])]))
 for i in range(100):
  vertices=ring([(0,0),(10,0),(0,10),(2,2)])
  # Live, stale and dead cached blockers with both user-data modes.
  for j,v in enumerate(vertices):v.update(user=0,z=0,blocker=3)
  vertices[3].update(next=None,prev=None)
  index=[dict(z=z,x=f(x),y=f(y),v=3) for z,x,y in [(268435455,2,2),(805306368,2,2)]]
  parents=[dict(level=0,bbox=[-100,-100,200,200],valid=True,index=index)]
  add(f'stale-index-{i}',graph(vertices,[dict(op='is_ear',v=i%3,matching=bool(i%2))],parents))
 for x in [-2147483648.5,2147483647.5,-0.5,0.5]:
  add('split-truncated-'+str(x),graph(ring([(x,x)]),[dict(op='split',a=0,b=0)]))
 # Fracture navigation requires the neighboring coincident z point and the
 # horizontal edge; exercise both preferred z directions and fallback branches.
 for direction in ['next_z','prev_z']:
  for horizontal,pair in itertools.product([False,True],repeat=2):
   vs=ring([(0,0),(4,0 if horizontal else 2),(5,4),(0,0),(4 if pair else 7,0)])
   vs[0][direction]=3;vs[3].update(prev=4,next=2)
   for op in ['next','prev','locally_inside']:
    add(f'fracture-{direction}-{horizontal}-{pair}-{op}',graph(vs,[dict(op=op,**({'v':0} if op!='locally_inside' else {'a':0,'b':2}))]))
 for x,y in [(0,1),(1,0),(float('nan'),1)]:
  refuse(f'undefined-z-{x}-{y}',graph([], [dict(op='z_order',x=f(x),y=f(y))],[dict(level=0,bbox=[0,0,0,0])]))
 for op,step in [('insert',dict(op='insert',i=0,point=[1,2],last=0)),('split',dict(op='split',a=0,b=0)),('build',dict(op='build_reflex',v=0)),('ear',dict(op='is_ear',v=0)),('local',dict(op='locally_inside',a=0,b=0)),('middle',dict(op='middle_inside',a=0,b=0))]:
  refuse('null-link-'+op,graph([dict(i=0,x=f(0),y=f(0),parent=0)],[step]))
 for x in [2147483648.,-2147483649.,float('inf'),float('nan')]:
  refuse('split-cast-'+str(x),graph(ring([(x,0)]),[dict(op='split',a=0,b=0)]))
 for z in [0,7]:
  inp=graph(ring([(1,1)],parent=None),[dict(op='update_order',v=0)]);inp['vertices'][0]['z']=z
  if z:add('cached-order-null-parent',inp)
  else:refuse('null-parent-order',inp)
 vs=ring([(0,0),(1,1),(2,2)]);vs[2]['next']=1
 for op in ['build_reflex','middle_inside']:
  refuse('cycle-'+op,graph(vs,[dict(op=op,**({'v':0} if op=='build_reflex' else {'a':0,'b':1}))]),'nonterminating vertex traversal')
 vs=ring([(0,0),(1,0),(0,1)]);vs[0].update(prev=0,user=0);vs[1]['user']=1
 refuse('matching-cycle',graph(vs,[dict(op='is_ear',v=1,matching=True)]),'nonterminating vertex traversal')
 vs=ring([(0,0),(10,0),(0,10)])
 entries=[dict(z=z,x=f(2),y=f(2),v=0) for z in [2147483647,0]]
 refuse('unpartitioned-lower-bound',graph(vs,[dict(op='is_ear',v=1)],[dict(level=0,bbox=[-100,-100,200,200],valid=True,index=entries)]))
 # A non-sorted sequence with all predicates false is still partitioned for
 # this lower_bound key; a stronger sorting guard would reject defined code.
 entries=[dict(z=z,x=f(2),y=f(2),v=0) for z in [2147483647,1073741823]]
 add('partitioned-unsorted-index',graph(vs,[dict(op='is_ear',v=1)],[dict(level=0,bbox=[-100,-100,200,200],valid=True,index=entries)]))
 refuse('distance-overflow',graph([], [dict(op='create',points=[[-2147483648,-2147483648],[2147483647,2147483647]],tail=None)]))
 refuse('split-future-fixture-id',graph(ring([(0,0)]), [dict(op='split',a=0,b=1)]))
 refuse('same-invalid-fixture-id',graph([], [dict(op='same',a=None,b=0)]))
 refuse('bad-parent',graph([], [dict(op='z_order',parent=4,x=f(0),y=f(0))]),'invalid parent')
 add('same-null-short-circuit',graph([], [dict(op='same',a=None,b=None)]))
 refuse('vertices-resource-bound',graph([dict(i=0,x=f(0),y=f(0))]*129),'input budget exceeded')
 refuse('points-resource-bound',graph([], [dict(op='create',points=[[0,0]]*65,tail=None)]),'input budget exceeded')
 refuse('steps-resource-bound',graph([], [dict(op='same',a=None,b=None)]*65),'input budget exceeded')
 refuse('bad-hex',graph([], [dict(op='z_order',x='+'+'0'*15,y=f(0))]),'expected binary64 hex')
 for i,value in enumerate([-(1<<63)-1,1<<63,True,0.0,None,'1']):
  refuse(f'bad-box-size-{i}',graph([],[],[dict(level=0,bbox=[0,0,value,1])]),'box size out of range')
 refuse('bad-op',graph([], [dict(op='bad')]),'unknown vertex action')
 refuse('extra-key',dict(**graph(),extra=0),'unexpected or missing field')
 assert len({c['case'] for c in cases})==len(cases)
 return cases,controls

def main():
 p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');a=p.parse_args()
 cases,controls=generate()
 for path,rows in [(CASES,cases),(CONTROLS,controls)]:
  data=''.join(json.dumps(r,separators=(',',':'))+'\n' for r in rows).encode()
  if a.check:assert path.read_bytes()==data,path
  else:path.write_bytes(data)
 print(f'{len(cases)} public cases; {len(controls)} separate controls')
if __name__=='__main__':main()
