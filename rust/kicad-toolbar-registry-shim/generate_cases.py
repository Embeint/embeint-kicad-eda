#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public registry programs, without stored reference results."""
import argparse,json,random
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2];UNIT='common.tool.ui.application.pure.p001'
CASES=ROOT/'port/cases'/f'{UNIT}.jsonl';CONTROLS=ROOT/'port/oracle/fixtures/toolbar-registry-controls.jsonl'
def f(tag=17,counter=1,copy_throws=False,call_throws=False):return dict(tag=tag,counter=counter,copy_throws=copy_throws,call_throws=call_throws)
def register(key,group=False,value=None):return dict(op='register',group=group,key=key,factory=value)
def get(key,slot=0,group=False):return dict(op='get',group=group,key=key,slot=slot)
def call(slot=0):return dict(op='call',slot=slot)
def build():
    rows=[]
    def add(name,ops):rows.append(dict(unit=UNIT,case=name,input=dict(ops=ops)))
    add('empty',[])
    keys=[[],[0],[0,0],[97,0,98],[255,128,0],list(range(128)),list(range(255,127,-1))]+[[n] for n in range(256)]
    for group in (False,True):
        for n,key in enumerate(keys):
            add(f'key-{group}-{n}',[get(key,0,group),call(),register(key,group,f(1)),get(key,0,group),call(),dict(op='clone',**{'from':0,'to':1}),call(1),register(key,group,f(2,0xffffffff)),get(key,2,group),call(2),call(),register(key,group,None),get(key,3,group),call(3),get(key,4,not group)])
        for copy in (False,True):
            for throws in (False,True):
                add(f'exception-{group}-{copy}-{throws}',[register([],group,f(5,0xffffffff,copy,throws)),get([],0,group),call(),get([],1,group),call(1),dict(op='clone',**{'from':0,'to':1}),get([],0,group),register([],group,f(9)),get([],1,group),call(1),dict(op='clear',slot=1),call(1)])
    rng=random.Random(0x20261207189)
    for n in range(600):
        bank=[[],[0],[255],[97,0,98]]+[[rng.randrange(256) for _ in range(rng.randrange(1,129))] for _ in range(12)]
        ops=[]
        for i in range(96):
            kind=rng.randrange(8);key=rng.choice(bank);group=bool(rng.randrange(2));slot=rng.randrange(32)
            if kind<3:ops.append(register(key,group,None if rng.randrange(5)==0 else f(rng.getrandbits(32),rng.choice([0,1,0xffffffff,rng.getrandbits(32)]),rng.randrange(7)==0,rng.randrange(5)==0)))
            elif kind<5:ops.append(get(key,slot,group))
            elif kind==5:ops.append(call(slot))
            elif kind==6:ops.append(dict(op='clone',**{'from':slot,'to':rng.randrange(32)}))
            else:ops.append(dict(op='clear',slot=slot))
        add(f'random-{n}',ops)
    add('max-program',[register([n%256],bool(n%2),f(n)) for n in range(256)])
    controls=[]
    bad=[({},'unexpected fields'),({'ops':None},'expected at most 256 operations'),({'ops':[{}]*257},'expected at most 256 operations'),({'ops':[None]},'expected operation'),({'ops':[{'op':'other'}]},'unknown operation')]
    samples=[register([0],False,f()),get([0]),call(),dict(op='clone',**{'from':0,'to':1}),dict(op='clear',slot=0)]
    for sample in samples:
        for key in sample:
            op=sample.copy();del op[key];bad.append((dict(ops=[op]),'expected operation' if key=='op' else 'unexpected fields'))
        bad.append((dict(ops=[dict(sample,extra=0)]),'unexpected fields'))
    for val in [None,False,0,'x',{},[0]*129]:bad.append((dict(ops=[register(val)]),'expected at most 128 key bytes'))
    for val in [-1,256,1.0,-0.0,None,True,'1',{},[],18446744073709551615]:bad.append((dict(ops=[get([val])]),'key byte outside uint8'))
    for val in [-1,32,0.0,-0.0,None,True,'0',{},[],18446744073709551615]:bad.append((dict(ops=[call(val)]),'slot outside 0..31'))
    for val in [0,1,None,'false',{},[]]:bad.append((dict(ops=[get([],group=val)]),'expected boolean'))
    for field in f():
        for val in ([-1,4294967296,1.0,-0.0,None,True,'0',{},[]] if field in ['tag','counter'] else [0,1,None,'false',{},[]]):
            value=f();value[field]=val;bad.append((dict(ops=[register([],value=value)]),'integer outside uint32' if field in ['tag','counter'] else 'expected boolean'))
    for val in [False,0,'factory',{},[],dict(f(),extra=0)]:bad.append((dict(ops=[register([],value=val)]),'unexpected fields'))
    for n,(inp,msg) in enumerate(bad):controls.append(dict(request=dict(unit=UNIT,case=f'control-{n}',input=inp),error=dict(kind='invalid_input',message=msg)))
    return rows,controls
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    for path,rows in zip((CASES,CONTROLS),build()):
        data=''.join(json.dumps(r,separators=(',',':'))+'\n' for r in rows).encode()
        if a.check:assert path.read_bytes()==data,('generator drift',str(path))
        else:path.write_bytes(data)
        print(path.name,len(rows))
if __name__=='__main__':main()
