#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Strict input budgets, lexical integers and immediate successful conversions."""
import argparse,copy,json,subprocess
from pathlib import Path
UNIT='common.settings.application.thin.replacement.p001';FIXTURE=Path(__file__).resolve().parent/'fixtures/bom-settings-controls.jsonl'
def requests():
    state=dict(name=[],label=[],show=False,group_by=False)
    value=['object',[[list(k.encode()),v] for k,v in [('group_by',['bool',False]),('label',['str',[]]),('name',['str',[]]),('show',['bool',False])]]]
    result=dict(status='ok',json=value,assertions=0)
    good=dict(unit=UNIT,case='followup',input=dict(kind='field',initial=None,steps=[dict(op='to',value=['null'])],returning_assert=True))
    success=dict(unit=UNIT,case='followup',result=dict(results=[dict(result=result,state=state)],state=state))
    rows=[]
    for c in map(json.loads,FIXTURE.read_text().splitlines()):rows.append((json.dumps(c['request']),dict(unit=UNIT,case=c['request']['case'],error=c['error'])))
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for line in ['', '[', '{"x":1,"x":2}', '{"x":1e1000}', '{"x":'+('9'*400)+'}']:rows.append((line,invalid))
    for tag in ['i64','u64']:
        req=copy.deepcopy(good);req['input']['steps'][0]['value']=[tag,0]
        rows.append((json.dumps(req,separators=(',',':')).replace('"'+tag+'",0','"'+tag+'",-0'),success))
    for val in [['str',[0]],['object',[[[0],['null']]]]]:
        req=copy.deepcopy(good);req['input']['steps'][0]['value']=val
        rows.append((json.dumps(req,separators=(',',':')).replace('[0]','[-0]'),success))
    req=copy.deepcopy(good);req['input']['initial']=dict(state,name=[0]);req['input']['steps']=[]
    expected=dict(unit=UNIT,case='followup',result=dict(results=[],state=dict(state,name=[0])))
    rows.append((json.dumps(req,separators=(',',':')).replace('"name":[0]','"name":[-0]'),expected))
    return [pair for row in rows for pair in [row,(json.dumps(good),success)]]
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');p.add_argument('--dump-requests',type=Path);a=p.parse_args();rows=requests();text=''.join(req+'\n' for req,_ in rows)
    if a.dump_requests:a.dump_requests.write_text(text,newline='\n')
    proc=subprocess.run([str(Path(a.binary).resolve())],input=text,capture_output=True,text=True,check=True,timeout=180)
    replies=list(map(json.loads,proc.stdout.splitlines()));assert len(replies)==len(rows)
    for (req,expected),actual in zip(rows,replies):assert actual==expected,(req,actual,expected)
    print(len(rows),'exact protocol/refusal probes and immediate successful conversions')
if __name__=='__main__':main()
