#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Verify genuine router primitive source owners and both final executable closures."""
import argparse
import copy
import json
from pathlib import Path
import shlex
import subprocess

UNIT = "pcbnew.router.application.pure.p001"


SOURCES=['time_limit.cpp','pns_mouse_trail_tracer.cpp']

def check(db,links,source,overlay):
    for name in SOURCES:
        path=source/'pcbnew/router'/name
        rows=[r for r in db if Path(r['file'])==path];assert len(rows)==1,(path,'unique compilation')
        assert any('CMakeFiles/router-primitives-reference.dir/' in s for s in rows[0]['arguments']),(path,'owner')
    adapter=overlay/'shims/router_primitives.cpp';rows=[r for r in db if Path(r['file'])==adapter]
    assert len(rows)==3,'adapter in own library and both drivers'
    for driver in ['router-primitives-reference','kicad-oracle','oracle-dispatch-test']:
        assert sum(any('CMakeFiles/'+driver+'.dir/' in s for s in r['arguments']) for r in rows)==1
    text=adapter.read_text(encoding='utf-8')
    for symbol in ['timer->Get()', 'timer->Expired()', 'timer->Restart()', 'current.Merge(', 'number->Matches(', 'PNS::MOUSE_TRAIL_TRACER mouse;']:assert symbol in text
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        lines=[shlex.split(l) for l in links if '-o '+driver+' ' in l];assert len(lines)==1
        row=lines[0];indices=[i for i,s in enumerate(row) if s.endswith('librouter-primitives-reference.a')];assert len(indices)==1
        i=indices[0];assert max(j for j,s in enumerate(row) if s.endswith('.cpp.o'))<i
        assert row.count('-Wl,--wrap=_Z20wxGetLocalTimeMillisv')==1


def main():
    p=argparse.ArgumentParser(description=__doc__)
    for n in ['build','source','overlay']:p.add_argument('--'+n,type=Path,required=True)
    a=p.parse_args();db=json.loads((a.build/'compile_commands.json').read_text(encoding='utf-8'))
    for row in db:row['arguments']=row.get('arguments') or shlex.split(row['command'])
    links=list(dict.fromkeys(l for d in ['kicad-oracle','oracle-dispatch-test'] for l in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',d],text=True).splitlines()))
    check(db,links,a.source,a.overlay);mutations=[]
    for suffix in ['/shims/router_primitives.cpp']+['/pcbnew/router/'+n for n in SOURCES]:
        entries=[r for r in db if r['file'].endswith(suffix)]
        mutations.extend([([r for r in db if not r['file'].endswith(suffix)],links),(db+copy.deepcopy(entries),links)])
        moved=copy.deepcopy(db)
        for r in moved:
            if r['file'].endswith(suffix):r['arguments']=[s.replace('CMakeFiles/router-primitives-reference.dir/','CMakeFiles/wrong.dir/') for s in r['arguments']]
        mutations.append((moved,links))
    mutations.append((db,[l.replace('librouter-primitives-reference.a','libwrong.a') for l in links]))
    mutations.append((db,[l for l in links if '-o oracle-dispatch-test ' not in l]))
    mutations.append((db,[l.replace('-Wl,--wrap=_Z20wxGetLocalTimeMillisv','') for l in links]))
    mutations.append((db,[l.replace('-Wl,--wrap=_Z20wxGetLocalTimeMillisv','-Wl,--wrap=_Z20wxGetLocalTimeMillisv -Wl,--wrap=_Z20wxGetLocalTimeMillisv') for l in links]))
    for d,l in mutations:
        try:check(d,l,a.source,a.overlay)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print('router primitive: two complete pinned source owners, both final links and',len(mutations),'mutation controls pass')
if __name__=='__main__':main()
