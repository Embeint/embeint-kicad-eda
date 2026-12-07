#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the actual adapter/source compilation owners and both final executable links."""
import argparse,copy,json,re,shlex,subprocess
from pathlib import Path
UNIT='libs.kimath.src.geometry.vertex_set.application.pure.p001'
def check(db,links,source,overlay):
    def once(path,target):
        rows=[r for r in db if Path(r['file'])==path];assert len(rows)==1,(path,'unique compilation')
        assert any('CMakeFiles/'+target+'.dir/' in s for s in rows[0]['arguments']),(path,'owner')
    once(overlay/'shims/vertex_set_source.cpp','vertex-set-source-adapter')
    once(source/'libs/kimath/src/geometry/vertex_set.cpp','kimath')
    code=(overlay/'shims/vertex_set_source.cpp').read_text()
    assert not re.search(r'#define\s+(VERTEX|VERTEX_SET)\b',code)
    compact=re.sub(r'\s+','',code)
    for call in ['p->createList(', 'p->insertVertex(', 'a->split(b)', 'v->updateOrder()', 'p->buildReflexIndex(', 'v->isEar(matching)', 'p->locallyInside(', 'p->middleInside(', 'p->same_point(', 'p->getNextOutlineVertex(', 'p->getPrevOutlineVertex(', 'p->area(a,b,c)', 'p->zOrder(x,y)', 'par()->SetBoundingBox(']:assert call in compact,call
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        lines=[shlex.split(l) for l in links if '-o '+driver+' ' in l];assert len(lines)==1
        row=lines[0];indices=[i for i,s in enumerate(row) if s.endswith('libvertex-set-source-adapter.a')];assert len(indices)==1
        i=indices[0];assert max(j for j,s in enumerate(row) if s.endswith('.cpp.o'))<i
        assert any(s.endswith('libgeometry-pure-p002-adapter.a') for s in row[:i]) and any(s.endswith('libkimath.a') for s in row[i+1:])
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--build',type=Path,required=True);p.add_argument('--source',type=Path,required=True);p.add_argument('--overlay',type=Path,required=True);a=p.parse_args()
    db=json.loads((a.build/'compile_commands.json').read_text())
    for r in db:r['arguments']=r.get('arguments') or shlex.split(r['command'])
    links=list(dict.fromkeys(l for d in ['kicad-oracle','oracle-dispatch-test'] for l in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',d],text=True).splitlines()))
    check(db,links,a.source,a.overlay);mutations=[]
    for suffix in ['/shims/vertex_set_source.cpp','/geometry/vertex_set.cpp']:
        entries=[r for r in db if r['file'].endswith(suffix)];mutations.append(([r for r in db if not r['file'].endswith(suffix)],links));mutations.append((db+copy.deepcopy(entries),links))
    mutations.append((db,[l.replace('libvertex-set-source-adapter.a','libwrong.a') for l in links]))
    mutations.append((db,[l for l in links if '-o oracle-dispatch-test ' not in l]))
    for d,l in mutations:
        try:check(d,l,a.source,a.overlay)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print(f'{UNIT}: real source owners, both final links and {len(mutations)} mutation controls pass')
if __name__=='__main__':main()
