#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Execute all six corpora and protocol controls without dropping any request."""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT=Path(__file__).resolve().parents[2]
CASES=(
    'port/cases/common.application.thin.replacement.p001.jsonl',
    'port/cases/common.io.easyeda.application.thin.replacement.p001.jsonl',
    'port/cases/common.io.easyeda.application.pure.p001.jsonl',
    'port/cases/common.io.pads.application.thin.replacement.p001.jsonl',
    'port/cases/common.io.application.thin.replacement.p001.jsonl',
    'port/cases/include.git.application.pure.p001.jsonl',
)
REFUSALS=(
    "port/controls/common.application.thin.replacement.p001.jsonl",
    "port/controls/common.io.easyeda.application.thin.replacement.p001.jsonl",
)
DEFERRALS={
    ('AlphabeticFromIndex','common.application.ui.p023'),
    ('wxString::ToCDouble extended native conversion host','common.io.easyeda.application.thin.replacement.p001'),
    ('wxString::ToCDouble underflow errno host','common.io.easyeda.application.thin.replacement.p001'),
}
sys.path.insert(0,str(ROOT/'port/oracle'))
import test_common_io_bucket_inputs as controls

def canonical(value):
    # Preserve bool-vs-integer distinctions; Python's ordinary equality does not.
    return json.dumps(value,sort_keys=True,separators=(',',':'),ensure_ascii=True,allow_nan=False)

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--oracle',required=True);p.add_argument('--rust',required=True)
    p.add_argument('--output',type=Path,required=True);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=True)
    requests=[];identities=[];seen=set()
    for path in CASES:
        for line in (ROOT/path).read_text().splitlines():
            request=json.loads(line);identity=(request['unit'],request['case'])
            assert identity not in seen, 'duplicate corpus identity'
            seen.add(identity)
            requests.append(line);identities.append(identity)
    n_public=len(requests);control_rows=[]
    for path in REFUSALS:
        for line in (ROOT/path).read_text(encoding='utf8').splitlines():
            entry=json.loads(line)
            control_rows.append((json.dumps(entry['request']),entry['expected']))
    control_rows.extend(controls.requests())
    requests.extend(line for line,_ in control_rows)
    identities.extend((v['unit'],v['case']) for _,v in control_rows)
    text=''.join(line+'\n' for line in requests)
    (a.output/'requests.jsonl').write_text(text,encoding='utf8',newline='\n')
    (a.output/'controls.jsonl').write_text(''.join(line+'\n' for line,_ in control_rows),encoding='utf8',newline='\n')
    replies={};bindings={}
    for name,binary in [('cpp',a.oracle),('rust-native',a.rust)]:
        binary=Path(binary).resolve()
        before=hashlib.sha256(binary.read_bytes()).hexdigest()
        run=subprocess.run([str(binary)],input=text.encode(),capture_output=True,timeout=240)
        (a.output/(name+'.jsonl')).write_bytes(run.stdout);(a.output/(name+'.stderr')).write_bytes(run.stderr)
        assert run.returncode==0, (name,run.returncode,run.stderr[-1000:])
        assert hashlib.sha256(binary.read_bytes()).hexdigest()==before, 'executed binary changed'
        bindings[name]={'path':str(binary),'sha256':before,'bytes':binary.stat().st_size}
        values=[json.loads(line) for line in run.stdout.splitlines()]
        assert len(values)==len(requests),(name,'missing/extra replies',len(values),len(requests))
        for expected,actual in zip(identities,values):
            assert (actual.get('unit'),actual.get('case'))==expected,(name,'identity/order',expected,actual)
        for (_,expected),actual in zip(control_rows,values[n_public:]):
            assert canonical(expected)==canonical(actual),(name,expected,actual)
        replies[name]=values
    counts=collections.Counter();units={};failures=[]
    for request,cpp,rust in zip(requests,replies['cpp'],replies['rust-native']):
        unit=rust.get('unit');unit_counts=units.setdefault(str(unit),collections.Counter())
        if canonical(cpp)==canonical(rust):
            kind='exact_refusal' if 'error' in cpp else 'exact_result'
        elif (e:=rust.get('error',{})).get('kind')=='unported' and 'result' in cpp and (e.get('upstream'),e.get('unit')) in DEFERRALS:
            kind='deferred'
        else:
            kind='failure';failures.append({'request':request,'cpp':cpp,'rust':rust})
        counts[kind]+=1;unit_counts[kind]+=1
    summary={'public_requests':n_public,'control_requests':len(control_rows),'total_requests':len(requests),
             'counts':counts,'units':units,'binary_bindings':bindings,'failures':failures}
    (a.output/'summary.json').write_text(json.dumps(summary,indent=2),encoding='utf8',newline='\n')
    print(json.dumps({k:v for k,v in summary.items() if k not in ('failures','units','binary_bindings')},sort_keys=True))
    if failures: raise SystemExit('Bucket comparison failed; see preserved summary.json')
if __name__=='__main__': main()
