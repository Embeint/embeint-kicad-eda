#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Precise malformed-domain controls and raw integers, each followed by real work."""
import argparse,json,subprocess
from pathlib import Path
UNIT='pcbnew.exporters.fab_model.application.pure.p001'
def requests():
    rows=[]
    def add(inp,msg):
        case='control-'+str(len(rows));req=dict(unit=UNIT,case=case,input=inp)
        rows.append((json.dumps(req),dict(unit=UNIT,case=case,error=dict(kind='invalid_input',message=msg))))
    def program(c=None,ops=None):return dict(constructor=c if c is not None else dict(kind='default'),ops=ops if ops is not None else [])
    add({},'unexpected fields');add(program({}),'expected constructor');add(program(dict(kind='unknown')),'unknown constructor')
    add(program(dict(kind='default',x=1)),'unexpected fields');add(program(dict(kind='bits',value=-1)),'bits outside uint64')
    for v in (None,True,'0',0.0):add(program(dict(kind='bits',value=v)),'bits outside uint64')
    add(program(dict(kind='list',sections=None)),'expected at most 64 sections')
    add(program(dict(kind='list',sections=[0]*65)),'expected at most 64 sections')
    add(program(dict(kind='list',sections=[0.0])),'integer outside int32')
    add(program(ops=[{}]),'expected operation');add(program(ops=[dict(op='x')]),'unknown operation')
    add(program(ops=[dict(op='bits',x=1)]),'unexpected fields')
    add(program(ops=[dict(op='set',section=0,on=1)]),'expected boolean')
    for v in (-2147483649,2147483648,0.0,None,True):add(program(ops=[dict(op='contains',section=v)]),'integer outside int32')
    add(program(ops=[dict(op='bits')]*2049),'expected at most 2048 operations')
    add(dict(constructor=dict(kind='default'),ops={}), 'expected at most 2048 operations')
    for a in (None,[0]*4097):add(program(ops=[dict(op='drill',layers=a,start=0,must_cut=0)]),'expected at most 4096 layers')
    for line in ('','[','{"x":1,"x":2}','{"x":1e1000}'):
        rows.append((line,dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))))
    # Preserve literal -0 instead of serializing a Python integer that loses its sign.
    for path in ('bits','list','contains','set','layers','start','must_cut'):
        for token in ('0','-0','0.0','-0.0','0e0','1e0'):
            c=dict(kind='default');ops=[];initial=0;steps=[]
            if path=='bits':c=dict(kind='bits',value='TOKEN')
            elif path=='list':c=dict(kind='list',sections=['TOKEN']);initial=1
            elif path=='contains':ops=[dict(op='contains',section='TOKEN')];steps=[dict(value=False,bits=0)]
            elif path=='set':ops=[dict(op='set',section='TOKEN')];steps=[dict(same=True,bits=1)]
            else:
                drill=dict(op='drill',layers=[0,4],start=0,must_cut=0)
                if path=='layers':drill['layers']=['TOKEN',4]
                else:drill[path]='TOKEN'
                ops=[drill];steps=[dict(layer=4,bits=0)]
            case='raw-'+path+'-'+token;req=dict(unit=UNIT,case=case,input=program(c,ops));line=json.dumps(req).replace('"TOKEN"',token)
            expected=dict(unit=UNIT,case=case)
            if token in ('0','-0'):expected['result']=dict(initial=initial,steps=steps)
            else:expected['error']=dict(kind='invalid_input',message='bits outside uint64' if path=='bits' else 'integer outside int32')
            rows.append((line,expected))
    good=dict(unit=UNIT,case='followup',input=program(dict(kind='list',sections=[0,17]),[dict(op='set',section=17,on=False),dict(op='contains',section=0),dict(op='drill',layers=[0,4,2],start=0,must_cut=4)]))
    expected=dict(unit=UNIT,case='followup',result=dict(initial=131073,steps=[dict(same=True,bits=1),dict(value=True,bits=1),dict(layer=2,bits=1)]))
    return [pair for row in rows for pair in (row,(json.dumps(good),expected))]
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');p.add_argument('--dump-requests',type=Path);a=p.parse_args();rows=requests();text=''.join(r+'\n' for r,_ in rows)
    if a.dump_requests:a.dump_requests.write_text(text,encoding='utf8',newline='\n')
    proc=subprocess.run([str(Path(a.binary).resolve())],input=text,capture_output=True,text=True,check=True,timeout=120)
    replies=[json.loads(s) for s in proc.stdout.splitlines()];assert len(replies)==len(rows),(len(replies),len(rows))
    for (req,expected),actual in zip(rows,replies):assert actual==expected,(req,actual,expected)
    print(len(rows),'exact controls/raw-integer/followup replies')
if __name__=='__main__':main()
