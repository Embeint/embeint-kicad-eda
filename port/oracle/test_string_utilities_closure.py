#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Genuine accepted string source owner, isolated adapter, reached dependency guard and both links."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import shlex
import subprocess
UNIT='common.application.ui.p035'
SOURCE_HASH='d0fb84d326f855e769a5ed83b464cd58630f05808ae2c253b9ad74dfe12eae44'
HEADER_HASH='0e6cf7fc0ac17dc6db3c91d9742125b5147ae9c818af77989d561da795fe6043'
WRAP='-Wl,--wrap=_Z19ResolveUriByEnvVarsRK8wxStringPK7PROJECT'
CLOCK_WRAP='-Wl,--wrap=_ZN10wxDateTime8GetTmNowEP2tm'
def check(db,links,source,overlay,deps,payload):
    primary=source/'common/string_utils.cpp';adapter=overlay/'shims/string_utils.cpp'
    rows=[r for r in db if Path(r['file'])==primary];assert len(rows)==1,'one complete accepted string source owner'
    assert any('CMakeFiles/font-reference.dir/' in s for s in rows[0]['arguments']),'preserve formatter owner'
    rows=[r for r in db if Path(r['file'])==adapter];assert len(rows)==1,'adapter compiled once in its library'
    assert any('CMakeFiles/string-utilities-adapter.dir/' in s for s in rows[0]['arguments'])
    assert str(source/'include/string_utils.h') in deps,'genuine header dependency'
    assert hashlib.sha256(payload['source']).hexdigest()==SOURCE_HASH
    assert hashlib.sha256(payload['header']).hexdigest()==HEADER_HASH
    for owner in ['kicad-oracle','oracle-dispatch-test']:
        rows=[shlex.split(s) for s in links if '-o '+owner+' ' in s];assert len(rows)==1
        row=rows[0];assert row.count(CLOCK_WRAP)==1,'genuine Now clock primitive'
        assert row.count(WRAP)==1,'actual unavailable resolver cannot become a fake success'
        archive=[i for i,s in enumerate(row) if s.endswith('libstring-utilities-adapter.a')];assert len(archive)==1
        assert max(i for i,s in enumerate(row) if s.endswith('.cpp.o'))<archive[0]
        assert any(s.endswith('libfont-reference.a') for s in row)
        assert any(s.endswith('libnumeric-evaluator-reference.a') for s in row)
    text=(overlay/'shims/string_utils.cpp').read_text(encoding='utf-8')
    assert UNIT in text,'registered source owner'
    for call in ['ConvertToNewOverbarNotation(s)','SplitGraphemeClusters(text(', 'ReadDelimitedText(', 'SplitString(slots[positions[0]]','ExpandStackedPinNotation(', 'ConvertPathToFileUri(s,nullptr)','ResolveUriByEnvVars', 'throw oracle::UNPORTED', 'URI_FIXTURE fixture','GetISO8601CurrentDateTime()','STRING_CLOCK_SCOPE scope(script)']:
        assert ''.join(call.split()) in ''.join(text.split()),call
    assert 'return wxString();' not in text,'no fabricated project resolver result'
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ['build','source','overlay']:p.add_argument('--'+name,type=Path,required=True)
    a=p.parse_args();db=json.loads((a.build/'compile_commands.json').read_text())
    for r in db:r['arguments']=r.get('arguments') or shlex.split(r['command'])
    links=list(dict.fromkeys(s for owner in ['kicad-oracle','oracle-dispatch-test'] for s in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',owner],text=True).splitlines()))
    row=next(r for r in db if Path(r['file'])==a.overlay/'shims/string_utils.cpp');obj=row['arguments'][row['arguments'].index('-o')+1]
    deps=subprocess.check_output(['ninja','-C',str(a.build),'-t','deps',obj],text=True)
    payload={'source':(a.source/'common/string_utils.cpp').read_bytes(),'header':(a.source/'include/string_utils.h').read_bytes()}
    check(db,links,a.source,a.overlay,deps,payload);mutations=[]
    for suffix in ['/common/string_utils.cpp','/shims/string_utils.cpp']:
        entries=[r for r in db if r['file'].endswith(suffix)]
        mutations.append(([r for r in db if not r['file'].endswith(suffix)],links,deps,payload))
        mutations.append((db+copy.deepcopy(entries),links,deps,payload))
        moved=copy.deepcopy(db)
        for r in moved:
            if r['file'].endswith(suffix):r['arguments']=[s.replace('CMakeFiles/font-reference.dir/','CMakeFiles/wrong.dir/').replace('CMakeFiles/string-utilities-adapter.dir/','CMakeFiles/wrong.dir/') for s in r['arguments']]
        mutations.append((moved,links,deps,payload))
    for owner in ['kicad-oracle','oracle-dispatch-test']:
        mutations.append((db,[s for s in links if '-o '+owner+' ' not in s],deps,payload))
    for symbol in ['libstring-utilities-adapter.a','libfont-reference.a','libnumeric-evaluator-reference.a',WRAP,CLOCK_WRAP]:
        mutations.append((db,[s.replace(symbol,'') for s in links],deps,payload))
    for name in payload:
        changed=dict(payload);changed[name]+=b'\n';mutations.append((db,links,deps,changed))
    mutations.append((db,links,deps.replace(str(a.source/'include/string_utils.h'),'/wrong/header'),payload))
    for d,l,dep,files in mutations:
        try:check(d,l,a.source,a.overlay,dep,files)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print('complete accepted string source, genuine header, isolated adapter, both links and',len(mutations),'mutations pass')
if __name__=='__main__':main()
