#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Compare separate refusal controls and successful followups on both real processes.
No refusal is blessed as a successful corpus case; every refusal is followed by a valid
constructor/inflation/diagonal/Clone program in the same process, detecting leaked state.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.include.geometry.application.ui.p006'
FIXTURE = ROOT / 'port/oracle/fixtures/shape-basic-controls.jsonl'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'


def expected(control, is_rust):
    base = {'unit': control['request']['unit'], 'case': control['request']['case']}
    if is_rust and 'rust_unported' in control:
        return {**base, 'error': {'kind': 'unported', **control['rust_unported']}}
    return {**base, 'error': control['error']}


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
    requests = ''.join(json.dumps(r) + '\n' for c in controls for r in (c['request'], c['followup']))
    programs = [(args.rust, True)] + ([(args.oracle, False)] if args.oracle else [])
    replies = {}
    for binary, is_rust in programs:
        r = subprocess.run([binary], input=requests, text=True, capture_output=True, check=True,
                           timeout=120)
        out = [json.loads(s) for s in r.stdout.splitlines()]
        assert len(out) == len(controls)*2, (binary, len(out))
        followups=out[1::2]
        assert all('result' in v for v in followups), (binary, followups)
        out=out[::2]
        for control, reply in zip(controls, out):
            assert reply == expected(control, is_rust), (binary, control['request'], reply)
        replies[binary] = (out, followups)
    if args.oracle:
        assert replies[args.oracle][1] == replies[args.rust][1], 'continuation mismatch'
        for control, oracle, rust in zip(controls, replies[args.oracle][0], replies[args.rust][0]):
            if 'rust_unported' not in control:
                assert oracle == rust, (control['request']['case'], oracle, rust)
    ops = {}
    for c in controls:
        key = c['error']['message'] + (' (after Rust deferral)' if 'rust_unported' in c else '')
        ops[key] = ops.get(key, 0) + 1
    print(f'{len(controls)} controls and {len(controls)} successful continuations checked on {len(programs)} program(s):',
          dict(sorted(ops.items())))


if __name__ == '__main__':
    main()
