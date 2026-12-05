#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""include.preview_items.application.pure.p001: genuine unique preview source closure and final adapter."""
import argparse
import json
from pathlib import Path
import shlex
import subprocess
from audit import verify_source, check_flags

SOURCES=tuple('common/preview_items/'+name+'.cpp' for name in
              ('arc_geom_manager','bezier_geom_manager','ellipse_geom_manager',
               'polygon_geom_manager','simple_overlay_item')) + ('common/kiid.cpp',)


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--build',type=Path,required=True)
    p.add_argument('--source',type=Path,required=True)
    args=p.parse_args()
    source=args.source.resolve()
    verify_source(source)
    database=json.loads((args.build/'compile_commands.json').read_text())
    for name in SOURCES:
        entries=[e for e in database if Path(e['file']).resolve()==source/name]
        assert len(entries)==1,(name,entries)
        tokens=entries[0].get('arguments') or shlex.split(entries[0]['command'])
        owner = 'properties-reference' if name == 'common/kiid.cpp' else 'preview-items-pure-reference'
        assert any('CMakeFiles/' + owner + '.dir/' in t for t in tokens),tokens
        check_flags(tokens)
        assert '-ffp-contract=off' in tokens and '-fno-fast-math' in tokens,tokens
    for target in ('kicad-oracle','oracle-dispatch-test'):
        commands=subprocess.check_output(['ninja','-C',str(args.build),'-t','commands',target],text=True).splitlines()
        links=[shlex.split(c) for c in commands if '-o '+target+' ' in c]
        assert len(links)==1,(target,links)
        tokens=links[0]
        objects=[t for t in tokens if '/shims/' in t and t.endswith('.cpp.o')]
        assert objects[-1].endswith('/shims/preview_items_pure_p001.cpp.o'),objects[-3:]
        assert sum('libpreview-items-pure-reference.a' in t for t in tokens)==1,tokens
        previous=[i for i,t in enumerate(tokens) if 'libeda-item-reference.a' in t]
        own=next(i for i,t in enumerate(tokens) if 'libpreview-items-pure-reference.a' in t)
        assert previous and max(previous)<own,tokens
        property_archives=[i for i,t in enumerate(tokens) if 'libproperties-reference.a' in t]
        assert property_archives and max(property_archives)>own,tokens
    print('Raw pin verified; five preview sources and shared properties-owned KIID compiled uniquely, unchanged; final adapter/reference closure in both executables')


if __name__=='__main__':main()
