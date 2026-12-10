#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Real Gerber header calls and unique separately compiled constructor source."""
import argparse,copy,hashlib,json,shlex,subprocess
from pathlib import Path
UNIT='gerbview.application.pure.p001'
SNIPPETS=['AM_PARAM_EVAL(k)','AM_PARAM_EVAL(Scalar(input.at("value")))',
          'AM_PARAM_EVAL::GetPriority(k)','AM_PARAM_ITEM(k,Int(input.at("value")))',
          'AM_PARAM_ITEM(k,Scalar(input.at("value")))','v.SetValue(Scalar(x))',
          'AM_PARAMv','v.SetIndex(Int(x))','std::make_unique<AM_PRIMITIVE>(metric)',
          'std::make_unique<AM_PRIMITIVE>(metric,AM_PRIMITIVE_ID(id))',
          'v->m_Params.push_back(param)','v.reset()','v.ResetToDefaults()',
          'GERBER_DIFF_RESULTv','v.overlap.OutlineCount()',
          'if(value<0||value>15)Bad()','if(id<-32||id>31)Bad()']
def check(db,links,deps,files,source,overlay,profile):
    for n,digest in profile['source'].items():assert hashlib.sha256(files[n]).hexdigest()==digest,n
    for suffix,target,key in [('/shims/gerber_values.cpp','gerber-values-adapter.dir/','adapter'),('/gerbview/am_param.cpp','gerber-values-reference.dir/','constructor')]:
        rows=[r for r in db if r['file'].endswith(suffix)];assert len(rows)==1,suffix
        args=rows[0]['arguments'];assert any(target in x for x in args)
        for flag in ['-DNDEBUG','-O3','-fno-fast-math','-ffp-contract=off']:assert flag in args,(suffix,flag)
        # color4d.h includes json_fwd.hpp through dcode.h on both paths. A
        # distribution-wide JSON installation must not mask a missing target edge.
        assert '-I'+str(source/'thirdparty/nlohmann_json') in args,(suffix,'pinned JSON include')
        assert str(source/'thirdparty/nlohmann_json/nlohmann/json_fwd.hpp') in deps[key],(suffix,'actual pinned JSON header')
    for n in ['am_param.h','am_primitive.h','excellon_defaults.h','gerber_diff.h']:
        assert str(source/'gerbview'/n)in deps['adapter'],n
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        rows=[shlex.split(s) for s in links if '-o '+driver+' 'in s];assert len(rows)==1,driver
        for archive in ['libgerber-values-adapter.a','libgerber-values-reference.a']:
            assert sum(s.endswith(archive) for s in rows[0])==1,(driver,archive)
    compact=''.join(files['adapter'].decode().split())
    assert f'UNIT_ID="{UNIT}"'in compact
    assert '#defineprivate'not in compact and '#defineprotected'not in compact
    assert 'am_param.cpp'not in compact,'constructor source must remain a separate compilation'
    for snippet in SNIPPETS:assert snippet in compact,snippet
def main():
    p=argparse.ArgumentParser()
    for n in ['build','source','overlay']:p.add_argument('--'+n,required=True,type=Path)
    a=p.parse_args();profile=json.loads((a.overlay/'gerber_values_profile.json').read_text())
    db=json.loads((a.build/'compile_commands.json').read_text())
    for r in db:r['arguments']=r.get('arguments')or shlex.split(r['command'])
    links=list(dict.fromkeys(s for n in ['kicad-oracle','oracle-dispatch-test'] for s in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',n],text=True).splitlines()))
    deps={}
    for key,suffix in [('adapter','/shims/gerber_values.cpp'),('constructor','/gerbview/am_param.cpp')]:
        row=next(r for r in db if r['file'].endswith(suffix));args=row['arguments'];obj=args[args.index('-o')+1]
        deps[key]=subprocess.check_output(['ninja','-C',str(a.build),'-t','deps',obj],text=True)
    files={n:(a.source/n).read_bytes() for n in profile['source']};files['adapter']=(a.overlay/'shims/gerber_values.cpp').read_bytes()
    check(db,links,deps,files,a.source,a.overlay,profile);mutations=[]
    for suffix in ['/shims/gerber_values.cpp','/gerbview/am_param.cpp']:
        owner=next(r for r in db if r['file'].endswith(suffix))
        mutations += [([r for r in db if r!=owner],links,deps,files),(db+[copy.deepcopy(owner)],links,deps,files)]
        for flag in ['-DNDEBUG','-O3','-fno-fast-math','-ffp-contract=off']:
            changed=copy.deepcopy(db)
            for r in changed:
                if r['file']==owner['file']:r['arguments'].remove(flag)
            mutations.append((changed,links,deps,files))
        changed=copy.deepcopy(db)
        for r in changed:
            if r['file']==owner['file']:r['arguments'].remove('-I'+str(a.source/'thirdparty/nlohmann_json'))
        mutations.append((changed,links,deps,files))
    for n in profile['source']:
        changed=dict(files);changed[n]+=b'\n';mutations.append((db,links,deps,changed))
    for archive in ['libgerber-values-adapter.a','libgerber-values-reference.a']:
        mutations.append((db,[s.replace(archive,'removed.a') for s in links],deps,files))
    mutations.append((db,links,{key:'' for key in deps},files))
    for key in deps:
        changed=dict(deps);changed[key]=changed[key].replace(str(a.source/'thirdparty/nlohmann_json/nlohmann/json_fwd.hpp'),'<removed>')
        mutations.append((db,links,changed,files))
    for snippet in SNIPPETS:
        changed=dict(files);compact=b''.join(files['adapter'].split());assert snippet.encode()in compact
        changed['adapter']=compact.replace(snippet.encode(),b'');mutations.append((db,links,deps,changed))
    for data,link,dep,f in mutations:
        try:check(data,link,dep,f,a.source,a.overlay,profile)
        except (AssertionError,StopIteration):pass
        else:raise AssertionError('GerbView closure mutation escaped')
    print(f'genuine GerbView header/constructor closure and {len(mutations)} mutations pass')
if __name__=='__main__':main()
