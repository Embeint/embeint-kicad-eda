#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Precise PADS refusal and raw protocol controls, each followed by a genuine success."""
import argparse,json,subprocess
from pathlib import Path
UNIT='common.io.pads.application.pure.p001'
def requests():
    rows=[]
    def add(inp,message):
        req=dict(unit=UNIT,case='control-'+str(len(rows)),input=inp)
        rows.append((json.dumps(req),dict(unit=UNIT,case=req['case'],error=dict(kind='invalid_input',message=message))))
    add({},'unexpected fields');add({'ops':None},'expected at most 1024 operations');add({'ops':[{}]*1025},'expected at most 1024 operations')
    for operation,msg in [({},'expected operation'),({'op':'wat'},'unknown operation'),({'op':'state','x':1},'unexpected fields'),
        ({'op':'base','unit':2147483648},'unit outside int32'),({'op':'base','unit':-2147483649},'unit outside int32'),({'op':'base','unit':1.0},'unit outside int32'),
        ({'op':'basic','enabled':1},'expected boolean'),({'op':'map','name':'abc'},'expected byte array of at most 16384'),
        ({'op':'map','name':[0]*16385},'expected byte array of at most 16384'),
        *[({'op':'map','name':[v]},'byte outside uint8') for v in (-1,256,1.0,None,True)],
        *[({'op':'scale','bits':v},'expected 16 hex float bits') for v in (None,'','x'*16,'0'*15,'0'*17,1)]]:
        add({'ops':[operation]},msg)
    for h in ('7ff0000000000000','fff0000000000000','7ff80000000000aa','fff00000000000bb','7fefffffffffffff','43e0000000000000','c3e0000000000001'):
        add({'ops':[{'op':'basic','enabled':True},{'op':'scale','bits':'3ff0000000000000'},{'op':'convert','bits':h}]},'rounded conversion outside int64')
    for h in ('7ff0000000000000','7ff80000000000aa','7fefffffffffffff'):
        add({'ops':[{'op':'scale','bits':h},{'op':'basic','enabled':True},{'op':'convert','bits':'3ff0000000000000'}]},'rounded conversion outside int64')
    for line in ('','[','{"x":1,"x":2}','{"x":1e1000}'):
        rows.append((line,dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))))
    # Keep numeric spellings raw: json.dumps(-0) would erase the regression.
    # Every byte-input path must accept integer -0, reject floating spellings,
    # and preserve the inclusive uint8 endpoints without narrowing other values.
    state=dict(unit=0,basic=False,basic_scale='3fe5555555555555',depth=0,override=False)
    for path in ('map.name','add.name','add.field','header.text','code.text','push.text'):
        tag,field=path.split('.')
        for token in ('0','-0','255','-1','256','0.0','-0.0','0e0','1e0'):
            operation=dict(op=tag)
            if tag=='add':operation.update(name=[120],field=[88])
            operation[field]=['BYTE_TOKEN']
            ops=[operation]+([dict(op='mappings')] if tag=='add' else [])
            case='raw-byte-'+path+'-'+token
            req=dict(unit=UNIT,case=case,input=dict(ops=ops))
            line=json.dumps(req).replace('"BYTE_TOKEN"',token)
            if token in ('0','-0','255'):
                byte=0 if token=='-0' else int(token)
                out={}
                if tag=='map':out=dict(field=[byte],reference=False,value=False,footprint=False,standard=False)
                elif tag=='header':out=dict(recognized=False)
                elif tag=='code':out=dict(parsed=None)
                elif tag=='push':out=dict(pushed=False)
                steps=[dict(out,state=state)]
                if tag=='add':steps.append(dict(mappings=[[[byte],[88]]] if field=='name' else [[[120],[byte]]],state=state))
                expected=dict(unit=UNIT,case=case,result=dict(steps=steps))
            else:expected=dict(unit=UNIT,case=case,error=dict(kind='invalid_input',message='byte outside uint8'))
            rows.append((line,expected))
    good=dict(unit=UNIT,case='followup',input={'ops':[{'op':'convert','bits':'3ff0000000000000'}]})
    expected=dict(unit=UNIT,case='followup',result={'steps':[{'coordinate':25400,'size':25400,'state':{'unit':0,'basic':False,'basic_scale':'3fe5555555555555','depth':0,'override':False}}]})
    return [pair for row in rows for pair in (row,(json.dumps(good),expected))]
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');p.add_argument('--dump-requests',type=Path);a=p.parse_args();rows=requests();text=''.join(r+'\n' for r,_ in rows)
    if a.dump_requests:a.dump_requests.write_text(text,encoding='utf8',newline='\n')
    proc=subprocess.run([str(Path(a.binary).resolve())],input=text,capture_output=True,text=True,check=True,timeout=120)
    replies=[json.loads(line) for line in proc.stdout.splitlines()];assert len(rows)==len(replies),(len(rows),len(replies))
    for (req,expected),actual in zip(rows,replies):assert actual==expected,(req,actual,expected)
    print(len(rows),'exact refusal/raw-byte/protocol and immediate success replies')
if __name__=='__main__':main()
