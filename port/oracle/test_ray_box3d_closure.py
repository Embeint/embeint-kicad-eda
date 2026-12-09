#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Unique unchanged source owners, real classes, precise null guard and both links."""
import argparse
import copy
import hashlib
import json
import shlex
import subprocess
from pathlib import Path
UNIT='3d.viewer.3d_rendering.raytracing.shapes3d.application.pure.p001'
PREFIX='3d-viewer/3d_rendering/raytracing/shapes3D/'
HASHES={
 '3d-viewer/3d_fastmath.h':'ff0b4486d4e9448e733ee6a4330618b22b819087b21c5878b7cb6a6311626b78',
 '3d-viewer/3d_rendering/raytracing/ray.h':'541d8d9ee37f941225712f08ce73e46164c541f03646a1a35fb80e88324fe094',
 PREFIX+'bbox_3d.h':'3848b6d56dd40c06f9a0d654c3f7f864363fbe8a26334483840733b7e5a46060',
 PREFIX+'bbox_3d.cpp':'44d619705d4a07d9b635950fcde35df20c1dd7336e093c7d260b507e080dcda5',
 PREFIX+'bbox_3d_ray.cpp':'50262fd6cf720182cebabeff60e03b7e63fdb110dc4afb0199ef663507334d46',
 PREFIX+'triangle_3d.h':'18c342d049d91f45379c966ad95e766f0b176029fd7e7903a5cae602be21f4d9'}

def check(db,links,deps,files,source,overlay):
 for name,digest in HASHES.items():assert hashlib.sha256(files[name]).hexdigest()==digest,name
 for name,target in [(PREFIX+'bbox_3d.cpp','ray-box3d-reference'),(PREFIX+'bbox_3d_ray.cpp','ray-box3d-reference'),('shims/ray_box3d.cpp','ray-box3d-adapter')]:
  path=(overlay if name.startswith('shims/') else source)/name
  rows=[r for r in db if Path(r['file'])==path];assert len(rows)==1,('unique owner',name)
  assert any('CMakeFiles/'+target+'.dir/'in s for s in rows[0]['arguments']),name
  assert '-DNDEBUG'in rows[0]['arguments'],name
  assert '-fno-fast-math'in rows[0]['arguments'] and '-ffp-contract=off'in rows[0]['arguments'],name
 for name in ['3d-viewer/3d_fastmath.h','3d-viewer/3d_rendering/raytracing/ray.h',PREFIX+'bbox_3d.h','include/plugins/3dapi/xv3d_types.h']:
  assert str(source/name) in deps,('real dependency',name)
 assert '/glm/glm.hpp'in deps,'genuine GLM header'
 for driver in ['kicad-oracle','oracle-dispatch-test']:
  rows=[shlex.split(s) for s in links if '-o '+driver+' 'in s];assert len(rows)==1;row=rows[0]
  positions=[]
  for archive in ['libcadstar-parts-source-adapter.a','libray-box3d-adapter.a','libray-box3d-reference.a']:
   pos=[i for i,s in enumerate(row) if s.endswith(archive)];assert len(pos)==1,archive;positions.append(pos[0])
  assert positions==sorted(positions),'accepted objects precede adapter/source closure'
 text=files['adapter'].decode();compact=''.join(text.split());assert '#defineprivate'not in compact
 for call in ['RAY r{}','BBOX_3D box(SFVEC3F(0.0f))','const_cast<SFVEC3F&>(box.Min())=min','const_cast<SFVEC3F&>(box.Max())=max',
              'if(absent&&box.Intersect(r))throw std::invalid_argument("undefined ray box operation")',
              'bool hit=box.Intersect(r,pointer)','outputField(op.at("out"),box,r)','out.push_back(box.Intersect(r))','oracle::RunIsolated']:
  assert ''.join(call.split()) in compact,call

def main():
 p=argparse.ArgumentParser()
 for name in ['build','source','overlay']:p.add_argument('--'+name,required=True,type=Path)
 a=p.parse_args();db=json.loads((a.build/'compile_commands.json').read_text())
 for row in db:row['arguments']=row.get('arguments') or shlex.split(row['command'])
 links=list(dict.fromkeys(s for name in ['kicad-oracle','oracle-dispatch-test'] for s in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',name],text=True).splitlines()))
 owned=[r for r in db if r['file'].endswith(('/bbox_3d.cpp','/bbox_3d_ray.cpp','/shims/ray_box3d.cpp'))];deps=''
 for row in owned:
  args=row['arguments'];obj=args[args.index('-o')+1];deps+=subprocess.check_output(['ninja','-C',str(a.build),'-t','deps',obj],text=True)
 files={name:(a.source/name).read_bytes() for name in HASHES};files['adapter']=(a.overlay/'shims/ray_box3d.cpp').read_bytes()
 check(db,links,deps,files,a.source,a.overlay);mutations=[]
 for row in owned:
  mutations += [([r for r in db if r!=row],links,deps,files),(db+[copy.deepcopy(row)],links,deps,files)]
  changed=copy.deepcopy(db)
  for r in changed:
   if r['file']==row['file']:r['arguments']=[s.replace('ray-box3d-reference.dir','other.dir').replace('ray-box3d-adapter.dir','other.dir') for s in r['arguments']]
  mutations.append((changed,links,deps,files))
 for driver in ['kicad-oracle','oracle-dispatch-test']:mutations.append((db,[s for s in links if '-o '+driver+' 'not in s],deps,files))
 for archive in ['libray-box3d-reference.a','libray-box3d-adapter.a']:mutations.append((db,[s.replace(archive,'') for s in links],deps,files))
 for name in HASHES:
  changed=dict(files);changed[name]+=b'\n';mutations.append((db,links,deps,changed))
 for old,new in [(b'if(absent&&box.Intersect(r))',b'if(absent)'),(b'if(absent&&box.Intersect(r))throw std::invalid_argument("undefined ray box operation");',b'')]:
  changed=dict(files);changed['adapter']=changed['adapter'].replace(old,new);assert changed!=files;mutations.append((db,links,deps,changed))
 mutations.append((db,links,'',files))
 for data,link,dep,f in mutations:
  try:check(data,link,dep,f,a.source,a.overlay)
  except (AssertionError,StopIteration):pass
  else:raise AssertionError('ray box closure mutation escaped')
 print(f'unchanged unique ray-box sources, real types and both links; {len(mutations)} mutations rejected')
if __name__=='__main__':main()
