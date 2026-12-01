#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the properties bootstrap executable (oracle-properties-bootstrap).

It must register only include.properties.application.ui.p002, answer only bootstrap_instance,
and observe a genuinely fresh PROPERTY_MANAGER in every request: the state the pinned private
constructor leaves (m_dirty( false ), m_managedCommit( nullptr ), m_nextListenerHandle = 0 and
empty maps; include/properties/property_mgr.h), whatever ran before, because each request runs in
a forked child of a parent that never constructed the manager. A manager constructed by anything
else first (a static initialiser linked by mistake) makes the executable refuse to start or fail
the request, never answer. The Rust comparison of the same requests is
rust/kicad-properties-shim/compare_bootstrap.py.
"""
import json
from pathlib import Path
import subprocess
import sys

UNIT = 'include.properties.application.ui.p002'
FIXTURES = Path(__file__).resolve().parent / 'fixtures'
CONSTRUCTED = {'dirty': False, 'managed_commit_null': True, 'next_listener_handle': '0' * 16,
               'class_names': 0, 'classes': 0, 'listeners': 0}


def lines(path):
    return [json.loads(line) for line in path.read_text(encoding='utf-8').splitlines()]


def run(binary, requests):
    text = ''.join(json.dumps(r) + '\n' for r in requests)
    result = subprocess.run([binary], input=text, text=True, capture_output=True, check=True,
                            timeout=60)
    replies = [json.loads(line) for line in result.stdout.splitlines()]
    assert len(replies) == len(requests), (len(replies), len(requests), result.stderr)
    return replies


def main():
    binary = sys.argv[1]
    listed = json.loads(subprocess.run([binary, '--list'], text=True, capture_output=True,
                                       check=True, timeout=30).stdout)
    assert listed == [{'unit': UNIT, 'upstream': 'include/properties/property_mgr.h'}], listed

    cases = lines(FIXTURES / 'properties-p002-bootstrap.jsonl')
    assert cases and all(c['input']['op'] == 'bootstrap_instance' for c in cases)
    # Forward, reversed and repeated: each request sees the constructor's state.
    ordered = cases + cases[::-1] + cases
    for request, reply in zip(ordered, run(binary, ordered)):
        expected = {'unit': UNIT, 'case': request['case'], 'result': dict(CONSTRUCTED, same=True)}
        assert reply == expected, (request, reply)

    controls = lines(FIXTURES / 'properties-p002-bootstrap-controls.jsonl')
    for control, reply in zip(controls, run(binary, [c['request'] for c in controls])):
        expected = {'unit': UNIT, 'case': control['request']['case'], 'error': control['error']}
        assert reply == expected, (control, reply)

    # Only the bootstrap operation: the shared adapter's operations stay in kicad-oracle.
    others = [{'unit': UNIT, 'case': f'other-{op}', 'input': {'op': op, 'calls': 1}}
              for op in ('instance', 'type_cast', 'subscription', 'type_name')]
    for request, reply in zip(others, run(binary, others)):
        assert reply == {'unit': UNIT, 'case': request['case'],
                         'error': {'kind': 'invalid_input', 'message': 'unknown operation'}}, reply

    print(f'{len(ordered)} bootstrap requests observed the constructed manager; '
          f'{len(controls) + len(others)} refusals')


if __name__ == '__main__':
    main()
