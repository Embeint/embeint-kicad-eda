#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Verify complete genuine evaluator/formatter owners and exact generated include dependencies."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import shlex
import subprocess
UNIT='common.libeval.application.ui.p001'
PARSER='build.common.libeval.generated.thin.replacement.p001'
def check(db,links,source,overlay,deps,payload):
    primary=source/'common/libeval/numeric_evaluator.cpp';adapter=overlay/'shims/numeric_evaluator.cpp'
    rows=[r for r in db if Path(r['file'])==primary];assert len(rows)==1,'one complete primary evaluator compilation'
    assert any('CMakeFiles/numeric-evaluator-reference.dir/' in s for s in rows[0]['arguments']),'primary owner'
    for name in ['YYSTACKDEPTH','YYNOERRORRECOVERY','YYERRORSYMBOL','YYFALLBACK','YYWILDCARD','NUMERIC_EVALUATOR','numEval','Parse_ENGINEALWAYSONSTACK']:
        assert not any(s.startswith('-D'+name) for s in rows[0]['arguments']),('profile override',name)
    rows=[r for r in db if Path(r['file'])==adapter];assert len(rows)==3,'adapter library and both driver owners'
    for owner in ['numeric-evaluator-reference','kicad-oracle','oracle-dispatch-test']:
        assert sum(any('CMakeFiles/'+owner+'.dir/' in s for s in r['arguments']) for r in rows)==1
    formatter=[r for r in db if Path(r['file'])==source/'common/string_utils.cpp'];assert len(formatter)==1
    assert any('CMakeFiles/font-reference.dir/' in s for s in formatter[0]['arguments']),'preserve original formatter owner'
    base=overlay/'reference/libeval';canonical=str(base/'grammar.c');header=str(base/'grammar.h');guard=str(base/'checked_grammar.c')
    assert canonical in deps['primary'] and header in deps['primary'] and guard not in deps['primary'],'primary canonical includes'
    assert canonical in deps['adapter'] and guard in deps['adapter'],'raw original and separate checked preflight'
    assert hashlib.sha256(payload['grammar.c']).hexdigest()=='31cc76ae4ca2c3474be7c8bea90d4988edc9d8333691ebecf5743c5a9937c244'
    assert hashlib.sha256(payload['grammar.h']).hexdigest()=='135e359874e6bf0db4cf97dad85c1ef977f83dbdb8e7005ac4e518753f3823ec'
    original=payload['grammar.c'].decode()
    expected=original.replace('typedef union {','typedef struct {').replace('        YYMINORTYPE yylhsminor;','').replace('  switch( yyruleno ){','  YYMINORTYPE yylhsminor{};\n  switch( yyruleno ){').encode()
    assert payload['checked_grammar.c']==expected,'checked domain has only documented type/temporary projection'
    text=adapter.read_text(encoding='utf-8')
    for call in ['value = e->Process( s )','e->Next()','UIDouble2Str(', 'native_parser::ParseAlloc( scriptedMalloc )','native_parser::ParseFree( p, scriptedFree )','native_parser::Parse( raw.get()', 'target ? e.get() : nullptr','sizeof( native_parser::yyParser ) == 5632']:
        assert call in text,call
    for owner in ['kicad-oracle','oracle-dispatch-test']:
        matches=[shlex.split(s) for s in links if '-o '+owner+' ' in s];assert len(matches)==1
        row=matches[0];where=[i for i,s in enumerate(row) if s.endswith('libnumeric-evaluator-reference.a')];assert len(where)==1
        assert max(i for i,s in enumerate(row) if s.endswith('.cpp.o'))<where[0]
        assert any(s.endswith('libfont-reference.a') for s in row),'genuine UIDouble2Str'
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ['build','source','overlay']:p.add_argument('--'+name,type=Path,required=True)
    a=p.parse_args();db=json.loads((a.build/'compile_commands.json').read_text(encoding='utf-8'))
    for row in db:row['arguments']=row.get('arguments') or shlex.split(row['command'])
    links=list(dict.fromkeys(s for owner in ['kicad-oracle','oracle-dispatch-test'] for s in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',owner],text=True).splitlines()))
    deps={}
    for key,file in [('primary',a.source/'common/libeval/numeric_evaluator.cpp'),('adapter',a.overlay/'shims/numeric_evaluator.cpp')]:
        row=next(r for r in db if Path(r['file'])==file and any('CMakeFiles/numeric-evaluator-reference.dir/' in s for s in r['arguments']))
        object=row['arguments'][row['arguments'].index('-o')+1]
        deps[key]=subprocess.check_output(['ninja','-C',str(a.build),'-t','deps',object],text=True)
    payload={n:(a.overlay/'reference/libeval'/n).read_bytes() for n in ['grammar.c','grammar.h','checked_grammar.c']}
    check(db,links,a.source,a.overlay,deps,payload);mutations=[]
    for suffix in ['/common/libeval/numeric_evaluator.cpp','/shims/numeric_evaluator.cpp','/common/string_utils.cpp']:
        entries=[r for r in db if r['file'].endswith(suffix)]
        mutations.append(([r for r in db if not r['file'].endswith(suffix)],links,deps,payload))
        mutations.append((db+copy.deepcopy(entries),links,deps,payload))
        moved=copy.deepcopy(db)
        for r in moved:
            if r['file'].endswith(suffix):r['arguments']=[s.replace('CMakeFiles/numeric-evaluator-reference.dir/','CMakeFiles/wrong.dir/').replace('CMakeFiles/font-reference.dir/','CMakeFiles/wrong.dir/') for s in r['arguments']]
        mutations.append((moved,links,deps,payload))
    for owner in ['kicad-oracle','oracle-dispatch-test']:
        mutations.append((db,[s for s in links if '-o '+owner+' ' not in s],deps,payload))
    mutations.append((db,[s.replace('libnumeric-evaluator-reference.a','libwrong.a') for s in links],deps,payload))
    for name in ['grammar.c','grammar.h','checked_grammar.c']:
        changed=dict(payload);changed[name]+=b'\n';mutations.append((db,links,deps,changed))
    for name in ['primary','adapter']:
        changed=dict(deps);changed[name]=changed[name].replace(str(a.overlay/'reference/libeval/grammar.c'),'/wrong/grammar.c');mutations.append((db,links,changed,payload))
    changed=copy.deepcopy(db);next(r for r in changed if r['file'].endswith('/common/libeval/numeric_evaluator.cpp'))['arguments'].append('-DYYSTACKDEPTH=200');mutations.append((changed,links,deps,payload))
    for d,l,dep,files in mutations:
        try:check(d,l,a.source,a.overlay,dep,files)
        except AssertionError:pass
        else:raise AssertionError('closure mutation escaped')
    print('genuine evaluator/formatter, raw mapped parser, separate checked domain, both links and',len(mutations),'mutations pass')
if __name__=='__main__':main()
