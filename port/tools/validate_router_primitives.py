#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Complete router stream conservation, exact identities and explicit dependency owner."""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import subprocess
import sys
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'port/oracle'))
import test_router_primitives_inputs as controls
UNITS=(controls.PURE,controls.TIMER)
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--oracle',required=True);p.add_argument('--rust',required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
    public=[s for u in UNITS for s in (ROOT/f'port/cases/{u}.jsonl').read_text(encoding='utf-8').splitlines()]
    fixtures=(ROOT/'port/controls/router-primitives.jsonl').read_text(encoding='utf-8').splitlines();requests=public+fixtures+[s for s,_ in controls.requests()]
    data=''.join(s+'\n' for s in requests).encode();(a.output/'requests.jsonl').write_bytes(data)
    seen=set()
    for line in public+fixtures:
        r=json.loads(line);key=(r['unit'],r['case']);assert key not in seen;seen.add(key)
    replies={};bindings={}
    for name,exe in [('cpp',a.oracle),('rust-native',a.rust)]:
        path=Path(exe).resolve();before=hashlib.sha256(path.read_bytes()).hexdigest();run=subprocess.run([str(path)],input=data,capture_output=True,timeout=240)
        (a.output/(name+'.jsonl')).write_bytes(run.stdout);(a.output/(name+'.stderr')).write_bytes(run.stderr)
        assert run.returncode==0,(name,run.returncode,run.stderr[-2000:]);assert hashlib.sha256(path.read_bytes()).hexdigest()==before
        values=[json.loads(s) for s in run.stdout.splitlines()];assert len(values)==len(requests),(name,'reply count',len(values),len(requests))
        for line,v in zip(public+fixtures,values):
            r=json.loads(line);assert (r['unit'],r['case'])==(v.get('unit'),v.get('case')),'identity/order'
        assert all('result' in v or v.get('error',{}).get('kind')=='unported' for v in values[:len(public)]),(name,'public harness refusal')
        assert all(v.get('error',{}).get('kind')=='invalid_input' for v in values[len(public):len(public)+len(fixtures)]),(name,'fixture not refused')
        controls.check(values[len(public)+len(fixtures):]);replies[name]=values;bindings[name]={'path':str(path),'sha256':before}
    counts=collections.Counter();failures=[]
    for line,cpp,rust in zip(requests,replies['cpp'],replies['rust-native']):
        if cpp==rust:counts['exact_result' if 'result' in cpp else 'exact_refusal']+=1
        elif 'result' in cpp and rust.get('error')==dict(kind='unported',unit='pcbnew.router.application.ui.p015',upstream='PNS::MOUSE_TRAIL_TRACER::MOUSE_TRAIL_TRACER') and json.loads(line)['input']['kind']=='mouse':counts['deferred']+=1
        else:failures.append(dict(request=line,cpp=cpp,rust=rust))
    summary=dict(public=len(public),controls=len(requests)-len(public),requests=len(requests),counts=counts,binary_bindings=bindings,failures=failures)
    (a.output/'summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8');print(json.dumps({k:v for k,v in summary.items() if k not in ('failures','binary_bindings')}))
    assert not failures,('parity failures',len(failures))
if __name__=='__main__':main()
