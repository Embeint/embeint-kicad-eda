#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Controls never enter the successful public corpus.

Each control is a request the shape_line_chain.cpp p002 adapter refuses: a body or a callee it
reaches would overflow a signed int or int64_t or read outside m_points, m_shapes or m_arcs
(classified by generate_cases.py's exact model or hand label), a call into a deferred body
outside the adapter's verified domain (a harness limit), aliased output chains for Split or
OffsetLine (a harness limit too: defined C++ the Rust borrows cannot express, refused before any
body runs; the two hand programs keep their "malformed-*-alias" identifiers), or a malformed
input. The C++ adapter
must refuse it with exactly the recorded error, and so must Rust. A control marked
"rust_unported" (none at present) would instead have the undefined operation follow a call the
Rust port defers, and Rust would defer to exactly that owner.
With --rust only, the Rust side is checked alone.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.shape_line_chain.application.ui.p002'
FIXTURE = ROOT / 'port/oracle/fixtures/shape-line-chain-source-controls.jsonl'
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
        calls = c['request']['input'].get('calls')
        last = calls[-1].get('call') if isinstance(calls, list) and calls and isinstance(calls[-1], dict) else None
        key = c['error']['message'] + ': ' + str(last or 'construct') + (' (after Rust deferral)' if 'rust_unported' in c else '')
        ops[key] = ops.get(key, 0) + 1
    print(f'{len(controls)} controls checked on {len(programs)} program(s):',
          dict(sorted(ops.items())))


if __name__ == '__main__':
    main()
