#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Compare the absolute constructor state against the properties bootstrap executable.

The shared oracle observes the property registry relative to KiCad's initialised state (the
"instance" cases report singleton identity and request-local deltas). The state the pinned
private PROPERTY_MANAGER constructor leaves is compared here instead: every request in
port/oracle/fixtures/properties-p002-bootstrap.jsonl ("bootstrap_instance", the former absolute
instance cases) must get exactly the same reply from oracle-properties-bootstrap, which links only
the properties foundation and runs each request in a forked child of a parent that never
constructed the manager, and from the Rust shim, which constructs a fresh manager per request.
Every control in properties-p002-bootstrap-controls.jsonl must be refused by both with exactly the
recorded error. A missing, extra or differing reply is a failure; there are no deferrals here.
With --rust only, the Rust side is checked against the controls and run on the cases alone.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.properties.application.ui.p002'
CASES = ROOT / 'port/oracle/fixtures/properties-p002-bootstrap.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/properties-p002-bootstrap-controls.jsonl'


def run(binary, requests):
    text = ''.join(json.dumps(r) + '\n' for r in requests)
    result = subprocess.run([binary], input=text, text=True, capture_output=True, check=True,
                            timeout=120)
    replies = [json.loads(line) for line in result.stdout.splitlines()]
    assert len(replies) == len(requests), (binary, len(replies), len(requests))
    return replies


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--oracle', help='oracle-properties-bootstrap')
    parser.add_argument('--rust', required=True)
    args = parser.parse_args()
    cases = [json.loads(s) for s in CASES.read_text(encoding='utf-8').splitlines()]
    controls = [json.loads(s) for s in CONTROLS.read_text(encoding='utf-8').splitlines()]
    names = [c['case'] for c in cases] + [c['request']['case'] for c in controls]
    assert len(set(names)) == len(names), 'duplicate case'
    assert all(c['unit'] == UNIT and c['input']['op'] == 'bootstrap_instance' for c in cases)

    programs = [args.rust] + ([args.oracle] if args.oracle else [])
    replies = {binary: run(binary, cases) for binary in programs}
    for binary, out in replies.items():
        for case, reply in zip(cases, out):
            assert reply.get('unit') == UNIT and reply.get('case') == case['case'], (binary, reply)
            assert 'result' in reply, (binary, case, reply)
    if args.oracle:
        for case, rust, oracle in zip(cases, replies[args.rust], replies[args.oracle]):
            assert rust == oracle, (case['case'], rust, oracle)

    for binary in programs:
        for control, reply in zip(controls, run(binary, [c['request'] for c in controls])):
            expected = {'unit': UNIT, 'case': control['request']['case'], 'error': control['error']}
            assert reply == expected, (binary, control['request'], reply)

    compared = len(cases) if args.oracle else 0
    print(f'{len(cases)} bootstrap cases ({compared} compared exactly with the bootstrap '
          f'executable) and {len(controls)} controls refused identically by {len(programs)} '
          f'program(s)')


if __name__ == '__main__':
    main()
