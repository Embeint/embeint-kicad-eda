#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Exact, separately counted dependency probes and refusals with same-process followups."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.tool.application.ui.p005'
CASES = ROOT / 'port/cases' / (UNIT + '.jsonl')
CONTROLS = ROOT / 'port/oracle/fixtures/tool-framework-controls.jsonl'
PROBES = Path(__file__).with_name('diagnostics.jsonl')


def execute(binary, requests):
    proc = subprocess.run([str(Path(binary).resolve())], input=''.join(json.dumps(v) + '\n' for v in requests),
                          text=True, capture_output=True, timeout=120, check=True)
    replies = [json.loads(line) for line in proc.stdout.splitlines()]
    if len(replies) != len(requests):
        raise AssertionError((binary, 'reply count', len(replies), len(requests), proc.stderr))
    return replies


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--oracle')
    parser.add_argument('--rust', required=True)
    parser.add_argument('--report', type=Path)
    parser.add_argument('--native-reference', type=Path)
    parser.add_argument('--oracle-reference', type=Path)
    args = parser.parse_args()
    public = [json.loads(line) for line in CASES.read_text().splitlines()]
    probes = [json.loads(line) for line in PROBES.read_text().splitlines()]
    controls = [json.loads(line) for line in CONTROLS.read_text().splitlines()]
    followup = next(r for r in public if r['input']['op'] == 'manager_fixture')
    requests = public + probes
    for c in controls:
        requests += [c['request'], followup]
    rust = execute(args.rust, requests)
    offset = len(public) + len(probes)
    for i, c in enumerate(controls):
        assert rust[offset + 2 * i]['error'] == c['error'], (c, rust[offset + 2 * i])
        assert 'result' in rust[offset + 2 * i + 1], 'failed refusal continuation'
    for actual in rust[len(public):offset]:
        assert actual.get('result', {}).get('qualification') == 'diagnostic dependency seam', actual
    if args.oracle:
        oracle = execute(args.oracle, requests)
        if args.oracle_reference:
            args.oracle_reference.write_text(''.join(json.dumps(r, separators=(',', ':')) + '\n' for r in oracle))
        for req, native, portable in zip(requests, oracle, rust):
            if portable.get('error', {}).get('kind') == 'unported':
                # Only a labelled, incomplete owned-prefix observation is valid.
                # Generic native UNPORTED/failures are never converted or accepted.
                observation = native.get('result', {})
                assert observation.get('qualification') == 'unavailable dependency boundary', (req, native)
                deferred = observation['deferred']
                assert deferred['unit'] == portable['error']['unit'], (req, native, portable)
                assert deferred['upstream'] == portable['error']['upstream'], (req, native, portable)
                assert observation['reference_scope'] in ['owned header prefix only', 'no constructor qualification']
                assert isinstance(deferred['args'], dict)
                assert isinstance(deferred['prefix_events'], list)
                assert isinstance(deferred['instrumentation_unwind_events'], list)
                inp = req['input']
                symbol, a = deferred['upstream'], deferred['args']
                if symbol == 'TOOL_MANAGER::FindTool(int)':
                    active = inp['state']['active']
                    assert a == {'id': active[0] if active else -1}
                elif symbol == 'TOOLS_HOLDER::PushTool':
                    assert a == {'event': inp['event']}
                elif symbol == 'ZOOM_MENU::ZOOM_MENU' and inp['op'] != 'construct':
                    assert a == {'parent': inp['parent']}
                    assert deferred['instrumentation_unwind_events'] == [['release_failed']]
                elif symbol == 'TOOL_ACTION::TOOL_ACTION(string,...)':
                    assert a == dict(name='fixture.action', scope=1, hotkey=0, legacy='', text='', tooltip='', icon=0, flags=0)
                    assert observation['reference_scope'] == 'no constructor qualification'
                elif symbol == 'TOOL_MANAGER::doRunAction':
                    call = inp['calls'][0]
                    is_name = call['call'].endswith('name')
                    now = call['call'].startswith('run') or call['call'] == 'sync'
                    commit = call['commit'] if call['call'] in ['sync', 'api'] else 0
                    assert a == dict(target=['name', 'fixture.action'] if is_name else ['action', 7], now=now,
                                     type='v' if call['parameter'] == 'empty' else 'i',
                                     value=None if call['parameter'] == 'empty' else call['value'],
                                     commit=commit, api=call['call'] == 'api')
                elif inp['op'] == 'construct':
                    assert a == {'class': inp['class']}
                    assert observation['reference_scope'] == 'no constructor qualification'
                else:
                    raise AssertionError(('unexpected reference boundary', req, native))
            else:
                assert native == portable, (req, native, portable)
    if args.native_reference:
        # Replay the identical ordered program in wasm, including a successful
        # same-process continuation immediately after every refused control.
        selected = rust
        args.native_reference.write_bytes(''.join(json.dumps(r, separators=(',', ':')) + '\n'
                                               for r in selected).encode())
    result = dict(public_cases=len(public), public_compared=sum('result' in r for r in rust[:len(public)]),
                  public_deferred=sum(r.get('error', {}).get('kind') == 'unported' for r in rust[:len(public)]),
                  diagnostic_probes=len(probes), refusal_controls=len(controls),
                  compile_time_ill_formed_controls=sum(c['error']['message'].startswith('ill-formed:') for c in controls),
                  control_followups=len(controls), native_cpp_compared=bool(args.oracle), failures=0,
                  inputs_sha256={p.relative_to(ROOT).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
                                 for p in [CASES, PROBES, CONTROLS]})
    if args.report:
        args.report.write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, sort_keys=True))


if __name__ == '__main__':
    main()
