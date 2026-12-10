#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public fixed-seed GerbView scalar contracts and actual C++ enum domains."""
import argparse,json,random
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='gerbview.application.pure.p001'

def corpora():
    rows=[];refused=[];r=random.Random(2102026)
    def add(name,value):rows.append(dict(unit=UNIT,case=name,input=value))
    specials=['0000000000000000','8000000000000000','0000000000000001','000fffffffffffff','0010000000000000','3ff0000000000000','bff0000000000000','7fefffffffffffff','ffefffffffffffff','7ff0000000000000','fff0000000000000','7ff8123456789abc','fff854321abcdef0','7ff123456789abcd','fff123456789abcd']
    indices=[-2147483648,-1,0,1,2,2147483647]
    for k in range(16):
        add(f'eval-type-{k}',dict(action='eval_type',type=k))
        for i,x in enumerate(specials):
            add(f'item-double-{k}-{i}',dict(action='item',constructor='double',type=k,value=x,set=specials))
        for i,x in enumerate(indices):
            add(f'item-index-{k}-{i}',dict(action='item',constructor='int',type=k,value=x,set=specials))
    for sign in [0,0x8000000000000000]:
        for exponent in range(2048):
            for fraction in [0,1,0xfffffffffffff]:
                value=f'{sign|(exponent<<52)|fraction:016x}'
                add('eval-word-'+value,dict(action='eval_value',value=value))
    add('parameter-indices',dict(action='param',indices=indices))
    add('empty-parameter',dict(action='param',indices=[]))
    for metric in [False,True]:
        for ident in [None]+list(range(-32,32)):
            add(f'primitive-{int(metric)}-{ident}',dict(action='primitive',metric=metric,id=ident,indices=indices,level=-2147483648 if metric else 2147483647))
    for i in range(500):
        add(f'drill-defaults-{i:03}',dict(action='defaults',dirty=[bool(i%2),bool(i%3)]+[r.randint(-2147483648,2147483647) for _ in range(4)]))
    add('diff-result-constructor',dict(action='diff'))
    for i,k in enumerate([-2147483648,-1,16,2147483647]):
        refused.append(dict(unit=UNIT,case=f'undefined-param-enum-{i}',input=dict(action='eval_type',type=k)))
        refused.append(dict(unit=UNIT,case=f'undefined-item-enum-{i}',input=dict(action='item',constructor='int',type=k,value=0,set=[])))
    for i,k in enumerate([-2147483648,-33,32,2147483647]):
        refused.append(dict(unit=UNIT,case=f'undefined-primitive-enum-{i}',input=dict(action='primitive',metric=False,id=k,indices=[],level=0)))
    return rows,refused

def main():
    p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');a=p.parse_args()
    rows,refused=corpora()
    for path,values in [(ROOT/f'port/cases/{UNIT}.jsonl',rows),(ROOT/'port/fixtures/gerber_values/refused.jsonl',refused)]:
        data=''.join(json.dumps(v,separators=(',',':'))+'\n' for v in values).encode()
        if a.check:
            if path.read_bytes()!=data:raise SystemExit(f'corpus drift: {path}')
        else:path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
    print(f'{len(rows)} public successful programs; {len(refused)} exact undefined-enum controls')
if __name__=='__main__':main()
