#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public fixed-seed signed severity masks and strict protocol controls."""
import argparse,itertools,json,random
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='common.widgets.application.thin.replacement.p001'
CASES=ROOT/'port/cases'/(UNIT+'.jsonl')
CONTROLS=ROOT/'port/oracle/fixtures/report-severity-controls.jsonl'
def signed(n):return n if n<(1<<31) else n-(1<<32)
def generate():
 rng=random.Random(18120261207);masks=set(range(256))|{-(1<<31),(1<<31)-1,-1}
 for selected in range(8):
  value=sum(bit for j,bit in enumerate([4,16,32]) if selected&(1<<j))
  for bit in range(32):
   masks.add(signed(value|(1<<bit)))
   masks.add(signed(((1<<32)-1)^(1<<bit)))
 masks.update(rng.randrange(-(1<<31),(1<<31)) for _ in range(2048))
 cases=[dict(unit=UNIT,case=f'mask-{n&0xffffffff:08x}',input=dict(mask=n)) for n in sorted(masks)]
 controls=[]
 def bad(name,data,message):controls.append(dict(request=dict(unit=UNIT,case=name,input=data),error=dict(kind='invalid_input',message=message)))
 for i,data in enumerate([{},dict(other=0),dict(mask=0,extra=0)]):bad(f'fields-{i}',data,'expected mask field')
 for i,value in enumerate([-(1<<31)-1,1<<31,1<<64,-(1<<63),1<<63,(1<<64)-1,32.0,-0.0,1e-300,True,False,None,'32',[],{}, {'$serde_json::private::Number':'32'}]):bad(f'mask-domain-{i}',dict(mask=value),'mask outside int32')
 return cases,controls

def main():
 p=argparse.ArgumentParser();p.add_argument('--check',action='store_true');a=p.parse_args()
 cases,controls=generate()
 for path,rows in [(CASES,cases),(CONTROLS,controls)]:
  data=''.join(json.dumps(row,separators=(',',':'))+'\n' for row in rows).encode()
  if a.check:assert path.read_bytes()==data,path
  else:path.write_bytes(data)
 print(len(cases),'public masks;',len(controls),'separate controls')
if __name__=='__main__':main()
