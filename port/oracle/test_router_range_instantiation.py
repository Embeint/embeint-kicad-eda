#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Reproduce the native scalar const-Set defect without altering the pinned header."""
import argparse
from pathlib import Path
import subprocess
import tempfile

UNIT = "pcbnew.router.application.pure.p001"

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--source',type=Path,required=True);p.add_argument('--compiler',required=True);a=p.parse_args()
    with tempfile.TemporaryDirectory(prefix='router-range-') as directory:
        root=Path(directory)
        def compile(name,body):
            file=root/(name+'.cpp');file.write_text('#include <algorithm>\n#include "range.h"\n'+body,encoding='utf-8')
            return subprocess.run([a.compiler,'-std=c++20','-fno-fast-math','-ffp-contract=off','-I',str(a.source/'pcbnew/router'),'-c',str(file),'-o',str(root/(name+'.o'))],capture_output=True,text=True,timeout=30)
        for kind in ['int','double']:
            good=compile('grow-'+kind,'void test(){RANGE<'+kind+'> r;r.Grow(1);(void)r.MinV();(void)r.MaxV();}\n')
            assert good.returncode==0,good.stderr
            bad=compile('set-'+kind,'void test(){RANGE<'+kind+'> r;r.Set(1,2);}\n')
            assert bad.returncode!=0,'scalar const Set unexpectedly instantiated'
            assert any(token in bad.stderr for token in ['read-only','const','not assignable']),bad.stderr
        # The problem is scalar instantiation, not a claim that no possible T can
        # support a const assignment. This valid host type demonstrates that gap.
        host=compile('const-assignable','''
struct Host {
    mutable int value = 0;
    Host() = default;
    Host(int n):value(n){}
    const Host& operator=(const Host& rhs) const {value=rhs.value;return *this;}
};
void test(){RANGE<Host> r;r.Set(Host(1),Host(2));}
''')
        assert host.returncode==0,host.stderr
    print(UNIT+': int/double Grow compile; both scalar Set calls reject const mutation; const-assignable host control compiles')
if __name__=='__main__':main()
