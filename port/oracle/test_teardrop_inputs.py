#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Malformed protocol/domain controls followed by genuine target-name successes."""
import argparse
import json
from pathlib import Path
import subprocess
UNIT='pcbnew.teardrop.application.pure.p001'
def requests():
    rows=[]
    def add(v,message):
        req=dict(unit=UNIT,case='control-'+str(len(rows)),input=v)
        rows.append((json.dumps(req),dict(unit=UNIT,case=req['case'],error=dict(kind='invalid_input',message=message))))
    add({},'expected string: op');add(dict(op=1),'expected string: op');add(dict(op='unknown'),'unknown operation')
    add(dict(op='parameters',extra=1),'unexpected or missing field')
    for n in [-5,4,-2147483648,2147483647]:add(dict(op='target_name',target=n),'undefined TARGET_TD conversion')
    for n in [None,True,1.,2147483648,-2147483649]:add(dict(op='target_name',target=n),'integer outside int32')
    add(dict(op='target_name'),'unexpected or missing field')
    add(dict(op='target_type',name_bytes=[0]*4097),'expected at most 4096 name bytes')
    add(dict(op='target_type',name_bytes='td_track_end'),'expected at most 4096 name bytes')
    for b in [-1,256,1.,True,None]:add(dict(op='target_type',name_bytes=[b]),'name byte outside uint8')
    add(dict(op='parameters',initial=[]),'expected object')
    add(dict(op='parameters',other=dict(extra=True)),'unexpected or missing field')
    for v in [None,True,1.,'FFFFFFFFFFFFFFFF','7ff00000000000000','short']:
        add(dict(op='parameters',initial=dict(best_length_ratio=v)),'expected binary64 hex')
    add(dict(op='parameters',initial=dict(enabled=1)),'expected bool')
    add(dict(op='list',flags=dict(target_vias=1)),'expected bool')
    add(dict(op='list',flags=dict(unknown=False)),'unexpected or missing field')
    for op in ['parameters','list']:
        add(dict(op=op,calls=[{}]*65),'expected at most 64 calls')
        add(dict(op=op,calls={ }),'expected at most 64 calls')
    add(dict(op='parameters',calls=[dict(op='set_ratio',args=[0,1,2])]),'expected at most two ratios')
    add(dict(op='parameters',calls=[dict(op='set_ratio',args=[0])]),'expected binary64 hex')
    add(dict(op='parameters',calls=[dict(op='set_size',length=0)]),'unexpected or missing field')
    add(dict(op='parameters',calls=[dict(op='unknown')]),'unknown parameter operation')
    add(dict(op='list',calls=[dict(target=4,action=dict(op='get'))]),'undefined TARGET_TD conversion')
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for line in ['', '[', '{"x":1,"x":2}', '{"x":1e1000}', '{"x":'+('9'*400)+'}']:rows.append((line,invalid))
    good=json.dumps(dict(unit=UNIT,case='followup',input=dict(op='target_name',target=1)))
    expected=dict(unit=UNIT,case='followup',result=dict(name='td_rect_shape'))
    return [pair for row in rows for pair in (row,(good,expected))]
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');p.add_argument('--dump-requests',type=Path);a=p.parse_args();rows=requests();text=''.join(r+'\n' for r,_ in rows)
    if a.dump_requests:a.dump_requests.write_text(text,encoding='utf8',newline='\n')
    proc=subprocess.run([str(Path(a.binary).resolve())],input=text,capture_output=True,text=True,check=True,timeout=120);replies=[json.loads(l) for l in proc.stdout.splitlines()];assert len(rows)==len(replies),(len(rows),len(replies))
    for (req,expected),actual in zip(rows,replies):assert expected==actual,(req,expected,actual)
    print(len(rows),'exact controls and successful followups')
if __name__=='__main__':main()
