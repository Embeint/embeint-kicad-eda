#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public IDF source programs, defined boundaries and precise refusal controls."""
import argparse
import itertools
import json
import math
import random
import struct
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='common.io.idf.application.thin.replacement.p001'
def bits(x):return struct.pack('>d',x).hex()
def point(x=0,y=0):return [bits(x),bits(y)]
def hx(s):return s.encode().hex() if isinstance(s,str) else s.hex()
def line(a,b):return {'ctor':'line','a':point(*a),'b':point(*b)}
def arc(a,b,angle,kicad=False):return {'ctor':'arc','a':point(*a),'b':point(*b),'angle':bits(angle),'kicad':kicad}
def segment(value):return {'op':'segment','value':value}
def evaluate(swap=False,calc=False):return {'op':'segment_eval','point':point(),'radius':bits(.001),'calc':calc,'swap':swap}
def stream(state=0,flags=None,width=0,precision=6,fill=32):return dict(state=state,flags=flags or [],width=width,precision=precision,fill=fill)
def read(op,data,unit=0,board=2,version=1,state=0,pos=0):
 out=dict(op=op,bytes=hx(data),pos=pos,state=state,unit=unit,board=board)
 if op=='drill_read':out['version']=version
 return out
def token(value,index=0,quoted=False):return dict(op='token',line=hx(value),token=hx(b'prior\0token'),quoted=quoted,index=index)
def programs():
 rng=random.Random(0x1DF202)
 out=[];controls=[]
 def add(case,steps,control=False):
  req={'unit':UNIT,'case':case,'input':{'op':'program','steps':steps}}
  (controls if control else out).append(req)
 add('real-default-constructors',[{'op':'note_new'},{'op':'drill_new','args':None},segment({'ctor':'default'}),{'op':'outline_eval','circle':False}])
 for i,(file,method,msg) in enumerate(itertools.product([None,b'',b'file\0hidden'],[None,b'',b'method\0hidden'],[b'',b'error\0tail',b'\xff\x80'])):
  add(f'error-{i:03}',[dict(op='error',file=None if file is None else hx(file),method=None if method is None else hx(method),line=rng.choice([-2147483648,-1,0,2147483647]),message=hx(msg))])
 values=[0.,-0.,1.,-1.,1e-300,1e200,math.inf,-math.inf,float('nan')]
 for i,(x,y,r) in enumerate(itertools.product(values,values,[-1e-5,0.,1e-5,math.inf,float('nan')])):
  add(f'point-{i:04}',[dict(op='point',a=point(x,y),b=point(y,x),radius=bits(r))])
 for i in range(500):
  a=tuple(rng.uniform(-1e4,1e4) for _ in range(2));b=tuple(rng.uniform(-1e4,1e4) for _ in range(2))
  angle=rng.choice([-720.,-360.011,-360.01,-360.,-359.99,-270.,-180.,-.01,-.009,0.,.009,.01,.011,90.,180.,270.,359.99,360.,360.01,720.])
  add(f'geometry-{i:04}',[dict(op='angle',a=point(*a),b=point(*b)),segment(arc(a,b,angle,bool(i%2))),evaluate(),evaluate(swap=True),evaluate(swap=True)])
 for i,(x,y,angle) in enumerate(itertools.product([0.,-0.,1e-200,1e150],[-0.,2.,1e-200],[-180.,-90.,0.,90.,180.])):
  add(f'degenerate-{i:03}',[segment(arc((x,y),(x,y),angle)),evaluate()])
 # Arbitrary public fields exercise C++ min/NaN branches without reaching an int cast.
 for i,(x,y,ang) in enumerate(itertools.product(values,values,[0.,-360.,360.,90.,float('nan')])):
  value={'start':point(x,0),'end':point(y,1),'center':point(x,y),'angle':bits(ang),'offset':bits(y),'radius':bits(x)}
  add(f'segment-fields-{i:04}',[segment({'ctor':'members','value':value}),evaluate()])
 for i in range(250):
  x=rng.uniform(-100,100);y=rng.uniform(-100,100);w=rng.choice([0.,1e-4,1.,15.]);h=rng.choice([0.,.5,19.])
  edges=[line((x,y),(x+w,y)),line((x+w,y+h),(x+w,y)),line((x,y+h),(x+w,y+h)),line((x,y+h),(x,y))]
  rng.shuffle(edges)
  add(f'outline-{i:04}',[dict(op='outline_extract',segments=edges),dict(op='outline_eval',circle=False),{'op':'outline_clear'}])
 outlines=[[],[line((0,0),(1,0))],[arc((0,0),(1,0),360.)],[arc((0,0),(1,0),90.)],
  [line((0,0),(1,0)),line((1,0),(2,0))], [arc((0,0),(1,0),90.),arc((1,0),(0,0),-270.)]]
 for i,edges in enumerate(outlines[1:]):add(f'outline-special-{i}',[dict(op='outline_extract',segments=edges),dict(op='outline_eval',circle=False)])
 for i,ctors in enumerate([[line((0,0),(1,0)),line((1,0),(0,0))],[arc((0,0),(1,0),360.),line((0,0),(1,0))],
  [line((0,0),(1,0)),arc((1,0),(2,0),360.)],[line((0,0),(1,0)),line((2,0),(3,0))]]):
  steps=[]
  for c in ctors:steps += [segment(c),{'op':'outline_push','null':False},dict(op='outline_eval',circle=False)]
  add(f'ownership-{i}',steps)
 samples=[b'',b' ',b'\v\f\t',b'abc def',b'"abc" tail',b'"unterminated',b'"{dblquote}{space}{brace}"',b'"a\0b"',b'"\xff"',b'"\xc3\xa9"',b'abc\xff',b'\xff']
 for i,(s,idx,quoted) in enumerate(itertools.product(samples,[-1,0,1,7,2147483647],[False,True])):add(f'token-{i:04}',[token(s,idx,quoted)],control=s == b'\"\xc3\xa9\"' and idx==1)
 for i in range(300):
  value=bytes(rng.choice(b' abcXYZ0123456789{}"\t\r\0') for _ in range(rng.randrange(80)))
  add(f'token-random-{i:03}',[token(value)])
 for i,(s,state) in enumerate(itertools.product([b'',b'\n',b'#\n',b' # c\n',b'\n #a\r\n#  c\n  x\r\nlast',b'\xff',b'a\xffb',b'"\xc3\xa9"\n'],range(8))):
  add(f'fetch-{i:03}',[dict(op='fetch',bytes=hx(s),pos=0,state=state,line=hx(b'prior'),comment=True,filepos=17,count=5)])
 for i,(s,value) in enumerate(itertools.product([b'ECAD',b'mcad',b'unowned',b'Top',b'BOTTOM',b'both',b'inner',b'ALL',b'invalid',b'ECAD\0',b'\xff'],[-2147483648,0,2,2147483647])):
  add(f'helper-{i:03}',[dict(op='compare',token=hx(b'ECAD\0ignored'),input=hx(s)),dict(op='owner',token=hx(s),value=value),dict(op='layer',token=hx(s),value=value),dict(op='labels',owner=value,layer=value,placement=value)])
 numbers=[b'',b'abc',b'+',b'.',b'1e',b'1e+',b'1e-500',b'-1e-500',b'1e500',b'-1e500',b'nan',b'inf',b'0x1',b'1junk',b'2.2250738585072012e-308',b'-0',b'1.25',b'"1"']
 for i,(field,numeric) in enumerate(itertools.product(range(5),numbers)):
  fields=[b'1',b'2',b'3',b'4',b'"hello{space}world"'];fields[field]=numeric
  add(f'note-field-{i:03}',[read('note_read',b' '.join(fields)+b'\n'),dict(op='note_write',value=0,stream=stream())])
 for i,s in enumerate([b'',b'\n',b'#comment\n',b'.END_NOTES\n',b'".END_NOTES"\n',b'1',b'1 2',b'1 2 3',b'1 2 3 4',b'1 2 3 4 "bad',b'1 2 3 4 "a\0b"',b'1 2 3 4 text']):
  add(f'note-incomplete-{i:03}',[read('note_read',s),read('note_read',b'5 6 7 8 "followup"\n')])
 drill_fields=[b'1',b'2',b'3',b'PTH',b'BOARD',b'PIN',b'ECAD']
 for i,(field,value) in enumerate(itertools.product(range(7),numbers+[b'MCAD',b'NPTH',b'"other"'])):
  fields=drill_fields.copy();fields[field]=value
  add(f'drill-field-{i:03}',[read('drill_read',b' '.join(fields)+b'\n'),dict(op='drill_get',dia=bits(1),position=point(2,3))])
 for i,(unit,version,length) in enumerate(itertools.product([-1,0,1,2,3],[0,1,2],range(8))):
  add(f'drill-domain-{i:03}',[read('drill_read',b' '.join(drill_fields[:length]),unit=unit,version=version)])
 for i in range(250):
  ref=rng.choice([b'',b'BOARD',b'board',b'PANEL',b'NOREFDES',b'R1',b'R\0hidden',b'\xff'])
  hole=rng.choice([b'',b'PIN',b'pin',b'MTG',b'VIA',b'TOOL',b'other\0tail'])
  dia=rng.choice([.0001,.3,1.,-0.,math.inf,float('nan')]);x=rng.uniform(-1e5,1e5);y=rng.uniform(-1e5,1e5)
  args=dict(dia=bits(dia),position=point(x,y),plating=rng.choice([-1,0,1,2]),refdes=hx(ref),hole=hx(hole),owner=rng.choice([-1,0,1,2,3]))
  out_stream=stream(state=i%8,flags=rng.choice([[],['scientific'],['showpos','uppercase'],['showpoint','left'],['internal']]),width=rng.choice([0,20,50]),fill=rng.choice([32,48,255]))
  add(f'drill-constructor-{i:03}',[dict(op='drill_new',args=args),dict(op='drill_write',value=i%4,stream=out_stream),dict(op='drill_get',dia=bits(dia),position=point(x,y)),dict(op='drill_write',value=0,stream=stream())])
 for i in range(120):
  v=rng.choice(values+[-1e15,1e-20,1.125,99.99999]);out_stream=stream(state=i%8,flags=rng.choice([[],['scientific'],['showpos','uppercase'],['showpoint','left'],['internal','right']]),width=rng.choice([0,25,50]),fill=rng.choice([32,48,255]))
  add(f'note-output-{i:03}',[dict(op='note_set',text=hx(b'A\0B\xff'),position=point(v,-v),size=point(v,v)),dict(op='note_write',value=i%4,stream=out_stream),dict(op='write_layer',value=(i%8)-1,stream=out_stream)])
 for i,(op,state) in enumerate(itertools.product(['note_read','drill_read'],range(8))):
  add(f'read-state-{i}',[read(op,b'1 2 3 4 "text"\n' if op=='note_read' else b'1 2 3 PTH BOARD PIN ECAD\n',state=state)])
 # Refuse only operations that actually reach an undefined source expression.
 add('undefined-empty-outline',[dict(op='outline_eval',circle=True)],True)
 add('undefined-empty-extract',[dict(op='outline_extract',segments=[])],True)
 add('undefined-null-push',[dict(op='outline_push',null=True)],True)
 for i,x in enumerate([math.inf,-math.inf,float('nan')]):
  add(f'undefined-angle-{i}',[dict(op='angle',a=point(x,0),b=point(x,0))],True)
  add(f'undefined-arc-{i}',[segment(arc((x,0),(x,0),45.,True))],True)
 for i,s in enumerate([b'\x80',b'\xfe',b'a\x80']):
  add(f'undefined-ctype-{i}',[token(s)],True)
  add(f'undefined-upper-{i}',[dict(op='compare',token='',input=hx(s))],True)
 # Complete unit conversion, v2 field reversal, boundary numeric and stream-position paths.
 for i,(unit,version,dia) in enumerate(itertools.product([-1,0,1,2,3],[0,1,2],[.001,math.nextafter(.001,0),.00039,math.nextafter(.00039,0),100.,math.nextafter(100.,0)])):
  text=(f'{dia:.17g} -1.25 2.5 '.encode()+ (b'NPTH "ref" "hole" MCAD' if version>0 else b'"hole" "ref"'))
  add(f'drill-conversion-{i:03}',[read('drill_read',text,unit=unit,version=version),dict(op='drill_write',value=unit,stream=stream())])
 for i,unit in enumerate([-1,0,1,2,3]):
  add(f'note-conversion-{i}',[read('note_read',b'12.5 -2.5 1.5 -0 "unit"',unit=unit),dict(op='note_write',value=unit,stream=stream())])
 for i in range(400):
  values=[f'{rng.choice([1,-1])*rng.randrange(10**17)}.{rng.randrange(10**18):018}e{rng.randrange(-340,310):+d}'.encode() for _ in range(4)]
  add(f'numeric-rounding-{i:04}',[read('note_read',b' '.join(values)+b' "numeric"'),read('drill_read',b' '.join(values[:3])+b' PTH BOARD PIN ECAD')])
 for i,pos in enumerate(range(9)):
  add(f'fetch-position-{i}',[dict(op='fetch',bytes=hx(b'abc\n#def\n'),pos=pos,state=0,line='',comment=False,filepos=-9,count=3)])
 # Distinct NaN payloads remain successful IEEE source results, including winding.
 words=['0000000000000000','7ff0000000000000','fff0000000000000','7ff8000000000001','fff8000000000002','7ff0000000000003','fff0000000000004']
 for i,(ay,by) in enumerate(itertools.product(words,words)):
  c={'ctor':'line','a':[bits(0),ay],'b':[bits(1),by]}
  add(f'winding-line-nan-{i:03}',[segment(c),{'op':'outline_push','null':False},dict(op='outline_eval',circle=False)])
 for i,(cx,cy,radius,ang) in enumerate(itertools.product(words[3:5],words[3:5],words[3:5],[-90.,90.,math.inf])):
  value={'start':point(0,0),'end':point(1,1),'center':[cx,cy],'angle':bits(ang),'offset':bits(0),'radius':radius}
  add(f'winding-arc-nan-{i:03}',[segment({'ctor':'members','value':value}),{'op':'outline_push','null':False},dict(op='outline_eval',circle=False)])
 # Wasm must retain target NaN bits in distance, circle radius/min-X and KiCad endpoints.
 for i,(ax,by) in enumerate(itertools.product(words,words)):
  add(f'portable-distance-{i:03}',[dict(op='point',a=[ax,bits(1e200)],b=[bits(-1e250),by],radius=bits(.001))])
 for i,word in enumerate(words):
  add(f'portable-kicad-arc-{i:03}',[segment({'ctor':'arc','a':point(0,0),'b':point(1,0),'angle':word,'kicad':True}),evaluate()])
 for i,(cx,radius) in enumerate(itertools.product(words,words)):
  value={'start':point(0,0),'end':point(1,1),'center':[cx,bits(0)],'angle':bits(360),'offset':bits(0),'radius':radius}
  add(f'portable-circle-{i:03}',[segment({'ctor':'members','value':value}),evaluate(),{'op':'outline_push','null':False}])
 return out,controls
def main():
 p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');a=p.parse_args()
 public,controls=programs()
 for path,rows in [(ROOT/f'port/cases/{UNIT}.jsonl',public),(ROOT/'port/controls/idf-common.jsonl',controls)]:
  data=''.join(json.dumps(r,separators=(',',':'))+'\n' for r in rows).encode()
  if a.check:
   if path.read_bytes()!=data:raise SystemExit(f'IDF corpus drift: {path}')
  else:path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(data)
 print(f'{len(public)} public IDF programs; {len(controls)} undefined-operation controls')
if __name__=='__main__':main()
