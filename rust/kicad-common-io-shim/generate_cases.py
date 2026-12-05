#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Deterministic public data for all seven common/io bodies; no reference outputs."""
import argparse
import itertools
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'common.io.application.ui.p001'
CASES = ROOT / 'port/cases' / (UNIT + '.jsonl')
CONTROLS = ROOT / 'port/oracle/fixtures/common-io-p001-controls.jsonl'
def w(s):
    return [ord(c) for c in s]
def request(name, value):
    return {'unit': UNIT, 'case': name, 'input': value}
def build():
    cases = []
    controls = []
    def case(name, **value):
        cases.append(request(name, value))
    def decode(name, text, locale='C'):
        case(name, op='decode', text=w(text) if isinstance(text,str) else text,
             initial=[[w('old'), [0, -1]]], locale=locale)
    inputs = ['', '\n', '\r', '\r\n', ' ', ' \n', '#comment', ' #comment\nA,B',
              '"#quoted",ignored\nx,y', 'a,b\nc\nd,e,f', ',\n,', 'a,b\n',
              'a\tb,c', 'a,b\nc\td', 'a,"b\tc",d', '"a\nb",c', '"a\rb",c',
              '"a\r\nb",c', '"a""b", c', 'x"a,b', '  "a,b"  ,c',
              '  "a""b,c",d', '"unterminated\nabc', "'a,b',c", 'a\rb,c',
              'a\0b,c\nq,\0', '\ufeffa,b', 'é,ß', '😀,x', '\x0b a\x0c, b',
              '"a"x",b\nc,d', '"",\n"",""', '\n#x\n\nA,B\n \n']
    for i,s in enumerate(inputs):
        for locale in ['C','C.UTF-8']:
            decode(f'decode-{i}-{locale}',s,locale)
    for i,units in enumerate([[0], [0,44,65], [65,44,0xD800], [0x110000,44,65],
                              [-2147483648,44,65], [-1], [2147483647,44,65],
                              [0xFEFF,65,44,0,66], [0xFFFF,44,65], [0xFEFF]]):
        for locale in ['C','C.UTF-8']:
            decode(f'decode-wide-{i}-{locale}',units,locale)
    rng = random.Random(6550787)
    alphabet = 'ab# ,\t\n\r"\0\v\f'
    for i in range(350):
        decode(f'decode-fuzz-{i}', ''.join(rng.choice(alphabet) for _ in range(rng.randrange(0,160))))
    # Parser's 64KiB input chunk boundary, with quote, CR/LF and UTF8 boundaries.
    for suffix in ['"\n",b', ',b\n', '\r\n', '""', '\tX']:
        decode('decode-chunk-'+str(len(cases)), '"' + 'a'*65530 + suffix)
    line = {'op':'line','cols':[w('a"b'),w('x,y'),[0,65],w('😀')]}
    base_steps = [line, {'op':'delimiter','value':w('||')},
                  {'op':'escape','value':w('\\')},line,{'op':'line','cols':[]},
                  {'op':'escape','value':[34,34]},line,{'op':'reset'},
                  {'op':'lines','rows':[[w('"')],[],[w('tail')]]}]
    for cap in [0,1,2,5,13,32,100,1000,2**64-1]:
        case('write-cap-'+str(cap),op='write',capacity=cap,steps=base_steps)
    for i,units in enumerate([[],[34],[-1],[-2147483648],[0],[0xD800],[0x110000],
                              [65,0x110000,66],[0,65,0],list(range(0,128))]):
        case(f'write-wide-{i}',op='write',capacity=10000,steps=[{'op':'line','cols':[units]},line])
    for i in range(120):
        rows = [[w(''.join(rng.choice(alphabet) for _ in range(rng.randrange(0,20))))
                 for _ in range(rng.randrange(0,9))] for _ in range(rng.randrange(0,6))]
        case(f'write-random-{i}',op='write',capacity=rng.choice([0,1,20,80,10000]),
             steps=[{'op':'delimiter','value':w(rng.choice(['',',','\t','\0','||','"']))},
                    {'op':'escape','value':w(rng.choice(['','\\','"','a"b','\0']))},
                    {'op':'lines','rows':rows},{'op':'reset'},line])
    prefix_data = [b'',b'a',b'a\n',b' a\n',b'\n a\n',b'\n\n\t a\n',
                   b' \n\na',b'\r\na',b'\ra\r\n',b'\0a\n',b'\n\0a\n',
                   b'\xef\xbb\xbfa\n',b'\xffa\n',b'\xc3\xa9\n',
                   'a\n'.encode('utf-16'), 'a\n'.encode('utf-32'),
                   b'\n'*5,b'\n\v\fa',b'\n\xc2\xa0a']
    for i,b in enumerate(prefix_data):
        for prefix,ignore in itertools.product(['','a',' a','é','\0','ÿ'],[False,True]):
            case(f'prefix-{i}-{len(cases)}',op='prefix',mode='file',bytes=b.hex(),prefix=w(prefix),ignore=ignore)
    for mode in ['missing','directory']:
        for prefix,ignore in itertools.product(['','a'],[False,True]):
            if mode == 'directory' and ignore:
                continue  # Refusal controls below: pinned body's read-error loop never ends.
            case(f'prefix-{mode}-{len(cases)}',op='prefix',mode=mode,bytes='',prefix=w(prefix),ignore=ignore)
    headers = [b'',b'a',b'ab',b'\0', bytes.fromhex('d0cf11e0a1b11ae1')]
    for mode, data in itertools.product(['file','missing','directory'],[b'',b'abc',b'\0abc',headers[-1]]):
        for h in headers:
            for offset in [0,1,2,3,4,2**63-1,2**63,2**64-len(h) if h else 2**64-1,2**64-1]:
                case(f'header-{len(cases)}',op='header',mode=mode,bytes=data.hex(),header=h.hex(),offset=offset)
    for size in list(range(0,65))+[1023,1024,1025,2047,2048,2049,4095,4096,4097,65536]:
        b=bytes(rng.randrange(256) for _ in range(size))
        case(f'hash-size-{size}',op='hash',mode='file',bytes=b.hex())
    for mode in ['missing','directory']:
        case('hash-'+mode,op='hash',mode=mode,bytes='')
    def bad(name, value, message):
        controls.append({'request':request('bad-'+name,value), 'error':{'kind':'invalid_input','message':message}})
    bad('op',{},'expected op')
    bad('unknown',{'op':'x'},'unknown op')
    bad('op-type',{'op':1},'expected string')
    for op in ['write','decode','prefix','header','hash']:
        sample=next(c['input'] for c in cases if c['input']['op']==op)
        bad(op+'-extra',{**sample,'extra':0},'unexpected or missing field')
        for key in sample:
            if key != 'op':
                bad(op+'-missing-'+key,{k:v for k,v in sample.items() if k!=key},'unexpected or missing field')
    for val in [-1,1.0,True,'0',None,2**64]:
        bad('capacity-'+str(val),{'op':'write','capacity':val,'steps':[]},'expected unsigned integer')
    for val in [None,3,True,'a',{},[2147483648],[-2147483649],[False],[1.0]]:
        bad('wide-'+str(val),{'op':'decode','text':val,'initial':[],'locale':'C'},
            'invalid wchar' if isinstance(val,list) else 'expected bounded array')
    bad('wide-limit',{'op':'decode','text':[0]*131073,'initial':[],'locale':'C'},'expected bounded array')
    bad('locale',{'op':'decode','text':[],'initial':[],'locale':'x'},'unknown locale')
    for val in ['A0','abc','gg','00'*65537]:
        bad('bytes-'+str(len(controls)),{'op':'hash','mode':'file','bytes':val},'invalid bytes')
    bad('mode',{'op':'hash','mode':'x','bytes':''},'unknown file mode')
    bad('step',{'op':'write','capacity':10,'steps':[{}]},'expected op')
    bad('step-op',{'op':'write','capacity':10,'steps':[{'op':'x'}]},'unknown writer action')
    bad('ignore',{'op':'prefix','mode':'file','bytes':'','prefix':[],'ignore':0},'expected boolean')
    for prefix in ['', 'a']:
        bad('directory-loop-'+str(len(controls)),{'op':'prefix','mode':'directory','bytes':'','prefix':w(prefix),'ignore':True},'nonterminating directory prefix probe')
    # Append exact ordinary-file liveness controls without changing the original
    # controls. Bytes after the blocked ten-byte prefix are never read.
    for tail, prefix in itertools.product([b'', b'a\n'], ['', 'a']):
        bad('bom-loop-'+str(len(controls)),{'op':'prefix','mode':'file',
            'bytes':(bytes.fromhex('efbbbfffffffffffffff')+tail).hex(),
            'prefix':w(prefix),'ignore':True},'nonterminating BOM prefix probe')
    for c in controls:
        c['followup']=request('after-'+c['request']['case'],{'op':'decode','text':w('"ok", value\nnext,row'),'initial':[[w('stale')]],'locale':'C'})
        if 'directory-loop' in c['request']['case'] or 'bom-loop' in c['request']['case']:
            c['classification']='harness_nontermination'
    append_incremental_cases(cases)
    # Finite neighbours remain ordinary exact comparisons, including long
    # ignore=true input that already yielded a nonempty decoded character.
    for i,blob in enumerate([bytes.fromhex('efbbbfffffffffffff'),
                              bytes.fromhex('efbbbfffffffffffffff'),
                              bytes.fromhex('efbbbf61ffffffffffffff')]):
        for ignore in [False, True]:
            if i == 1 and ignore:
                continue  # The exact retained ordinary-file liveness controls above.
            for prefix in ['', 'a']:
                case(f'bom-buffer-finite-{i}-{int(ignore)}-{len(prefix)}',
                     op='prefix',mode='file',bytes=blob.hex(),prefix=w(prefix),ignore=ignore)
    return cases, controls
def append_incremental_cases(cases):
    """Append only: preserve the original 1431 requests and all control bytes."""
    def add(name, value):
        cases.append(request(name, value))
    def prefix(name, blob, units, ignore):
        add(name, {'op':'prefix','mode':'file','bytes':blob.hex(),'prefix':units,'ignore':ignore})
    reduced = [('c3a90aff',[233],False),('c3a9ff0a',[233],False),
               ('efbbbf61ff0a',[97,255],False),('efbb',[239],False),
               ('0ac3a9ff0a',[233],True)]
    for i,(blob,units,ignore) in enumerate(reduced):
        prefix(f'review-reduced-{i}',bytes.fromhex(blob),units,ignore)
    # Reproduce all 397 independent file-text requests, including the six
    # event mismatches. They are ordinary successful requests, with no guard.
    blobs=[bytes([i])+b'a\n' for i in range(256)]
    blobs += [b'a\n'+bytes([i]) for i in range(128,256)]
    blobs += [bytes.fromhex(h) for h in ['c3a9ff0a','c3a9610aff','efbbbf61ff0a','61c0af0a','61e080800a','fffe61000a','fffe610000d80a00','feff0061000a00','fffe0000610000000a0000','0000feff000000610000000a','efbb','efbbbf','c3a9f09f9a80ff']]
    for i,blob in enumerate(blobs):
        prefix(f'review-prefix-sweep-{i}',blob,[],False)
    # Preserve the independent 4301 CSV sweep in the generated public corpus.
    rng=random.Random(0x167683523)
    alphabet=[0,9,10,11,12,13,32,34,35,44,65,66,0x7f,0x80,0xe9,0xA0,0xFEFF,0xD800,0x1F680,0x110000,-1]
    values=[]
    for _ in range(1500):
        values.append({'op':'decode','text':[rng.choice(alphabet) for _ in range(rng.randrange(1,95))],
                       'initial':[[[97,98]]],'locale':rng.choice(['C','C.UTF-8'])})
    for n in range(5):
        for value in itertools.product('a,"\r\n #',repeat=n):
            values.append({'op':'decode','text':w(''.join(value)),'initial':[[[97]]],'locale':'C'})
    assert len(values)==4301
    for i,value in enumerate(values):
        add(f'review-csv-sweep-{i}',value)
    # Full independent writer/header/hash sweep, unchanged input generation.
    rng=random.Random(683523)
    wide=[0,9,10,13,34,44,65,0x7f,0x80,0xe9,0xD800,0x10FFFF,0x110000,-1,-2147483648]
    other=[]
    for _ in range(200):
        steps=[]
        for _ in range(8):
            op=rng.choice(['delimiter','escape','line','lines','reset']);step={'op':op}
            if op in ['delimiter','escape']:step['value']=[rng.choice(wide) for _ in range(rng.randrange(0,7))]
            if op=='line':step['cols']=[[rng.choice(wide) for _ in range(rng.randrange(0,12))] for _ in range(rng.randrange(0,8))]
            if op=='lines':step['rows']=[[[rng.choice(wide) for _ in range(rng.randrange(0,12))] for _ in range(rng.randrange(0,8))] for _ in range(rng.randrange(0,6))]
            steps.append(step)
        other.append({'op':'write','capacity':rng.choice([0,1,2,10,100,1000,2**64-1]),'steps':steps})
    for _ in range(250):
        data=rng.randbytes(rng.randrange(0,128))
        header=rng.choice([b'',data[:rng.randrange(1,16)],rng.randbytes(rng.randrange(0,16))])
        other.append({'op':'header','mode':rng.choice(['file','directory','missing']),'bytes':data.hex(),
                      'header':header.hex(),'offset':rng.choice([0,1,len(data),2**63,2**64-1,2**64-len(header) if header else 2**64-1])})
    for size in [0,1,15,16,17,31,32,33,1000,1023,1024,1025,2047,2048,2049,65535]:
        other.append({'op':'hash','mode':'file','bytes':rng.randbytes(size).hex()})
    assert len(other)==466
    for i,value in enumerate(other):
        add(f'review-other-sweep-{i}',value)
    # Incremental fallback, forced BOM errors, partial BOM/code units, CR
    # lookahead/pushback and NUL. Small arbitrary fragments terminate at EOF
    # before the text stream's ten-byte conversion buffer can remain blocked.
    fragments=[bytes.fromhex(h) for h in ['', '00','ff','80','c3','c3a9','c3ff','e0a0','e08080',
               'eda080','f09f','f09f9a80','f4bfbfbf','ef','efbb','efbbbf',
               'efbbbf61ff','fffe','fffe00','fffe6100','fffe00d8','fffe00dc00dc',
               'feff0061','feffd800','fffe0000','fffe000061000000','0000feff00000061']]
    expanded=[]
    for fragment, lead, tail in itertools.product(fragments,[b'',b'\n',b'\r',b'\0'],[b'',b'\n',b'\r',b'\0',b'\xff']):
        blob=lead+fragment+tail
        for ignore in ([False,True] if len(blob)<10 else [False]):
            for units in [[],[97],[233],[239],[0]]:
                expanded.append((blob,units,ignore))
    rng=random.Random(0xC0A076)
    octets=[0,9,10,13,32,65,0x7f,0x80,0xa9,0xc3,0xe0,0xef,0xbb,0xbf,0xfe,0xff]
    for _ in range(400):
        blob=bytes(rng.choice(octets) for _ in range(rng.randrange(10)))
        expanded.append((blob,[rng.choice([0,65,233,239,255])],rng.choice([False,True])))
    for i,(blob,units,ignore) in enumerate(expanded):
        prefix(f'incremental-text-{i}',blob,units,ignore)

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check',action='store_true')
    args=parser.parse_args()
    cases,controls=build()
    for path,items in [(CASES,cases),(CONTROLS,controls)]:
        output=''.join(json.dumps(i,separators=(',',':'))+'\n' for i in items).encode()
        if args.check:
            assert path.read_bytes()==output, str(path)+' differs'
        else:
            path.write_bytes(output)
    print(f'{len(cases)} cases, {len(controls)} controls')
if __name__=='__main__':
    main()
