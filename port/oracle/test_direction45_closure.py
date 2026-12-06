#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Bind the genuine source, private instrumented preflight and both actual executable links."""
import argparse,copy,json,shlex,subprocess
from pathlib import Path
UNIT='libs.kimath.src.geometry.direction_45.application.ui.p001'
def check(db,links,source,overlay):
    def owned(path,target):
        rows=[r for r in db if Path(r['file'])==path]
        assert len(rows)==1,(path,'must compile once')
        assert any('CMakeFiles/'+target+'.dir/' in t for t in rows[0]['arguments']),(path,'wrong owner')
        return rows[0]['arguments']
    owned(source/'libs/kimath/src/geometry/direction_45.cpp','kimath')
    owned(overlay/'shims/direction45_source.cpp','direction45-source-adapter')
    flags=owned(overlay/'reference/direction45_guard.cpp','direction45-source-adapter')
    for flag in ['-fsanitize=undefined','-fsanitize=float-cast-overflow','-fno-sanitize=vptr']:
        assert flag in flags,flag
    assert '-fsanitize-undefined-trap-on-error' in flags or '-fsanitize-trap=all' in flags,'missing trap mode'
    code=(overlay/'reference/direction45_guard.cpp').read_text()
    assert code.count('#include <geometry/direction_45.cpp>')==1
    assert '#define DIRECTION_45 D45_GUARD_DIRECTION' in code
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        lines=[shlex.split(l) for l in links if '-o '+driver+' ' in l];assert len(lines)==1
        t=lines[0];indices=[i for i,s in enumerate(t) if s.endswith('libdirection45-source-adapter.a')];assert len(indices)==1
        i=indices[0];assert max(n for n,s in enumerate(t) if s.endswith('.cpp.o'))<i
        assert any(s.endswith('libpreview-items-pure-reference.a') for s in t[:i])
        assert any(s.endswith('libkimath.a') for s in t[i+1:])
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--build',type=Path,required=True);p.add_argument('--source',type=Path,required=True);p.add_argument('--overlay',type=Path,required=True);a=p.parse_args()
    db=json.loads((a.build/'compile_commands.json').read_text())
    for r in db:r['arguments']=r.get('arguments') or shlex.split(r['command'])
    links=[]
    for driver in ['kicad-oracle','oracle-dispatch-test']:links+=subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',driver],text=True).splitlines()
    links=list(dict.fromkeys(links));check(db,links,a.source,a.overlay)
    mutations=[]
    for suffix in ['/geometry/direction_45.cpp','/shims/direction45_source.cpp','/reference/direction45_guard.cpp']:
        entries=[r for r in db if r['file'].endswith(suffix)]
        mutations.append(([r for r in db if not r['file'].endswith(suffix)],links))
        mutations.append((db+copy.deepcopy(entries),links))
    for flag in ['-fsanitize=undefined','-fsanitize-float-cast-overflow']:
        changed=copy.deepcopy(db)
        for r in changed:
            if r['file'].endswith('/reference/direction45_guard.cpp'):
                r['arguments']=[x for x in r['arguments'] if x!=flag.replace('-fsanitize-float','-fsanitize=float')]
        mutations.append((changed,links))
    mutations.append((db,[l.replace('libdirection45-source-adapter.a','libwrong.a') for l in links]))
    mutations.append((db,[l for l in links if '-o oracle-dispatch-test ' not in l]))
    for d,l in mutations:
        try:check(d,l,a.source,a.overlay)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print(f'{UNIT}: actual source, instrumented preflight, both links and {len(mutations)} mutation controls pass')
if __name__=='__main__':main()
