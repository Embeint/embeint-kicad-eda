#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Precise domain/protocol refusals with immediate genuine default-width successes."""
import argparse
import json
from pathlib import Path
import subprocess
UNIT='pcbnew.router.application.thin.replacement.p001'
def requests():
    rows=[]
    def add(v,message):
        r=dict(unit=UNIT,case='control-'+str(len(rows)),input=v)
        rows.append((json.dumps(r),dict(unit=UNIT,case=r['case'],error=dict(kind='invalid_input',message=message))))
    def action(a,message):add(dict(op='run',calls=[a]),message)
    add({},'expected string: op');add(dict(op='unknown'),'unknown operation')
    add(dict(op='run'),'unexpected or missing field');add(dict(op='run',calls=[],extra=1),'unexpected or missing field')
    for v in [None,{},[{}]*129]:add(dict(op='run',calls=v),'expected at most 128 calls')
    for v in [None,{},list(range(257))]:add(dict(op='run',calls=[],queries=v),'expected at most 256 queries')
    action({},'expected string: call');action(dict(call=1),'expected string: call');action(dict(call='unknown'),'unknown call')
    action(dict(call='track_width',value=0),'unexpected or missing field')
    action(dict(call='set_track_width'),'unexpected or missing field')
    for v in [None,True,1.,-2147483649,2147483648]:action(dict(call='set_track_width',value=v),'integer outside int32')
    action(dict(call='set_track_width_is_explicit',value=1),'expected bool')
    for v in [None,{},[0]*4097]:action(dict(call='set_clearance_source',value=v),'expected at most 4096 wide units')
    action(dict(call='set_clearance_source',value=[2147483648]),'integer outside int32')
    action(dict(call='paired_layer',value=True),'integer outside int32')
    action(dict(call='add_layer_pair',a=0),'unexpected or missing field')
    # Test each signed arithmetic refusal, preserving legal setters before the explicit calculation.
    for d,r,h,c in [(-2147483648,1,0,0),(2147483647,-1,0,0),
                    (2,0,-2147483648,0),(-2,0,2147483647,0),
                    (2,0,0,-2147483648),(-2,0,0,2147483647)]:
        calls=[dict(call='set_via_diameter',value=d),dict(call='set_via_drill',value=r),
               dict(call='set_diff_pair_hole_to_hole',value=h),dict(call='set_diff_pair_copper_to_hole',value=c),
               dict(call='effective_gap')]
        add(dict(op='run',calls=calls),'undefined effective via gap')
    invalid=dict(unit=None,case=None,error=dict(kind='invalid_request',message='invalid JSON or duplicate key'))
    for line in ['', '[', '{"x":1,"x":2}', '{"x":1e1000}', '{"x":'+('9'*400)+'}']:rows.append((line,invalid))
    good=json.dumps(dict(unit=UNIT,case='followup',input=dict(op='default_width')))
    success=dict(unit=UNIT,case='followup',result=dict(track_width=155000))
    return [pair for row in rows for pair in (row,(good,success))]
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('binary');p.add_argument('--dump-requests',type=Path);a=p.parse_args();rows=requests();text=''.join(r+'\n' for r,_ in rows)
    if a.dump_requests:a.dump_requests.write_text(text,encoding='utf8',newline='\n')
    proc=subprocess.run([str(Path(a.binary).resolve())],input=text,capture_output=True,text=True,check=True,timeout=120);replies=[json.loads(l) for l in proc.stdout.splitlines()];assert len(rows)==len(replies),(len(rows),len(replies))
    for (req,expected),actual in zip(rows,replies):assert actual==expected,(req,expected,actual)
    print(len(rows),'exact refusals and immediate successful followups')
if __name__=='__main__':main()
