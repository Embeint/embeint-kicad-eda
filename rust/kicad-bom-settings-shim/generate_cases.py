#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public fixed-seed BOM programs; no expected answers or goldens are generated."""
import argparse,copy,itertools,json,random
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2];UNIT='common.settings.application.thin.replacement.p001'
CASES=ROOT/'port/cases'/f'{UNIT}.jsonl';CONTROLS=ROOT/'port/oracle/fixtures/bom-settings-controls.jsonl'
def wide(s):return list(map(ord,s))
def string(s):return ['str',list(s.encode() if isinstance(s,str) else s)]
def object_value(pairs):return ['object',[[list(k.encode() if isinstance(k,str) else k),v] for k,v in pairs]]
def wire(v):
    if v is None:return ['null']
    if isinstance(v,bool):return ['bool',v]
    if isinstance(v,str):return string(v)
    if isinstance(v,int):return ['i64',v]
    if isinstance(v,list):return ['array',list(map(wire,v))]
    return object_value([(k,wire(v)) for k,v in v.items()])
def field():return dict(name=wide('old-name'),label=wide('old-label'),show=True,group_by=True)
def view():return dict(name=wide('old-view'),read_only=True,fields_ordered=[field()],sort_field=wide('old-sort'),sort_asc=False,filter_string=wide('old-filter'),filter_scope=2,group_symbols=True,exclude_dnp=True,include_excluded_from_bom=True)
def format_state():return dict(name=wide('old-format'),read_only=True,field_delimiter=wide(';'),string_delimiter=wide('!'),ref_delimiter=wide('/'),ref_range_delimiter=wide('-'),keep_tabs=True,keep_line_breaks=True,include_byte_order_mark=True)
def data(kind):
    f=dict(name='new-name',label='new-label',show=False,group_by=False)
    if kind=='field':return f
    if kind=='view':return dict(name='new-view',fields_ordered=[f,dict(f,name='second')],sort_field='Reference',sort_asc=True,filter_string='R*',filter_scope='visible',group_symbols=False,exclude_dnp=False,include_excluded_from_bom=False)
    return dict(name='new-format',field_delimiter=',',string_delimiter='"',ref_delimiter=',',ref_range_delimiter='',keep_tabs=False,keep_line_breaks=False,include_byte_order_mark=False)
def build():
    rows=[]
    def add(name,kind,initial,steps,returning=True):rows.append(dict(unit=UNIT,case=name,input=dict(kind=kind,initial=initial,steps=steps,returning_assert=returning)))
    seed={'field':field(),'view':view(),'format':format_state()}
    names={'view':['default_editing','grouped_by_value','grouped_by_value_footprint','attributes'],'format':['csv','tsv','semicolons']}
    to=dict(op='to',value=['i64',42])
    for kind in seed:
        add(f'{kind}-default',kind,None,[to])
        add(f'{kind}-self',kind,seed[kind],[dict(op='compare',value=seed[kind]),to])
        if kind in names:
            add(f'{kind}-list',kind,None,[dict(op='list')])
            for name in names[kind]:add(f'builtin-{name}',kind,seed[kind],[dict(op='builtin',name=name),to,dict(op='compare',value=seed[kind])])
        base=data(kind)
        add(f'{kind}-parse',kind,seed[kind],[dict(op='from',value=wire(base)),to])
        add(f'{kind}-parse-extra',kind,seed[kind],[dict(op='from',value=wire(dict(base,read_only=False,unknown='ignored'))),to])
        for n,key in enumerate(base):
            missing=copy.deepcopy(base);del missing[key]
            add(f'{kind}-missing-{key}',kind,seed[kind],[dict(op='from',value=wire(missing)),to])
            variants=[['null'],['bool',True],['i64',-1],['u64',18446744073709551615],['f64','7ff8000000001234'],string('wrong'),['array',[]],['object',[]]]
            for m,value in enumerate(variants):
                pairs=[(k,wire(v)) for k,v in base.items()];pairs[n]=(key,value)
                add(f'{kind}-type-{key}-{m}',kind,seed[kind],[dict(op='from',value=object_value(pairs)),to])
        for n,value in enumerate([['null'],['bool',False],['i64',1],['u64',2],['f64','8000000000000000'],string('x'),['array',[]]]):
            add(f'{kind}-root-{n}',kind,seed[kind],[dict(op='from',value=value),to])
        for key,old in seed[kind].items():
            changed=copy.deepcopy(seed[kind])
            if isinstance(old,bool):changed[key]=not old
            elif isinstance(old,int):changed[key]=-1
            elif key=='fields_ordered':changed[key]=[]
            else:changed[key]=old+[0,66]
            add(f'{kind}-compare-{key}',kind,seed[kind],[dict(op='compare',value=changed)])
        for n,units in enumerate([[],[0],[65,0,66],[0x7f,0x80,0x7ff,0x800,0xffff,0x10000,0x10ffff],[0xd800],[0xdfff],[0x110000],[-1],[-2147483648],[2147483647],[0,0x110000],[0x110000,0]]):
            raw=copy.deepcopy(seed[kind]);raw['name']=units
            add(f'{kind}-wide-compare-{n}',kind,raw,[dict(op='compare',value=seed[kind])])
            for returning in [True,False]:add(f'{kind}-wide-to-{n}-{returning}',kind,raw,[to,dict(op='compare',value=seed[kind])],returning)
        for n,bytes_ in enumerate([b'',b'A\0B',b'\xc3\xa9',b'\xf0\x9f\x98\x80',b'\xff',b'\xc0\xaf',b'\xed\xa0\x80',bytes(range(256))]):
            pairs=[(k,string(bytes_) if k=='name' else wire(v)) for k,v in base.items()]
            add(f'{kind}-byte-input-{n}',kind,seed[kind],[dict(op='from',value=object_value(pairs)),to])
    for n,value in enumerate([string('reference'),string('visible'),string('all'),string('VISIBLE'),string(b'visible\0x'),string(b'\xff'),['null'],['bool',True],['i64',2],['f64','7ff0000000000000'],['array',[]],['object',[]]]):
        pairs=[(k,value if k=='filter_scope' else wire(v)) for k,v in data('view').items()]
        add(f'scope-json-{n}','view',view(),[dict(op='from',value=object_value(pairs)),to])
    for n,scope in enumerate([-2147483648,-1,0,1,2,3,2147483647]):
        raw=view();raw['filter_scope']=scope;add(f'scope-raw-{n}','view',raw,[to,dict(op='compare',value=view())])
    for index in range(4):
        values=[data('field')]*4;values=copy.deepcopy(values);del values[index]['label'];d=data('view');d['fields_ordered']=values
        add(f'field-array-failure-{index}','view',view(),[dict(op='from',value=wire(d)),to])
    d=data('view');d['fields_ordered']=[data('field')]*64;add('field-array-64','view',view(),[dict(op='from',value=wire(d)),to])
    rng=random.Random(0x20261207190)
    for n in range(600):
        kind=rng.choice(list(seed));raw=copy.deepcopy(seed[kind]);raw['name']=[rng.choice([-1,0,65,128,0xd800,0x110000,rng.randrange(0x110000)]) for _ in range(rng.randrange(5))]
        steps=[]
        for _ in range(6):
            op=rng.choice(['from','to','compare','builtin'] if kind in names else ['from','to','compare'])
            if op=='from':
                d=data(kind)
                for k in list(d):
                    if rng.randrange(5)==0:del d[k]
                    elif rng.randrange(7)==0:d[k]=rng.choice([None,False,17,'A\0B',[],{}])
                steps.append(dict(op='from',value=wire(d)))
            elif op=='to':steps.append(to)
            elif op=='compare':steps.append(dict(op='compare',value=seed[kind]))
            else:steps.append(dict(op='builtin',name=rng.choice(names[kind])))
        add(f'random-{n}',kind,raw,steps,bool(n%2))
    add('max-steps','field',field(),[to]*16)
    controls=[]
    good=dict(kind='field',initial=None,steps=[],returning_assert=True)
    bad=[({},'unexpected fields'),(dict(good,kind='unknown'),'unknown kind'),(dict(good,returning_assert=1),'expected boolean'),(dict(good,steps=None),'expected at most 16 steps'),(dict(good,steps=[{}]*17),'expected at most 16 steps'),(dict(good,steps=[None]),'expected operation'),(dict(good,steps=[dict(op='other')]),'unknown operation'),(dict(good,steps=[dict(op='builtin',name='csv')]),'unknown builtin'),(dict(good,steps=[dict(op='list')]),'no field builtin list')]
    for value in [None,0,True,{},[],['str'],['null',0],['str',None],['str',[256]],['array',None],['object',[[]]],['f64','x']]:
        bad.append((dict(good,steps=[dict(op='from',value=value)]),'invalid JSON wire bytes' if value in [['str',None],['str',[256]]] else 'invalid JSON wire'))
    for name in ['initial','kind','steps','returning_assert']:
        inp=good.copy();del inp[name];bad.append((inp,'unexpected fields'))
    raw=field();raw['name']=[0]*129;bad.append((dict(good,initial=raw),'expected at most 128 wide units'))
    for v in [-2147483649,2147483648,0.0,-0.0,None,True,'x']:
        raw=field();raw['name']=[v];bad.append((dict(good,initial=raw),'wide unit outside int32'))
    for n,(inp,msg) in enumerate(bad):controls.append(dict(request=dict(unit=UNIT,case=f'control-{n}',input=inp),error=dict(kind='invalid_input',message=msg)))
    return rows,controls
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    for path,rows in zip((CASES,CONTROLS),build()):
        value=''.join(json.dumps(row,separators=(',',':'))+'\n' for row in rows).encode()
        if a.check:assert path.read_bytes()==value,('generator drift',str(path))
        else:path.write_bytes(value)
        print(path.name,len(rows))
if __name__=='__main__':main()
