#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public fixed-seed source string algorithms; no private designs or blessed replies."""
import argparse
import json
from pathlib import Path
import random
import struct
ROOT=Path(__file__).resolve().parents[2]
UNIT='common.application.ui.p035'
def text(s):return [ord(c) for c in s]
def bits(n):return struct.unpack('<Q',struct.pack('<d',n))[0]
def outputs():
    rows=[];controls=[];rng=random.Random(0x2005712)
    def add(case,steps):rows.append(dict(unit=UNIT,case=case,input=dict(steps=steps)))
    def op(name,**kw):return dict(op=name,**kw)
    add('default-arguments',[op('defaults')])
    simple=['','~','~~','~~~','~~{','~abc','~abc~','a~b c','x~)y','~{abc}','{slash}','${slash}','~{dblquote}','{a{slash}b}','{unterminated','{{}}','{return}\r\n\t','^{} _{x} ~{a{b}}', ' a  b ','a\0b','\u00e9\u03bc\u00b5','a\u0301','\u0915\u094d\u0937','a\ufe0fb','\ud83d\ude00','\U0001f600x','<a href="http://x">&amp;</a>']
    for i,s in enumerate(simple):
        for name in ['overbar','unescape','escape_html','unescape_html','smart','title','initial','empty','printable','full_filename','trailing','graphemes','escaped_utf8','escape_pin','pin_display']:
            add(f'boundary-{name}-{i:03}',[op(name,text=text(s))])
        for context in range(16):add(f'escape-context-{i:03}-{context:02}',[op('escape',text=text(s),context=context)])
    alphabet='abcd XYZ0123456789{}\\/~_^$\"\'[],-.:&;<>\n\r\t'
    for i in range(700):
        s=''.join(rng.choice(alphabet) for _ in range(rng.randrange(0,90)))
        add(f'escape-seeded-{i:04}',[op('escape',text=text(s),context=rng.randrange(16)),op('unescape',text=text(s)),op('overbar',text=text(s)),op('smart',text=text(s)),op('printable',text=text(s))])
    for i in range(350):
        s=''.join(rng.choice(' aAbBCc_012\t\n') for _ in range(rng.randrange(60)))
        add(f'words-seeded-{i:04}',[op('title',text=text(s)),op('initial',text=text(s)),op('empty',text=text(s)),op('split',text=text(s),splitter=rng.choice([32,0,95,9]),initial=[text('keep')])])
    for i in range(900):
        a=''.join(rng.choice('abcXYZ0123456789') for _ in range(rng.randrange(20)));b=''.join(rng.choice('abcXYZ0123456789') for _ in range(rng.randrange(20)))
        add(f'compare-seeded-{i:04}',[op('compare',first=text(a),second=text(b),ignore=bool(i%2)),op('value_compare',first=text(a),second=text(b))])
    for i,(a,b) in enumerate([('a001b','a1B'),('A2147483599','a2147483599'),('1\0a','1\0b'),('a\0z','a\0A'),('10','2'),('x0000000000001','x1'),('a999999999999','b0'),('a0','a999999999999')]):
        for ignore in [False,True]:add(f'compare-edge-{i}-{ignore}',[op('compare',first=text(a),second=text(b),ignore=ignore)])
    for i in range(650):
        a=''.join(rng.choice('abcABC*?') for _ in range(rng.randrange(20)));b=''.join(rng.choice('abcABC') for _ in range(rng.randrange(20)))
        add(f'wildcard-seeded-{i:04}',[op('wildcard',first=text(a),second=text(b),sensitive=bool(i%2))])
    numeric=['','1','-1','+1','1.0','1,0','1 234,56','1,234.56','0,123','1,234','1.234','1,234,567','1.23.456','4K7','K7','K7X','4KK7','1u5F','2ps/mm','10mils','2in','2cm','12MHz','2\u00b5F','9\u03bcF','10\u03a9','001','x001','foo 21k','1.2,3.4','...','0\0x']
    for i,s in enumerate(numeric):
        add(f'numeric-boundary-{i:03}',[op('split_number',text=text(s)),op('separators',text=text(s)),op('quacks',text=text(s),bits=bits(17.0),output=bool(i%2))])
    for i in range(650):
        a=rng.randrange(100000);b=rng.randrange(10000);s=rng.choice(['','x','R'])+str(a)+rng.choice(['.',',','K','u',''])+str(b)+rng.choice(['','F','Hz','mils','V','W'])
        add(f'numeric-seeded-{i:04}',[op('split_number',text=text(s)),op('quacks',text=text(s),bits=bits(-0.0),output=True),op('value_compare',first=text(s),second=text(str(a)))])
    values=[0,0x8000000000000000,1,0x0010000000000000,0x3ff0000000000000,0xbff0000000000000,0x7fefffffffffffff,0xffefffffffffffff,0x7ff0000000000000,0xfff0000000000000,0x7ff8000000000011,0xfff8000000000123,0x7ff0000000000001]
    for i,v in enumerate(values+[rng.getrandbits(64) for _ in range(1800)]):
        kind=['fmt','ui','trimmed'][i%3];add(f'format-bits-{i:04}',[op('format',bits=v,kind=kind,precision=rng.choice([-1,0,1,2,6,10,16,32]))])
    modifiers=['',' ','m','mils','in','f','af','pF','nF','uF','\u00b5F','\u03bcF','4K7','mW','L','R','F','cm','k','KHz','M','G','T','P','E','hz','\u03a9','\u2126','W','s','m ',' m','mm','k\0x']
    for i,s in enumerate(modifiers):
        for j,v in enumerate(values):add(f'modifier-{i:03}-{j:02}',[op('modifier',text=text(s),bits=v)])
    for i,s in enumerate(['1200','12.0000','.0000','0','0000','1,000','a000','12\0.000','-0.000']):
        for allowed in [0,1,2,10,0xffffffff]:add(f'trim-zeros-{i}-{allowed}',[op('strip_zeros',text=text(s),allowed=allowed)])
    html=['','&quot;&apos;&amp;&lt;&gt;','&#;','&#0;','&#65;','&#00065;','&#999999999999999999999999;','&#x0041;','&#x12zz;','&#xzzzz;','&#X0041;','&amp;lt;','http://x','HTTP://x?y=3.','https://abc).','(https://abc)','xhttp://x','http://x"','file:///tmp/abc','ftp://a\nb','\u00e9 http://\u00e9','&#\u0661;','a<foo\n>bar</foo>b','<<x>>','<unterminated','a\0http://b']
    for i,s in enumerate(html):
        for name in ['unescape_html','remove_html','linkify','is_url']:add(f'html-{name}-{i:03}',[op(name,text=text(s))])
    for i in range(300):
        s=''.join(rng.choice(['x','&amp;','&#48;','&#x0041;','<b>','</b>','http://x.', 'https://y?x=0&z=1 ', '\n','"']) for _ in range(rng.randrange(15)))
        add(f'html-seeded-{i:04}',[op('unescape_html',text=text(s)),op('remove_html',text=text(s)),op('linkify',text=text(s)),op('is_url',text=text(s))])
    for i in range(256):add(f'from-byte-{i:03}',[op('from_utf8',bytes=[65,i,66],length=bool(i%2))])
    for i,b in enumerate([[],[0],[65,0,66],[0xc3,0xa9],[0xed,0xa0,0x80],[0xff,0,65],[65,0,0xff],[0xc0,0x80],[0xe0,0x80,0x80],[0xf4,0xbf,0xbf,0xbf]]):
        for length in [False,True]:add(f'from-utf8-edge-{i}-{length}',[op('from_utf8',bytes=b,length=length)])
    delimiters=['','prefix "abc" tail','"a\\q\\\\\\\"b"','"abc\\','"unterminated','abc','""','"a"','"\u00e9"','"line\nline"']
    for i,s in enumerate(delimiters):
        for size in [-1,0,1,2,3,7,20,100]:
            for is_wide in [False,True]:add(f'delimited-{i}-{size}-{is_wide}',[op('delimited',bytes=list(s.encode()),wide=is_wide,size=size)])
    for i in range(200):
        b=[rng.choice([34,92,97,98,99,0,10,255]) for _ in range(rng.randrange(30))]
        add(f'delimited-seeded-{i:03}',[op('delimited',bytes=b,wide=bool(i%2),size=rng.randrange(1,20))])
    for i,b in enumerate([list(b'"abc"\0')+[0]*8,list(b'xx"a\\q"\0')+[0]*8,list(b'"\\\\a"\0')+[0]*8]):
        for dest in [0,1,2,4,8]:add(f'alias-delimited-{i}-{dest}',[op('delimited_alias',buffer=b,source=0,destination=dest,size=5)])
    for i,b in enumerate([[],[0],list(b'  \t\0'),list(b'  abc \t\0tail'),list(b'x\0'),list(b'abc\0'),[32,0,120,0]]):
        for null in [False,True]:add(f'purge-{i}-{null}',[op('purge',buffer=b,offset=0,null=null)])
    for i,b in enumerate([b'',b'#comment\n\nhello\r\nworld\n',b'abc\0garbage\n#x\r\ny',b'\0\nhi\n',b'abcdefghi']):
        for size in [-1,0,2,3,8,100]:add(f'lines-{i}-{size}',[op('lines',bytes=list(b),size=size,number=7,count=6)])
    pins=['','A1','[A1,A2]','[]','[ ]','[1-3]','[A01-A03]','[A3-A1]','[A1-B2]','[A-1]','[A\\-1,B\\,2]','[A\\B,C]','A[1]','[A1','A1]','[1,,2]','[\\[,\\],\\\\]','[000-002]','[0-0]','[1\0X-2\0Y]']
    for i,s in enumerate(pins):
        for out in [False,True]:add(f'pins-boundary-{i}-{out}',[op('expand_pins',text=text(s),valid=False,output=out),op('pin_display',text=text(s)),op('escape_pin',text=text(s))])
    for i in range(350):
        a=rng.randrange(30);b=a+rng.randrange(20);prefix=rng.choice(['','A','B','X0']);s='['+prefix+str(a)+'-'+prefix+str(b)+rng.choice([',foo',',A\\,B',''])+']'
        add(f'pins-seeded-{i:03}',[op('expand_pins',text=text(s),valid=True,output=bool(i%2))])
    for i,s in enumerate(['file:///tmp/a','file://C:\\x:y','file://','file://abc','file:////x','file://a\0b','http://x','']):add(f'normalize-uri-{i}',[op('normalize_uri',text=text(s))])
    for i,s in enumerate(['','~','hello','https://x','./file','./dir','./missing','/','../unknown','${UNKNOWN}/x']):add(f'path-uri-{i}',[op('path_uri',text=text(s),project=False)])
    # These are declared native construction/clock harness limits, never successful parity.
    blocked=[dict(unit=UNIT,case='project-construction',input=dict(steps=[op('path_uri',text=text('./file'),project=True)])),dict(unit=UNIT,case='clock-host',input=dict(steps=[op('clock')]))]
    for i,s in enumerate(['R4K7F','4K7','none','1mF']):
        for begin in range(4):
            for digits in range(4):
                for end in range(4):add(f'split-alias-{i}-{begin}{digits}{end}',[op('split_alias',slots=[text(s),text('keepA'),text('keepB'),text('keepC')],ids=[0,begin,digits,end])])
    add('nullable-c-string',[op('from_null')])
    for i,s in enumerate(['http\u017f://x','f\u0130le://x','f\u0131le://x','\u00e9http://x','\u017fhttp://x','http://x\0tail','a\0z','a\0b<q>tail\0after']):
        add(f'regex-library-edge-{i}',[op('is_url',text=text(s)),op('linkify',text=text(s)),op('remove_html',text=text(s))])
    dates=[[1970,1,1,0,0,0],[1999,12,31,23,59,59],[2000,2,29,0,0,0],[2024,2,29,12,34,56],[2099,12,31,23,59,59]]
    dates.extend([rng.randrange(1970,2100),rng.randrange(1,13),rng.randrange(1,29),rng.randrange(24),rng.randrange(60),rng.randrange(60)] for _ in range(200))
    for i,date in enumerate(dates):add(f'clock-script-{i:03}',[op('clock_script',date=date)])
    for i,b in enumerate([b'',b'#comment\n\nhello\r\nworld\n',b'abc\0garbage\n#x\r\ny',b'\0\nhi\n',b'abcdefghi']):
        for word in [0,1,3,15]:
            for size in [2,4,8,64]:add(f'lines-alias-{i}-{word}-{size}',[op('lines_alias',bytes=list(b),size=size,word=word,number=7,count=6)])
    for byte in [0,10,13,35]:add(f'lines-full-capacity-{byte}',[op('lines',bytes=[byte]*65536,size=2,number=None,count=1)])
    # Retain every ID and complete program. Four rows reach signed int overflow;
    # two supply an out-of-bounds/before-allocation C-string pointer. These stay
    # separate from public successful reference comparisons.
    refused={'compare-seeded-0131','compare-seeded-0635','compare-edge-7-False','compare-edge-7-True','purge-0-False','purge-1-False'}
    controls=[r for r in rows if r['case'] in refused]
    rows=[r for r in rows if r['case'] not in refused]
    return {ROOT/f'port/cases/{UNIT}.jsonl':rows,ROOT/'port/controls/string-utilities.jsonl':controls,ROOT/'port/controls/string-utilities-blocked.jsonl':blocked}
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    for path,rows in outputs().items():
        data=''.join(json.dumps(r,separators=(',',':'),allow_nan=False)+'\n' for r in rows).encode()
        if a.check:
            if not path.exists() or path.read_bytes()!=data:raise SystemExit('fixture drift: '+str(path))
        else:path.parent.mkdir(exist_ok=True);path.write_bytes(data)
        print(path.name,len(rows))
if __name__=='__main__':main()
