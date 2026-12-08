#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Conserve all string requests and distinguish exact results, refusals and real host gaps."""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import subprocess
import sys
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'port/oracle'))
import test_string_utilities_inputs as controls
UNIT=controls.UNIT
HOSTS={
    'wxUniChar::ToHi8bit assert host','hb_unicode_general_category host','hb_unicode_combining_class host',
    'wxRegEx Unicode/error host','wxString::ToCDouble underflow errno host','wxString::FromCDouble precision assert host',
    'wxCHECK NormalizeFileUri assert host','wxFileExists host','wxDirExists host',
}
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--oracle',required=True);p.add_argument('--rust',required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
    public=(ROOT/f'port/cases/{UNIT}.jsonl').read_text().splitlines();fixtures=(ROOT/'port/controls/string-utilities.jsonl').read_text().splitlines();blocked=(ROOT/'port/controls/string-utilities-blocked.jsonl').read_text().splitlines();requests=public+fixtures+blocked+[s for s,_ in controls.requests()]
    data=''.join(s+'\n' for s in requests).encode();(a.output/'requests.jsonl').write_bytes(data)
    seen=set()
    for line in public+fixtures+blocked:
        r=json.loads(line);key=(r['unit'],r['case']);assert key not in seen;seen.add(key)
    replies={};bindings={}
    for name,exe in [('cpp',a.oracle),('rust-native',a.rust)]:
        path=Path(exe).resolve();before=hashlib.sha256(path.read_bytes()).hexdigest();run=subprocess.run([str(path)],input=data,capture_output=True,timeout=240)
        (a.output/(name+'.jsonl')).write_bytes(run.stdout);(a.output/(name+'.stderr')).write_bytes(run.stderr)
        assert run.returncode==0,(name,run.returncode,run.stderr[-2000:]);assert hashlib.sha256(path.read_bytes()).hexdigest()==before
        values=[json.loads(s) for s in run.stdout.splitlines()];assert len(values)==len(requests),(name,'reply count',len(values),len(requests))
        for line,v in zip(public+fixtures+blocked,values):
            r=json.loads(line);assert (r['unit'],r['case'])==(v.get('unit'),v.get('case')),'identity/order'
        if name=='cpp':assert all('result' in v for v in values[:len(public)]),'public source refusal'
        assert all(v.get('error',{}).get('kind')=='invalid_input' for v in values[len(public):len(public)+len(fixtures)]),(name,'fixture not refused')
        controls.check(values[len(public)+len(fixtures)+len(blocked):]);replies[name]=values;bindings[name]={'path':str(path),'sha256':before}
    counts=collections.Counter();failures=[];deferrals=[]
    expected_blocked={
        'clock-host':dict(kind='unported',unit=UNIT,upstream='wxDateTime::Now host'),
        'project-construction':dict(kind='unported',unit='common.application.ui.p031',upstream='PROJECT::PROJECT'),
    }
    for i,(line,cpp,rust) in enumerate(zip(requests,replies['cpp'],replies['rust-native'])):
        if len(public)+len(fixtures)<=i<len(public)+len(fixtures)+len(blocked):
            req=json.loads(line)
            if cpp==rust and rust.get('error')==expected_blocked[req['case']]:counts['harness_blocked']+=1
            else:failures.append(dict(request=line,cpp=cpp,rust=rust))
        elif rust.get('error',{}).get('kind')=='unported':
            error=rust['error']
            if 'result' in cpp and error.get('unit')==UNIT and error.get('upstream') in HOSTS:counts['deferred']+=1;deferrals.append(dict(request=line,error=error))
            elif 'result' in cpp and error.get('unit')=='libs.core.include.core.application.ui.p001' and error.get('upstream')=='wxOnAssert':counts['deferred']+=1;deferrals.append(dict(request=line,error=error))
            else:failures.append(dict(request=line,cpp=cpp,rust=rust))
        elif cpp==rust:counts['exact_result' if 'result' in cpp else 'exact_refusal']+=1
        else:failures.append(dict(request=line,cpp=cpp,rust=rust))
    summary=dict(public=len(public),controls=len(requests)-len(public),requests=len(requests),counts=counts,binary_bindings=bindings,deferrals=deferrals,failures=failures)
    (a.output/'summary.json').write_text(json.dumps(summary,indent=2)+'\n',encoding='utf-8');print(json.dumps({k:v for k,v in summary.items() if k not in ('failures','binary_bindings','deferrals')}));assert not failures,('parity failures',len(failures))
if __name__=='__main__':main()
