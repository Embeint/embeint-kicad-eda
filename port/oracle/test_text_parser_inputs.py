# SPDX-License-Identifier: GPL-3.0-or-later
"""Bounded and malformed parser inputs, each followed by real AST construction."""
import argparse
import json
from pathlib import Path
import subprocess

UNIT = 'build.common.text_eval.generated.pure.p001'
INVALID = ('invalid_input', 'invalid text parser input')


def token():
    return {'text': '61', 'number': '0000000000000000', 'is_string': True}


def feed():
    return {'op': 'feed', 'major': 15, 'token': token(), 'slot': 0, 'collector': 0}


def fixture():
    return {'action': 'parse', 'ops': [{'op': 'alloc', 'success': True}, feed(), dict(feed(), major=0), {'op': 'free'}, {'op': 'fallback', 'token': -2147483648}]}


def requests():
    rows = []
    def add(value):
        rows.append((json.dumps({'unit': UNIT, 'case': f'bad-{len(rows):03d}', 'input': value}, separators=(',', ':')), INVALID))
    for value in [{}, {'action': 'no', 'ops': []}, {'action': 'parse', 'ops': None}, {'action': 'parse', 'ops': [None]}, {'action': 'parse', 'ops': [{'op': 'bad'}]}, {'action': 'parse', 'ops': [{'op': 'free'}] * 513}, dict(fixture(), extra=0)]:
        add(value)
    for key, value in [('op', None), ('major', True), ('major', 15.0), ('major', -2147483649), ('major', 2147483648), ('major', 24), ('major', 255), ('major', -1), ('slot', -1), ('slot', 3), ('slot', True), ('collector', -2), ('collector', 3), ('collector', 0.0), ('token', None), ('token', {}), ('extra', 0)]:
        op = feed(); op[key] = value
        add({'action': 'parse', 'ops': [{'op': 'alloc', 'success': True}, op]})
    for key, value in [('text', 'A0'), ('text', '0'), ('text', 'xx'), ('text', 0), ('text', 'a' * 32770), ('number', '0'), ('number', 'FFFFFFFFFFFFFFFF'), ('number', 'gggggggggggggggg'), ('number', 0), ('is_string', 0), ('extra', 0)]:
        op = feed(); op['token'][key] = value
        add({'action': 'parse', 'ops': [{'op': 'alloc', 'success': True}, op]})
    for op in [feed(), {'op': 'init'}, {'op': 'finalize'}]:
        add({'action': 'parse', 'ops': [op]})
    for success in [None, 0, 1, 'true']:
        add({'action': 'parse', 'ops': [{'op': 'alloc', 'success': success}]})
    add({'action': 'parse', 'ops': [{'op': 'alloc', 'success': True}] * 2})
    for op in [{'op': 'free', 'extra': 0}, {'op': 'fallback', 'token': True}, {'op': 'fallback', 'token': 0.0}, {'op': 'fallback', 'token': 2147483648}, {'op': 'lookup', 'kind': 'bad', 'state': 0, 'token': 0}, {'op': 'lookup', 'kind': 'shift', 'state': 0, 'token': 24}, {'op': 'lookup', 'kind': 'shift', 'state': 0, 'token': 34}, {'op': 'lookup', 'kind': 'shift', 'state': 256, 'token': 0}, {'op': 'lookup', 'kind': 'shift', 'state': True, 'token': 0}, {'op': 'lookup', 'kind': 'reduce', 'state': 20, 'token': 24}, {'op': 'lookup', 'kind': 'reduce', 'state': 0, 'token': 0}, {'op': 'lookup', 'kind': 'reduce', 'state': 2, 'token': 0}, {'op': 'lookup', 'kind': 'reduce', 'state': 0, 'token': 34}]:
        add({'action': 'parse', 'ops': [op]})
    out = []
    for i, row in enumerate(rows):
        good = json.dumps({'unit': UNIT, 'case': f'after-{i:03d}', 'input': fixture()}, separators=(',', ':'))
        out.extend([row, (good, None)])
    for i, raw in enumerate(['{', '{"unit":"a","unit":"b","case":"c","input":{}}', '{"unit":"' + UNIT + '","case":"duplicate","input":{"action":"parse","action":"parse","ops":[]}}']):
        good = json.dumps({'unit': UNIT, 'case': f'after-raw-{i}', 'input': fixture()}, separators=(',', ':'))
        out.extend([(raw, ('invalid_request', 'invalid JSON or duplicate key')), (good, None)])
    for i, envelope in enumerate([None, [], {}, {'unit': UNIT, 'input': fixture()}, {'unit': UNIT, 'case': 'envelope', 'input': None}, {'unit': UNIT, 'case': 'envelope', 'input': fixture(), 'extra': 0}, {'unit': UNIT, 'case': '', 'input': fixture()}, {'unit': 0, 'case': 'envelope', 'input': fixture()}]):
        good = json.dumps({'unit': UNIT, 'case': f'after-envelope-{i}', 'input': fixture()}, separators=(',', ':'))
        out.extend([(json.dumps(envelope, separators=(',', ':')), ('invalid_request', 'expected unit, case, input object')), (good, None)])
    return out


def check(values):
    rows = requests()
    assert len(values) == len(rows), (len(values), len(rows))
    for (line, expected), value in zip(rows, values):
        if expected and expected[1] == 'invalid JSON or duplicate key':
            identity = (None, None)
        else:
            request = json.loads(line)
            request = request if isinstance(request, dict) else {}
            identity = tuple(request.get(key) if isinstance(request.get(key), str) else None for key in ['unit', 'case'])
        assert (value.get('unit'), value.get('case')) == identity, (line, value)
        if expected:
            assert value.get('error') == dict(kind=expected[0], message=expected[1]), (line, value)
        else:
            steps = value.get('result', {}).get('steps', [])
            assert len(steps) == len(fixture()['ops']), value
            last = steps[-1]
            assert last['value'] == 0 and last['parser'] is None, value
            assert last['documents'] == [[{'kind': 'text', 'data': {'string': '61'}}], None, None], value


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('binary')
    args = parser.parse_args()
    result = subprocess.run([str(Path(args.binary).resolve())], input=''.join(s + '\n' for s, _ in requests()).encode(), capture_output=True, timeout=180)
    assert result.returncode == 0, result.stderr
    check([json.loads(s) for s in result.stdout.splitlines()])
    print(f'{len(requests())} text parser controls/followups passed')


if __name__ == '__main__':
    main()
