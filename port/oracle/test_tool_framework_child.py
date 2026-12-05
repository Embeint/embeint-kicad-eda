#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Adapter-local child containment: one failure, then one genuine valid reply."""
import json
import subprocess
import sys


def main():
    unit = 'include.tool.application.ui.p005'
    event = dict(command='fixture.tool', commit=7, parameter=-13)
    failure = dict(unit=unit, case='unexpected-child', input=dict(
        op='pusher_child_failure_probe', event=event, null_holder=False,
        copy_fail=False, push_fail=False, pop_fail=True, body_fail=False, nested=False))
    valid = dict(unit=unit, case='after-child', input=dict(
        op='pusher_probe', event=event, null_holder=False,
        copy_fail=False, push_fail=False, pop_fail=False, body_fail=False, nested=False))
    process = subprocess.run([sys.argv[1]], input=''.join(
        json.dumps(request) + '\n' for request in [failure, valid, valid]),
        text=True, capture_output=True, timeout=30, check=True)
    replies = [json.loads(line) for line in process.stdout.splitlines()]
    assert len(replies) == 3, (replies, process.stderr)
    assert replies[0]['case'] == 'unexpected-child', replies
    assert 'result' not in replies[0], replies[0]
    assert 'pusher child failed' in replies[0]['error']['message'], replies[0]
    assert 'injected unexpected child exception' in replies[0]['error']['message'], replies[0]
    expected_events = [['copy_event', event], ['push', event], ['body'],
                       ['pop', event], ['destroy_event', event]]
    for reply in replies[1:]:
        assert reply['case'] == 'after-child', reply
        assert reply['result'] == dict(qualification='diagnostic dependency seam',
            outcome={'value': None}, events=expected_events), reply
    print('unexpected child: one failure; two following requests: one reply each, clean state')


if __name__ == '__main__':
    main()
