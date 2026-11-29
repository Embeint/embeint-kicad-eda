#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the deferral accounting of the two partial comparisons of the grid_geometry.cpp unit.

--deferred is the kicad-difftest report of the production shim: every case is compared or
deferred, and the only deferral is wxOnAssert (the wx assertion handler, which no unit ports),
on exactly the cases whose grid has a KIND other than CARTESIAN (0) or POLAR (1).

--returning is the report of the same oracle replies against the shim with
--assert-host=returning, a handler that records wxOnAssert's arguments and returns as wx's
default handler does: there nothing defers, so every case that deferred at wxOnAssert compared
exactly, its recorded assertion and continuation included. Both reports must come from the same
corpus and the same oracle output.
"""
import argparse
import json
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.grid_geometry.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
ASSERT = (UNIT, 'wxOnAssert')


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
    unnamed = set()
    for line in CASES.read_text(encoding='utf-8').splitlines():
        case = json.loads(line)
        if case['input']['grid']['kind'] not in (0, 1):
            unnamed.add(case['case'])
    deferred = deferrals(production)
    assert set(deferred) == unnamed, sorted(set(deferred) ^ unnamed)
    assert set(deferred.values()) == {ASSERT}, set(deferred.values())
    assert not deferrals(returning), sorted(deferrals(returning))
    kinds = Counter(case.split('-')[0] for case in deferred)
    print(f'{production["cases"]} cases: {production["compared"]} compared and {len(deferred)} '
          f'wxOnAssert deferrals ({dict(sorted(kinds.items()))}); with a returning assertion host '
          f'all {returning["compared"]} compared')


if __name__ == '__main__':
    main()
