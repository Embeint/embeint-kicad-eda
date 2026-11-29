#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Controls never enter the successful public corpus.

Each control is a request the common.application.pure.p001 adapters refuse: a LOCALE_IO history
whose evaluation is undefined (a null reply to the constructor's setlocale query), one the
request cannot express (a destruction with no live object, a reply script too short for the
calls made), or a malformed input (classified by generate_cases.py). The C++ adapter must refuse
it with exactly the recorded error, and so must Rust. With --rust only, the Rust side is checked
alone.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'common.application.pure.p001'
FIXTURE = ROOT / 'port/oracle/fixtures/common-p001-controls.jsonl'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'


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
    # Keep the fixture's exact number tokens (-0, 0.0, 1e0): send each request's own text.
    lines = FIXTURE.read_text(encoding='utf-8').splitlines()
    requests = ''.join(line[len('{"request": '):line.index(', "error": ')] + '\n' for line in lines)
    for line, control in zip(requests.splitlines(), controls):
        assert json.loads(line) == control['request'], control['request']['case']
    programs = [args.rust] + ([args.oracle] if args.oracle else [])
    replies = {}
    for binary in programs:
        r = subprocess.run([binary], input=requests, text=True, capture_output=True, check=True,
                           timeout=120)
        out = [json.loads(s) for s in r.stdout.splitlines()]
        assert len(out) == len(controls), (binary, len(out))
        for control, reply in zip(controls, out):
            expected = {'unit': UNIT, 'case': control['request']['case'], 'error': control['error']}
            assert reply == expected, (binary, control['request']['case'], reply)
        replies[binary] = out
    if args.oracle:
        assert replies[args.oracle] == replies[args.rust]
    kinds = {}
    for c in controls:
        kinds[c['error']['message']] = kinds.get(c['error']['message'], 0) + 1
    print(f'{len(controls)} controls checked on {len(programs)} program(s):', dict(sorted(kinds.items())))


if __name__ == '__main__':
    main()
