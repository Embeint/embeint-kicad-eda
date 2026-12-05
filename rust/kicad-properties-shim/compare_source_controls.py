#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Controls never enter the successful public corpus.

Each control is a malformed request or an undefined source operation (such as a
nonterminating registry search or an invalid choices conversion), classified by
generate_source_cases.py. The C++ adapter must refuse it with
exactly the recorded error, and so must Rust; both read a request completely before running it,
so no Rust deferral comes first. Each refusal is followed immediately by a successful
request whose result must match a separately executed baseline. With --rust only,
the Rust side is checked alone.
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
    parser.add_argument('--write-requests', type=Path,
                        help='save the ordered controls and successful follow-ups for wasm replay')
    args = parser.parse_args()
    controls = [json.loads(s) for s in FIXTURE.read_text(encoding='utf-8').splitlines()]
    cases = [json.loads(s) for s in CASES.read_text(encoding='utf-8').splitlines()]
    public = {c['case'] for c in cases}
    names = [c['request']['case'] for c in controls]
    assert len(set(names)) == len(names), 'duplicate control case'
    assert not public & set(names), sorted(public & set(names))
    followups = [dict(cases[0], case=c['request']['case'] + '-followup') for c in controls]
    requests = ''.join(json.dumps(r) + '\n' for c, f in zip(controls, followups)
                       for r in (c['request'], f))
    if args.write_requests:
        args.write_requests.write_text(requests, encoding='utf-8')
    programs = [args.rust] + ([args.oracle] if args.oracle else [])
    baselines = []
    for binary in programs:
        baseline_run = subprocess.run([binary], input=json.dumps(cases[0]) + '\n', text=True,
                                      capture_output=True, check=True, timeout=120)
        baseline_lines = baseline_run.stdout.splitlines()
        assert len(baseline_lines) == 1, (binary, baseline_lines)
        baseline = json.loads(baseline_lines[0])
        assert 'result' in baseline and 'error' not in baseline, (binary, baseline)
        baselines.append(baseline)
        r = subprocess.run([binary], input=requests, text=True, capture_output=True, check=True,
                           timeout=120)
        out = [json.loads(s) for s in r.stdout.splitlines()]
        assert len(out) == 2 * len(controls), (binary, len(out))
        for control, followup, reply, resumed in zip(controls, followups, out[::2], out[1::2]):
            expected = {'unit': control['request']['unit'], 'case': control['request']['case'],
                        'error': control['error']}
            assert reply == expected, (binary, control['request'], reply)
            assert resumed == dict(baseline, case=followup['case']), (binary, followup, resumed)
    assert all(b == baselines[0] for b in baselines), baselines
    kinds = {}
    for c in controls:
        key = 'undefined' if c['error']['message'] == 'undefined registry operation' else 'malformed'
        kinds[key] = kinds.get(key, 0) + 1
    print(f'{len(controls)} controls and immediate successful follow-ups match '
          f'by {len(programs)} program(s):',
          dict(sorted(kinds.items())))


if __name__ == '__main__':
    main()
