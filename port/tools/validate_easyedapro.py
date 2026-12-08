#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Complete stream conservation, defined error/mutation checks and exact deferral owners."""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import subprocess
import sys
ROOT=Path(__file__).resolve().parents[2]
UNITS=('common.io.easyedapro.application.pure.p001','common.io.easyedapro.application.thin.replacement.p001')
sys.path.insert(0,str(ROOT/'port/oracle'))
import test_easyedapro_inputs as controls
ALLOWED={('EASYEDAPRO::AnyMapToStringMap','common.io.easyedapro.application.ui.p001'),('EASYEDAPRO::V3_DOC_PARSER::V3_DOC_PARSER','common.io.easyedapro.application.ui.p001')}


def canonical(v):return json.dumps(v,sort_keys=True,separators=(',',':'),allow_nan=False)


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--oracle',required=True);p.add_argument('--rust',required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
    requests=[];seen=set()
    for unit in UNITS:
        for line in (ROOT/f'port/cases/{unit}.jsonl').read_text(encoding='utf-8').splitlines():
            r=json.loads(line);key=(r['unit'],r['case']);assert key not in seen;seen.add(key);requests.append(line)
    n_public=len(requests)
    requests+=(ROOT/'port/controls/easyedapro.jsonl').read_text(encoding='utf-8').splitlines();n_fixtures=len(requests)
    requests.extend(s for s,_ in controls.requests());text=''.join(s+'\n' for s in requests).encode();(a.output/'requests.jsonl').write_bytes(text)
    replies={};bindings={}
    for name,exe in [('cpp',a.oracle),('rust-native',a.rust)]:
        exe=Path(exe).resolve();before=hashlib.sha256(exe.read_bytes()).hexdigest();run=subprocess.run([str(exe)],input=text,capture_output=True,timeout=240)
        (a.output/(name+'.jsonl')).write_bytes(run.stdout);(a.output/(name+'.stderr')).write_bytes(run.stderr);assert run.returncode==0,(name,run.stderr[-1000:]);assert hashlib.sha256(exe.read_bytes()).hexdigest()==before
        values=[json.loads(s) for s in run.stdout.splitlines()];assert len(values)==len(requests),(name,'reply count')
        for r,v in zip(requests[:n_fixtures],values):
            r=json.loads(r);assert (r['unit'],r['case'])==(v.get('unit'),v.get('case')),'identity/order'
        assert all('result' in r or r.get('error',{}).get('kind')=='unported' for r in values[:n_public]),(name,'public harness refusal')
        for r in values[n_public:n_fixtures]:assert r.get('error',{}).get('kind')=='invalid_input',(name,'undefined fixture not refused',r)
        controls.check(values[n_fixtures:]);replies[name]=values;bindings[name]={'path':str(exe),'sha256':before}
    failures=[];counts=collections.Counter();exceptions=collections.Counter();owned=collections.Counter()
    for request,cpp,rust in zip(requests,replies['cpp'],replies['rust-native']):
        error=rust.get('error',{})
        if canonical(cpp)==canonical(rust):counts['exact_refusal' if 'error' in cpp else 'exact_result']+=1
        elif 'result' in cpp and error.get('kind')=='unported' and (error.get('upstream'),error.get('unit')) in ALLOWED:counts['deferred']+=1
        else:failures.append({'request':request,'cpp':cpp,'rust':rust})
        for step in cpp.get('result',{}).get('steps',[]):
            if step['exception']:exceptions[str(step['exception']['id'])]+=1
            else:owned[json.loads(request)['input']['kind']]+=1
    summary={'public':n_public,'controls':len(requests)-n_public,'requests':len(requests),'counts':counts,'native_json_exceptions':exceptions,'successful_conversions':owned,'binary_bindings':bindings,'failures':failures}
    (a.output/'summary.json').write_text(json.dumps(summary,indent=2),encoding='utf-8',newline='\n');print(json.dumps({k:v for k,v in summary.items() if k not in ('failures','binary_bindings')},sort_keys=True))
    assert len(owned)==14,'every converter needs a successful operation'
    if failures:raise SystemExit('EasyEDA Pro comparison failed; see summary.json')
if __name__=='__main__':main()
