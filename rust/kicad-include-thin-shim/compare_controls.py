#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Controls never enter the successful public corpus.

Each control of include.application.thin.replacement.p004 is a malformed request, an input whose
C++ evaluation is undefined (rewind( nullptr ), &m_buffer[0] of an empty OUTPUTFORMATTER buffer
reached by Print or Indent, isspace() of a negative char in StripUseless, ReadLine writing past
the 5-byte buffer of aMaxLineLength UINT_MAX), or a harness limit (an OUTPUTFORMATTER buffer
above 65536 bytes). The C++ adapter must refuse each one with exactly the recorded error before
the real call, and so must Rust. With --rust only, the Rust side is checked alone.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.application.thin.replacement.p004'
FIXTURE = ROOT / 'port/oracle/fixtures/include-thin-p004-controls.jsonl'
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
    programs = [[args.rust]] + ([[args.oracle]] if args.oracle else [])
    for binary in programs:
        r = subprocess.run(binary, input=requests, text=True, capture_output=True, check=True,
                           timeout=120)
        out = [json.loads(s) for s in r.stdout.splitlines()]
        assert len(out) == len(controls), (binary, len(out))
        for control, reply in zip(controls, out):
            assert reply == expected(control), (binary, control['request']['case'], reply)
    kinds = {}
    for c in controls:
        message = c['error']['message']
        key = message.split(':')[0] if message.startswith(('undefined', 'harness')) else 'malformed'
        kinds[key] = kinds.get(key, 0) + 1
    print(f'{len(controls)} controls checked on {len(programs)} program(s):',
          dict(sorted(kinds.items())))


if __name__ == '__main__':
    main()
