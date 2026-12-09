#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public deterministic parts libraries, action programs and malformed neighbors."""
import argparse
import itertools
import json
import random
import re
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='common.io.cadstar.application.pure.p001'
def hx(value):return value.hex() if isinstance(value,(bytes,bytearray)) else value.encode().hex()
def rule(name,data,actions=True):return dict(op='rule',name=name,bytes=hx(data),actions=actions)
def parse(data):return dict(op='parse',bytes=hx(data))
def header(data):return dict(op='header',bytes=hx(data))
def samples():
 out={
 'WHITESPACE':b' ','EMPTY_LINE':b' \t\n','LINE_CONTINUATION':b'&\n','WHITESPACE_OR_CONTINUATION':b'&\r\n',
 'QUOTED_STRING':b'"quoted"','SINGLE_QUOTED_STRING':b"'quoted'",'STRING_IN_BRACKETS':b' (value)','STRING_IN_BRACKETS_EOLF':b' (value)\n',
 'CURRENT_FORMAT_NUMBER':b'32','FORMAT':b'#FORMAT 32\n','HIERARCHY_NODE_INDEX':b'7','HIERARCHY_CURRENT_NODE':b'N7','HIERARCHY_PARENT_NODE':b'N1',
 'HIERARCHY_NODE_NAME':b"'Node'",'HIERARCHY_PART_NAME':b"'Part'",'HIERARCHY_NODE_ENTRY':b"+N7 N1 'Node' 'A' 'B'\n",
 'PART_HEADER_START':b'.','PART_NAME_FILTER':b' (','PART_NUMBER_FILTER':b')','PART_VERSION_FILTER':b' ;',
 'PART_NAME':b'Part','PART_NUMBER':b'(123)','PART_VERSION':b'v1','PART_DESCRIPTION':b'description','PART_HEADER':b'.Part (123):v1;desc\n',
 'PCB_COMPONENT_FILTER':b' (','PCB_ALTERNATE_FILTER':b')','PCB_COMPONENT':b'PCB','PCB_ALTERNATE':b'(Other)','PART_PCB_COMPONENT':b'PCB (ALT)\n',
 'VALUE':b'v','PART_VALUE':b'*VALUE v\n','PINNUM':b'1','PINNAME':b'A1','PINNAME_ENTRY':b' 1=A1','PIN_NAMES_LIST':b'*PNM 1=A1 2=A2\n',
 'PINLABEL':b'"label"','PINLABEL_ENTRY':b' 1=label','PIN_LABELS_LIST':b'*PLB 1=label 2="two words"\n',
 'EQUIVALENT_PIN':b'1','EQUIVALENT_PINS_GROUP':b' 1=2=3','PIN_EQUIVALENCES':b'*EQU 1=2, 3=4\n',
 'SYM_ELEMENT_NAME':b'gates','SYM_LINE':b'*SYM gates\n','GATE_PINS_LIST':b' 1 2','INTERNAL_SWAP_GATE':b'*INT 1 2\n','EXTERNAL_SWAP_GATE':b'*EXT 1 2\n',
 'INTERNAL_SWAP_GROUP':b'*SYM gates\n*INT 1 2\n*INT 3 4\n','EXTERNAL_SWAP_GROUP':b'*SYM gates\n*EXT 1 2\n*EXT 3 4\n',
 'DEFINITION_NAME':b'definition','DFN_LINE':b'*DFN def\n','NGS_LINE':b'*NGS\n','NPV_LINE':b'*NPV\n','STEM':b'IC','STM_LINE':b'*STM IC\n',
 'MAX_PIN_COUNT':b'400','MXP_LINE':b'*MXP 400\n','SPICE_PART_NAME':b'(name)','SPICE_MODEL':b'"model"','SPI_LINE':b'*SPI (name) model\n',
 'ACCEPTANCE_PART_NAME':b'(name)','ACCEPTANCE_TEXT':b'text','PAC_LINE':b'*PAC (name) text\n',
 'USER_PART_ATTRIBUTE_NAME':b'custom','USER_PART_ATTRIBUTE_VALUE':b'value','USER_PART_ATTRIBUTE':b'*custom value\n','READONLY':b'!',
 'ATTRIBUTE_NAME':b'name','ATTRIBUTE_VALUE':b'(value)','ATTRIBUTE_VALUE_EOLF':b'(value)\n','SCM_ATTRIBUTE':b'$!name(value)\n',
 'PCB_ATTRIBUTE':b'%name(value)\n','PART_ATTRIBUTE':b'~name(value)\n','SCH_PCB_ATTRIBUTE':b'@name(value)\n',
 'SCH_NAME':b'SYM','SCH_ALTERNATE':b'(ALT)','SCH_SYMBOL_LINE':b'SYM (ALT)\n','PIN_IDENTIFIER':b'1','PIN_POSITION':b'2','PIN_TYPE':b'TI','PIN_LOADING':b'3',
 'PIN_ENTRY':b'1.2!I:3','PIN_LIST':b'1.0!I:2 2.3!P','SYMBOL_ENTRY':b'SYM\n1.0!I:2 2.3!P\n','PIN_SIGNAL_NAME':b'/VCC','HIDDEN_PIN_ENTRY':b'/VCC 3.0!P 4.2\n',
 'PART_ENTRY':b'.Part\nPCB\n','GRAMMAR':b'#FORMAT 32\n.Part\nPCB\n.END\n','VALID_HEADER':b'#FORMAT 32\n'}
 return out
def programs():
 rng=random.Random(0xCAD57203);public=[];controls=[]
 def add(case,ops,refused=False):
  (controls if refused else public).append(dict(unit=UNIT,case=case,input={'ops':ops}))
 add('construct-defaults',[dict(op='reset'),dict(op='rules')])
 for name,data in samples().items():
  add('rule-'+name,[rule(name,data),dict(op='reset'),rule(name,data,False)])
  for i,value in enumerate([b'',data[:-1],data+b'garbage',data.replace(b'\n',b'\r\n')]):
   add(f'rule-neighbor-{name}-{i}',[rule(name,value)])
 for i,(lines,ending) in enumerate(itertools.product(range(8),[b'\n',b'\r\n',b'\r'])):
  value=(b' \t'+ending)*lines+b'.Header'+ending+b'PCB'+ending+b'.END'+ending
  add(f'header-depth-{i:03}',[header(value),parse(value)])
 for i,value in enumerate([b'',b' ',b'\n',b'\r\n',b'#FORMAT 32',b'#FORMAT 32x',b'.',b'.P',b'.P\n',b'.P\nPCB',b'.P\nPCB\n',b'.END\n',b'\xef\xbb\xbf#FORMAT 32\n',b'.N\0ame\nP\xffCB\n.END\n']):
  add(f'library-boundary-{i:03}',[header(value),parse(value)])
 attrs=[b'*VALUE 100n',b'*PNM 1=A1 2=A2',b'*PLB 1="Input pin" 2=OUT',b'*EQU 1=2, 3=4',b'*DFN Standard',b'*NGS',b'*NPV',b'*STM IC',b'*MXP 40',b'*SPI (IC) model',b'*PAC (IC) accepted',b'*custom own value',b'$!Tolerance(1%)',b'%Footprint(PCB)',b'~Class(Passive)',b'@Shared(value)',b'*SYM Internal\n*INT 1 2\n*INT 3 4',b'*SYM External\n*EXT 1 2\n*EXT 3 4']
 libraries=[]
 for i in range(350):
  chosen=rng.sample(attrs,rng.randrange(0,len(attrs)+1));rng.shuffle(chosen)
  value=(b'#FORMAT '+str(rng.choice([0,32,100,10**30])).encode()+b'\n' if i%3 else b'')
  if i%7==0:value+=b"+N0 'root' 'P0'\n+N1 N0 'child' 'P1'\n"
  for part in range(1+rng.randrange(3)):
   value+=f'.P{part} ({part}):V{part};description\nPCB (ALT)\n'.encode()+b''.join(a+b'\n' for a in chosen)
   value+=rng.choice([b'',b'SYM\n1.0!I:2 2.1!Y\n',b'"Some symbol" (alt)\n3.2!TI 4.3!TD\n'])
   value+=rng.choice([b'',b'/VCC 5.0!P 6.0!G\n'])
  value+=b'.END\n';libraries.append(value)
  add(f'library-{i:04}',[header(value),parse(value)])
 for i in range(500):
  value=bytearray(rng.choice(libraries))
  for _ in range(1+rng.randrange(5)):
   index=rng.randrange(len(value)+1)
   if index<len(value) and rng.randrange(2):del value[index]
   else:value.insert(index,rng.choice(b'.#*%$@~+()[]/=&!;:\'" abcXYZ0123456789\n\r\t\0\xff'))
  add(f'mutated-{i:04}',[header(value),parse(value)])
 for i in range(350):
  value=bytes(rng.choice(b'.#*%$@~+()[]/=&!;:\'" abcXYZ0123456789\n\r\t\0\xff') for _ in range(rng.randrange(250)))
  name=rng.choice(list(samples()));add(f'raw-{i:04}',[parse(value),rule(name,value)])
 for i,attr in enumerate(attrs):
  value=b'.First\nPCB\n.Second\nPCB\n'+attr+b'\n'+attr+b'\n.END\n'
  add(f'duplicate-{i:03}',[parse(value),rule('PART_ENTRY',value)])
 for i,key in enumerate([b'NAME',b'name',b'bad\0name',b'\xffname',b'with space']):
  for prefix in [b'$',b'%',b'~',b'@',b'*']:
   line=prefix+b'"'+key+b'"'+(b' value' if prefix==b'*' else b'(value)')+b'\n'
   add(f'attribute-bytes-{i}-{prefix.hex()}',[parse(b'.P\nPCB\n'+line+line+b'.END\n')])
 for i,ending in enumerate([b'\n',b'\r\n']):
  for name in ['PART_NAME','PART_DESCRIPTION','SCH_NAME','ATTRIBUTE_VALUE','HIERARCHY_NODE_ENTRY']:
   value=samples()[name].replace(b'Node',b'No&'+ending+b'de').replace(b'Part',b'Pa&'+ending+b'rt').replace(b'v',b'v&'+ending+b'x')
   add(f'continuation-{i}-{name}',[rule(name,value),parse(b'.P&'+ending+b'art'+ending+b'PCB'+ending+b'.END'+ending)])
 for i,value in enumerate([b'0',b'-0',b'0001',b' +42 suffix',b'-42',b'1e3',b'0xFF',b'1.25',b'1\0tail',b'\x80',b'-',b'+',b'--1',str(2**63-1).encode(),str(-2**63).encode(),str(2**63).encode(),str(-2**63-1).encode(),b'9'*200,b'-'+b'9'*200]):
  add(f'long-{i:03}',[dict(op='long',bytes=hx(value))])
 for i,value in enumerate([b'',b' ',b'\r\n\t']):add(f'undefined-long-{i}',[dict(op='long',bytes=hx(value))],True)
 for i in range(100):
  value=dict(id=rng.choice([-2**63,-1,0,1,2**63-1]),position=rng.choice([-2**31,0,1,2,3,2**31-1]),kind=rng.choice([-2**31,0,1,2,3,9,2**31-1]),loading=rng.choice([None,-2**63,-1,0,2**63-1]))
  add(f'construct-{i:03}',[dict(op='pin',value=value),dict(op='symbol',name=hx(b'S\0ym\xff'),alternate=rng.choice([None,'',hx(b'alt\0name')]),pins=[value])])
 for i,value in enumerate([b'',b'#FORMAT 32\n',b'.P\nPCB\n.END\n',b'.P\nPCB\n*VALUE x\n*VALUE y\n.END\n',b'.N\0ame\nPCB\n.END\n']):
  for mode in ['data','missing']:
   add(f'file-{i}-{mode}',[dict(op='file',mode=mode,bytes=hx(value),method=method) for method in ['read_path','read_string','header_path','header_string']])
 # Retain action state across unrelated rules and failures, including duplicate
 # insertion, moved values and the parser's deliberately incomplete resets.
 choices=list(samples().items())
 for i in range(250):
  ops=[]
  for _ in range(rng.randrange(2,20)):
   name,value=rng.choice(choices)
   value=rng.choice([value,value,value[:-1],value+b'junk',b''])
   ops.append(rule(name,value,rng.randrange(5)!=0))
  add(f'persistent-actions-{i:04}',ops)
 return public,controls
def main():
 p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');a=p.parse_args();public,controls=programs()
 for name,values in [(f'port/cases/{UNIT}.jsonl',public),('port/controls/cadstar-parts.jsonl',controls)]:
  data=''.join(json.dumps(v,separators=(',',':'))+'\n' for v in values).encode();path=ROOT/name
  if a.check:
   if path.read_bytes()!=data:raise SystemExit('CADSTAR corpus drift: '+name)
  else:path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
 print(f'{len(public)} public programs; {len(controls)} precise undefined-helper controls')
if __name__=='__main__':main()
