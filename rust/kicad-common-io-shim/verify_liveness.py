#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Require target-runtime qualification of the narrow nontermination guard.

Reads the producer's verified, checksum-bound CTest log or the standalone build's
fresh probe report. Local wx3.2.9 evidence deliberately cannot pass this gate.
"""
import json
from pathlib import Path
import sys

def main():
    text=Path(sys.argv[1]).read_text()
    try:
        reports=[json.loads(text)]
    except json.JSONDecodeError:
        reports=[]
        for line in text.splitlines():
            try:
                value=json.loads(line)
            except json.JSONDecodeError:
                continue
            if isinstance(value,dict) and value.get('classification')=='harness_nontermination':
                reports.append(value)
    assert len(reports)==1,('missing or duplicate bounded liveness qualification',len(reports))
    r=reports[0]
    assert r['classification']=='harness_nontermination',r
    assert r['wx']=='3.2.4' and r['glibc']=='glibc 2.39',r
    probes=r['probes']
    assert [(p['kind'],p['bytes']) for p in probes]==[
        ('directory',''),('bom-file','efbbbfffffffffffffff'),
        ('bom-file','efbbbfffffffffffffff610a')],r
    for p in probes:
        assert p['returncode']==-9 and p['timeout_seconds']==0.25,p
        assert p['trace']=={'open_ok':True,'trace':[{'before_eof':False,'empty':True,'after_eof':False,'error':3}]*3},p
    print('Directory and BOM-file prefix nontermination guards qualified on target wx3.2.4/glibc2.39')
if __name__=='__main__':
    main()
