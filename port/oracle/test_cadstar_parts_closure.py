#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Raw source inclusion, genuine PEGTL dependency, unique ownership and both links."""
import argparse
import copy
import hashlib
import json
import shlex
import subprocess
from pathlib import Path
UNIT='common.io.cadstar.application.pure.p001'
HASHES={
 'cadstar_archive_objects.h':'1adb527e8434e0634781550dc49de43ccc72592b7d167567f89044f2825345a4',
 'cadstar_parts_lib_grammar.h':'29325f5849be9ee0a267d077aa8aa0e24fc9c742d6a316def4ab06615ecddccb',
 'cadstar_parts_lib_model.h':'1a5b2192802a5599b4bf1ced27a7c622a565b3418d78c9060fd70cca8af25578',
 'cadstar_parts_lib_parser.cpp':'397f002dc56c920a6806bd9826ad10ea5fb1aeb517912a6c1889d0c028d9f73d',
 'cadstar_parts_lib_parser.h':'dd89dd9019731410df70717348dc2a867b31dda1b050b1c19fd086841898ac03'}

def check(db,links,deps,files,source,overlay):
 for name,expected in HASHES.items():
  assert hashlib.sha256(files[name]).hexdigest()==expected,name
  assert str(source/'common/io/cadstar'/name) in deps,('genuine source dependency',name)
 assert str(source/'thirdparty/pegtl/pegtl.hpp') in deps,'genuine PEGTL'
 for name in ['cadstar_parts_codec.h','../reference/cadstar_parts_rules.inc']:
  assert str((overlay/'shims'/name).resolve()) in deps,name
 rows=[r for r in db if Path(r['file'])==overlay/'shims/cadstar_parts_source.cpp'];assert len(rows)==1,'unique owner'
 assert any('CMakeFiles/cadstar-parts-source-adapter.dir/'in a for a in rows[0]['arguments'])
 assert '-DNDEBUG'in rows[0]['arguments'],'source assertion profile'
 assert not any(Path(r['file']).name=='cadstar_parts_lib_parser.cpp' for r in db),'no duplicate direct source owner'
 for driver in ['kicad-oracle','oracle-dispatch-test']:
  rows=[shlex.split(s) for s in links if '-o '+driver+' 'in s];assert len(rows)==1;row=rows[0]
  pos=[i for i,s in enumerate(row) if s.endswith('libcadstar-parts-source-adapter.a')];assert len(pos)==1
  assert max(i for i,s in enumerate(row) if s.endswith('.cpp.o'))<pos[0]
  assert next(i for i,s in enumerate(row) if s.endswith('libidf-common-source-adapter.a'))<pos[0]
 text=files['adapter'].decode();assert text.count('#include <io/cadstar/cadstar_parts_lib_parser.cpp>')==1
 assert '#define private'not in text
 for call in ['oracle::RunIsolated','parser.ReadContent(data)','parser.ReadFile(std::filesystem::path(path))','parser.ReadFile(path)',
              'parser.CheckFileHeader(std::filesystem::path(path))','parser.CheckFileHeader(path)',
              'tao::pegtl::parse<Rule,CADSTAR_LIB_PARSER_ACTION>(input,state)','guardLong(data);value=helperStringToLong(data)',
              'long a=17,b=-29','if(a!=b)throw std::invalid_argument("undefined CADSTAR operation")']:
  assert call in text,call

def main():
 p=argparse.ArgumentParser()
 for name in ['build','source','overlay']:p.add_argument('--'+name,required=True,type=Path)
 a=p.parse_args();db=json.loads((a.build/'compile_commands.json').read_text())
 for row in db:row['arguments']=row.get('arguments') or shlex.split(row['command'])
 links=list(dict.fromkeys(s for name in ['kicad-oracle','oracle-dispatch-test'] for s in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',name],text=True).splitlines()))
 row=next(r for r in db if Path(r['file'])==a.overlay/'shims/cadstar_parts_source.cpp');args=row['arguments'];obj=args[args.index('-o')+1]
 deps=subprocess.check_output(['ninja','-C',str(a.build),'-t','deps',obj],text=True)
 files={name:(a.source/'common/io/cadstar'/name).read_bytes() for name in HASHES};files['adapter']=(a.overlay/'shims/cadstar_parts_source.cpp').read_bytes()
 check(db,links,deps,files,a.source,a.overlay);mutations=[]
 owned=[r for r in db if r['file']==row['file']]
 mutations += [([r for r in db if r not in owned],links,deps,files),(db+owned,links,deps,files)]
 changed=copy.deepcopy(db)
 for r in changed:
  if r['file']==row['file']:r['arguments']=[s.replace('CMakeFiles/cadstar-parts-source-adapter.dir/','CMakeFiles/other.dir/') for s in r['arguments'] if s!='-DNDEBUG']
 mutations.append((changed,links,deps,files));mutations.append((db+[dict(file=str(a.source/'common/io/cadstar/cadstar_parts_lib_parser.cpp'),arguments=[])],links,deps,files))
 for driver in ['kicad-oracle','oracle-dispatch-test']:
  mutations.append((db,[s for s in links if '-o '+driver+' 'not in s],deps,files))
 mutations.append((db,[s.replace('libcadstar-parts-source-adapter.a','') for s in links],deps,files))
 for name in HASHES:
  changed=dict(files);changed[name]+=b'\n';mutations.append((db,links,deps,changed))
  mutations.append((db,links,deps.replace(str(a.source/'common/io/cadstar'/name),''),files))
 changed=dict(files);changed['adapter']=changed['adapter'].replace(b'guardLong(data);',b'');mutations.append((db,links,deps,changed))
 mutations.append((db,links,deps.replace(str(a.source/'thirdparty/pegtl/pegtl.hpp'),''),files))
 for data,link,dep,f in mutations:
  try:check(data,link,dep,f,a.source,a.overlay)
  except (AssertionError,StopIteration):pass
  else:raise AssertionError('CADSTAR closure mutation escaped')
 print(f'raw complete source, PEGTL, unique archive and both links verified; {len(mutations)} mutations rejected')
if __name__=='__main__':main()
