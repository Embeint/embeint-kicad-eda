#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Exhaustive small comparator relations and valid allocation-grown NaN groups."""
import argparse,itertools,json,math,struct,subprocess,time
from pathlib import Path
UNIT='libs.kimath.src.geometry.vertex_set.application.pure.p001'
def bits(x):return struct.pack('>d',x).hex()
def less(a,b):
 for field in ['z','x','y','i']:
  x,y=a[field],b[field]
  if x!=y:return x<y
 return False
def defined(rows):
 def eq(a,b):return not less(a,b) and not less(b,a)
 return all(not(less(a,b) and less(b,c) and not less(a,c)) and
            not(eq(a,b) and eq(b,c) and not eq(a,c))
            for a,b,c in itertools.product(rows,repeat=3))
def request(case,rows,steps):
 vertices=[];n=len(rows)
 for j,v in enumerate(rows):
  vertices.append(dict(v,x=bits(v['x']),y=bits(v['y']),parent=0,prev=(j+n-1)%n,next=(j+1)%n))
 return dict(unit=UNIT,case=case,input=dict(parents=[dict(level=0,bbox=[-100,-100,200,200])],vertices=vertices,steps=steps))
def fixtures():
 atoms=[dict(z=z,x=x,y=y,i=i) for z,x,y,i in [
  (0,0.,0.,0),(0,0.,0.,1),(0,0.,1.,0),(0,1.,0.,0),
  (0,math.nan,0.,0),(0,0.,math.nan,0),(0,math.inf,0.,0),
  (0,-math.inf,-0.,1),(1,math.nan,0.,1),(1,1.,1.,0)]]
 small=[]
 for size,pool in [(3,atoms),(4,atoms[:6])]:
  for i,rows in enumerate(itertools.product(pool,repeat=size)):
   small.append((request(f'domain-{size}-{i}',rows,[dict(op='z_sort',v=0)]),defined(rows)))
 large=[]
 for op in ['z_sort','update_list']:
  steps=[dict(op='create',points=[[j,j%7] for j in range(64)],tail=0) for _ in range(63)]
  steps.append(dict(op=op,v=0))
  large.append(request('grown-4033-'+op,[dict(i=0,x=math.nan,y=0.,z=4294967295)],steps))
 return small,large

def execute(binary,requests,timeout):
 start=time.monotonic()
 p=subprocess.run([str(Path(binary).resolve())],input=''.join(json.dumps(q,separators=(',',':'))+'\n' for q in requests),text=True,capture_output=True,check=True,timeout=timeout)
 rows=[json.loads(x) for x in p.stdout.splitlines()]
 assert len(rows)==len(requests),(len(rows),len(requests))
 for q,r in zip(requests,rows):assert r.get('unit')==UNIT and r.get('case')==q['case']
 return rows,time.monotonic()-start

def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');p.add_argument('--report',type=Path);a=p.parse_args()
 small,large=fixtures();replies,elapsed=execute(a.binary,[q for q,_ in small],30)
 accepted=refused=0
 for (q,valid),r in zip(small,replies):
  if valid:assert 'result' in r,(q,r);accepted+=1
  else:assert r.get('error')==dict(kind='invalid_input',message='undefined vertex source operation'),(q,r);refused+=1
 measurements={}
 for q in large:
  # The cubic guard takes >90s for this defined request. The bound includes
  # the complete protocol output and snapshots, not just native zSort time.
  rows,seconds=execute(a.binary,[q],20);r=rows[0]
  assert 'result' in r,r
  assert len(r['result']['state']['vertices'])==4033
  assert len(r['result']['state']['parents'][0]['owned'])==4032
  measurements[q['case']]=seconds
 report=dict(relation_cases=len(small),accepted=accepted,refused=refused,small_seconds=elapsed,grown_vertices=4033,grown_seconds=measurements,failures=0)
 if a.report:a.report.write_text(json.dumps(report,indent=2)+'\n')
 print(json.dumps(report))
if __name__=='__main__':main()
