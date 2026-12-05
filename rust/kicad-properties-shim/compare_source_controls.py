#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Controls never enter the successful public corpus.

Each control is a request the include/properties header adapter refuses: one whose pinned
evaluation is undefined (Format of a limit error through a null UNITS_PROVIDER*, or
wxAny::As<T> of a value of another type in PositiveRatioValidator or VariantDataFactory),
classified by generate_cases.py, or a malformed input. The C++ adapter must refuse it with
exactly the recorded error, and so must Rust; both read a request completely before running it,
so no Rust deferral comes first. With --rust only, the Rust side is checked alone.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'common.properties.application.ui.p002'
FIXTURE = ROOT / 'port/oracle/fixtures/properties-source-p002-controls.jsonl'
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
            assert reply == expected, (binary, control['request'], reply)
    kinds = {}
    for c in controls:
        key = 'undefined' if c['error']['message'] == 'undefined registry operation' else 'malformed'
        kinds[key] = kinds.get(key, 0) + 1
    print(f'{len(controls)} controls refused identically by {len(programs)} program(s):',
          dict(sorted(kinds.items())))


if __name__ == '__main__':
    main()
