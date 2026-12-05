#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Source-unit corpus. Inputs only: exact integers and explicit IEEE bit patterns, no libm.
Fixture types and pointer ranks are explicit host state; they qualify actual manager operations,
not application-class constructors. Undefined traversals/casts remain separate controls.
"""
import argparse
import copy
import itertools
import json
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='common.properties.application.ui.p002'
CASES=ROOT/'port/cases'/f'{UNIT}.jsonl'
CONTROLS=ROOT/'port/oracle/fixtures/properties-source-p002-controls.jsonl'
def units(s):return [ord(c) for c in s]
def prop(owner='root',name='Value',base=None,available=True,writeable=True):
 return dict(owner=owner,base=base or owner,name=units(name),available=available,writeable=writeable)
def step(op,**kw):return dict(op=op,**kw)
def cls(op,c,**kw):return step(op,**{'class':c},**kw)
def program(properties=(),steps=(),objects=()):return dict(op='registry',properties=list(properties),objects=list(objects),steps=list(steps))
def obj(t='item',dynamic=()):return dict(type=t,dynamic=list(dynamic))
def add(p,g=''):return step('add',property=p,group=units(g))
def build():
 cases=[];controls=[]
 def case(name,inp):cases.append(dict(unit=UNIT,case=name,input=inp))
 def control(name,inp,message='undefined registry operation'):controls.append(dict(request=dict(unit=UNIT,case='control-'+name,input=inp),error=dict(kind='invalid_input',message=message)))
 case('unknown-lookups',program(steps=[cls('snapshot','root'),cls('lookup','item',name=units('none')),cls('is_a','root',base='root'),cls('is_a','root',base='base'),step('all')]))
 case('registered-name-first-wins',program(steps=[cls('register','root',name=units('First')),cls('register','root',name=units('Second')),cls('mask','root',base='base',name=[]),step('all')]))
 case('all-inserts-empty-name-without-rebuild',program([prop()], [add(0),step('all'),cls('register','root',name=units('late')),step('all'),cls('snapshot','root'),step('all')]))
 case('duplicate-case-sensitive-insert-insensitive-lookup',program([prop(name='Name'),prop(name='Name'),prop(name='name')],[add(0,'first'),cls('snapshot','root'),add(1,'ignored'),add(2,'second'),cls('snapshot','root'),cls('lookup','root',name=units('NAME')),cls('lookup','root',name=units('missing')),step('all')]))
 # The source's case-insensitive comparison includes wchar units. Non-ASCII locale service is
 # an honest host deferral, not removed from the public domain.
 case('unicode-name-host-call',program([prop(name='\u00c9')],[add(0),cls('lookup','root',name=units('\u00e9'))]))
 for order in itertools.permutations(range(3)):
  ps=[prop('root','Alpha'),prop('base','Beta'),prop('item','Own')]
  ss=[add(p,['root','base','item'][p]) for p in order]
  ss += [step('cast_add',base='base'),cls('inherit','item',base='root'),cls('inherit','item',base='base'),cls('snapshot','item'),step('all'),cls('lookup','item',name=units('ALPHA'))]
  case('inherit-order-'+''.join(map(str,order)),program(ps,ss))
 for mask in [False,True]:
  for name in ['Alpha','alpha','missing']:
   ss=[add(0,'g0'),add(1,'g1'),cls('inherit','item',base='root')]
   ss += [cls('mask','item',base='root',name=units(name))] if mask else [step('replace',property=2,group=units('replacement'),base='root',name=units(name))]
   ss += [cls('snapshot','item'),cls('snapshot','root'),cls('lookup','item',name=units('Alpha'))]
   case(f'{"mask" if mask else "replace"}-{name}',program([prop('root','Alpha'),prop('root','Other'),prop('item','New')],ss))
 case('replacement-duplicate-does-not-dirty',program([prop('root','Alpha'),prop('item','Own'),prop('item','Own')],[add(0),add(1),cls('inherit','item',base='root'),cls('snapshot','item'),step('replace',property=2,group=[],base='root',name=units('Alpha')),cls('snapshot','item'),step('rebuild'),cls('snapshot','item')]))
 case('diamond-repeats-and-sibling-mask-leaks',program([prop('root','A'),prop('base','B'),prop('item','I')],[add(0),add(1),add(2),cls('inherit','base',base='root'),cls('inherit','item',base='root'),cls('inherit','item',base='base'),cls('snapshot','item'),cls('mask','base',base='root',name=units('A')),cls('snapshot','item')]))
 case('group-cache-rebuild-retains-old-inherited-order',program([prop('root','A'),prop('item','I'),prop('root','B'),prop('item','J')],[add(0,'old'),add(1,'own'),cls('inherit','item',base='root'),cls('snapshot','item'),add(2,'new-base'),add(3,'new-own'),cls('snapshot','item'),step('rebuild'),cls('snapshot','item')]))
 # availability short circuit, base-hash vs owner-hash, replacing an override, empty function.
 for owner,base in itertools.product(['root','base','item'],repeat=2):
  for available,writeable in itertools.product([False,True],repeat=2):
   ps=[prop(owner,base=base,available=available,writeable=writeable)]
   ss=[add(0),cls('override','item',base=base,name=units('Value'),writeable=False,value=False),cls('available','item',property=0,object=None),cls('override','item',base=base,name=units('Value'),writeable=False,value=True),cls('available','item',property=0,object=0),cls('override','item',base=base,name=units('Value'),writeable=True,value=None),cls('writeable','item',property=0,object=0),cls('override','item',base=base,name=units('value'),writeable=False,value=False),cls('available','item',property=0,object=0)]
   case(f'predicate-{owner}-{base}-{int(available)}{int(writeable)}',program(ps,ss,[obj()]))
 case('dynamic-static-precedence-and-name-intersection',program([prop('item','Field'),prop('root','Field'),prop('root','field'),prop('base','Other')],[add(0),step('object_properties',object=0),step('object_lookup',object=0,name=units('FIELD')),step('object_lookup',object=1,name=units('fIeLd')),step('common',objects=[0,1]),step('common',objects=[1,0]),step('common',objects=[]),step('common',objects=[2,None])],[obj('item',[1,2,1,3]),obj('root',[1,3]),obj('base',[])]))
 case('notifications-direct-bases-only-and-commit-lifecycle',program([prop('item')],[add(0),cls('inherit','item',base='root'),cls('inherit','root',base='base'),cls('listen','item',tag=10),cls('listen','root',tag=20),cls('listen','base',tag=30),cls('listen','item',tag=11),step('begin',commit=2),step('begin',commit=3),step('change',object=0,property=0),step('reset',subscription=0),step('change',object=0,property=None),step('end'),step('change',object=0,property=0)],[obj()]))
 case('listener-reentrant-registration-inheritance-and-commit',dict(op='listener_reentry'))
 case('empty-listener-throws-and-resumes',program(steps=[cls('listen','item',tag=1),cls('listen_empty','item'),cls('listen','item',tag=2),step('change',object=0,property=None),step('reset',subscription=1),step('change',object=0,property=None)],objects=[obj()]))
 case('null-commit-handler-assertion-and-continuation',program(steps=[step('begin',commit=None),step('begin',commit=1),step('end'),step('end'),step('begin',commit=0),step('end')]))
 case('duplicate-bases-notification-order',program(steps=[cls('inherit','item',base='root'),cls('inherit','item',base='root'),cls('listen','item',tag=0),cls('listen','root',tag=1),step('change',object=0,property=None)],objects=[obj()]))
 for base,source in [('root',0),('base',8)]:
  case('cast-'+base,program(steps=[step('cast_add',base=base),step('cast_add',base=base),cls('cast',base,target='item',source=source),cls('cast',base,target='item',source=None),cls('cast',base,target=base,source=source),cls('cast',base,target='0000000000000001',source=source)]))
 case('inheritance-casts-and-negative-search',program(steps=[cls('inherit','item',base='root'),cls('cast','item',target='root',source=0),cls('cast','item',target='base',source=0),cls('is_a','item',base='root'),cls('is_a','item',base='base')]))
 case('self-inherit-assertion-with-terminating-query',program(steps=[cls('inherit','root',base='root'),cls('is_a','root',base='root')]))
 case('cycle-with-first-path-return',program(steps=[cls('inherit','item',base='root'),cls('inherit','root',base='item'),cls('is_a','item',base='root')]))
 for op in ['snapshot','lookup','rebuild']:
  query=step(op) if op=='rebuild' else cls(op,'root',**({'name':units('x')} if op=='lookup' else {}))
  control('cycle-'+op,program(steps=[cls('inherit','root',base='base'),cls('inherit','base',base='root'),query]))
 control('cycle-is-a',program(steps=[cls('inherit','root',base='root'),cls('is_a','root',base='item')]))
 control('owned-pointer-readd',program([prop()],[add(0),add(0)]))
 control('deleted-duplicate-use',program([prop(),prop()],[add(0),add(1),add(1)]))
 control('dynamic-null',program(steps=[step('common',objects=[None])]))
 control('invalid-downcast',program(steps=[step('cast_add',base='base'),cls('cast','base',target='item',source=0)]))
 # Rehash boundaries: one genuine baseline EDA_ITEM class plus controlled fixture classes.
 for count in [1,11,12,13,27,28,29,45]:
  ss=[]
  for i in range(count):ss.append(cls('mask',f'{1000+i:016x}',base='root',name=[]))
  ss += [step('all'),step('rebuild'),step('all')]
  case(f'type-registry-rehash-{count}',program(steps=ss))
 vals=[{'type':'null'},{'type':'bool','value':False},{'type':'bool','value':True}]
 for t,values in [('signed_char',[-128,-1,0,127]),('short',[-32768,1,32767]),('int',[-2147483648,0,1,2147483647]),('long',[-9223372036854775808,-1,0,1,4294967296,4294967297,9223372036854775807]),('unsigned_int',[0,1,4294967295]),('unsigned_long_long',[0,1,4294967296,4294967297,18446744073709551615])]:
  vals += [dict(type=t,value=x) for x in values]
 bits=['0000000000000000','8000000000000000','3ff0000000000000','3ff0000000000001','3ff0000010000000','7fefffffffffffff','7ff0000000000000','fff0000000000000','7ff8000000000001','7ff0000000000001','0000000000000001']
 vals += [dict(type='double',bits=b) for b in bits]
 vals += [dict(type='string',units=units(s)) for s in ['', '1','true','abc','a\0b','\u03a9']]
 vals += [dict(type='optional_int',value=v) for v in [None,-2147483648,0,1,2147483647]]
 vals += [dict(type='optional_double',bits=b) for b in [None]+bits]
 vals += [dict(type='std_string',bytes=v) for v in [[],[0],[65,0,66],[255]]]
 vals += [dict(type='vector',x=x,y=y) for x,y in [(0,0),(1,2),(-2147483648,2147483647)]]
 vals += [dict(type='box',x=x,y=y,w=w,h=h) for x,y,w,h in [(0,0,10,20),(10,20,-10,-20),(0,0,0,0)]]
 vals += [dict(type='layer',value=v) for v in [0,1,31,127]]
 vals += [dict(type='kiid',bytes=v) for v in [[0]*16,list(range(16)),[255]*16]]
 vals += [dict(type='angle',bits=b) for b in bits]
 vals += [dict(type='color',bits=b) for b in [[bits[0]]*4,[bits[2]]*4,[bits[8]]*4]]
 vals += [dict(type='unsupported')]
 for i,a in enumerate(vals):
  for j,b in enumerate(vals):case(f'equals-{i:03d}-{j:03d}',dict(op='equals',a=a,b=b,choices=False))
 optional=[v for v in vals if v['type'] in ['optional_int','optional_double']]
 for i,a in enumerate(optional):
  for j,b in enumerate(optional+[dict(type='bool',value=False)]):case(f'optional-eq-{i:02d}-{j:02d}',dict(op='optional_eq',a=a,b=b))
 # HasChoices conversion continuations, with successful, failed and undefined conversions.
 for i,a in enumerate(vals):
  for j,b in enumerate([dict(type='int',value=1),dict(type='string',units=units('1')),dict(type='optional_int',value=None),dict(type='std_string',bytes=[49]),dict(type='unsupported')]):
   inp=dict(op='equals',a=a,b=b,choices=True)
   if a['type']=='double' and a['bits'] in ['fff0000000000000','7ff8000000000001','7ff0000000000001']:
    # -infinity fails range tests, so is defined; only NaNs pass invalid casts.
    if a['bits']!='fff0000000000000':control(f'choices-nan-{i}-{j}',inp);continue
   case(f'choices-{i:03d}-{j:02d}',inp)
 case('choice-short-circuit-unsupported-before-nan',dict(op='equals',a=dict(type='unsupported'),b=dict(type='double',bits='7ff8000000000001'),choices=True))
 case('choice-string-fallback-before-nan',dict(op='equals',a=dict(type='string',units=units('abc')),b=dict(type='double',bits='7ff8000000000001'),choices=True))
 # Fixed seed xorshift64 supplies exact finite double bit patterns, close float-rounding pairs.
 seed=0x70726f7073726332
 for i in range(128):
  seed ^= (seed<<13)&((1<<64)-1);seed ^= seed>>7;seed ^= (seed<<17)&((1<<64)-1);seed&=(1<<64)-1
  bitsv=(seed&((1<<52)-1)) | (0x3ff<<52)
  case(f'generated-float-collapse-{i:03d}',dict(op='equals',a=dict(type='double',bits=f'{bitsv:016x}'),b=dict(type='double',bits=f'{bitsv+1:016x}'),choices=False))
 control('extra',dict(op='equals',a=vals[0],b=vals[0],choices=False,extra=0),'unexpected or missing field')
 control('unknown-op',dict(op='none'),'unknown operation')
 control('steps-limit',program(steps=[step('all')]*65),'too many steps')
 control('invalid-index',program(steps=[add(0)]),'index out of range')
 # Review regressions: CmpNoCase sees all wxString chunks, not a C-string prefix.
 # Append without changing any existing public request or control.
 names=['A','a','A\0','A\0X','a\0x','A\0Z','A\0X\0','A\0X\0Z','A\0\0X','\0X','\0','']
 for i,name in enumerate(names):
  for j,query in enumerate(names):
   case(f'nul-static-{i:02d}-{j:02d}',program([prop(name=name)],[add(0),cls('lookup','root',name=units(query)),cls('lookup','root',name=units(name))]))
   case(f'nul-dynamic-{i:02d}-{j:02d}',program([prop(name=name)],[step('object_lookup',object=0,name=units(query)),step('object_lookup',object=0,name=units(name))],[obj('root',[0])]))
 case('nul-distinct-properties-same-prefix',program([prop(name='A\0X'),prop(name='A\0Z')],[add(0),add(1),cls('lookup','root',name=units('a\0z')),cls('lookup','root',name=units('A')),cls('lookup','root',name=units('a\0x'))]))
 case('arbitrary-id-remains-valid-for-registry',program(steps=[cls('register','0000000000000001',name=units('arbitrary')),step('all')]))
 for bad_type in ['0000000000000000','0000000000000001','ffffffffffffffff']:
  for index,dynamic in enumerate([[],[0],None]):
   control(f'unknown-object-{bad_type}-{index}',program(objects=[dict(type=bad_type,dynamic=dynamic)]),'unknown class')
 return cases,controls
def render(rows):return ''.join(json.dumps(r,separators=(',',':'),ensure_ascii=True)+'\n' for r in rows).encode()
def main():
 p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');args=p.parse_args();cases,controls=build()
 for path,data in [(CASES,render(cases)),(CONTROLS,render(controls))]:
  if args.check:assert path.read_bytes()==data,path
  else:path.write_bytes(data)
 print(f'{len(cases)} cases, {len(controls)} controls'+(' match' if args.check else ' written'))
if __name__=='__main__':main()
