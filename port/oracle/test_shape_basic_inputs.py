#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Real pinned p006 input refusals and successful unarmed allocation continuations."""
import json
from pathlib import Path
import subprocess
import sys


def main():
    controls = [json.loads(line) for line in (Path(__file__).parent / 'fixtures/shape-basic-controls.jsonl').read_text().splitlines()]
    requests = [r for c in controls for r in (c['request'], c['followup'])]
    # The failing allocator is armed only around the genuine Clone. Both following ordinary
    # allocation requests run in the same oracle process, proving it did not leak the arm.
    for kind in ('rect', 'segment', 'simple'):
        requests.append({'unit': 'libs.kimath.include.geometry.application.ui.p006',
                         'case': kind + '-allocation-arm', 'input': {
                             'shape': {'kind': kind, 'ctor': 'default', 'allocation_failure': True},
                             'calls': [{'call': 'clone_failure'}, {'call': 'bbox'}, {'call': 'state'}]}})
        requests += [controls[0]['followup']] * 2
    result = subprocess.run([sys.argv[1]], input=''.join(json.dumps(r) + '\n' for r in requests),
                            text=True, capture_output=True, check=True, timeout=120)
    replies = [json.loads(line) for line in result.stdout.splitlines()]
    assert len(replies) == len(requests)
    for i, control in enumerate(controls):
        reply = replies[2 * i]
        assert reply == {'unit': control['request']['unit'], 'case': control['request']['case'],
                         'error': control['error']}, (control, reply)
        assert 'result' in replies[2 * i + 1], replies[2 * i + 1]
    for reply in replies[len(controls) * 2:]:
        assert 'result' in reply, reply
    print(f'{len(controls)} exact controls and {len(replies)-len(controls)} successful continuations/allocation probes')


if __name__ == '__main__':
    main()
