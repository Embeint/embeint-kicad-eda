#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Bind the genuine toolbar registry source and adapter to both final executable links."""
import argparse,copy,json,shlex,subprocess
from pathlib import Path
UNIT = "common.tool.ui.application.pure.p001"

def check(db,links,source,overlay):
    native=source/'common/tool/ui/toolbar_context_menu_registry.cpp'
    rows=[r for r in db if Path(r['file'])==native]
    assert len(rows)==1, 'genuine source must compile once'
    assert any('CMakeFiles/toolbar-registry-reference.dir/' in t for t in rows[0]['arguments']), 'wrong source owner'
    adapter=overlay/'shims/toolbar_registry.cpp'
    rows=[r for r in db if Path(r['file'])==adapter]
    assert len(rows)==1 and any('CMakeFiles/toolbar-registry-adapter.dir/' in t for t in rows[0]['arguments']), 'adapter must compile once in its archive'
    for driver in ('kicad-oracle','oracle-dispatch-test'):
        lines=[shlex.split(l) for l in links if '-o '+driver+' ' in l]
        assert len(lines)==1, 'missing final executable link'
        row=lines[0]
        assert sum(t.endswith('libtoolbar-registry-reference.a') for t in row)==1, 'missing/duplicate genuine archive'
        assert sum(t.endswith('libtoolbar-registry-adapter.a') for t in row)==1, 'missing/duplicate real adapter archive'
        assert row.index(next(t for t in row if t.endswith('libgeometry-pure-p002-adapter.a'))) < row.index(next(t for t in row if t.endswith('libtoolbar-registry-adapter.a'))), 'accepted adapter order changed'


def main():
    p=argparse.ArgumentParser(description=__doc__)
    for n in ('build','source','overlay'):p.add_argument('--'+n,type=Path,required=True)
    a=p.parse_args();db=json.loads((a.build/'compile_commands.json').read_text())
    for row in db:row['arguments']=row.get('arguments') or shlex.split(row['command'])
    links=list(dict.fromkeys(l for driver in ('kicad-oracle','oracle-dispatch-test') for l in
        subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',driver],text=True).splitlines()))
    check(db,links,a.source,a.overlay);mutations=[]
    for suffix in ('/common/tool/ui/toolbar_context_menu_registry.cpp','/shims/toolbar_registry.cpp'):
        rows=[r for r in db if r['file'].endswith(suffix)]
        mutations.extend([([r for r in db if not r['file'].endswith(suffix)],links),(db+copy.deepcopy(rows),links)])
    mutations.extend([(db,[l.replace('libtoolbar-registry-reference.a','libwrong.a') for l in links]),
                      (db,[l for l in links if '-o oracle-dispatch-test ' not in l])])
    wrong=copy.deepcopy(db)
    for row in wrong:
        if row['file'].endswith('/common/tool/ui/toolbar_context_menu_registry.cpp'):
            row['arguments']=[t.replace('toolbar-registry-reference.dir','wrong-reference.dir') for t in row['arguments']]
    mutations.append((wrong,links))
    mutations.append((db,[l.replace('libtoolbar-registry-adapter.a','libwrong-adapter.a') for l in links]))
    for d,l in mutations:
        try:check(d,l,a.source,a.overlay)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print(UNIT+': genuine source, both final links and',len(mutations),'mutation controls pass')
if __name__=='__main__':main()
