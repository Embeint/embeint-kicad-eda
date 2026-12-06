#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the actual adapter/source compilation owners and both final executable links."""
import argparse,copy,json,re,shlex,subprocess
from pathlib import Path
UNIT='libs.kimath.include.geometry.application.pure.p002'
def check(db,links,source,overlay):
    def once(path,target):
        rows=[r for r in db if Path(r['file'])==path];assert len(rows)==1,(path,'unique compilation')
        assert any('CMakeFiles/'+target+'.dir/' in s for s in rows[0]['arguments']),(path,'owner')
    once(overlay/'shims/geometry_pure_p002.cpp','geometry-pure-p002-adapter')
    for name in ['vertex_set.cpp','roundrect.cpp','shape_file_io.cpp','transform_trs.cpp']:
        once(source/'libs/kimath/src/geometry'/name,'kimath')
    code=(overlay/'shims/geometry_pure_p002.cpp').read_text()
    assert not re.search(r'#define\s+(VERTEX|ROUNDRECT|SHAPE_NULL|TRANSFORM_TRS|SEGMENT_INDEX)\b',code)
    compact=re.sub(r'\s+','',code)
    for call in ['start->zSort()','start->updateList()','start->area(end)','s.Clone()','base->TransformToPolygon(','index.VisitCandidates(','io.Write(c','t.SetScale(']:assert call in compact,call
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        lines=[shlex.split(l) for l in links if '-o '+driver+' ' in l];assert len(lines)==1
        row=lines[0];indices=[i for i,s in enumerate(row) if s.endswith('libgeometry-pure-p002-adapter.a')];assert len(indices)==1
        i=indices[0];assert max(j for j,s in enumerate(row) if s.endswith('.cpp.o'))<i
        assert any(s.endswith('libpreview-items-pure-reference.a') for s in row[:i]) and any(s.endswith('libkimath.a') for s in row[i+1:])
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--build',type=Path,required=True);p.add_argument('--source',type=Path,required=True);p.add_argument('--overlay',type=Path,required=True);a=p.parse_args()
    db=json.loads((a.build/'compile_commands.json').read_text())
    for r in db:r['arguments']=r.get('arguments') or shlex.split(r['command'])
    links=list(dict.fromkeys(l for d in ['kicad-oracle','oracle-dispatch-test'] for l in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',d],text=True).splitlines()))
    check(db,links,a.source,a.overlay);mutations=[]
    for suffix in ['/shims/geometry_pure_p002.cpp','/geometry/vertex_set.cpp','/geometry/shape_file_io.cpp']:
        entries=[r for r in db if r['file'].endswith(suffix)];mutations.append(([r for r in db if not r['file'].endswith(suffix)],links));mutations.append((db+copy.deepcopy(entries),links))
    mutations.append((db,[l.replace('libgeometry-pure-p002-adapter.a','libwrong.a') for l in links]))
    mutations.append((db,[l for l in links if '-o oracle-dispatch-test ' not in l]))
    for d,l in mutations:
        try:check(d,l,a.source,a.overlay)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print(f'{UNIT}: real source owners, both final links and {len(mutations)} mutation controls pass')
if __name__=='__main__':main()
