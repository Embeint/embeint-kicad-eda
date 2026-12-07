#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Bind the genuine fabrication source and adapter to both final executable links."""
import argparse,copy,json,shlex,subprocess
from pathlib import Path
UNIT = "pcbnew.exporters.fab_model.application.pure.p001"

def check(db,links,source,overlay):
    native=source/'pcbnew/exporters/fab_model/fab_drill.cpp'
    rows=[r for r in db if Path(r['file'])==native]
    assert len(rows)==1, 'genuine source must compile once'
    assert any('CMakeFiles/fab-model-reference.dir/' in t for t in rows[0]['arguments']), 'wrong source owner'
    adapter=overlay/'shims/fab_model.cpp'
    rows=[r for r in db if Path(r['file'])==adapter]
    assert len(rows)==2, 'adapter must compile for both final executables'
    for driver in ('kicad-oracle','oracle-dispatch-test'):
        assert sum(any('CMakeFiles/'+driver+'.dir/' in t for t in r['arguments']) for r in rows)==1
        lines=[shlex.split(l) for l in links if '-o '+driver+' ' in l]
        assert len(lines)==1, 'missing final executable link'
        row=lines[0]
        assert sum(t.endswith('libfab-model-reference.a') for t in row)==1, 'missing/duplicate genuine archive'
        assert sum(t.endswith('.dir/shims/fab_model.cpp.o') for t in row)==1, 'missing/duplicate real adapter'


def main():
    p=argparse.ArgumentParser(description=__doc__)
    for n in ('build','source','overlay'):p.add_argument('--'+n,type=Path,required=True)
    a=p.parse_args();db=json.loads((a.build/'compile_commands.json').read_text())
    for row in db:row['arguments']=row.get('arguments') or shlex.split(row['command'])
    links=list(dict.fromkeys(l for driver in ('kicad-oracle','oracle-dispatch-test') for l in
        subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',driver],text=True).splitlines()))
    check(db,links,a.source,a.overlay);mutations=[]
    for suffix in ('/pcbnew/exporters/fab_model/fab_drill.cpp','/shims/fab_model.cpp'):
        rows=[r for r in db if r['file'].endswith(suffix)]
        mutations.extend([([r for r in db if not r['file'].endswith(suffix)],links),(db+copy.deepcopy(rows),links)])
    mutations.extend([(db,[l.replace('libfab-model-reference.a','libwrong.a') for l in links]),
                      (db,[l for l in links if '-o oracle-dispatch-test ' not in l])])
    for d,l in mutations:
        try:check(d,l,a.source,a.overlay)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print(UNIT+': genuine source, both final links and',len(mutations),'mutation controls pass')
if __name__=='__main__':main()
