#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Exact refusal, raw-protocol and immediate successful-followup checks."""
import argparse
import json
from pathlib import Path
import subprocess
FIXTURE = Path(__file__).resolve().parent / 'fixtures/report-severity-controls.jsonl'
UNIT = 'common.widgets.application.thin.replacement.p001'

def requests():
    controls=[json.loads(line) for line in FIXTURE.read_text(encoding='utf8').splitlines()]
    rows=[]
    for c in controls:
        rows.append((json.dumps(c['request']),dict(unit=UNIT,case=c['request']['case'],error=c['error'])))
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for line in ('', '[', '{"x":1,"x":2}', '{"x":1e1000}', '{"x":'+('9'*400)+'}'):
        rows.append((line,invalid))
    for token in ('1.0','-0.0','1e0','18446744073709551616','-9223372036854775809'):
        line='{"unit":"'+UNIT+'","case":"raw-number","input":{"mask":'+token+'}}'
        rows.append((line,dict(unit=UNIT,case='raw-number',error=dict(kind='invalid_input',message='mask outside int32'))))
    # Integer -0 is a defined int32 zero in the shared protocol; do not parse through float.
    line='{"unit":"'+UNIT+'","case":"negative-zero","input":{"mask":-0}}'
    rows.append((line,dict(unit=UNIT,case='negative-zero',result=dict(text='None'))))
    good=dict(unit=UNIT,case='followup',input=dict(mask=0x34))
    success=dict(unit=UNIT,case='followup',result=dict(text='Errors, Warnings, Exclusions'))
    return [pair for row in rows for pair in (row,(json.dumps(good),success))]

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('binary')
    p.add_argument('--dump-requests',type=Path)
    a=p.parse_args()
    rows=requests()
    text=''.join(req+'\n' for req,_ in rows)
    if a.dump_requests:
        a.dump_requests.write_text(text,encoding='utf8',newline='\n')
    proc=subprocess.run([str(Path(a.binary).resolve())],input=text,capture_output=True,text=True,check=True,timeout=120)
    replies=[json.loads(line) for line in proc.stdout.splitlines()]
    assert len(rows)==len(replies),(len(rows),len(replies))
    for (req,expected),actual in zip(rows,replies):
        assert actual==expected,(req,actual,expected)
    print(len(rows),'exact controls/protocol probes and immediate successes')
if __name__=='__main__':
    main()
