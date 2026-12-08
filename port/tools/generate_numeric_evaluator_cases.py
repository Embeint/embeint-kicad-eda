#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed evaluator programs, exact binary inputs and canonical raw parser streams."""
import argparse
import json
from pathlib import Path
import random
import struct
ROOT=Path(__file__).resolve().parents[2]
SOURCE='common.libeval.application.ui.p001'
HEADER='include.libeval.application.thin.replacement.p001'
PARSER='build.common.libeval.generated.thin.replacement.p001'
CONSTANTS='build.common.libeval.generated.pure.p001'
def text(s):return [ord(c) for c in s]
def bits(n):return struct.unpack('<Q',struct.pack('<d',n))[0]
def op(operation,**v):return dict(op=operation,**v)
def outputs():
    out={u:[] for u in [SOURCE,HEADER,PARSER,CONSTANTS]};controls=[];rng=random.Random(0x1992026)
    def add(u,case,input):out[u].append(dict(unit=u,case=case,input=input))
    def program(case,steps,units=1,u=SOURCE):add(u,case,dict(kind='program',units=units,steps=steps))
    add(CONSTANTS,'all-terminal-identities',dict(kind='constants'))
    expressions=['',' ','3+4','1-2-3','1/2/4','2*3+4','2+3*4','-1','--1','+-1','+1','1.25','1,25','.5',',5','1.','.',',',
        '1.2.3','1e3','1e-3','x=1; y=2; x+y','x=1','x=1;','x=y=3','x=x+1','missing+1','1+','(1+2)','1+(2*3)',
        '2 3','2;3','2;;3',';','1;','2; ','1/0;','0/0;','1/(2-2);','x=1; x/0;','(2+3)mm','2mm*3mm','2 mm',
        '1um','1cm','1mm','1in','1mil','1thou','1"','90\u00b0','2ps','2fs','2ps/in','2ps/cm','2ps/mm',
        '1mmx','1 mm_foo','a123456789012345678901234567890123456=2; a1234567890123456789012345678901',
        '2K2','4R7','4u7','4m7','1M','1p0',' 1\t+2','1\n+2','1\0+999','\0not parsed']
    for units in [0,1,2,3,4,5,6,7,8,9,10,11,12,-2147483648,2147483647]:
        for i,s in enumerate(expressions):program(f'expression-{units}-{i:03}',[op('process',text=text(s)),op('process',text=text('2+3'))],units)
    for i in range(600):
        a,b,c=[rng.randrange(-10000,10001) for _ in range(3)]
        expression=f'x={a}; y={b}; (x+y)*{c}/7'
        program(f'variables-fixed-seed-{i:04}',[op('set',name=text('x'),bits=bits(17.0)),op('process',text=text(expression)),op('get',name=text('x')),op('get',name=text('y')),op('remove',name=text('x')),op('get',name=text('x')),op('clear_vars'),op('process',text=text('2+3'))],rng.randrange(-2,15))
    values=[0,1,0x8000000000000000,0x0010000000000000,0x000fffffffffffff,0x3ff0000000000000,0xbff0000000000000,0x7fefffffffffffff,0xffefffffffffffff,0x7ff0000000000000,0xfff0000000000000,0x7ff8000000000001,0x7ff8000000000002,0xfff8000000000003,0x7ff0000000000001,0xfff0000000000011]
    for i,a in enumerate(values):
        for j,b in enumerate(values):
            for operator in ['+','-','*','/']:
                if operator=='/' and b in (0,0x8000000000000000):continue
                program(f'binary-{i:02}-{j:02}-{operator}',[op('set',name=text('x'),bits=a),op('set',name=text('y'),bits=b),op('process',text=text('z=x'+operator+'y;')),op('get',name=text('z'))])
        program(f'unary-{i:02}',[op('set',name=text('x'),bits=a),op('process',text=text('z=-x;')),op('get',name=text('z')),op('process',text=text('z=+x;')),op('get',name=text('z'))])
    for i,v in enumerate(values+[rng.getrandbits(64) for _ in range(2000)]):add(SOURCE,f'formatter-{i:04}',dict(kind='format',bits=v))
    for i in range(256):add(SOURCE,f'byte-helper-{i:03}',dict(kind='helpers',byte=i,wide=rng.choice([i,0xb5,0x3bc,0xffffffff]),scaler=values[i%len(values)],separator=rng.choice([0,44,46,47,255]),allow=bool(i%2)))
    for n in [1,2,30,31,32,33,97,98,99,100,101,110,200,300]:
        program(f'parser-depth-{n}',[op('process',text=text('('*n+'1'+')'*n)),op('process',text=text('2+3'))])
    for i in range(100):
        program(f'header-state-{i:03}',[op('result',bits=values[i%len(values)]),op('set',name=[120,0,i],bits=values[(i+1)%len(values)]),op('get',name=[120,0,i]),op('process',text=text('x=2; x+1')),op('clear'),op('get',name=text('x')),op('remove',name=text('x')),op('clear_vars'),op('locale'),op('units',units=rng.randrange(-2,16)),op('process',text=[]),op('ok'),op('error'),op('destroy')],rng.randrange(-2,16),HEADER)
    lexical=['1.25mm +2in','2K2 4R7 9u8','1mmx 1mm_foo','90\u00b0 + 1mm',' x0123456789012345678901234567890123456789=2;', '   ', '1\0+9']
    for units in [0,1,2,3,5,8,9,10,11,12]:
        for i,s in enumerate(lexical):program(f'tokenizer-{units}-{i:02}',[op('begin',text=text(s))]+[op('token') for _ in range(25)]+[op('clear'),op('token')],units)
    for i in range(250):
        steps=[op('process',text=[])]
        for _ in range(rng.randrange(1,40)):
            major=rng.randrange(13)
            steps.append(op('feed',major=major,bits=rng.choice(values),valid=bool(rng.randrange(2)),text=list(rng.choice([b'x',b'y',b'',b'abc']))))
        steps += [op('feed',major=9,bits=0,valid=False,text=[]),op('feed',major=0,bits=0,valid=False,text=[]),op('get',name=text('x')),op('finalize'),op('fallback',token=rng.randrange(-100,100)),op('destroy')]
        add(PARSER,f'raw-parser-{i:04}',dict(kind='parser',units=1,steps=steps))
    def raw_value(n):return op('feed',major=10,bits=bits(n),valid=True,text=[])
    for n in [0,1,2,31,97,98,99,100,101,150]:
        steps=[op('process',text=[])] + [op('feed',major=11,bits=0,valid=False,text=[])]*n+[raw_value(1.0)]+[op('feed',major=12,bits=0,valid=False,text=[])]*n+[op('feed',major=9,bits=0,valid=False,text=[]),op('feed',major=0,bits=0,valid=False,text=[]),op('finalize')]
        add(PARSER,f'raw-depth-{n}',dict(kind='parser',units=1,steps=steps))
    for i,s in enumerate(['1/0','(1/0);','x=1/0;','1/0+1;','0*(1/0);','1\u00b5m','abc\u00e9','1mm\u00e9','\u03bc','\u00e9']):
        controls.append(dict(unit=SOURCE,case=f'reached-undefined-{i:02}',input=dict(kind='program',units=1,steps=[op('process',text=text(s))])))
    controls.append(dict(unit=HEADER,case='null-buffer-after-clear',input=dict(kind='program',units=1,steps=[op('process',text=[]),op('clear'),op('result',bits=bits(2.0))])))
    for i,s in enumerate(['1/(x=0)','0/(x=0);','1/(x=0)0','1/(x=0); y=2','1/(x=0); x=2']):
        program(f'unread-indeterminate-{i}',[op('process',text=text(s)),op('get',name=text('x')),op('get',name=text('y'))])
    for i,s in enumerate(['+(1/(x=0))','1/(x=0)+2','x=(1/(y=0))']):
        controls.append(dict(unit=SOURCE,case=f'late-indeterminate-{i}',input=dict(kind='program',units=1,steps=[op('process',text=text(s))])))
    for success in [False,True]:
        for finalize in [False,True]:add(PARSER,f'allocation-{success}-{finalize}',dict(kind='allocation',success=success,finalize=finalize))
    def feed(major,n=0.0,target=False):return op('feed',major=major,bits=bits(n),valid=True,text=list(b'x') if major==1 else [],target=target)
    for major in [1,4,5,10,11]:
        add(PARSER,f'null-target-prefix-{major}',dict(kind='parser',units=1,steps=[op('process',text=[]),feed(major),op('init'),op('finalize'),op('destroy')]))
    add(PARSER,'null-target-pure-reductions',dict(kind='parser',units=1,steps=[op('process',text=[]),feed(10,1),feed(4),feed(10,2),feed(4),op('finalize')]))
    for name,steps in [('syntax',[feed(12)]),('variable',[feed(1),feed(9)]),('result',[feed(10,1),feed(9),feed(0)]),('accept',[feed(9),feed(0)])]:
        controls.append(dict(unit=PARSER,case='null-target-'+name,input=dict(kind='parser',units=1,steps=[op('process',text=[])]+steps)))
    for i,s in enumerate(['@\u00e9','1+@\u00e9','('*99,'('*100,'('*200,'+'*100]):
        program(f'reference-recovery-edge-{i}',[op('process',text=text(s)),op('process',text=text('2+3'))])
    # These generated programs reach a genuinely indeterminate Lemon semantic
    # double. Preserve their identities and full programs as refusal controls;
    # the public parity gate requires actual reference results.
    undefined={('common.libeval.application.ui.p001','expression-2-055')}
    undefined.update((PARSER,f'raw-parser-{i:04}') for i in [32,48,49,65,99,148,201,222])
    for unit,rows in out.items():
        moved=[r for r in rows if (unit,r['case']) in undefined]
        out[unit]=[r for r in rows if (unit,r['case']) not in undefined]
        controls.extend(moved)
    return {**{ROOT/f'port/cases/{u}.jsonl':r for u,r in out.items()},ROOT/'port/controls/numeric-evaluator.jsonl':controls}
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    for path,rows in outputs().items():
        data=''.join(json.dumps(r,separators=(',',':'),allow_nan=False)+'\n' for r in rows).encode()
        if a.check:
            if not path.exists() or path.read_bytes()!=data:raise SystemExit('fixture drift: '+str(path))
        else:path.parent.mkdir(exist_ok=True);path.write_bytes(data)
        print(path.name,len(rows))
if __name__=='__main__':main()
