#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Complete genuine parser, canonical node/string owners, shared tree codec and both drivers."""
import argparse,copy,hashlib,json,shlex,subprocess
from pathlib import Path
UNIT='libs.sexpr.application.ui.p001'
SOURCE_HASH='9ec0fb0d4ef9c8c9d63ce6877a0a73acb09cc3ccd19afe15947c01845e48e4fb'
HEADER_HASH='6d69c961f0c6b0e1f408649aaa2901c1ccef575a665bc4f12b4f7805a0cc4b54'
def check(db,links,source,overlay,deps,payload):
 for file,owner in [(source/'libs/sexpr/sexpr_parser.cpp','sexpr-parser-reference'),(source/'libs/sexpr/sexpr.cpp','sexpr-reference'),(source/'common/string_utils.cpp','font-reference'),(overlay/'shims/sexpr_parser_source.cpp','sexpr-parser-adapter')]:
  rows=[r for r in db if Path(r['file'])==file];assert len(rows)==1,('one complete source owner',file)
  assert any('CMakeFiles/'+owner+'.dir/' in s for s in rows[0]['arguments']),owner
 assert str(source/'libs/sexpr/include/sexpr/sexpr_parser.h') in deps['primary']
 assert str(source/'libs/sexpr/include/sexpr/sexpr.h') in deps['primary']
 assert str(overlay/'sexpr_codec.h') in deps['adapter']
 assert hashlib.sha256(payload['source']).hexdigest()==SOURCE_HASH
 assert hashlib.sha256(payload['header']).hexdigest()==HEADER_HASH
 for driver in ['kicad-oracle','oracle-dispatch-test']:
  rows=[shlex.split(s) for s in links if '-o '+driver+' ' in s];assert len(rows)==1
  row=rows[0]
  for archive in ['libsexpr-parser-adapter.a','libsexpr-parser-reference.a']:
   positions=[i for i,s in enumerate(row) if s.endswith(archive)];assert len(positions)==1,archive
   assert max(i for i,s in enumerate(row) if s.endswith('.cpp.o'))<positions[0]
  for archive in ['libsexpr-reference.a','libfont-reference.a']:assert any(s.endswith(archive) for s in row),archive
 text=(overlay/'shims/sexpr_parser_source.cpp').read_text()
 assert UNIT in text
 for call in ['parser->Parse(bytes)','parser->ParseFromFile(bytes)','SEXPR::PARSER::GetFileContents(bytes)','oracle::DumpSexpr(tree.get())','oracle::RunIsolated','str.ToCDouble(&a)','str.ToCDouble(&b)']:
  assert ''.join(call.split()) in ''.join(text.split()),call
 assert 'm_lineNumber' not in text and '#define private' not in text,'no private parser fabrication'
def main():
 p=argparse.ArgumentParser(description=__doc__)
 for name in ['build','source','overlay']:p.add_argument('--'+name,type=Path,required=True)
 a=p.parse_args();db=json.loads((a.build/'compile_commands.json').read_text())
 for r in db:r['arguments']=r.get('arguments') or shlex.split(r['command'])
 links=list(dict.fromkeys(s for owner in ['kicad-oracle','oracle-dispatch-test'] for s in subprocess.check_output(['ninja','-C',str(a.build),'-t','commands',owner],text=True).splitlines()))
 deps={}
 for name,file in [('primary',a.source/'libs/sexpr/sexpr_parser.cpp'),('adapter',a.overlay/'shims/sexpr_parser_source.cpp')]:
  row=next(r for r in db if Path(r['file'])==file);obj=row['arguments'][row['arguments'].index('-o')+1];deps[name]=subprocess.check_output(['ninja','-C',str(a.build),'-t','deps',obj],text=True)
 payload={'source':(a.source/'libs/sexpr/sexpr_parser.cpp').read_bytes(),'header':(a.source/'libs/sexpr/include/sexpr/sexpr_parser.h').read_bytes()};check(db,links,a.source,a.overlay,deps,payload);mutations=[]
 for file in ['libs/sexpr/sexpr_parser.cpp','libs/sexpr/sexpr.cpp','common/string_utils.cpp','shims/sexpr_parser_source.cpp']:
  selected=[r for r in db if r['file'].endswith('/'+file)];mutations.append(([r for r in db if r not in selected],links,deps,payload));mutations.append((db+copy.deepcopy(selected),links,deps,payload))
 for driver in ['kicad-oracle','oracle-dispatch-test']:mutations.append((db,[s for s in links if '-o '+driver+' ' not in s],deps,payload))
 for archive in ['libsexpr-parser-adapter.a','libsexpr-parser-reference.a','libsexpr-reference.a','libfont-reference.a']:mutations.append((db,[s.replace(archive,'') for s in links],deps,payload))
 for name in payload:
  copy_payload=dict(payload);copy_payload[name]+=b'\n';mutations.append((db,links,deps,copy_payload))
 for name in deps:
  copy_deps=dict(deps);copy_deps[name]='';mutations.append((db,links,copy_deps,payload))
 for d,l,dep,files in mutations:
  try:check(d,l,a.source,a.overlay,dep,files)
  except AssertionError:pass
  else:raise AssertionError('closure mutation escaped')
 print('complete parser/canonical dependencies, two links and',len(mutations),'closure mutations pass')
if __name__=='__main__':main()
