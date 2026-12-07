#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Precise vertex refusals and a genuine immediate Morton-code success."""
import argparse,json,subprocess
from pathlib import Path
FIXTURE=Path(__file__).resolve().parent/'fixtures/vertex-set-source-controls.jsonl'
UNIT='libs.kimath.src.geometry.vertex_set.application.pure.p001'
def main():
 p=argparse.ArgumentParser();p.add_argument('binary');a=p.parse_args()
 controls=[json.loads(x) for x in FIXTURE.read_text().splitlines()]
 state={'vertices':[],'parents':[{'bbox':{'origin':[0,0],'size':[1,1],'valid':True},'simplification':0,'owned':[],'valid':False,'index':[]}]}
 good={'unit':UNIT,'case':'immediate-success','input':{'parents':[{'level':0,'bbox':[0,0,1,1]}],'vertices':[],'steps':[{'op':'z_order','x':'0000000000000000','y':'0000000000000000'}]}}
 success={'unit':UNIT,'case':'immediate-success','result':{'steps':[{'answer':0,'state':state}],'state':state}}
 rows=[]
 for c in controls:rows.extend([(c['request'],{'unit':UNIT,'case':c['request']['case'],'error':c['error']}),(good,success)])
 proc=subprocess.run([str(Path(a.binary).resolve())],input=''.join(json.dumps(q)+'\n' for q,_ in rows),capture_output=True,text=True,check=True,timeout=60)
 replies=[json.loads(x) for x in proc.stdout.splitlines()];assert len(replies)==len(rows)
 for (q,expected),r in zip(rows,replies):assert r==expected,(q,r,expected)
 print(len(controls),'precise refusals and genuine immediate source successes pass')
if __name__=='__main__':main()
