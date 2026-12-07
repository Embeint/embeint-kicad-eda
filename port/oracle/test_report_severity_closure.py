#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the actual adapter/source compilation owners and both final executable links."""
import argparse,copy,json,re,shlex,subprocess
from pathlib import Path
UNIT='common.widgets.application.thin.replacement.p001'
def check(db,links,source,overlay):
    def once(path,target):
        rows=[r for r in db if Path(r['file'])==path];assert len(rows)==1,(path,'unique compilation')
        assert any('CMakeFiles/'+target+'.dir/' in s for s in rows[0]['arguments']),(path,'owner')
    once(overlay/'shims/report_severity.cpp','report-severity-reference')
    once(source/'common/widgets/report_severity.cpp','report-severity-reference')
    code=(overlay/'shims/report_severity.cpp').read_text()
    assert 'formatSeverities( value.get<int>() )' in code
    assert '"Errors"' not in code and '"Warnings"' not in code and '"Exclusions"' not in code
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        lines=[shlex.split(l) for l in links if '-o '+driver+' ' in l];assert len(lines)==1
        row=lines[0];indices=[i for i,s in enumerate(row) if s.endswith('libreport-severity-reference.a')];assert len(indices)==1
        i=indices[0];assert max(j for j,s in enumerate(row) if s.endswith('.cpp.o'))<i
        assert any(s.endswith('libgeometry-pure-p002-adapter.a') for s in row[:i])
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--build',type=Path,required=True);p.add_argument('--source',type=Path,required=True);p.add_argument('--overlay',type=Path,required=True);a=p.parse_args()
    db=json.loads((a.build/'compile_commands.json').read_text())
    for r in db:r['arguments']=r.get('arguments') or shlex.split(r['command'])
    links=list(dict.fromkeys(l for d in ['kicad-oracle','oracle-dispatch-test'] for l in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',d],text=True).splitlines()))
    check(db,links,a.source,a.overlay);mutations=[]
    for suffix in ['/shims/report_severity.cpp','/common/widgets/report_severity.cpp']:
        entries=[r for r in db if r['file'].endswith(suffix)];mutations.append(([r for r in db if not r['file'].endswith(suffix)],links));mutations.append((db+copy.deepcopy(entries),links))
    mutations.append((db,[l.replace('libreport-severity-reference.a','libwrong.a') for l in links]))
    mutations.append((db,[l for l in links if '-o oracle-dispatch-test ' not in l]))
    for d,l in mutations:
        try:check(d,l,a.source,a.overlay)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print(f'{UNIT}: real source owners, both final links and {len(mutations)} mutation controls pass')
if __name__=='__main__':main()
