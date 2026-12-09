#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Real complete camera TU/header/GLM owners, strict flags and both final links."""
import argparse
import copy
import hashlib
import json
import shlex
import subprocess
from pathlib import Path
UNIT='common.gal.3d.application.ui.p001'
def check(db,links,deps,files,source,overlay,profile):
 for name,digest in profile['source'].items():assert hashlib.sha256(files[name]).hexdigest()==digest,name
 path=overlay/'shims/camera_source.cpp';rows=[r for r in db if Path(r['file'])==path];assert len(rows)==1,'unique camera owner'
 args=rows[0]['arguments'];assert any('camera-source-adapter.dir/'in s for s in args)
 assert '-DNDEBUG'in args and '-O3'in args and '-fno-fast-math'in args and '-ffp-contract=off'in args
 assert f'-DKICAD_CAMERA_SOURCE="{source}/common/gal/3d/camera.cpp"'in args,'pinned include definition'
 assert not any(r['file'].endswith('/common/gal/3d/camera.cpp') for r in db),'duplicate camera TU'
 for name in profile['source']:assert str(source/name)in deps,('genuine dependency',name)
 assert '/glm/glm.hpp'in deps
 for driver in ['kicad-oracle','oracle-dispatch-test']:
  rows=[shlex.split(s) for s in links if '-o '+driver+' 'in s];assert len(rows)==1
  assert sum(s.endswith('libcamera-source-adapter.a') for s in rows[0])==1,driver
 compact=''.join(files['adapter'].decode().split())
 assert f'UNIT_ID="{UNIT}"'in compact,'unit registration identity'
 assert '#defineprivate'not in compact and '#defineprotected'not in compact
 for snippet in ['#includeKICAD_CAMERA_SOURCE','static_assert(GLM_VERSION==998', 'classCamerafinal:publicCAMERA','CAMERA::Reset_T1()','CAMERA::SetT0_and_T1_current_T()','CAMERA::Interpolate(t)','normalise2PI(x)','MakeRay(p,a,b)','MakeRayAtCurrentMousePosition(a,b)','oracle::RunIsolated','if(!(t>=0.0f))Bad()','if(next==x||++n>1000000)Bad()']:
  assert snippet in compact,snippet
def main():
 p=argparse.ArgumentParser()
 for n in ['build','source','overlay']:p.add_argument('--'+n,required=True,type=Path)
 a=p.parse_args();profile=json.loads((a.overlay/'camera_profile.json').read_text())
 db=json.loads((a.build/'compile_commands.json').read_text())
 for row in db:row['arguments']=row.get('arguments')or shlex.split(row['command'])
 links=list(dict.fromkeys(s for n in ['kicad-oracle','oracle-dispatch-test'] for s in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',n],text=True).splitlines()))
 row=next(r for r in db if r['file'].endswith('/shims/camera_source.cpp'));args=row['arguments'];obj=args[args.index('-o')+1]
 deps=subprocess.check_output(['ninja','-C',str(a.build),'-t','deps',obj],text=True)
 files={n:(a.source/n).read_bytes() for n in profile['source']};files['adapter']=(a.overlay/'shims/camera_source.cpp').read_bytes()
 # Bind every GLM header actually included by this compilation to the noble
 # package. Other, unused package headers are recorded but do not enlarge closure.
 glm=[]
 for line in deps.splitlines():
  path=Path(line.strip())
  if path.is_file() and '/glm/'in path.as_posix():
   rel=path.as_posix().split('/glm/',1)[1];assert hashlib.sha256(path.read_bytes()).hexdigest()==profile['glm']['headers'][rel],path;glm.append(rel)
 assert glm,'missing audited GLM headers'
 check(db,links,deps,files,a.source,a.overlay,profile);mutations=[]
 mutations += [([r for r in db if r!=row],links,deps,files),(db+[copy.deepcopy(row)],links,deps,files)]
 for flag in ['-DNDEBUG','-O3','-fno-fast-math','-ffp-contract=off']:
  changed=copy.deepcopy(db)
  for r in changed:
   if r['file']==row['file']:r['arguments']=[x for x in r['arguments'] if x!=flag]
  mutations.append((changed,links,deps,files))
 for n in profile['source']:
  changed=dict(files);changed[n]+=b'\n';mutations.append((db,links,deps,changed))
 for driver in ['kicad-oracle','oracle-dispatch-test']:mutations.append((db,[s for s in links if '-o '+driver+' 'not in s],deps,files))
 mutations.append((db,[s.replace('libcamera-source-adapter.a','') for s in links],deps,files));mutations.append((db,links,'',files))
 for old in [b'CAMERA::Interpolate(t)',b'if(next==x||++n>1000000)Bad()',b'#include KICAD_CAMERA_SOURCE']:
  changed=dict(files);compact=b''.join(changed['adapter'].split());needle=b''.join(old.split());assert needle in compact;changed['adapter']=compact.replace(needle,b'');mutations.append((db,links,deps,changed))
 for data,link,dep,f in mutations:
  try:check(data,link,dep,f,a.source,a.overlay,profile)
  except (AssertionError,StopIteration):pass
  else:raise AssertionError('camera closure mutation escaped')
 print(f'camera closure and {len(mutations)} mutations pass; {len(glm)} genuine GLM headers bound')
if __name__=='__main__':main()
