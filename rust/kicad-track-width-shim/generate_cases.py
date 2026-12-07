#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public IEEE inputs; expected values always come from real C++."""
import argparse,itertools,json,math,random,struct
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='common.application.pure.p035'
CASES=ROOT/'port/cases'/f'{UNIT}.jsonl'
CONTROLS=ROOT/'port/oracle/fixtures/track-width-controls.jsonl'
def bits(x):return struct.pack('>d',x).hex()
def build():
    cases=[]
    def add(name,op,x,t,d,internal):
        cases.append(dict(unit=UNIT,case=name,input=dict(op=op,x=x,thickness=t,delta=d,internal=internal)))
    # All mixed payload placements, generated invalid-operation NaNs, signed
    # zeros, infinities, subnormals, extremes and negative physical quantities.
    special=['0000000000000000','8000000000000000','0000000000000001',bits(1.0),bits(-1.0),bits(1.378),bits(10.0),'7fefffffffffffff','7ff0000000000000','fff0000000000000','7ff8000000000123','fff8000000000456','7ff0000000000789','fff0000000000abc']
    for op,internal in itertools.product(('current','width'),(False,True)):
        for n,(x,t,d) in enumerate(itertools.product(special,repeat=3)):
            add(f'{op}-{internal}-ieee-{n}',op,x,t,d,internal)
        thresholds=[(0.689+1.378)/2,(1.378+2.756)/2,(2.756+4.134)/2]
        for n,(t,x,d) in enumerate(itertools.product([q for m in thresholds for q in [math.nextafter(m,-math.inf),m,math.nextafter(m,math.inf)]],[0.1,1.0,5.0,100.0],[0.1,1.0,10.0,100.0])):
            add(f'{op}-{internal}-threshold-{n}',op,bits(x),bits(t),bits(d),internal)
    rng=random.Random(0x20261207188)
    for n in range(1600):
        values=[f'{rng.getrandbits(64):016x}' for _ in range(3)]
        add(f'random-bits-{n}',('current','width')[n%2],*values,bool(n%3))
    # pow's last bit depends on the host libm. Keep the original public sample
    # bits so generation checks never rewrite those inputs on another host.
    physical=json.loads(Path(__file__).with_name('physical-inputs.json').read_text())
    if physical['schema']!=1 or physical['seed']!='0x20261207188' or len(physical['inputs'])!=400:
        raise ValueError('invalid physical input fixture')
    for n,values in enumerate(physical['inputs']):
        if len(values)!=3 or any(not isinstance(v,str) or len(v)!=16 or any(c not in '0123456789abcdef' for c in v) for v in values):
            raise ValueError('invalid physical input bits')
        add(f'physical-{n}',('current','width')[n%2],*values,bool(n%3))
    cases.append(dict(unit=UNIT,case='event-declarations',input=dict(op='events')))
    controls=[]
    base=dict(op='current',x=bits(10.0),thickness=bits(1.378),delta=bits(10.0),internal=False)
    bad=[({},'expected operation'),({'op':0},'expected operation'),({'op':'other'},'unknown operation'),({'op':'events','extra':0},'unexpected fields')]
    for field in base:
        inp=base.copy();del inp[field];bad.append((inp,'expected operation' if field=='op' else 'unexpected fields'))
    bad.append((dict(base,extra=0),'unexpected fields'))
    for field in ['x','thickness','delta']:
        for v in [None,True,1,1.0,-0.0,[],{},'', '0'*15,'0'*17,'0x'+'0'*14,'g'*16,'\u00e9'*16]:bad.append((dict(base,**{field:v}),'expected 16 hex float bits'))
    for v in [None,0,1,-0.0,'true',[],{}]:bad.append((dict(base,internal=v),'expected boolean'))
    for n,(inp,msg) in enumerate(bad):controls.append(dict(request=dict(unit=UNIT,case=f'control-{n}',input=inp),error=dict(kind='invalid_input',message=msg)))
    return cases,controls
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');args=p.parse_args()
    for path,rows in zip((CASES,CONTROLS),build()):
        data=''.join(json.dumps(row,separators=(',',':'))+'\n' for row in rows).encode()
        if args.check:assert path.read_bytes()==data,('generator drift',str(path))
        else:path.write_bytes(data)
        print(path.name,len(rows))
if __name__=='__main__':main()
