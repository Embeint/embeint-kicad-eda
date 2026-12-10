#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Bind actual header/API code, the unique CAMERA source archive and final links."""
import argparse
import copy
import hashlib
import json
import shlex
import subprocess
from pathlib import Path

UNIT='include.gal.3d.application.thin.replacement.p001'
SNIPPETS=['classHeaderCamerafinal:publicCAMERA','classLifetimeCamerafinal:publicCAMERA',
          'std::vector<std::unique_ptr<CAMERA>>objects','objects[i].reset()',
          'c->Update()','c->SetMinZoom(x)','c->SetMaxZoom(x)','c->SetLookAtPos_T1(v)',
          'c->SetProjection(PROJECTION_TYPE(x))','c->SetInterpolateMode(CAMERA_INTERPOLATION(x))',
          'if(!c->focal)Bad()','constauto&target=c->GetLookAtPos_T1()',
          'constauto&frustum=c->GetFrustum()','constauto&mouse=c->GetCurMousePosition()',
          'oracle::RunIsolated']

def check(db,links,deps,files,source,overlay,profile):
    for n,digest in profile['source'].items():assert hashlib.sha256(files[n]).hexdigest()==digest,n
    rows=[r for r in db if Path(r['file'])==overlay/'shims/camera_header.cpp']
    assert len(rows)==1,'unique header compilation'
    args=rows[0]['arguments'];assert any('camera-header-adapter.dir/'in s for s in args)
    for flag in ['-DNDEBUG','-O3','-fno-fast-math','-ffp-contract=off']:assert flag in args,flag
    assert len([r for r in db if r['file'].endswith('/shims/camera_source.cpp')])==1
    assert not any(r['file'].endswith('/common/gal/3d/camera.cpp') for r in db),'duplicate CAMERA TU'
    assert str(source/'include/gal/3d/camera.h')in deps,'pinned camera header'
    assert str(source/'include/3d_enums.h')in deps,'fixed enum definitions'
    assert '/glm/glm.hpp'in deps,'actual GLM types'
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        rows=[shlex.split(s) for s in links if '-o '+driver+' 'in s];assert len(rows)==1,driver
        for archive in ['libcamera-header-adapter.a','libcamera-source-adapter.a']:
            assert sum(s.endswith(archive) for s in rows[0])==1,(driver,archive)
    compact=''.join(files['adapter'].decode().split())
    assert f'UNIT_ID="{UNIT}"'in compact
    assert '#defineprivate'not in compact and '#defineprotected'not in compact
    assert 'KICAD_CAMERA_SOURCE'not in compact,'header adapter must not include camera.cpp'
    for snippet in SNIPPETS:assert snippet in compact,snippet
    for getter in ['GetRight','GetUp','GetDir','GetPos','GetFocalLen','GetFrustum','GetLookAtPos',
                   'GetLookAtPos_T1','GetCameraPos','GetCameraInitPos','GetCurMousePosition',
                   'GetNear','GetFar','GetZoom','GetMinZoom','GetMaxZoom','GetProjection','ParametersChangedQuery']:
        assert getter+'()'in compact,getter

def main():
    p=argparse.ArgumentParser()
    for n in ['build','source','overlay']:p.add_argument('--'+n,required=True,type=Path)
    a=p.parse_args();profile=json.loads((a.overlay/'camera_profile.json').read_text())
    db=json.loads((a.build/'compile_commands.json').read_text())
    for r in db:r['arguments']=r.get('arguments')or shlex.split(r['command'])
    links=list(dict.fromkeys(s for driver in ['kicad-oracle','oracle-dispatch-test'] for s in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',driver],text=True).splitlines()))
    row=next(r for r in db if r['file'].endswith('/shims/camera_header.cpp'));args=row['arguments'];obj=args[args.index('-o')+1]
    deps=subprocess.check_output(['ninja','-C',str(a.build),'-t','deps',obj],text=True)
    files={n:(a.source/n).read_bytes() for n in profile['source']};files['adapter']=(a.overlay/'shims/camera_header.cpp').read_bytes()
    glm=[]
    for line in deps.splitlines():
        path=Path(line.strip())
        if path.is_file() and '/glm/'in path.as_posix():
            rel=path.as_posix().split('/glm/',1)[1]
            assert hashlib.sha256(path.read_bytes()).hexdigest()==profile['glm']['headers'][rel],path
            glm.append(rel)
    assert glm
    check(db,links,deps,files,a.source,a.overlay,profile)
    mutations=[([r for r in db if r!=row],links,deps,files),(db+[copy.deepcopy(row)],links,deps,files)]
    for flag in ['-DNDEBUG','-O3','-fno-fast-math','-ffp-contract=off']:
        changed=copy.deepcopy(db)
        for r in changed:
            if r['file']==row['file']:r['arguments'].remove(flag)
        mutations.append((changed,links,deps,files))
    for name in profile['source']:
        changed=dict(files);changed[name]+=b'\n';mutations.append((db,links,deps,changed))
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        mutations.append((db,[s for s in links if '-o '+driver+' 'not in s],deps,files))
    for archive in ['libcamera-header-adapter.a','libcamera-source-adapter.a']:
        mutations.append((db,[s.replace(archive,'') for s in links],deps,files))
    mutations.append((db,links,'',files))
    for snippet in SNIPPETS:
        changed=dict(files);compact=b''.join(files['adapter'].split());assert snippet.encode()in compact
        changed['adapter']=compact.replace(snippet.encode(),b'');mutations.append((db,links,deps,changed))
    for data,link,dep,f in mutations:
        try:check(data,link,dep,f,a.source,a.overlay,profile)
        except (AssertionError,StopIteration):pass
        else:raise AssertionError('camera header closure mutation escaped')
    print(f'camera header closure and {len(mutations)} mutations pass; {len(glm)} GLM headers bound')
if __name__=='__main__':main()
