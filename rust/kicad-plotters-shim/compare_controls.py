#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Controls never enter the successful public corpus.

Each control is a request the plotter header adapter refuses: a member call through a null
pointer or an arc definition whose int conversion is undefined ("undefined plotter operation"),
a malformed input (among them "call not a member", a call the fixture's static type does not
declare), or a limit of the harness described as such ("call not available": a pure virtual
function of the base fixture, which has no KiCad body). A defined call reaching an out-of-line
override is never a control: it is a public case Rust defers (check_deferrals.py). The C++
adapter must refuse each control with exactly the recorded error, and so must Rust. A control marked "rust_unported" (none at present)
would instead have the refusal follow a call the Rust port defers. With --rust only, the Rust
side is checked alone.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.plotters.application.ui.p001'
FIXTURE = ROOT / 'port/oracle/fixtures/include-plotters-controls.jsonl'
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
    requests = ''.join(json.dumps(c['request']) + '\n' for c in controls)
    programs = [(args.rust, True)] + ([(args.oracle, False)] if args.oracle else [])
    replies = {}
    for binary, is_rust in programs:
        r = subprocess.run([binary], input=requests, text=True, capture_output=True, check=True,
                           timeout=120)
        out = [json.loads(s) for s in r.stdout.splitlines()]
        assert len(out) == len(controls), (binary, len(out))
        for control, reply in zip(controls, out):
            assert reply == expected(control, is_rust), (binary, control['request'], reply)
        replies[binary] = out
    if args.oracle:
        for control, oracle, rust in zip(controls, replies[args.oracle], replies[args.rust]):
            if 'rust_unported' not in control:
                assert oracle == rust, (control['request']['case'], oracle, rust)
    ops = {}
    for c in controls:
        key = str(c['request']['input'].get('op')) + (' (after Rust deferral)' if 'rust_unported' in c else '')
        ops[key] = ops.get(key, 0) + 1
    print(f'{len(controls)} controls checked on {len(programs)} program(s):',
          dict(sorted(ops.items())))


if __name__ == '__main__':
    main()
