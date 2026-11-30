#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the deferral accounting of the two partial comparisons of this unit.

--deferred is the kicad-difftest report of the production shim, --returning that of the shim with
--assert-host=returning (a wxOnAssert handler that records and returns, as wx's default handler
does in the reference process); both from the same corpus and oracle output. Every case is
compared or deferred, and the deferrals are exactly:

* a utf8.h member that libs/core/utf8.cpp defines (unit libs.core.application.ui.p001), on the
  UTF8 scripts whose last step calls one: uni_forward (uni_iter ++, * and ->, and the static
  call), the wxString and wchar_t constructors, operator=( const wxString& ),
  operator+=( unsigned ), wx_str, operator wxString, operator<< and IsUTF8. These defer with
  either assertion host;
* wxOnAssert (no unit ports the wx assertion handler), on exactly the other cases that reach a
  wx assertion. Which those are is read from the returning shim's replies (--rust), which the
  returning comparison shows equal to the oracle's: a case defers on wxOnAssert under the
  production host iff its returning reply records an assertion.
"""
import argparse
import json
from collections import Counter
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.core.include.core.application.ui.p001'
SOURCE_UNIT = 'libs.core.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
UPSTREAM = {
    'uinc': 'UTF8::uni_forward', 'upostinc': 'UTF8::uni_forward', 'uderef': 'UTF8::uni_forward',
    'uarrow': 'UTF8::uni_forward', 'uni_forward': 'UTF8::uni_forward',
    'wx_str': 'UTF8::wx_str', 'to_wxstring': 'UTF8::operator wxString',
    'stream': 'operator<<(std::ostream&, const UTF8&)', 'is_utf8': 'IsUTF8',
    'append_unicode': 'UTF8::operator+=(unsigned int)',
    'assign_wxstring': 'UTF8::operator=(const wxString&)',
}


def utf8_deferral(steps):
    last = steps[-1] if steps else {}
    call = last.get('call')
    if call == 'new' and last.get('from') == 'wxstring':
        return 'UTF8::UTF8(const wxString&)'
    if call == 'new' and last.get('from') == 'wchar':
        return 'UTF8::UTF8(const wchar_t*)'
    return UPSTREAM.get(call)


def asserted(reply):
    result = reply.get('result', {})
    if result.get('assertions'):
        return True
    return any(isinstance(e, list) and e and e[0] == 'assert' for e in result.get('events', []))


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
    parser.add_argument('--rust', required=True)
    args = parser.parse_args()
    production, returning = load(args.deferred), load(args.returning)
    for key in ('cases', 'cases_sha256', 'oracle_output_sha256'):
        assert production[key] == returning[key], key
    text = CASES.read_text(encoding='utf-8')
    cases = [json.loads(line) for line in text.splitlines()]
    replies = subprocess.run([args.rust, '--assert-host=returning'], input=text, text=True,
                             capture_output=True, check=True, timeout=600).stdout.splitlines()
    assert len(replies) == len(cases)
    expected_production, expected_returning = {}, {}
    for case, line in zip(cases, replies):
        name, inp = case['case'], case['input']
        source = utf8_deferral(inp['steps']) if inp['op'] == 'utf8' else None
        if source:
            expected_production[name] = expected_returning[name] = (SOURCE_UNIT, source)
        elif asserted(json.loads(line)):
            expected_production[name] = (UNIT, 'wxOnAssert')
    actual_production, actual_returning = deferrals(production), deferrals(returning)
    assert actual_production == expected_production, sorted(
        set(actual_production.items()) ^ set(expected_production.items()))[:20]
    assert actual_returning == expected_returning, sorted(
        set(actual_returning.items()) ^ set(expected_returning.items()))[:20]
    counts = Counter(upstream for _, upstream in expected_production.values())
    print(f'{production["cases"]} cases: {production["compared"]} compared, '
          f'{len(expected_production)} deferred {dict(sorted(counts.items()))}; with a returning '
          f'assertion host {returning["compared"]} compared and {len(expected_returning)} '
          f'deferred (utf8.cpp members)')


if __name__ == '__main__':
    main()
