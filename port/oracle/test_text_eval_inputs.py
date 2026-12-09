# SPDX-License-Identifier: GPL-3.0-or-later
"""Malformed/bounded controls retain a real successful operation after every refusal."""
import argparse
import copy
import json
from pathlib import Path
import subprocess
UNIT = 'include.text_eval.application.pure.p001'
def fixture():
    return {'action': 'values', 'left': {'number': '3ff0000000000000'}, 'right': {'string': '32'}, 'op': 43}
def requests():
    rows=[]
    def add(v):
        rows.append((json.dumps({'unit':UNIT,'case':f'bad-{len(rows)}','input':v}), ('invalid_input','invalid text evaluation input')))
    for key, val in [('action',None),('op',True),('op',-1),('op',256),('op',43.0),('left',{}),('left',{'number':'FFFFFFFFFFFFFFFF'}),('left',{'number':'0'}),('left',{'number':0}),('left',{'string':'0'}),('left',{'string':'xx'}),('left',{'string':'a'*32770}),('left',{'string':'','extra':0}),('right',[])]:
        v=fixture();v[key]=val;add(v)
    for v in [{},dict(fixture(),extra=0),{'action':'errors','ops':[{'op':'syntax','line':0,'column':2**31}]},{'action':'errors','ops':[{'op':'parse'}]*129},{'action':'contexts','ops':[{'op':'close','id':0}]},{'action':'contexts','ops':[{'op':'open','id':0,'collector':3}]},{'action':'contexts','ops':[{'op':'open','id':0,'collector':0}]*2},{'action':'ast','nodes':[],'raw':0,'visitor':{'string':''}},{'action':'ast','nodes':[],'raw':False,'visitor':{'error':'x'}},{'action':'ast','nodes':[{'kind':'function','name':'','args':None}],'raw':True,'visitor':{'string':''}}]:add(v)
    deep=None
    for _ in range(26):deep={'kind':'calc','left':deep}
    add({'action':'ast','nodes':[deep],'raw':False,'visitor':{'string':''}})
    good=json.dumps({'unit':UNIT,'case':'after-refusal','input':fixture()})
    out=[]
    for row in rows:out.extend([row,(good,None)])
    for raw in ['{','{"unit":"a","unit":"b","case":"c","input":{}}']:
        out.extend([(raw,('invalid_request','invalid JSON or duplicate key')),(good,None)])
    return out
def check(values):
    rows=requests();assert len(values)==len(rows)
    for (line,expected),v in zip(rows,values):
        if expected:assert v.get('error')==dict(kind=expected[0],message=expected[1]),(line,v)
        else:assert v.get('result',{}).get('arithmetic')=={'value':{'number':'4008000000000000'}},v
def main():
    p=argparse.ArgumentParser();p.add_argument('binary');a=p.parse_args()
    r=subprocess.run([str(Path(a.binary).resolve())],input=''.join(s+'\n' for s,_ in requests()).encode(),capture_output=True,timeout=180)
    assert r.returncode==0,r.stderr;check([json.loads(s) for s in r.stdout.splitlines()]);print(f'{len(requests())} text evaluation controls/followups passed')
if __name__=='__main__':main()
