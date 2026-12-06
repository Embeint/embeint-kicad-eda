#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check every refusal followed by a successful request in each real process; save full replay."""
import argparse,json,hashlib,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
UNIT='libs.kimath.src.geometry.direction_45.application.ui.p001'
CONTROLS=ROOT/'port/oracle/fixtures/direction45-controls.jsonl'
def requests():
    for line in CONTROLS.read_text().splitlines():
        c=json.loads(line);yield c['request']
        yield dict(unit=UNIT,case=c['request']['case']+'-followup',input=dict(p0=[0,0],p1=[10,0]))
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--oracle');p.add_argument('--rust',required=True);p.add_argument('--replay-dir');a=p.parse_args()
    controls=[json.loads(l) for l in CONTROLS.read_text().splitlines()];q=list(requests());payload=''.join(json.dumps(r)+'\n' for r in q)
    programs=[('rust',str(Path(a.rust).resolve()))]+([('cpp',str(Path(a.oracle).resolve()))] if a.oracle else [])
    for name,binary in programs:
        r=subprocess.run([binary],input=payload,text=True,capture_output=True,check=True,timeout=120);out=[json.loads(l) for l in r.stdout.splitlines()];assert len(out)==len(q),(name,'reply count')
        for i,c in enumerate(controls):
            error=c.get('rust_unported',c['error']) if name=='rust' else c['error']
            assert out[2*i]==dict(unit=UNIT,case=c['request']['case'],error=error),(name,c,out[2*i])
            follow=out[2*i+1];assert follow['unit']==UNIT and follow['case']==q[2*i+1]['case'] and 'result' in follow
            assert follow['result']['points']==[[0,0],[10,0]]
    if a.replay_dir:
        directory=Path(a.replay_dir);directory.mkdir(parents=True,exist_ok=True)
        public=(ROOT/'port/cases'/(UNIT+'.jsonl')).read_text();stream=public+payload
        (directory/'requests.jsonl').write_text(stream,newline='\n');streams={}
        for name,binary in programs:
            r=subprocess.run([binary],input=stream,text=True,capture_output=True,check=True,timeout=180)
            lines=r.stdout.splitlines();assert len(lines)==len(stream.splitlines())
            (directory/(name+'-native.jsonl')).write_text(r.stdout,newline='\n');streams[name]=[json.loads(l) for l in lines]
        if 'cpp' in streams:
            compared=deferred=0;owners={}
            for r,c in zip(streams['rust'],streams['cpp']):
                assert r['unit']==c['unit']==UNIT and r['case']==c['case']
                if r.get('error',{}).get('kind')=='unported':
                    assert 'result' in c,(r,c)
                    owner=(r['error']['unit'],r['error']['upstream']);owners[str(owner)]=owners.get(str(owner),0)+1;deferred+=1
                else:assert r==c,(r,c);compared+=1
            report=dict(rows=len(streams['rust']),compared=compared,deferred=deferred,owners=owners,failures=0,controls=len(controls),successful_followups=len(controls),native_reply_sha256=hashlib.sha256((directory/'rust-native.jsonl').read_bytes()).hexdigest())
            (directory/'replay.json').write_text(json.dumps(report,indent=2)+'\n');print(report)
    print(f'{len(controls)} control outcomes and immediate successful followups pass on {len(programs)} processes')
if __name__=='__main__':main()
