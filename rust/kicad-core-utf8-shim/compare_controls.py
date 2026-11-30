#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Controls never enter the successful public corpus.

Each control of libs.core.application.ui.p001 is a malformed request or a request beyond the
harness bounds (4096 bytes, units or code points, a stream width or buffer capacity beyond 4096):
every evaluation of libs/core/utf8.cpp the requests can express is defined, so there is no
undefined-behaviour control. The C++ adapter must refuse each one with exactly the recorded error
before the real call, and so must Rust, with either assertion host. With --rust only, the Rust
side is checked alone.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.core.application.ui.p001'
FIXTURE = ROOT / 'port/oracle/fixtures/core-utf8-p001-controls.jsonl'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'


def expected(control):
    return {'unit': control['request']['unit'], 'case': control['request']['case'],
            'error': control['error']}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--oracle')
    parser.add_argument('--rust', required=True)
    args = parser.parse_args()
    controls = [json.loads(s) for s in FIXTURE.read_text(encoding='utf-8').splitlines()]
    public = {json.loads(s)['case'] for s in CASES.read_text(encoding='utf-8').splitlines()}
    names = [c['request']['case'] for c in controls]
    assert len(set(names)) == len(names), 'duplicate control case'
    assert not public & set(names), sorted(public & set(names))
    requests = ''.join(json.dumps(c['request']) + '\n' for c in controls)
    programs = [[args.rust], [args.rust, '--assert-host=returning']]
    programs += [[args.oracle]] if args.oracle else []
    for binary in programs:
        r = subprocess.run(binary, input=requests, text=True, capture_output=True, check=True,
                           timeout=120)
        out = [json.loads(s) for s in r.stdout.splitlines()]
        assert len(out) == len(controls), (binary, len(out))
        for control, reply in zip(controls, out):
            assert reply == expected(control), (binary, control['request'], reply)
    kinds = {}
    for c in controls:
        message = c['error']['message']
        key = 'harness limit' if any(w in c['request']['case'] for w in ('long', 'high', 'low')) \
            else 'malformed'
        kinds[key] = kinds.get(key, 0) + 1
    print(f'{len(controls)} controls checked on {len(programs)} program(s):',
          dict(sorted(kinds.items())))


if __name__ == '__main__':
    main()
