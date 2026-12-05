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
    # KiROUND saturation is defined. Guards must not duplicate its assertions.
    shapes = {
        'rect': {'kind':'rect','ctor':'size','position':[2147483647]*2,'size':[0,0]},
        'segment': {'kind':'segment','ctor':'points','a':[2147483647]*2,'b':[2147483647]*2},
        'simple': {'kind':'simple','ctor':'chain','chain':{'points':[[2147483647]*2]}},
    }
    assertions_start = len(requests)
    expected_counts = []
    for kind, shape in shapes.items():
        for angle in ('4046800000000000', '7fefffffffffffff'):
            requests.append({'unit':'libs.kimath.include.geometry.application.ui.p006',
                'case':f'guard-log-{kind}-{angle}','input':{'shape':shape,'calls':[
                    {'call':'rotate','angle':angle},{'call':'state'},{'call':'clone'}]}})
            expected_counts.append(1 if kind == 'simple' else 2)
    for width in (0,-1):
        requests.append({'unit':'libs.kimath.include.geometry.application.ui.p006',
            'case':f'guard-log-length-{width}','input':{'shape':{
                'kind':'segment','ctor':'points','a':[0,0],'b':[2147483647]*2,'width':width},
                'calls':[{'call':'length'},{'call':'state'},{'call':'clone'}]}})
        expected_counts.append(0)  # Integer EuclideanNorm clamps without logging.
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
    for reply, count in zip(replies[assertions_start:], expected_counts):
        result = reply['result']
        assert len(result.get('kimath_log', [])) == count, reply
        assert all(event['call']=='wxOnAssert' and event['function']=='kimathLogOverflow'
                   for event in result.get('kimath_log', [])), reply
        # The real call returns and the later state/Clone calls still execute.
        assert len(result['replies']) == 3, reply
        assert result['replies'][2]['distinct'] is True, reply
        assert result['replies'][1] == result['state'], reply
        if reply['case'].endswith('4046800000000000'):
            data = result['state']['data']
            point = data.get('position', data.get('a', data.get('points', [None])[0]))
            assert point == [2147483647, 0], reply
        if 'length' in reply['case']:
            width = -1 if reply['case'].endswith('-1') else 0
            assert result['replies'][0] == 2147483647 + width, reply
    print(f'{len(controls)} exact controls and {len(replies)-len(controls)} successful continuations/allocation probes')


if __name__ == '__main__':
    main()
