#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the deferral accounting of the two partial comparisons of the plotter header unit.

--deferred is the kicad-difftest report of the production shim: every case is compared or
deferred, and the deferrals are exactly
- wxOnAssert (this unit: the wx assertion handler, which no unit ports) on the plot_params cases
  that call GetDXFPlotMode, whose body is wxFAIL; and
- PLOTTER::PLOTTER (common.plotters.application.ui.p008) on dxf_construct, the DXF_PLOTTER
  constructor, which first constructs its PLOTTER base out-of-line.
Which cases those are is derived here from the inputs alone.

--returning is the report of the same oracle replies against the shim with
--assert-host=returning, a handler that records wxOnAssert's arguments and returns as wx's default
handler does: there only the constructor defers, so every wxOnAssert case compared exactly, its
recorded assertion and continuation included. Both reports must come from the same corpus and
the same oracle output.
"""
import argparse
import json
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.plotters.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
ASSERT = (UNIT, 'wxOnAssert')
CONSTRUCTOR = ('common.plotters.application.ui.p008', 'PLOTTER::PLOTTER')


def expected(inp, returning):
    """The deferral the shim must report for this input, or None."""
    if inp['op'] == 'dxf_construct':
        return CONSTRUCTOR
    if inp['op'] == 'plot_params' and 'get_dxf_plot_mode' in inp['calls'] and not returning:
        return ASSERT
    return None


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
    inputs = {}
    for line in CASES.read_text(encoding='utf-8').splitlines():
        case = json.loads(line)
        inputs[case['case']] = case['input']
    for report, is_returning in ((production, False), (returning, True)):
        want = {case: d for case, inp in inputs.items()
                if (d := expected(inp, is_returning)) is not None}
        got = deferrals(report)
        assert got == want, sorted(set(got.items()) ^ set(want.items()))[:20]
    kinds = Counter(deferrals(production).values())
    print(f'{production["cases"]} cases: {production["compared"]} compared, deferred '
          f'{dict(sorted((f"{u}: {s}", n) for (u, s), n in kinds.items()))}; with a returning '
          f'assertion host {returning["compared"]} compared and {len(deferrals(returning))} '
          f'deferred (the constructor)')


if __name__ == '__main__':
    main()
