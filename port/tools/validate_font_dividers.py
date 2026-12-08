#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Execute every glyph, solver fixture and refusal/control, with binary bindings and no deferrals."""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'port/oracle'))
import test_font_dividers_inputs as controls


def canonical(value):
    return json.dumps(value,sort_keys=True,separators=(',',':'),ensure_ascii=True,allow_nan=False)


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--oracle',required=True);p.add_argument('--rust',required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
    requests=[];seen=set()
    for n in range(2,35):
        for line in (ROOT/f'port/cases/common.application.pure.p{n:03}.jsonl').read_text(encoding='utf-8').splitlines():
            r=json.loads(line);identity=(r['unit'],r['case']);assert identity not in seen;seen.add(identity);requests.append(line)
    n_public=len(requests)
    generated=(ROOT/'port/controls/font-dividers.jsonl').read_text(encoding='utf-8').splitlines()
    requests+=generated
    n_generated=len(requests)
    requests.extend(line for line,_,_ in controls.requests())
    text=''.join(line+'\n' for line in requests).encode();(a.output/'requests.jsonl').write_bytes(text)
    replies={};bindings={}
    for name,exe in [('cpp',a.oracle),('rust-native',a.rust)]:
        binary=Path(exe).resolve();before=hashlib.sha256(binary.read_bytes()).hexdigest()
        run=subprocess.run([str(binary)],input=text,capture_output=True,timeout=240)
        (a.output/(name+'.jsonl')).write_bytes(run.stdout);(a.output/(name+'.stderr')).write_bytes(run.stderr)
        assert run.returncode==0,(name,run.returncode,run.stderr[-1000:])
        assert hashlib.sha256(binary.read_bytes()).hexdigest()==before,'executed binary changed'
        bindings[name]={'path':str(binary),'sha256':before,'bytes':binary.stat().st_size}
        values=[json.loads(line) for line in run.stdout.splitlines()];assert len(values)==len(requests),(name,'missing/extra replies')
        for request,reply in zip(requests[:n_generated],values):
            r=json.loads(request);assert (reply.get('unit'),reply.get('case'))==(r['unit'],r['case']),'identity/order'
        assert all('result' in reply for reply in values[:n_public]),(name,'public refusal or deferral')
        for request,reply in zip(generated,values[n_public:n_generated]):
            r=json.loads(request);expected='result' if r['case'].endswith('-followup') or r['case'] in ('unsorted-unreached','nan-unreached') else 'invalid_input'
            assert reply.get('error',{}).get('kind','result')==expected,(name,r,reply)
            if r['case'].endswith('-followup'):assert reply['result']['dividers'],'unsuccessful followup'
            if r['case'].endswith('-unreached'):assert reply['result']=={'dividers':[]},'early return changed'
        controls.check(values[n_generated:])
        # Exhaustive native table traversal: each glyph occurs once, in order.
        glyphs=[]
        for request,reply in zip(requests[:n_public],values):
            r=json.loads(request)
            if r['input']['op']=='font' and r['input']['count']:
                assert reply['result']['start']==len(glyphs),'glyph omission/reordering'
                assert len(reply['result']['glyphs'])==r['input']['count']
                glyphs.extend(reply['result']['glyphs'])
        manifest=json.loads((ROOT/'rust/kicad-include-pure-p005/newstroke-manifest.json').read_text(encoding='utf-8'))
        assert len(glyphs)==manifest['glyphs']
        assert hashlib.sha256(b''.join(v.encode('ascii')+b'\0' for v in glyphs)).hexdigest()==manifest['payload_sha256']
        replies[name]=values
    mismatches=[{'request':r,'cpp':x,'rust':y} for r,x,y in zip(requests,replies['cpp'],replies['rust-native']) if canonical(x)!=canonical(y)]
    counts=collections.Counter(v.get('error',{}).get('kind','result') for v in replies['cpp'])
    summary={'public_requests':n_public,'controls':len(requests)-n_public,'requests':len(requests),'glyphs':manifest['glyphs'],'counts':counts,'binary_bindings':bindings,'failures':mismatches,
             'successful_solver_requests':sum(bool(v.get('result',{}).get('dividers')) for v in replies['cpp'][:n_public]),
             'returned_pair_legs':sum(int(d[side][2]!='0000000000000000') for v in replies['cpp'][:n_public] for d in v.get('result',{}).get('dividers',[]) for side in ['top','bottom'])}
    (a.output/'summary.json').write_text(json.dumps(summary,indent=2),encoding='utf-8',newline='\n')
    print(json.dumps({k:v for k,v in summary.items() if k not in ('binary_bindings','failures')},sort_keys=True))
    assert summary['successful_solver_requests']>100 and summary['returned_pair_legs']>100
    if mismatches:raise SystemExit('font/divider comparison failed; see summary.json')


if __name__=='__main__':main()
