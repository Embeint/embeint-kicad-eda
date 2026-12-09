#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public fixed-seed bytes exercise the complete S-expression parser source."""
import argparse,json,random,decimal
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='libs.sexpr.application.ui.p001'
def hx(value):return value.hex()
def parse(value):return {'kind':'parse','bytes':hx(value)}
def outputs():
 rows=[];controls=[];rng=random.Random(0x5e201)
 def add(case,steps,files=(),refused=False):
  row={'unit':UNIT,'case':case,'input':{'op':'program','files':[{'name':hx(n),'bytes':hx(d)} for n,d in files],'steps':steps}}
  (controls if refused else rows).append(row)
 simple=[b'',b' ',b'\n',b'()',b'(',b')',b'( )',b'(a)',b'(a',b'a',b'a ',b'(1 08 010 -077 09)',b'(1.0 1..2 -.0)',b'""',b'"line\nline"',b'"a\\"b"',b'"missing',b'"slash\\',b'(x) trailing\n',b'\n(\ny\n)',b'"x"z',b'"a\0b"',b'a\0b ',b'(\n\n\n)',b'(- -0 +1 0x10 1e9)',b'((a)(b))',b'#comment\n']
 for i,value in enumerate(simple):add(f'boundary-{i:03}',[parse(value),parse(b'\nnext '),{'kind':'reset'},parse(b'last ')])
 for byte in range(256):add(f'byte-{byte:03}',[parse(bytes([byte])+b' '),parse(b'after ')],refused=byte==46)
 def atom():
  choice=rng.randrange(4)
  if choice==0:return rng.choice([b'alpha',b'x-y',b'#x',b'\0atom',bytes([255]),b'1e9',b'+2'])
  if choice==1:return str(rng.randrange(-10**24,10**24)).encode()
  if choice==2:return str(rng.randrange(-100000,100000)).encode()+b'.'+str(rng.randrange(100000)).encode()
  return b'"'+b''.join(rng.choice([b'x',b' ',b'\n',b'\0',b'\\q',b'\\"',bytes([255]),b'\\\\']) for _ in range(rng.randrange(12)))+b'"'
 def expression(depth=0):
  if depth>3 or rng.randrange(3):return atom()
  return b'('+rng.choice([b' ',b'\n',b'\t']).join(expression(depth+1) for _ in range(rng.randrange(7)))+b')'
 for i in range(1800):
  values=[expression()+rng.choice([b' ',b'\n',b' tail ',b'']) for _ in range(rng.randrange(1,6))]
  add(f'program-{i:04}',[parse(v) for v in values])
 for i in range(400):
  value=bytes(rng.choice(b'abcXYZ0123456789()"\\ \t\n\r\0') for _ in range(rng.randrange(100)))
  add(f'malformed-{i:04}',[parse(value),parse(b'\nafter ')])
 for i in range(250):
  value=(b'0'*rng.randrange(0,15))+str(rng.randrange(-10**30,10**30)).encode()+b' '
  add(f'integer-{i:03}',[parse(value)])
 for i,value in enumerate([b'. ',b'.. ',b'-. ',b'(.)',b'('+b'9'*400+b'.0)',b'(0.'+b'0'*400+b'1)',b'('*130+b')'*130]):add(f'undefined-{i}',[parse(value)],refused=True)
 # Exact tiny values and both sides of glibc's normal-precision tininess cutoff.
 with decimal.localcontext() as ctx:
  ctx.prec=1200
  exact=[decimal.Decimal(n)*decimal.Decimal(2)**-1074 for n in [1,2,3,7,1024,2**51,2**52-1,2**52]]
  cutoff=decimal.Decimal(2)**-1022-decimal.Decimal(2)**-1076
  for i,value in enumerate(exact):
   for negative in [False,True]:add(f'exact-tiny-{i}-{negative}',[parse((('-' if negative else '')+format(value,'f')+' ').encode())])
  for i,value in enumerate([cutoff-decimal.Decimal(10)**-1100,cutoff,cutoff+decimal.Decimal(10)**-1100]):
   for negative in [False,True]:add(f'tiny-cutoff-{i}-{negative}',[parse((('-' if negative else '')+format(value,'f')+' ').encode())],refused=i==0)
 files=[(b'file',b'\n(a 12 "raw\nline")'),(b'empty',b''),(bytes([0xc3,0xa9]),b'(utf8 010)'),(bytes([255]),b'("fallback")')]
 for i,name in enumerate([b'file',b'empty',b'missing',bytes([0xc3,0xa9]),bytes([255]),b'file\0ignored',b'']):add(f'file-{i}',[{'kind':'get_file','name':hx(name)},{'kind':'parse_file','name':hx(name)},parse(b'after ')],files)
 for i in range(120):
  value=expression()+b'\n'
  add(f'file-seeded-{i:03}',[{'kind':'get_file','name':hx(b'file')},{'kind':'parse_file','name':hx(b'file')},parse(b'next ')],[(b'file',value)])
 for n in [0,1,126,127,128]:add(f'depth-{n}',[parse(b'('*n+b'x '+b')'*n)])
 for value in [b' '*65536,b'\n'*65536,b'"'+b'a'*65534+b'"']:add('capacity-'+str(value[0]),[parse(value),parse(b'after ')])
 for tag,name in [('ascii',b'a'*255),('unicode',bytes([0xc3,0xa9])*127+b'a')]:
  add('filename-limit-255-'+tag,[{'kind':'get_file','name':hx(name)},{'kind':'parse_file','name':hx(name)}],[(name,b'(edge)')])
 return {ROOT/f'port/cases/{UNIT}.jsonl':rows,ROOT/'port/controls/sexpr-parser.jsonl':controls}
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
 for path,rows in outputs().items():
  data=''.join(json.dumps(r,separators=(',',':'))+'\n' for r in rows).encode()
  if a.check:
   if not path.exists() or path.read_bytes()!=data:raise SystemExit('fixture drift: '+str(path))
  else:path.parent.mkdir(exist_ok=True);path.write_bytes(data)
  print(path.name,len(rows))
if __name__=='__main__':main()
