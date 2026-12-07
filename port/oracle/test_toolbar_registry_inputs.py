#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Exact malformed-input results and immediate successful registry operations."""
import argparse,copy,json,subprocess
from pathlib import Path
UNIT='common.tool.ui.application.pure.p001';FIXTURE=Path(__file__).resolve().parent/'fixtures/toolbar-registry-controls.jsonl'
def requests():
    f=dict(tag=17,counter=1,copy_throws=False,call_throws=False)
    good=dict(unit=UNIT,case='followup',input=dict(ops=[dict(op='register',group=False,key=[0],factory=f),dict(op='get',group=False,key=[0],slot=0),dict(op='call',slot=0)]))
    final=dict(f,counter=2);success=dict(unit=UNIT,case='followup',result=dict(results=[dict(kind='registered'),dict(kind='lookup',present=True),dict(kind='call',tag=17,counter=2,null_menu=True)],trace=[[17,2]],slots=[final]+[None]*31))
    rows=[]
    for c in map(json.loads,FIXTURE.read_text().splitlines()):rows.append((json.dumps(c['request']),dict(unit=UNIT,case=c['request']['case'],error=c['error'])))
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for line in ['', '[', '{"x":1,"x":2}', '{"x":1e1000}', '{"x":'+('9'*400)+'}']:rows.append((line,invalid))
    # Exact integer -0 must be accepted in every unsigned input position.
    raw=json.dumps(good,separators=(',',':'))
    rows.extend([(raw.replace('"slot":0','"slot":-0'),success),(raw.replace('"key":[0]','"key":[-0]'),success)])
    for field in ['tag','counter']:
        request=copy.deepcopy(good);request['input']['ops'][0]['factory'][field]=0
        expected=copy.deepcopy(success)
        if field=='tag':expected['result']['results'][2]['tag']=0;expected['result']['trace'][0][0]=0;expected['result']['slots'][0]['tag']=0
        else:expected['result']['results'][2]['counter']=1;expected['result']['trace'][0][1]=1;expected['result']['slots'][0]['counter']=1
        rows.append((json.dumps(request,separators=(',',':')).replace('"'+field+'":0','"'+field+'":-0'),expected))
    return [pair for row in rows for pair in [row,(json.dumps(good),success)]]
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');p.add_argument('--dump-requests',type=Path);a=p.parse_args();rows=requests();text=''.join(req+'\n' for req,_ in rows)
    if a.dump_requests:a.dump_requests.write_text(text,newline='\n')
    proc=subprocess.run([str(Path(a.binary).resolve())],input=text,capture_output=True,text=True,check=True,timeout=180)
    replies=list(map(json.loads,proc.stdout.splitlines()));assert len(rows)==len(replies)
    for (req,expected),actual in zip(rows,replies):assert actual==expected,(req,actual,expected)
    print(len(rows),'exact controls and immediate successful followups')
if __name__=='__main__':main()
