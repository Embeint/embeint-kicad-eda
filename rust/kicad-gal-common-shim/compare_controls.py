#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Controls never enter the successful public corpus.

Each control of common.gal.application.ui.p001 is a malformed request, an input whose C++
evaluation is undefined, or a harness limit. Undefined: a double converted to unsigned char or
unsigned out of range, FromHSV's never-ending hue loop or out-of-range (int) conversion, a signed
overflow in FindNearestLegacyColor, an EDA_COLOR_T outside its range, an Unsubscribe without a
subscription list, an RgbToRgba loop outside its buffers after an allocation of at most 1 MiB, and
wxImage::Scale's int overflows (ResampleBoxPrecalc, the hot-spot product). Harness limits: the
hue loop bound, the fixture's image size, an RgbToRgba allocation between 1 MiB and 2^56 bytes
(std::bad_alloc or an undefined loop, depending on memory) and a non-uniform alpha resampled
bicubically. The C++ adapter must refuse each one with exactly the recorded error before the
undefined operation, and so must Rust, with either host configuration. With --rust only, the
Rust side is checked alone.
"""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'common.gal.application.ui.p001'
FIXTURE = ROOT / 'port/oracle/fixtures/common-gal-p001-controls.jsonl'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'


def expected(control):
    return {'unit': control['request']['unit'], 'case': control['request']['case'],
            'error': control['error']}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--oracle')
    parser.add_argument('--rust', required=True)
    args = parser.parse_args()
    controls = [json.loads(s) for s in FIXTURE.read_text(encoding='utf-8').splitlines()]
    public = {json.loads(s)['case'] for s in CASES.read_text(encoding='utf-8').splitlines()}
    names = [c['request']['case'] for c in controls]
    assert len(set(names)) == len(names), 'duplicate control case'
    assert not public & set(names), sorted(public & set(names))
    requests = ''.join(json.dumps(c['request']) + '\n' for c in controls)
    programs = [[args.rust], [args.rust, '--kimath-log=deferred', '--assert-host=deferred']]
    programs += [[args.oracle]] if args.oracle else []
    for binary in programs:
        r = subprocess.run(binary, input=requests, text=True, capture_output=True, check=True,
                           timeout=120)
        out = [json.loads(s) for s in r.stdout.splitlines()]
        assert len(out) == len(controls), (binary, len(out))
        for control, reply in zip(controls, out):
            assert reply == expected(control), (binary, control['request'], reply)
    kinds = {}
    for c in controls:
        message = c['error']['message']
        key = message.split(':')[0] if ':' in message else 'malformed'
        kinds[key] = kinds.get(key, 0) + 1
    print(f'{len(controls)} controls checked on {len(programs)} program(s):',
          dict(sorted(kinds.items())))


if __name__ == '__main__':
    main()
