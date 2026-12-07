#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Require one genuine bezier_geom_manager.cpp and a final adapter archive in both executable links."""
import argparse
import copy
import json
import shlex
import subprocess
from pathlib import Path

UNIT = 'common.preview_items.application.pure.p001'

def check(db, links, source, overlay):
    native=source/'common/preview_items/bezier_geom_manager.cpp'
    adapter=overlay/'shims/bezier_geom_manager_source.cpp'
    entries=[r for r in db if Path(r['file'])==native]
    assert len(entries)==1,'genuine source must compile once'
    assert any('CMakeFiles/preview-items-pure-reference.dir/' in a for a in entries[0]['arguments']),'wrong source owner'
    entries=[r for r in db if Path(r['file'])==adapter]
    assert len(entries)==1,'adapter must compile once'
    assert any('CMakeFiles/bezier-manager-adapter.dir/' in a for a in entries[0]['arguments']),'wrong adapter owner'
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        lines=[shlex.split(l) for l in links if '-o '+driver+' ' in l]
        assert len(lines)==1,'missing final executable link'
        tokens=lines[0];new=[i for i,t in enumerate(tokens) if t.endswith('libbezier-manager-adapter.a')]
        assert len(new)==1,'missing/duplicate adapter archive'
        accepted=[i for i,t in enumerate(tokens) if t.endswith('libpreview-items-pure-reference.a')]
        assert len(accepted)==1 and accepted[0]<new[0],'adapter archive precedes accepted closure'
        objects=[i for i,t in enumerate(tokens) if t.endswith('.cpp.o')]
        assert objects and max(objects)<new[0],'adapter must follow accepted direct objects'
        assert any(t.endswith('libkimath.a') for t in tokens[new[0]+1:]),'native archive must resolve new adapter'


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--build',type=Path,required=True);p.add_argument('--source',type=Path,required=True);p.add_argument('--overlay',type=Path,required=True);a=p.parse_args()
    db=json.loads((a.build/'compile_commands.json').read_text())
    for r in db: r['arguments']=r.get('arguments') or shlex.split(r['command'])
    links=[]
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        links += subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',driver],text=True).splitlines()
    # Both ninja outputs contain the common dependencies, but one final link per executable.
    links=list(dict.fromkeys(links))
    check(db,links,a.source,a.overlay)
    mutations=[]
    for needle in ['/preview_items/bezier_geom_manager.cpp','/shims/bezier_geom_manager_source.cpp']:
        entries=[r for r in db if r['file'].endswith(needle)]
        mutations.append(([r for r in db if not r['file'].endswith(needle)],links))
        mutations.append((db+copy.deepcopy(entries),links))
    mutations.append((db,[l.replace('libbezier-manager-adapter.a','libwrong-adapter.a') for l in links]))
    mutations.append((db,[l.replace('libpreview-items-pure-reference.a','libwrong-preview.a') for l in links]))
    mutations.append((db,[l for l in links if '-o oracle-dispatch-test ' not in l]))
    for d,l in mutations:
        try: check(d,l,a.source,a.overlay)
        except AssertionError: pass
        else: raise AssertionError('closure mutation escaped')
    print(f'{UNIT}: actual compilation/link closure and seven mutation controls pass')


if __name__=='__main__': main()
