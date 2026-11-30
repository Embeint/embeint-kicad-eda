#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check the deferral accounting of the include thin p004 comparison.

--report is the kicad-difftest --partial report. Every case is compared or deferred, and the
deferrals are exactly, derived here from the inputs alone:
- a line_reader_construct request: its reader constructor (common/richio.cpp,
  common.application.ui.p033), which the oracle runs genuinely with its ReadLine calls;
- a parser request: its STRING_LINE_READER constructor when it has a reader, else the generated
  STROKE_PARAMS_LEXER( LINE_READER* ) base constructor (build.common.generated.ui.p001);
- a string_formatter request whose constructor succeeds and whose last call reaches an
  out-of-line OUTPUTFORMATTER or STRING_FORMATTER body (richio.cpp).
Each deferred case's retained oracle reply must be a successful result: the genuine body ran.
No fixture case and no inline body defers.
"""
import argparse
from collections import Counter
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.application.thin.replacement.p004'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
RICHIO = 'common.application.ui.p033'
LEXER = 'build.common.generated.ui.p001'
STRING_CTOR = 'STRING_LINE_READER::STRING_LINE_READER( const std::string&, const wxString& )'
CONSTRUCTORS = {
    'base': 'LINE_READER::LINE_READER',
    'string': STRING_CTOR,
    'string_copy': STRING_CTOR,
    'file': 'FILE_LINE_READER::FILE_LINE_READER( FILE*, const wxString&, bool, unsigned, unsigned )',
    'inputstream': 'INPUTSTREAM_LINE_READER::INPUTSTREAM_LINE_READER',
}
FORMATTER = {
    'indent': 'OUTPUTFORMATTER::Indent',
    'quotes': 'OUTPUTFORMATTER::Quotes',
    'quotew': 'OUTPUTFORMATTER::Quotew',
    'get_quote_char': 'OUTPUTFORMATTER::GetQuoteChar( const char* ) const',
    'strip_useless': 'STRING_FORMATTER::StripUseless',
}


def expected(inp):
    """The (unit, upstream) deferral the shim must report for this input, or None."""
    if inp['op'] == 'line_reader_construct':
        return RICHIO, CONSTRUCTORS[inp['kind']]
    if inp['op'] == 'parser':
        if inp['reader'] is None:
            return LEXER, 'STROKE_PARAMS_LEXER::STROKE_PARAMS_LEXER( LINE_READER* )'
        return RICHIO, STRING_CTOR
    if inp['op'] == 'string_formatter' and inp['calls'] and not (inp['args'] and inp['args'][0] < 0):
        last = inp['calls'][-1]
        if last['call'] == 'print':
            if last['nest'] is None:
                return RICHIO, 'OUTPUTFORMATTER::Print( const char*, ... )'
            return RICHIO, 'OUTPUTFORMATTER::Print( int, const char*, ... )'
        if last['call'] in FORMATTER:
            return RICHIO, FORMATTER[last['call']]
    return None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--report', required=True)
    args = parser.parse_args()
    report = json.loads(Path(args.report).read_text(encoding='utf-8'))
    assert report['unit'] == UNIT and report['mode'] == 'partial', args.report
    assert report['failures'] == 0 and report['unprocessed'] == 0, report.get('error')
    assert not report['run_faults'] and not report['extra_replies'], args.report
    inputs = {}
    for line in CASES.read_text(encoding='utf-8').splitlines():
        case = json.loads(line)
        inputs[case['case']] = case['input']
    want = {case: d for case, inp in inputs.items() if (d := expected(inp)) is not None}
    got = {o['case']: (o['unit'], o['upstream']) for o in report['outcomes']
           if o['outcome'] == 'deferred'}
    assert got == want, sorted(set(got.items()) ^ set(want.items()))[:20]
    for o in report['outcomes']:
        if o['outcome'] == 'deferred':
            assert 'result' in json.loads(o['oracle']), (o['case'], o['oracle'][:200])
    kinds = Counter(got.values())
    print(f'{report["cases"]} cases: {report["compared"]} compared, {len(got)} deferred, each '
          f'with a successful genuine oracle reply: '
          f'{dict(sorted((f"{u}: {s}", n) for (u, s), n in kinds.items()))}')


if __name__ == '__main__':
    main()
