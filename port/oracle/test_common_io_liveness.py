#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Qualify the narrow harness nontermination guard on the actual wx runtime.

An isolated genuine helper process must remain live for 0.25s after three
observed read-error/non-EOF transitions. Kill only this Popen-owned process,
reap it and retain its PID/status and trace. Returning is a failing guard test.
"""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('probe')
    p.add_argument('--report',type=Path)
    args=p.parse_args()
    with tempfile.TemporaryDirectory(prefix='kicad-common-io-liveness-') as directory:
        trace=json.loads(subprocess.check_output([args.probe,'trace',directory],text=True,timeout=5))
        assert trace=={'open_ok':True,'trace':[{'before_eof':False,'empty':True,'after_eof':False,'error':3}]*3},trace
        child=subprocess.Popen([args.probe,'loop',directory],stdout=subprocess.PIPE,stderr=subprocess.PIPE)
        pid=child.pid
        try:
            stdout,stderr=child.communicate(timeout=0.25)
        except subprocess.TimeoutExpired:
            child.kill()
            stdout,stderr=child.communicate(timeout=5)
        else:
            raise AssertionError(('target helper returned; narrow guard is not qualified',child.returncode,stdout,stderr))
        report={'classification':'harness_nontermination','pid':pid,'timeout_seconds':0.25,
                'returncode':child.returncode,'trace':trace,'stdout':stdout.decode(),'stderr':stderr.decode(),
                'wx':subprocess.check_output(['wx-config','--version'],text=True).strip(),
                'glibc':subprocess.check_output(['getconf','GNU_LIBC_VERSION'],text=True).strip()}
        if args.report:
            args.report.write_text(json.dumps(report,indent=2)+'\n')
        print(json.dumps(report))
if __name__=='__main__':
    main()
