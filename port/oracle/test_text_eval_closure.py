# SPDX-License-Identifier: GPL-3.0-or-later
"""Unchanged genuine header/TLS ownership, dependency graph and both driver links."""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import shlex
import subprocess
HASHES = {'include/text_eval/text_eval_types.h': '7c8b8a0a4a84624b4fa36a27a7abe49c3b00a55a9274d9f048aaafe56b27ddf6', 'include/text_eval/text_eval_parser.h': 'a79dd93e5600c15024f4536c8aa594b552a4f672144b48d21571a899a0c8bfed', 'include/text_eval/text_eval_units.h': '7e0cf0af6837e73dca70e4897faf18e0cd2c9aa1de25fcac9ea3f67615304180', 'common/text_eval/text_eval_parser.cpp': '07bf8a0cf5bc0ef31922a1061b1904e5c87827a5124c5052fe23907636132c74'}
SOURCE='common/text_eval/text_eval_parser.cpp'
ADAPTER='shims/text_eval_foundation.cpp'
def check(db,links,deps,files,source,overlay):
    for name,digest in HASHES.items():assert hashlib.sha256(files[name]).hexdigest()==digest,name
    for name,target in [(SOURCE,'text-eval-reference'),(ADAPTER,'text-eval-adapter')]:
        rows=[r for r in db if Path(r['file'])==(overlay if name==ADAPTER else source)/name]
        assert len(rows)==1,('unique owner',name)
        assert any('CMakeFiles/'+target+'.dir/' in s for s in rows[0]['arguments'])
        assert all(s in rows[0]['arguments'] for s in ['-DNDEBUG','-fno-fast-math','-ffp-contract=off'])
    for name in HASHES:assert str(source/name) in deps,('real dependency',name)
    for driver in ['kicad-oracle','oracle-dispatch-test','text-eval-probe']:
        rows=[shlex.split(s) for s in links if '-o '+driver+' ' in s];assert len(rows)==1
        positions=[]
        for archive in (([] if driver=='text-eval-probe' else ['libray-box3d-adapter.a'])+['libtext-eval-adapter.a','libtext-eval-reference.a']):
            pos=[i for i,s in enumerate(rows[0]) if s.endswith(archive)];assert len(pos)==1,archive;positions.append(pos[0])
        assert positions==sorted(positions)
    text=files['adapter'].decode();compact=''.join(text.split())
    assert 'thread_local' not in compact and '#defineprivate' not in compact
    for call in ['NODE::CreateFunctionRaw','NODE::CreateBinOpRaw','doc.AddNodeRaw','n->Accept(visitor)','std::make_unique<PARSE_CONTEXT>','g_errorCollector->AddError','VALUE_UTILS::ArithmeticOp','UR::convertToEdaUnits','oracle::RunIsolated']:
        assert call in compact,call
def main():
    p=argparse.ArgumentParser()
    for n in ['build','source','overlay']:p.add_argument('--'+n,required=True,type=Path)
    a=p.parse_args();db=json.loads((a.build/'compile_commands.json').read_bytes())
    for r in db:r['arguments']=r.get('arguments') or shlex.split(r['command'])
    links=list(dict.fromkeys(s for n in ['kicad-oracle','oracle-dispatch-test','text-eval-probe'] for s in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',n],text=True).splitlines()))
    owned=[r for r in db if r['file'].endswith(('/'+SOURCE,'/'+ADAPTER))];deps=''
    for r in owned:
        args=r['arguments'];deps+=subprocess.check_output(['ninja','-C',str(a.build),'-t','deps',args[args.index('-o')+1]],text=True)
    files={n:(a.source/n).read_bytes() for n in HASHES};files['adapter']=(a.overlay/ADAPTER).read_bytes()
    check(db,links,deps,files,a.source,a.overlay);mutations=[]
    for row in owned:
        mutations.extend([([r for r in db if r!=row],links,deps,files),(db+[copy.deepcopy(row)],links,deps,files)])
    for name in HASHES:
        f=dict(files);f[name]+=b'\n';mutations.append((db,links,deps,f))
    for driver in ['kicad-oracle','oracle-dispatch-test','text-eval-probe']:mutations.append((db,[s for s in links if '-o '+driver+' ' not in s],deps,files))
    for ar in ['libtext-eval-reference.a','libtext-eval-adapter.a']:mutations.append((db,[s.replace(ar,'') for s in links],deps,files))
    mutations.append((db,links,'',files))
    for row,link,dep,f in mutations:
        try:check(row,link,dep,f,a.source,a.overlay)
        except AssertionError:pass
        else:raise AssertionError('text eval closure mutation escaped')
    print(f'text evaluation source/header/TLS closure verified; {len(mutations)} mutations rejected')
if __name__=='__main__':main()
