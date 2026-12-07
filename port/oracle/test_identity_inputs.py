#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Identity protocol/domain refusals, raw integer spellings and real followups."""
import argparse,json,subprocess
from pathlib import Path
UNIT='common.diff_merge.application.thin.replacement.p001'
DEFAULT=dict(threshold='3feb333333333333',similarity=True,duplicates=True,tolerance=0)
def item():return dict(id=[[0]*16],type=[],position=[0,0],bbox=None,props=[])
def frame():return dict(op='score',config=None,updates=[],a=[item()],b=[item()])
def success(score='3fe3333333333334',configs=None):return dict(configs=[DEFAULT] if configs is None else configs,score=score)
def requests():
    rows=[]
    def add(inp,message):
        case='control-'+str(len(rows));req=dict(unit=UNIT,case=case,input=inp)
        rows.append((json.dumps(req),dict(unit=UNIT,case=case,error=dict(kind='invalid_input',message=message))))
    def altered(path,value):
        f=frame();parent=f
        for p in path[:-1]:parent=parent[p]
        parent[path[-1]]=value;return f
    add({},'unexpected fields');add(altered(['op'],None),'expected operation');add(altered(['op'],'unknown'),'unknown operation')
    add(altered(['config'],{}),'unexpected fields')
    for name,value,msg in [('threshold','0','expected 16 hex float bits'),('threshold',0,'expected 16 hex float bits'),('similarity',1,'expected boolean'),('duplicates',None,'expected boolean'),('tolerance',-1,'tolerance outside uint32'),('tolerance',4294967296,'tolerance outside uint32'),('tolerance',0.0,'tolerance outside uint32')]:
        f=frame();f['config']=dict(DEFAULT);f['config'][name]=value;add(f,msg)
    add(altered(['updates'],[DEFAULT]*17),'expected at most 16 config updates')
    add(altered(['a'],[item()]*257),'expected at most 256 descriptors');add(altered(['b'],None),'expected at most 256 descriptors')
    add(altered(['a'],[]),'score needs one descriptor on each side')
    add(altered(['a',0,'id'],[[0]*16]*65),'expected at most 64 path elements')
    add(altered(['a',0,'id'],[[0]*15]),'expected 16 UUID bytes');add(altered(['a',0,'id'],[[0]*17]),'expected 16 UUID bytes')
    for value in (-1,256,0.0,True,None):add(altered(['a',0,'id'],[[value]+[0]*15]),'byte outside uint8')
    add(altered(['a',0,'type'],[0]*1025),'expected at most 1024 wide units')
    for value in (-2147483649,2147483648,0.0,True):add(altered(['a',0,'type'],[value]),'integer outside int32')
    add(altered(['a',0,'position'],[0]),'expected two coordinates')
    add(altered(['a',0,'bbox'],{}),'unexpected fields')
    add(altered(['a',0,'bbox'],dict(origin=[0,0],size=[0])),'expected two sizes')
    add(altered(['a',0,'bbox'],dict(origin=[0,0],size=[9223372036854775808,0])),'integer outside int64')
    add(altered(['a',0,'props'],[dict(name=[],value=[])]*129),'expected at most 128 properties')
    add(altered(['a',0,'props'],[dict(name=[],value=[0]*4097)]),'expected at most 4096 bytes')
    add(altered(['a',0,'props'],[dict(name=[],value=[-1])]),'byte outside uint8')
    # Precise arithmetic refusal, including source paths that still score before
    # filtering by an unreachable or NaN similarity threshold.
    for origin,size,tolerance in (([0,0],[-9223372036854775808,0],0),([-2147483648,0],[-9223372036854775807,0],0),([2147483647,0],[9223372036854775807,0],1),([-2147483648,0],[-9223372036854775808,0],1)):
        f=frame();f['config']=dict(DEFAULT,tolerance=tolerance);f['a'][0]['bbox']=dict(origin=origin,size=size);f['b'][0]['bbox']=dict(origin=origin,size=[0,0]);add(f,'undefined bbox arithmetic')
    for threshold in ('7ff0000000000000','7ff80000000000aa'):
        f=frame();f['op']='reconcile';f['b'][0]['id']=[[1]*16];f['config']=dict(DEFAULT,threshold=threshold);f['a'][0]['bbox']=dict(origin=[0,0],size=[-9223372036854775808,0]);add(f,'undefined bbox arithmetic')
    # Aggregate descriptor budgets are distinct from each individual field limit.
    for budget in ('props','bytes','units'):
        f=frame();f['op']='reconcile';f['a']=[];f['b']=[]
        count=4097 if budget=='props' else 257 if budget=='bytes' else 1025
        for start in range(0,count,128):
            d=item();d['props']=[dict(name=[0]*1024 if budget=='units' else [],value=[0]*4096 if budget=='bytes' else []) for _ in range(min(128,count-start))];f['a'].append(d)
        add(f,'descriptor budget exceeded')
    for line in ('','[','{"x":1,"x":2}','{"x":1e1000}'):
        rows.append((line,dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))))
    for path in ('uuid','type','position','origin','size','name','value','tolerance','update-tolerance'):
        for token in ('0','-0','0.0','-0.0','0e0','1e0'):
            f=frame();expected=success();message='integer outside int32'
            if path=='uuid':f['a'][0]['id']=[['TOKEN']+[0]*15];message='byte outside uint8'
            elif path=='type':f['a'][0]['type']=['TOKEN'];f['b'][0]['type']=[0]
            elif path=='position':f['a'][0]['position']=['TOKEN',0]
            elif path=='origin':f['a'][0]['bbox']=dict(origin=['TOKEN',0],size=[0,0])
            elif path=='size':f['a'][0]['bbox']=dict(origin=[0,0],size=['TOKEN',0]);message='integer outside int64'
            elif path in ('name','value'):
                f['a'][0]['props']=[dict(name=['TOKEN'] if path=='name' else [],value=['TOKEN'] if path=='value' else [])];f['b'][0]['props']=[dict(name=[0] if path=='name' else [],value=[0] if path=='value' else [])];expected=success('3ff0000000000000');message='byte outside uint8' if path=='value' else message
            else:
                c=dict(DEFAULT,tolerance='TOKEN');message='tolerance outside uint32'
                if path=='tolerance':f['config']=c
                else:f['updates']=[c];expected=success(configs=[DEFAULT,DEFAULT])
            case='raw-'+path+'-'+token;line=json.dumps(dict(unit=UNIT,case=case,input=f)).replace('"TOKEN"',token)
            reply=dict(unit=UNIT,case=case)
            if token in ('0','-0'):reply['result']=expected
            else:reply['error']=dict(kind='invalid_input',message=message)
            rows.append((line,reply))
    good=json.dumps(dict(unit=UNIT,case='followup',input=frame()));expected=dict(unit=UNIT,case='followup',result=success())
    return [pair for row in rows for pair in (row,(good,expected))]
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');p.add_argument('--dump-requests',type=Path);a=p.parse_args();rows=requests();text=''.join(r+'\n' for r,_ in rows)
    if a.dump_requests:a.dump_requests.write_text(text,encoding='utf8',newline='\n')
    proc=subprocess.run([str(Path(a.binary).resolve())],input=text,capture_output=True,text=True,check=True,timeout=120)
    replies=[json.loads(s) for s in proc.stdout.splitlines()];assert len(replies)==len(rows),(len(replies),len(rows))
    for (req,expected),actual in zip(rows,replies):assert actual==expected,(req,actual,expected)
    print(len(rows),'exact domain/raw/protocol/followup replies')
if __name__=='__main__':main()
