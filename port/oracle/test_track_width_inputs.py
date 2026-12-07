#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Malformed-input refusals plus immediate event-registration followups."""
import argparse,json,subprocess
from pathlib import Path
UNIT='common.application.pure.p035'
FIXTURE=Path(__file__).resolve().parent/'fixtures/track-width-controls.jsonl'
def requests():
    rows=[]
    for c in map(json.loads,FIXTURE.read_text().splitlines()):
        rows.append((json.dumps(c['request']),dict(unit=UNIT,case=c['request']['case'],error=c['error'])))
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for raw in ['', '[', '{"x":1,"x":2}', '{"x":1e1000}', '{"x":'+('9'*400)+'}']:rows.append((raw,invalid))
    # Raw JSON floats and -0 do not substitute for binary64 bit strings.
    for raw in ['-0','1e0','1.0','18446744073709551616']:
        req='{"unit":"'+UNIT+'","case":"raw-float","input":{"op":"current","x":'+raw+',"thickness":"3ff0000000000000","delta":"3ff0000000000000","internal":false}}'
        rows.append((req,dict(unit=UNIT,case='raw-float',error=dict(kind='invalid_input',message='expected 16 hex float bits'))))
    for req,expected in [(dict(unit=UNIT,case='bad-envelope',input=[]),dict(kind='invalid_request',message='expected unit, case, input object')),(dict(unit='not-a-unit',case='bad-unit',input={}),dict(kind='unknown_unit',message='unit has no registered shim'))]:
        rows.append((json.dumps(req),dict(unit=req['unit'],case=req['case'],error=expected)))
    names=['EDA_EVT_UNITS_CHANGED','EDA_LANG_CHANGED','EDA_EVT_SHOW_ERROR_INFOBAR','EDA_EVT_SHOW_WARNING_INFOBAR']
    good=dict(unit=UNIT,case='followup',input=dict(op='events'))
    success=dict(unit=UNIT,case='followup',result=dict(names=names,equality=[a==b for a in range(4) for b in range(4)]))
    return [pair for row in rows for pair in [row,(json.dumps(good),success)]]
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');p.add_argument('--dump-requests',type=Path);a=p.parse_args();rows=requests()
    text=''.join(req+'\n' for req,_ in rows)
    if a.dump_requests:a.dump_requests.write_text(text,newline='\n')
    proc=subprocess.run([str(Path(a.binary).resolve())],input=text,capture_output=True,text=True,check=True,timeout=120)
    replies=list(map(json.loads,proc.stdout.splitlines()));assert len(rows)==len(replies)
    for (req,expected),actual in zip(rows,replies):assert actual==expected,(req,actual,expected)
    print(len(rows),'exact controls/protocol probes and immediate successes')
if __name__=='__main__':main()
