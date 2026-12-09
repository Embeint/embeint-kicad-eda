#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Unique genuine source owners, strict floating flags and both executable links."""
import argparse,copy,hashlib,json,shlex,subprocess
from pathlib import Path
UNIT='3d.viewer.3d_rendering.application.pure.p001'
def check(db,links,deps,files,source,overlay,profile):
 for name,digest in profile['source'].items():assert hashlib.sha256(files[name]).hexdigest()==digest,name
 path=overlay/'shims/render_values.cpp';rows=[r for r in db if Path(r['file'])==path];assert len(rows)==1,'unique trackball owner'
 args=rows[0]['arguments'];assert any('render-values-adapter.dir/'in s for s in args)
 for flag in ['-DNDEBUG','-O3','-fno-fast-math','-ffp-contract=off']:assert flag in args,flag
 assert f'-DKICAD_TRACKBALL_SOURCE="{source}/3d-viewer/3d_rendering/trackball.cpp"'in args
 assert not any(r['file'].endswith('/3d_rendering/trackball.cpp')for r in db)
 for n in ['color_rgba.cpp','image.cpp']:
  rows=[r for r in db if r['file']==str(source/'3d-viewer/3d_rendering'/n)];assert len(rows)==1,n
  assert any('render-values-reference.dir/'in s for s in rows[0]['arguments'])
  for flag in ['-DNDEBUG','-O3','-fno-fast-math','-ffp-contract=off']:assert flag in rows[0]['arguments'],(n,flag)
 for n in ['trackball.cpp','trackball.h','color_rgba.h','image.h','orphaned_gl_objects.h']:assert str(source/'3d-viewer/3d_rendering'/n)in deps,n
 for driver in ['kicad-oracle','oracle-dispatch-test']:
  rows=[shlex.split(s)for s in links if '-o '+driver+' 'in s];assert len(rows)==1
  for name in ['librender-values-adapter.a','librender-values-reference.a']:assert sum(s.endswith(name)for s in rows[0])==1,(driver,name)
 compact=''.join(files['adapter'].decode().split());assert f'UNIT_ID="{UNIT}"'in compact
 for snippet in ['#includeKICAD_TRACKBALL_SOURCE','oracle::RunIsolated','normalize_quat(p)','tb_project_to_sphere(','axis_to_quat(','add_quats(a,b,d)','build_rotmatrix(matrix,p)','IMAGEimage(x,y)','image.GetWidth()','image.GetHeight()','BlendColor(colors[0],colors[1],colors[2],colors[3])','ORPHANED_GL_OBJECTS::Active()','std::make_unique<ORPHANED_GL_OBJECTS>()','if(std::isfinite(x)&&std::abs(x)>double(FLT_MAX))Bad()']:
  assert snippet in compact,snippet
 assert '#defineprivate'not in compact and '#defineprotected'not in compact

def main():
 p=argparse.ArgumentParser()
 for n in ['build','source','overlay']:p.add_argument('--'+n,required=True,type=Path)
 a=p.parse_args();profile=json.loads((a.overlay/'render_values_profile.json').read_text());db=json.loads((a.build/'compile_commands.json').read_text())
 for row in db:row['arguments']=row.get('arguments')or shlex.split(row['command'])
 links=list(dict.fromkeys(s for n in ['kicad-oracle','oracle-dispatch-test']for s in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',n],text=True).splitlines()))
 row=next(r for r in db if r['file'].endswith('/shims/render_values.cpp'));args=row['arguments'];obj=args[args.index('-o')+1];deps=subprocess.check_output(['ninja','-C',str(a.build),'-t','deps',obj],text=True)
 files={n:(a.source/n).read_bytes()for n in profile['source']};files['adapter']=(a.overlay/'shims/render_values.cpp').read_bytes()
 glm=json.loads((a.overlay/'camera_profile.json').read_text())['glm']['headers'];headers=[]
 for line in deps.splitlines():
  path=Path(line.strip())
  if path.is_file()and'/glm/'in path.as_posix():
   rel=path.as_posix().split('/glm/',1)[1];assert hashlib.sha256(path.read_bytes()).hexdigest()==glm[rel];headers.append(rel)
 assert headers
 check(db,links,deps,files,a.source,a.overlay,profile);mutations=[([r for r in db if r!=row],links,deps,files),(db+[copy.deepcopy(row)],links,deps,files)]
 for flag in ['-DNDEBUG','-O3','-fno-fast-math','-ffp-contract=off']:
  changed=copy.deepcopy(db)
  for r in changed:
   if r['file']==row['file']:r['arguments']=[s for s in r['arguments']if s!=flag]
  mutations.append((changed,links,deps,files))
 for n in profile['source']:
  changed=dict(files);changed[n]+=b'\n';mutations.append((db,links,deps,changed))
 for n in ['trackball.cpp','image.h','orphaned_gl_objects.h']:mutations.append((db,links,deps.replace(str(a.source/'3d-viewer/3d_rendering'/n),'<removed>'),files))
 for name in ['librender-values-adapter.a','librender-values-reference.a']:mutations.append((db,[s.replace(name,'removed.a')for s in links],deps,files))
 for values in mutations:
  try:check(*values,a.source,a.overlay,profile)
  except AssertionError:continue
  raise AssertionError('closure mutation escaped')
 print('genuine render value source closure;',len(mutations),'mutations;',len(headers),'GLM headers')
if __name__=='__main__':main()
