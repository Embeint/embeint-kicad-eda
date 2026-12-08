#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Verify actual owners for the full font/solver and both final executable closures."""
import argparse
import copy
import json
from pathlib import Path
import shlex
import subprocess

UNIT = "common.application.pure.p034"


def check(db,links,source,overlay):
    for path in [overlay/'shims/font_dividers.cpp',source/'common/newstroke_font.cpp',source/'common/r_divider_solver.cpp']:
        rows=[r for r in db if Path(r['file'])==path];assert len(rows)==1,(path,'unique compilation')
        assert any('CMakeFiles/font-dividers-reference.dir/' in s for s in rows[0]['arguments']),(path,'owner')
    adapter=(overlay/'shims/font_dividers.cpp').read_text(encoding='utf-8')
    assert 'FindResistorDividers( ratio, impedance,' in adapter and 'newstroke_font[i]' in adapter
    assert 'legsNear(' not in adapter and 'SEARCH_SPAN' not in adapter
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        lines=[shlex.split(l) for l in links if '-o '+driver+' ' in l];assert len(lines)==1
        row=lines[0];indices=[i for i,s in enumerate(row) if s.endswith('libfont-dividers-reference.a')];assert len(indices)==1
        i=indices[0];assert max(j for j,s in enumerate(row) if s.endswith('.cpp.o'))<i
        assert any(s.endswith('libcommon-io-bucket-adapter.a') for s in row[:i])


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--build',type=Path,required=True);p.add_argument('--source',type=Path,required=True);p.add_argument('--overlay',type=Path,required=True);a=p.parse_args()
    db=json.loads((a.build/'compile_commands.json').read_text(encoding='utf-8'))
    for row in db:row['arguments']=row.get('arguments') or shlex.split(row['command'])
    links=list(dict.fromkeys(l for d in ['kicad-oracle','oracle-dispatch-test'] for l in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',d],text=True).splitlines()))
    check(db,links,a.source,a.overlay);mutations=[]
    for suffix in ['/shims/font_dividers.cpp','/common/newstroke_font.cpp','/common/r_divider_solver.cpp']:
        entries=[r for r in db if r['file'].endswith(suffix)]
        mutations.extend([([r for r in db if not r['file'].endswith(suffix)],links),(db+copy.deepcopy(entries),links)])
        moved=copy.deepcopy(db)
        for r in moved:
            if r['file'].endswith(suffix):r['arguments']=[s.replace('CMakeFiles/font-dividers-reference.dir/','CMakeFiles/wrong.dir/') for s in r['arguments']]
        mutations.append((moved,links))
    mutations.append((db,[l.replace('libfont-dividers-reference.a','libwrong.a') for l in links]))
    mutations.append((db,[l for l in links if '-o oracle-dispatch-test ' not in l]))
    for d,l in mutations:
        try:check(d,l,a.source,a.overlay)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print(f'{UNIT}: all three source owners, both final links and {len(mutations)} mutation controls pass')


if __name__=='__main__':main()
