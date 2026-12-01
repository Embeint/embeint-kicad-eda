#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Controls never enter the successful public corpus.

Each control is a request the include.application.pure.p001 adapter refuses: an int cast to an
unscoped enumeration outside its values, an EDA_IU_SCALE conversion out of range, a lookup in
an empty config map, a BASE_SET access outside its storage (or a SIZE_MAX write, a ParseHex
count outside the buffer, ParseHex with aStart at the start of its buffer, an overflowing
iterator difference or decrement), the grid GetTransform's n % 0 on default options, all
classified by generate_cases.py from the request alone, or a malformed input. The C++ adapter must refuse it
with exactly the recorded error, and so must Rust. With --rust only, the Rust side is checked
alone.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.application.pure.p001'
FIXTURE = ROOT / 'port/oracle/fixtures/include-pure-p001-controls.jsonl'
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
    requests = ''.join(json.dumps(c['request']) + '\n' for c in controls)
    programs = [args.rust] + ([args.oracle] if args.oracle else [])
    for binary in programs:
        r = subprocess.run([binary], input=requests, text=True, capture_output=True, check=True,
                           timeout=120)
        out = [json.loads(s) for s in r.stdout.splitlines()]
        assert len(out) == len(controls), (binary, len(out))
        for control, reply in zip(controls, out):
            expected = {'unit': control['request']['unit'], 'case': control['request']['case'],
                        'error': control['error']}
            assert reply == expected, (binary, control['request']['case'], reply)
    ops = {}
    for c in controls:
        key = str(c['request']['input'].get('op'))
        ops[key] = ops.get(key, 0) + 1
    print(f'{len(controls)} controls checked on {len(programs)} program(s):',
          dict(sorted(ops.items())))


if __name__ == '__main__':
    main()
