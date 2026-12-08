#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Bind each genuine body and the appended adapter to both final links."""
import argparse
import copy
import json
from pathlib import Path
import shlex
import subprocess

SOURCES = ('common/jumper_group.cpp', 'common/model_preview_manager.cpp',
           'common/model_preview_manager_windows_classifier.cpp',
           'common/io/easyeda/easyeda_parser_structs.cpp')

def check(db, links, source, overlay):
    for suffix, owner in [(p, 'common-io-bucket-reference') for p in SOURCES] + [
            ('common/array_axis.cpp', 'array-options-reference'),
            ('common/increment.cpp', 'array-options-reference')]:
        rows = [r for r in db if Path(r['file']) == source/suffix]
        assert len(rows) == 1, 'genuine source must compile exactly once: '+suffix
        args = rows[0]['arguments']
        assert any('CMakeFiles/'+owner+'.dir/' in a for a in args), 'wrong source owner'
        assert any(str(source/'thirdparty/nlohmann_json') in a for a in args), 'missing pinned JSON target'
        assert '-DJSON_HAS_FILESYSTEM=0' in args, 'missing pinned JSON definition'
        assert '-ffp-contract=off' in args and '-ffast-math' not in args, 'wrong arithmetic flags'
    rows = [r for r in db if Path(r['file']) == overlay/'shims/common_io_bucket.cpp']
    assert len(rows) == 1, 'appended adapter must compile once'
    assert any('common-io-bucket-adapter.dir/' in a for a in rows[0]['arguments'])
    for driver in ('kicad-oracle', 'oracle-dispatch-test'):
        lines = [shlex.split(l) for l in links if '-o '+driver+' ' in l]
        assert len(lines) == 1, 'missing final executable link'
        row = lines[0]
        for archive in ('common-io-bucket-adapter', 'common-io-bucket-reference'):
            assert sum(t.endswith('lib'+archive+'.a') for t in row) == 1, 'missing/duplicate bucket archive'
        old = next(i for i,t in enumerate(row) if t.endswith('libboard-edges-reference.a'))
        new = next(i for i,t in enumerate(row) if t.endswith('libcommon-io-bucket-adapter.a'))
        assert old < new, 'accepted adapter link order changed'

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for n in ('build','source','overlay'): p.add_argument('--'+n,type=Path,required=True)
    a=p.parse_args()
    db=json.loads((a.build/'compile_commands.json').read_text())
    for r in db: r['arguments']=r.get('arguments') or shlex.split(r['command'])
    links=list(dict.fromkeys(l for driver in ('kicad-oracle','oracle-dispatch-test') for l in
        subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',driver],text=True).splitlines()))
    check(db,links,a.source,a.overlay)
    mutations=[]
    for suffix in (*SOURCES, 'common/array_axis.cpp', 'common/increment.cpp', 'shims/common_io_bucket.cpp'):
        rows=[r for r in db if r['file'].endswith('/'+suffix)]
        mutations.extend([([r for r in db if not r['file'].endswith('/'+suffix)],links),(db+copy.deepcopy(rows),links)])
    for archive in ('common-io-bucket-adapter','common-io-bucket-reference'):
        mutations.append((db,[l.replace('lib'+archive+'.a','libwrong.a') for l in links]))
    mutations.append((db,[l for l in links if '-o oracle-dispatch-test ' not in l]))
    for flag in ('-DJSON_HAS_FILESYSTEM=0','-ffp-contract=off'):
        changed=copy.deepcopy(db)
        for r in changed:
            if Path(r['file'])==a.source/SOURCES[0]: r['arguments']=[t for t in r['arguments'] if t!=flag]
        mutations.append((changed,links))
    for d,l in mutations:
        try: check(d,l,a.source,a.overlay)
        except (AssertionError,StopIteration): pass
        else: raise AssertionError('closure mutation escaped')
    print('common utilities bucket: genuine bodies, both links and',len(mutations),'mutation controls pass')
if __name__=='__main__': main()
