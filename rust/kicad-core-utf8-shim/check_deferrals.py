#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the production assertion host's deferrals for libs.core.application.ui.p001.

--deferred is the canonical partial kicad-difftest report of the default shim (the production
wxOnAssert callee, a typed deferral): its deferrals are exactly wxOnAssert naming this unit, on
exactly the cases whose returning reply (--rust with --assert-host=returning) records an
assertion (uni_forward with a result on an invalid sequence, and the strict wx encoder on a code
above U+10FFFF). --returning is the diagnostic report of the same corpus and oracle with
--assert-host=returning (a handler that records and returns, as wx 3.2's default handler does in
the reference process): every case compared, nothing deferred. It shows the continuations after
the assertion; it does not port wxOnAssert, so the unit stays partial.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.core.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'


def load(path, mode):
    report = json.loads(Path(path).read_text(encoding='utf-8'))
    assert report['unit'] == UNIT and report['mode'] == mode, path
    assert report['failures'] == 0 and report['unprocessed'] == 0, (path, report.get('error'))
    assert not report['run_faults'] and not report['extra_replies'], path
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--deferred', required=True)
    parser.add_argument('--returning', required=True)
    parser.add_argument('--rust', required=True)
    args = parser.parse_args()
    production, returning = load(args.deferred, 'partial'), load(args.returning, 'strict')
    for key in ('cases', 'cases_sha256', 'oracle_output_sha256'):
        assert production[key] == returning[key], key
    assert returning['deferred'] == 0 and returning['compared'] == returning['cases'], 'returning'
    text = CASES.read_text(encoding='utf-8')
    cases = [json.loads(line) for line in text.splitlines()]
    replies = subprocess.run([args.rust, '--assert-host=returning'], input=text, text=True,
                             capture_output=True, check=True, timeout=600).stdout.splitlines()
    assert len(replies) == len(cases)
    expected = {case['case']: (UNIT, 'wxOnAssert') for case, line in zip(cases, replies)
                if json.loads(line).get('result', {}).get('assertions')}
    actual = {o['case']: (o['unit'], o['upstream']) for o in production['outcomes']
              if o['outcome'] == 'deferred'}
    assert actual == expected, sorted(set(actual.items()) ^ set(expected.items()))[:20]
    print(f'{production["cases"]} cases: production host {production["compared"]} compared and '
          f'{len(actual)} deferred at wxOnAssert; diagnostic returning host '
          f'{returning["compared"]} compared')


if __name__ == '__main__':
    main()
