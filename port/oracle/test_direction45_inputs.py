#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Actual-process UBSan preflight refusal, genuine continuation and stdin containment checks."""
import json,subprocess,sys
UNIT='libs.kimath.src.geometry.direction_45.application.ui.p001'
def main():
    requests=[]
    for i,pair in enumerate([([-2147483648,0],[2147483647,0]),([0,0],[-2147483648,0]),([0,0],[0,-2147483648])]):
        requests.append(dict(unit=UNIT,case=f'refuse-{i}',input=dict(p0=pair[0],p1=pair[1])))
        requests.append(dict(unit=UNIT,case=f'followup-{i}',input=dict(p0=[0,0],p1=[10,0])))
    requests.append(dict(unit=UNIT,case='unknown-mode',input=dict(p0=[0,0],p1=[20,10],mode=2147483647)))
    r=subprocess.run([sys.argv[1]],input=''.join(json.dumps(q)+'\n' for q in requests),text=True,capture_output=True,check=True,timeout=30)
    replies=[json.loads(l) for l in r.stdout.splitlines()];assert len(replies)==len(requests)
    for q,r in zip(requests,replies):
        assert r['unit']==UNIT and r['case']==q['case']
        if q['case'].startswith('refuse'):
            assert r['error']==dict(kind='invalid_input',message='undefined initial trace operation')
        elif q['case'].startswith('followup'):assert r['result']['points']==[[0,0],[10,0]]
        else:assert r['result']['points']==[]
    print('three genuine preflight refusals, immediate successful followups and unknown-mode continuation pass')
if __name__=='__main__':main()
