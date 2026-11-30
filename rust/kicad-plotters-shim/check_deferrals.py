#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the deferral accounting of the two partial comparisons of the plotter header unit.

--deferred is the kicad-difftest report of the production shim: every case is compared or
deferred, and the deferrals are exactly
- wxOnAssert (this unit: the wx assertion handler, which no unit ports) on the plot_params cases
  that call GetDXFPlotMode, whose body is wxFAIL;
- PLOTTER::PLOTTER (common.plotters.application.ui.p008) on dxf_construct, the DXF_PLOTTER
  constructor, which first constructs its PLOTTER base out-of-line; and
- on each plotter program with a call reaching a format plotter's out-of-line override, that
  override (DXF_plotter.cpp p001, GERBER_plotter.cpp p003, PNG_plotter.cpp p005) at the first
  such call. The oracle cannot link those sources, so its stand-in for the override records the
  boundary: its retained reply must hold the completed calls before it and a "deferred" record
  naming the same call and member (the arguments the header body passed it are kept as
  evidence). No out-of-line result is claimed on either side.
Which cases those are is derived here from the inputs alone (generate_cases.deferral).

--returning is the report of the same oracle replies against the shim with
--assert-host=returning, a handler that records wxOnAssert's arguments and returns as wx's default
handler does: there the wxOnAssert cases compare exactly, their recorded assertion and
continuation included, and only the constructor and the override boundaries defer. Both reports
must come from the same corpus and the same oracle output.
"""
import argparse
import json
from collections import Counter
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from generate_cases import deferral  # noqa: E402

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
    boundary = deferral(inp)
    if boundary is not None:
        return boundary[1], boundary[2]
    return None


def check_boundary(case, inp, oracle_raw):
    """The retained oracle reply of an override deferral stops at the same call and member."""
    index, _, callee = deferral(inp)
    result = json.loads(oracle_raw)['result']
    assert len(result['calls']) == index, (case, len(result['calls']), index)
    d = result['deferred']
    assert d['call'] == inp['calls'][index]['call'] and d['callee'] == callee, (case, d)


def load(path):
    report = json.loads(Path(path).read_text(encoding='utf-8'))
    assert report['unit'] == UNIT and report['mode'] == 'partial', path
    assert report['failures'] == 0 and report['unprocessed'] == 0, (path, report.get('error'))
    assert not report['run_faults'] and not report['extra_replies'], path
    return report


def deferrals(report):
    return {o['case']: (o['unit'], o['upstream']) for o in report['outcomes']
            if o['outcome'] == 'deferred'}


def oracle_replies(report):
    return {o['case']: o['oracle'] for o in report['outcomes'] if 'oracle' in o}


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
        replies = oracle_replies(report)
        boundaries = 0
        for case, inp in inputs.items():
            if deferral(inp) is not None:
                check_boundary(case, inp, replies[case])
                boundaries += 1
    kinds = Counter(deferrals(production).values())
    print(f'{production["cases"]} cases: {production["compared"]} compared, deferred '
          f'{dict(sorted((f"{u}: {s}", n) for (u, s), n in kinds.items()))}; with a returning '
          f'assertion host {returning["compared"]} compared and {len(deferrals(returning))} '
          f'deferred (the constructor and {boundaries} override boundaries, each matching the '
          f'oracle\'s recorded boundary)')


if __name__ == '__main__':
    main()
