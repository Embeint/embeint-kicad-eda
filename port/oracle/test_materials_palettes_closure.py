#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Verify genuine materials/palettes source owners and both final executable closures."""
import argparse
import copy
import json
from pathlib import Path
import shlex
import subprocess

UNIT = "pcb_calculator.application.thin.replacement.p001"


SOURCES=['pcb_calculator/common_data.cpp','pcb_calculator/pcb_calculator_utils.cpp','pcbnew/board_stackup_manager/stackup_predefined_prms.cpp']

def check(db,links,source,overlay):
    for name in SOURCES:
        path=source/name
        rows=[r for r in db if Path(r['file'])==path];assert len(rows)==1,(path,'unique compilation')
        assert any('CMakeFiles/materials-palettes-reference.dir/' in s for s in rows[0]['arguments']),(path,'owner')
    adapter=overlay/'shims/materials_palettes.cpp';rows=[r for r in db if Path(r['file'])==adapter]
    assert len(rows)==3,'adapter in own library and both drivers'
    for driver in ['materials-palettes-reference','kicad-oracle','oracle-dispatch-test']:
        assert sum(any('CMakeFiles/'+driver+'.dir/' in s for s in r['arguments']) for r in rows)==1
    text=adapter.read_text(encoding='utf-8')
    for symbol in ['findMatch( list, value, index )','StandardCableTempCoefList()','GetStandardCopperFinishes(', 'GetColorAsString()', 'BOARD_STACKUP_ROW_UI_ITEM value( nullptr, sub, row )','panel.GetStackup()', 'v.AddPrm( p )']:
        assert symbol in text
    for driver in ['kicad-oracle','oracle-dispatch-test']:
        lines=[shlex.split(l) for l in links if '-o '+driver+' ' in l];assert len(lines)==1
        row=lines[0];indices=[i for i,s in enumerate(row) if s.endswith('libmaterials-palettes-reference.a')];assert len(indices)==1
        i=indices[0];assert max(j for j,s in enumerate(row) if s.endswith('.cpp.o'))<i


def main():
    p=argparse.ArgumentParser(description=__doc__)
    for n in ['build','source','overlay']:p.add_argument('--'+n,type=Path,required=True)
    a=p.parse_args();db=json.loads((a.build/'compile_commands.json').read_text(encoding='utf-8'))
    for row in db:row['arguments']=row.get('arguments') or shlex.split(row['command'])
    links=list(dict.fromkeys(l for d in ['kicad-oracle','oracle-dispatch-test'] for l in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',d],text=True).splitlines()))
    check(db,links,a.source,a.overlay);mutations=[]
    for suffix in ['/shims/materials_palettes.cpp']+['/'+n for n in SOURCES]:
        entries=[r for r in db if r['file'].endswith(suffix)]
        mutations.extend([([r for r in db if not r['file'].endswith(suffix)],links),(db+copy.deepcopy(entries),links)])
        moved=copy.deepcopy(db)
        for r in moved:
            if r['file'].endswith(suffix):r['arguments']=[s.replace('CMakeFiles/materials-palettes-reference.dir/','CMakeFiles/wrong.dir/') for s in r['arguments']]
        mutations.append((moved,links))
    mutations.append((db,[l.replace('libmaterials-palettes-reference.a','libwrong.a') for l in links]))
    mutations.append((db,[l for l in links if '-o oracle-dispatch-test ' not in l]))
    for d,l in mutations:
        try:check(d,l,a.source,a.overlay)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print('materials/palettes: three complete pinned source owners, both final links and',len(mutations),'mutation controls pass')
if __name__=='__main__':main()
