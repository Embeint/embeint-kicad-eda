#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Genuine source refusals and immediate successful construction followups."""
import argparse,json,subprocess
from pathlib import Path
UNIT='common.preview_items.application.pure.p001'
def main():
 p=argparse.ArgumentParser(description=__doc__);p.add_argument('--oracle',required=True);a=p.parse_args()
 requests=[];expected=[]
 for line in (Path(__file__).parent/'fixtures/bezier-manager-controls.jsonl').read_text().splitlines():
  c=json.loads(line);r=c['request'];requests.append(r);expected.append(dict(unit=UNIT,case=r['case'],error=c['error']))
  r=dict(unit=UNIT,case=r['case']+'-followup',input=dict(steps=[]));requests.append(r);expected.append(dict(unit=UNIT,case=r['case'],result=dict(initial=dict(step=0,changed=False,last=[0,0],points=[[0,0]]*4,complete=False,reset=True),states=[])))
 r=subprocess.run([a.oracle],input=''.join(json.dumps(x)+'\n' for x in requests),text=True,capture_output=True,check=True,timeout=60)
 rows=[json.loads(x) for x in r.stdout.splitlines()];assert rows==expected,[(a,b) for a,b in zip(rows,expected) if a!=b][:5]
 print(len(rows),'real source refusal/continuation probes pass')
if __name__=='__main__':main()
