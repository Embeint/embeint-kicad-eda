#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the deferral accounting of the two partial comparisons of the color4d.h unit.

--deferred is the kicad-difftest report of the production shim: every case is compared or
deferred, and the only deferral is wxOnAssert (the wx assertion handler, which no unit ports), on
exactly the cases where a wxASSERT condition of the header fails. Which those are is derived here
from the inputs alone: a factor or alpha argument, or a component the four-component constructor
receives, outside [0.0, 1.0] or NaN (Python's binary64 arithmetic gives the constructed
components, which only matter up to that test, exactly).

--returning is the report of the same oracle replies against the shim with
--assert-host=returning, a handler that records wxOnAssert's arguments and returns as wx's default
handler does: there nothing defers, so every case that deferred compared exactly, its recorded
assertions and continuation included. Both reports must come from the same corpus and the same
oracle output.
"""
import argparse
import json
from collections import Counter
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.gal.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
ASSERT = (UNIT, 'wxOnAssert')


def value(h):
    return struct.unpack('>d', bytes.fromhex(h))[0]


def ok(x):
    return 0.0 <= x <= 1.0


def asserts(inp):
    """Whether the body fails a wxASSERT for this input."""
    op = inp['op']
    if op in ('default', 'invert', 'brightness', 'hash', 'eda_colors'):
        return False
    if op == 'construct':
        return not all(ok(value(inp[k])) for k in 'rgba')
    c = {k: value(inp['color'][k]) for k in 'rgba'}
    if op == 'inverted':
        comps = [1.0 - c['r'], 1.0 - c['g'], 1.0 - c['b'], c['a']]
        return not all(ok(x) for x in comps)
    if op == 'with_alpha':
        alpha = value(inp['alpha'])
        return not ok(alpha) or not all(ok(x) for x in (c['r'], c['g'], c['b'], alpha))
    f = value(inp['factor'])
    if not ok(f):
        return True
    if op in ('brighten', 'darken'):
        return False
    keep = 1.0 - f
    if op == 'brightened':
        comps = [c[k] * keep + f for k in 'rgb']
    elif op == 'darkened':
        comps = [c[k] * keep for k in 'rgb']
    else:
        o = {k: value(inp['other'][k]) for k in 'rgb'}
        comps = [o[k] * keep + c[k] * f for k in 'rgb']
    return not all(ok(x) for x in comps + [c['a']])


def load(path):
    report = json.loads(Path(path).read_text(encoding='utf-8'))
    assert report['unit'] == UNIT and report['mode'] == 'partial', path
    assert report['failures'] == 0 and report['unprocessed'] == 0, (path, report.get('error'))
    assert not report['run_faults'] and not report['extra_replies'], path
    return report


def deferrals(report):
    return {o['case']: (o['unit'], o['upstream']) for o in report['outcomes']
            if o['outcome'] == 'deferred'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--deferred', required=True)
    parser.add_argument('--returning', required=True)
    args = parser.parse_args()
    production, returning = load(args.deferred), load(args.returning)
    for key in ('cases', 'cases_sha256', 'oracle_output_sha256'):
        assert production[key] == returning[key], key
    expected, ops_of = set(), {}
    for line in CASES.read_text(encoding='utf-8').splitlines():
        case = json.loads(line)
        ops_of[case['case']] = case['input']['op']
        if asserts(case['input']):
            expected.add(case['case'])
    deferred = deferrals(production)
    assert set(deferred) == expected, sorted(set(deferred) ^ expected)[:20]
    assert set(deferred.values()) == {ASSERT}, set(deferred.values())
    assert not deferrals(returning), sorted(deferrals(returning))
    ops = Counter(ops_of[case] for case in deferred)
    print(f'{production["cases"]} cases: {production["compared"]} compared and {len(deferred)} '
          f'wxOnAssert deferrals ({dict(sorted(ops.items()))}); with a returning assertion host '
          f'all {returning["compared"]} compared')


if __name__ == '__main__':
    main()
