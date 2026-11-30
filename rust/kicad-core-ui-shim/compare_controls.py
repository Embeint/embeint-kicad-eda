#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Controls never enter the successful public corpus.

Each control of port/oracle/fixtures/core-ui-headers-p001-controls.jsonl is a request the C++
adapter must refuse with exactly the recorded error, and so must Rust with either assertion host:
a malformed request, an undefined input (a float-to-int conversion out of range, a wrap loop that
never terminates, an invalidated or dangling iterator, a dereferenced or erased end position, a
null wxWindow or uni_iter) or a harness limit (including a uni_iter ordering across two strings,
whose C++ result is unspecified). No control reaches a wx assertion before its refusal. With --rust only, the Rust side is checked alone.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.core.include.core.application.ui.p001'
FIXTURE = ROOT / 'port/oracle/fixtures/core-ui-headers-p001-controls.jsonl'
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
                           timeout=600)
        out = [json.loads(s) for s in r.stdout.splitlines()]
        assert len(out) == len(controls), (binary, len(out))
        for control, reply in zip(controls, out):
            assert reply == expected(control), (binary, control['request']['case'], reply)
    kinds = {}
    for c in controls:
        message = c['error']['message']
        if message.startswith('undefined:'):
            key = 'undefined'
        elif message.startswith('harness limit:'):
            key = 'harness limit'
        else:
            key = 'malformed'
        kinds[key] = kinds.get(key, 0) + 1
    print(f'{len(controls)} controls checked on {len(programs)} program(s):',
          dict(sorted(kinds.items())))


if __name__ == '__main__':
    main()
