#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Bind the genuine identity source and adapter to both final executable links."""
import argparse,copy,json,shlex,subprocess
from pathlib import Path
UNIT = "common.diff_merge.application.thin.replacement.p001"

def include_paths(arguments):
    paths={Path(t[2:]) for t in arguments if t.startswith('-I') and t!='-I'}
    paths.update(Path(arguments[i+1]) for i,t in enumerate(arguments[:-1])
                 if t in ('-I','-isystem'))
    return paths


def check(db,links,source,overlay):
    native=source/'common/diff_merge/identity_reconciler.cpp'
    rows=[r for r in db if Path(r['file'])==native]
    assert len(rows)==1, 'genuine source must compile once'
    assert any('CMakeFiles/identity-reference.dir/' in t for t in rows[0]['arguments']), 'wrong source owner'
    # kiid.h includes json_fwd.hpp. Require the pinned target's include path and
    # definition even when an ambient system installation would let compilation pass.
    arguments=rows[0]['arguments']
    assert source/'thirdparty/nlohmann_json' in include_paths(arguments), 'missing pinned JSON include dependency'
    assert '-DJSON_HAS_FILESYSTEM=0' in arguments, 'missing pinned JSON target definition'
    kiid=[r for r in db if Path(r['file'])==source/'common/kiid.cpp']
    assert len(kiid)==1 and any('CMakeFiles/properties-reference.dir/' in t for t in kiid[0]['arguments']), 'KIID prerequisite must retain accepted unique owner'
    adapter=overlay/'shims/identity_reconciler.cpp'
    rows=[r for r in db if Path(r['file'])==adapter]
    assert len(rows)==2, 'adapter must compile for both final executables'
    for driver in ('kicad-oracle','oracle-dispatch-test'):
        assert sum(any('CMakeFiles/'+driver+'.dir/' in t for t in r['arguments']) for r in rows)==1
        lines=[shlex.split(l) for l in links if '-o '+driver+' ' in l]
        assert len(lines)==1, 'missing final executable link'
        row=lines[0]
        assert sum(t.endswith('libidentity-reference.a') for t in row)==1, 'missing/duplicate genuine archive'
        assert sum(t.endswith('.dir/shims/identity_reconciler.cpp.o') for t in row)==1, 'missing/duplicate real adapter'


def main():
    p=argparse.ArgumentParser(description=__doc__)
    for n in ('build','source','overlay'):p.add_argument('--'+n,type=Path,required=True)
    a=p.parse_args();db=json.loads((a.build/'compile_commands.json').read_text())
    for row in db:row['arguments']=row.get('arguments') or shlex.split(row['command'])
    links=list(dict.fromkeys(l for driver in ('kicad-oracle','oracle-dispatch-test') for l in
        subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',driver],text=True).splitlines()))
    check(db,links,a.source,a.overlay);mutations=[]
    for suffix in ('/common/diff_merge/identity_reconciler.cpp','/common/kiid.cpp','/shims/identity_reconciler.cpp'):
        rows=[r for r in db if r['file'].endswith(suffix)]
        mutations.extend([([r for r in db if not r['file'].endswith(suffix)],links),(db+copy.deepcopy(rows),links)])
    mutations.extend([(db,[l.replace('libidentity-reference.a','libwrong.a') for l in links]),
                      (db,[l for l in links if '-o oracle-dispatch-test ' not in l])])
    for requirement in ('include','definition'):
        changed=copy.deepcopy(db)
        for row in changed:
            if Path(row['file'])==a.source/'common/diff_merge/identity_reconciler.cpp':
                row['arguments']=[t for t in row['arguments'] if
                    (str(a.source/'thirdparty/nlohmann_json') not in t if requirement=='include'
                     else t!='-DJSON_HAS_FILESYSTEM=0')]
        mutations.append((changed,links))
    for d,l in mutations:
        try:check(d,l,a.source,a.overlay)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print(UNIT+': genuine source, both final links and',len(mutations),'mutation controls pass')
if __name__=='__main__':main()
