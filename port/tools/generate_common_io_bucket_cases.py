#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public, fixed-seed common utilities and JSON I/O boundary corpus."""
import argparse
import itertools
import json
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
COMMON = 'common.application.thin.replacement.p001'
EASY = 'common.io.easyeda.application.thin.replacement.p001'
HEADER = 'common.io.easyeda.application.pure.p001'
PADS = 'common.io.pads.application.thin.replacement.p001'
CSV = 'common.io.application.thin.replacement.p001'
GIT = 'include.git.application.pure.p001'
UNITS = (COMMON, EASY, HEADER, PADS, CSV, GIT)

def wide(s):
    return list(map(ord, s))

def wire(v):
    if v is None: return ['null']
    if isinstance(v, bool): return ['bool', v]
    if isinstance(v, int): return ['i64', v]
    if isinstance(v, float): return ['f64', struct.pack('>d', v).hex()]
    if isinstance(v, str): return ['str', list(v.encode())]
    if isinstance(v, list): return ['array', list(map(wire, v))]
    return ['object', [[list(k.encode()), wire(value)] for k,value in v.items()]]

def cases(with_refusals=False):
    out = {u: [] for u in UNITS}
    refusals = {}
    def add(unit, name, data, refusal=None):
        out[unit].append({'unit': unit, 'case': name, 'input': data})
        if refusal is not None:
            refusals[(unit,name)]={'unit':unit,'case':name,'error':{'kind':'invalid_input','message':refusal}}
    def common(name, data, refusal=None): add(COMMON, name, data, refusal)

    for kind in range(4):
        for name in ['', '0', '00', '01', '9', '10', 'F', 'f', 'A', 'a', 'Z',
                     'z', 'AA', 'aa', 'aA', 'Aa', 'IOSQXZ', 'iosqxz', ' ', '\0',
                     '2147483647', '2147483648', '999999999999x', 'A'*24, '\u00e9']:
            common(f'axis-name-{kind}-{len(out[COMMON])}', {'op':'axis','steps':[
                {'do':'type','value':kind}, {'do':'alphabet'}, {'do':'name','value':wide(name)},
                {'do':'offset'}, {'do':'name','value':[]}, {'do':'set_offset','value':-7},
                {'do':'type','value':(kind+1)%4}, {'do':'alphabet'}]},
                'undefined axis arithmetic' if name in ({0:{'2147483648','999999999999x'},1:{'2147483647','2147483648','999999999999x','A'*24},2:{'A'*24},3:{'A'*24}}[kind]) else None)
        for offset, step, n in itertools.product([-(2**31), -1, 0, 1, 2**31-1],[-2,0,1,2],[-2,0,1,2]):
            common(f'axis-item-{kind}-{offset}-{step}-{n}', {'op':'axis','steps':[
                {'do':'type','value':kind},{'do':'set_offset','value':offset},
                {'do':'step','value':step},{'do':'item','value':n}]},
                'undefined axis arithmetic' if not (-2**31 <= step*n <= 2**31-1 and -2**31 <= offset+step*n <= 2**31-1) else None)
    for kind in [-2**31,-1,4,2**31-1]:
        common(f'axis-enum-{kind}',{'op':'axis','steps':[{'do':'type','value':kind}]},'undefined axis enum')
    for kind in range(-2,16): common(f'pin-{kind}',{'op':'pin','type':kind},'undefined pin name index' if kind<0 or kind>=12 else None)
    rng=random.Random(0xc1012026)
    pool=[[],[0],[65],[97],[32],[-1],[0x7fffffff],[0xd800],[65,0,66],wide('\u00e9'),wide('GND')]
    for i in range(180):
        steps=[]
        for j in range(12):
            if j%4==3: steps.append({'do':'find','name':rng.choice(pool)})
            elif j==6: steps.append({'do':'clear'})
            else: steps.append({'do':'add','names':[rng.choice(pool) for _ in range(rng.randrange(8))], 'via_group':bool(j%2)})
        common(f'jumpers-{i}',{'op':'jumpers','steps':steps})
    for observations in itertools.product(range(4),repeat=5):
        for flags in range(8):
            common('classify-'+''.join(map(str,observations))+f'-{flags}',{
                'op':'classify','bundled_present':bool(flags&1),'foreign_owner':bool(flags&2),
                'same_module':bool(flags&4),'observations':list(observations),
                'bundled_version':wide('3.2'),'registered_version':wide('3.2' if flags%3 else 'old'),
                'requirement_id':[65,0,66]})
    for i in range(128):
        common(f'classify-unnamed-{i}',{'op':'classify','bundled_present':True,'foreign_owner':False,'same_module':True,
            'observations':[rng.choice([-2**31,-1,0,1,2,3,4,2**31-1]) for _ in range(5)],
            'bundled_version':rng.choice(pool),'registered_version':rng.choice(pool),'requirement_id':rng.choice(pool)})
    strings=['',' ','\t\nPREVIEW\r','preview','Preview',' other ','\u00c9','\u00e9','\u2003PREVIEW','PREVIEW\0X','preview\0x']
    for i,(enablement,guidance,repair) in enumerate(itertools.product([-1,0,1,2,3],[-1,0,1,2,3,4],[False,True])):
        for text in strings:
            common(f'policy-{i}-{len(out[COMMON])}',{'op':'policy','enablement':enablement,'guidance':guidance,'repair':repair,'requirement_id':wide(text),'declined':[wide('  OTHER ')], 'decline':[wide(''),wide(' \t'),wide(text),wide(text.lower()),wide('PREVIEW')]})
    for a,b in itertools.product(pool,repeat=2): add(PADS,f'presence-{len(out[PADS])}',{'pcb':a,'schematic':b})
    stamps=[-(2**63),-2**31,-1,0,1,2**31-1,2**63-1]
    for modified,size in itertools.product(stamps,repeat=2):
        for other in [[modified,size],[size,modified],[0,0]]:
            add(GIT,f'stamp-{len(out[GIT])}',{'a':[modified,size],'b':other})
    for doc,power in itertools.product([-2**31,-1,0,1,2,3,4,5,6,14,2**31-1],[-2**31,-1,0,1,2,3,4,5,6,7,8,9,10,11,2**31-1]):
        add(HEADER,f'values-{doc}-{power}',{'doc_type':doc,'power_flag':power})
    values=[None,False,True,0,-1,14,2**31,-2**31-1,1.5,-0.0,[],{},'','12junk','  -42x','9999999999999999999','\u00e9']
    numeric_strings=['0','-0','+1',' 12x','1e2','1e+','1.25garbage','0x1p2','inf','-nan','nan(7)','1e-310','1e-500','1e500','1,2','\0','12\0junk','1\u00e92']
    underflow_strings = ['-1e-500','-0e-500','-0.000e500','0.000e-500','-1e-500junk',
        '2.2250738585072012e-308','-2.2250738585072012e-308',
        '2.2250738585072014e-308','-2.2250738585072014e-308',
        '2.2250738585072013e-308','-2.2250738585072013e-308',
        '2.2250738585072011e-308','-2.2250738585072011e-308']
    for target in ['doc_type','head','document','c_para','pcb','sym','schematics','unwrap']:
        for value in values:
            add(EASY,f'{target}-primitive-{len(out[EASY])}',{'target':target,'values':[wire(value),wire({})]})
    targets={'head':['docType','editorVersion','title','description','c_para','x','y'],
             'document':['docType','head','canvas','title','shape','dataStr'],
             'c_para':['package','pre','Contributor','link','Model_3D'],
             'pcb':['c_para','layers','DRCRULE'], 'sym':['c_para'],'schematics':['schematics']}
    good={'docType':3,'editorVersion':'v','title':'title','description':'description','c_para':{'x':'a'},'x':1.25,'y':'-2.5',
          'head':{'docType':2,'title':'sheet'},'canvas':'canvas','shape':['a','b'],'dataStr':'{"head":{"title":"inner"}}',
          'package':'P','pre':'U','Contributor':'C','link':'L','Model_3D':'M','layers':['L1','L2'],'DRCRULE':{'rule':{'n':1}},'schematics':[{'head':{'title':'first'}}]}
    for target,keys in targets.items():
        baseline={k:good[k] for k in keys}
        for key,value in itertools.product(keys,values):
            changed=dict(baseline);changed[key]=value
            add(EASY,f'{target}-{key}-{len(out[EASY])}',{'target':target,'values':[wire(baseline),wire(changed),wire({})]})
        for i in range(96):
            changed={k:rng.choice(values+[good[k]]) for k in keys if rng.randrange(4)}
            add(EASY,f'{target}-mixed-{i}',{'target':target,'values':[wire(baseline),wire(changed),wire(baseline)]})
    for s in numeric_strings:
        add(EASY,f'numeric-doc-{len(out[EASY])}',{'target':'doc_type','values':[wire(s)]})
        add(EASY,f'numeric-head-{len(out[EASY])}',{'target':'head','values':[wire({'x':s,'y':s})]})
    for raw in ['{}','{"head":{}}','{"head":1,"x":1}','[1]','null','false','broken',
                '\ufeff{"head":{}}','{"head":{}}\0trailing','{"x":1,"x":2}','{"x":1e999}']:
        add(EASY,f'inner-json-{len(out[EASY])}',{'target':'document','values':[wire({'dataStr':raw}),wire({})]})
    for depth in (0,1,30,31,32,33,127,128,129,256,480):
        raw='{"v":'+'['*depth+'0'+']'*depth+'}'
        add(EASY,f'inner-depth-{depth}',{'target':'document','values':[wire({'dataStr':raw})]},'inner JSON nesting exceeds adapter limit' if depth>=32 else None)
    for data in [None,[],{}, {'head':{}},{'head':None},{'dataStr':{'head':{},'title':'x'}},{'head':None,'dataStr':{'head':1}}, {'dataStr':{'dataStr':{'head':{}}}}, {'dataStr':{'head':False}}]:
        add(EASY,f'unwrap-{len(out[EASY])}',{'target':'unwrap','values':[wire(data)]})
    for raw in [[],[0],[65,0,66],[0xff],[0xc3,0xa9],[0xed,0xa0,0x80],[0xe0,0x80,0x80],[0xf4,0xbf,0xbf,0xbf]]:
        for target,field in [('head','title'),('document','title'),('c_para','package')]:
            value=['object',[[list(field.encode()),['str',raw]]]]
            add(EASY,f'raw-string-{target}-{len(out[EASY])}',{'target':target,'values':[value]})
        # Key construction uses the locale constructor, distinct from value UTF-8.
        mapping=['object',[[raw,wire('first')],[list(b'plain'),wire('second')]]]
        for target in ['head','sym','pcb']:
            entries=[[list(b'c_para'),mapping]]
            if target=='pcb': entries.append([list(b'layers'),wire([])])
            add(EASY,f'raw-map-{target}-{len(out[EASY])}',{'target':target,'values':[['object',entries]]})
    for number in [float('nan'),float('inf'),float('-inf'),2147483648.0,-2147483649.0,-2147483648.5,2147483647.5]:
        for target in ['doc_type','head','document']:
            value=number if target=='doc_type' else {'docType':number}
            add(EASY,f'enum-float-{target}-{len(out[EASY])}',{'target':target,'values':[wire(value)]},
                'undefined document type conversion' if not (-2147483649.0 < number < 2147483648.0) else None)
    # Append corrections after the original corpus, preserving every legacy ID.
    for i,value in enumerate(underflow_strings):
        add(EASY,f'underflow-doc-{i}',{'target':'doc_type','values':[wire(value)]})
        add(EASY,f'underflow-head-{i}',{'target':'head','values':[wire({'x':value,'y':value})]})
    # Retain the original canonical writer programs verbatim under the header ID.
    source=ROOT/'port/cases/common.io.application.ui.p001.jsonl'
    for line in source.read_text().splitlines():
        case=json.loads(line)
        if case['input'].get('op')=='write':
            add(CSV,'header-'+case['case'],case['input'])
    assert out[CSV], 'Canonical writer corpus is required'
    return (out,refusals) if with_refusals else out

def main():
    ap=argparse.ArgumentParser();ap.add_argument('--check',action='store_true');args=ap.parse_args()
    all_cases,refusals=cases(with_refusals=True)
    def write(path,data):
        if args.check:
            if not path.exists() or path.read_bytes()!=data: raise SystemExit(f'Case/control drift: {path}')
        else:
            path.parent.mkdir(parents=True,exist_ok=True)
            path.write_bytes(data)
    for unit,requests in all_cases.items():
        public=[r for r in requests if (unit,r['case']) not in refusals]
        controls=[{'request':r,'expected':refusals[(unit,r['case'])]} for r in requests if (unit,r['case']) in refusals]
        encode=lambda rows: ''.join(json.dumps(r,ensure_ascii=True,separators=(',',':'))+'\n' for r in rows).encode()
        write(ROOT/'port/cases'/f'{unit}.jsonl',encode(public))
        if controls: write(ROOT/'port/controls'/f'{unit}.jsonl',encode(controls))
        print(unit,len(public),'public',len(controls),'refusal controls')
if __name__=='__main__': main()
