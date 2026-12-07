#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Execute the complete stream, preserving earlier source deferrals on separate UB controls."""
import argparse,hashlib,json,subprocess
from pathlib import Path
from generate_cases import CASES,CONTROLS,UNIT,followup
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--oracle');p.add_argument('--rust',required=True);p.add_argument('--replay-dir',required=True);a=p.parse_args()
    public=[json.loads(x) for x in CASES.read_text().splitlines()];controls=[json.loads(x) for x in CONTROLS.read_text().splitlines()]
    q=list(public)
    for c in controls:q.extend([c['request'],followup(c['request']['case'])])
    payload=''.join(json.dumps(x,separators=(',',':'))+'\n' for x in q)
    out=Path(a.replay_dir);out.mkdir(parents=True,exist_ok=True);(out/'requests.jsonl').write_text(payload,newline='\n')
    streams={}
    for name,binary in [('rust',a.rust)]+([('cpp',a.oracle)] if a.oracle else []):
        r=subprocess.run([str(Path(binary).resolve())],input=payload,text=True,capture_output=True,check=True,timeout=180)
        (out/(name+'-native.jsonl')).write_text(r.stdout,newline='\n');(out/(name+'-stderr.txt')).write_text(r.stderr)
        rows=[json.loads(x) for x in r.stdout.splitlines()];assert len(rows)==len(q),(name,'reply count')
        for request,reply in zip(q,rows):assert request['unit']==reply['unit']==UNIT and request['case']==reply['case']
        for i,c in enumerate(controls):
            n=len(public)+2*i;expected=c.get('rust_unported',c['error']) if name=='rust' else c['error']
            assert rows[n].get('error')==expected,(name,c,rows[n]);assert 'result' in rows[n+1],(name,'followup',rows[n+1])
        streams[name]=rows
    if 'cpp' in streams:
        compared=deferred=after_deferred=0;owners={}
        for i,(r,c) in enumerate(zip(streams['rust'],streams['cpp'])):
            if i>=len(public) and (i-len(public))%2==0 and 'rust_unported' in controls[(i-len(public))//2]:
                after_deferred+=1;continue
            if r.get('error',{}).get('kind')=='unported':
                assert 'result' in c,(r,c);deferred+=1;k=str((r['error']['unit'],r['error']['upstream']));owners[k]=owners.get(k,0)+1
            else:assert r==c,(q[i],r,c);compared+=1
        report=dict(rows=len(q),compared=compared,deferred=deferred,after_deferred_controls=after_deferred,failures=0,controls=len(controls),successful_followups=len(controls),owners=owners,native_reply_sha256=hashlib.sha256((out/'rust-native.jsonl').read_bytes()).hexdigest())
        (out/'replay.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
    print(f'{len(controls)} exact control outcomes and immediate successful followups pass on {len(streams)} processes')
if __name__=='__main__':main()
