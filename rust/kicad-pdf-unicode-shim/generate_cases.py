#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public fixed-seed formatter inputs, without expected numerical results."""
import argparse
import json
from pathlib import Path
import random
ROOT = Path(__file__).resolve().parents[2]
UNIT = 'common.plotters.application.pure.p001'
CASES = ROOT / 'port/cases' / (UNIT + '.jsonl')
CONTROLS = ROOT / 'port/oracle/fixtures/pdf-unicode-controls.jsonl'

def build():
    rng = random.Random(20261207)
    values = set(range(256))
    for boundary in (0x7ff, 0x800, 0xd7ff, 0xd800, 0xdbff, 0xdc00, 0xdfff, 0xe000,
                     0xffff, 0x10000, 0x10ffff, 0x110000, 0x7fffffff, 0x80000000, 0xffffffff):
        values.update(n for n in range(boundary-2, boundary+3) if 0 <= n <= 0xffffffff)
    # First and last low surrogate for every high surrogate; every low-surrogate
    # value in two different high-surrogate groups. This catches shifts/masks/order.
    for n in range(1024):
        values.update((0x10000 + (n << 10), 0x103ff + (n << 10), 0x10000+n, 0x10fc00+n))
    values.update(range(0xd800, 0xe000))
    values.update(rng.randrange(0x10000) for _ in range(256))
    values.update(rng.randrange(0x10000, 0x110000) for _ in range(256))
    values.update(rng.getrandbits(32) for _ in range(256))
    cases = [{'unit':UNIT,'case':f'codepoint-{n:08x}','input':{'codepoint':n}} for n in sorted(values)]
    controls = []
    malformed = [({}, 'expected codepoint field'),
                 ({'codepoint':0,'extra':0}, 'expected codepoint field'),
                 ({'value':0}, 'expected codepoint field')]
    malformed += [({'codepoint':v},'codepoint outside uint32') for v in
                  (-1, -2147483648, 4294967296, 18446744073709551615, 1.0, -0.0,
                   1e-300, True, False, None, '65', [], {}, {'$serde_json::private::Number':'65'})]
    for n,(inp,msg) in enumerate(malformed):
        controls.append({'request':{'unit':UNIT,'case':f'control-{n}','input':inp},
                         'error':{'kind':'invalid_input','message':msg}})
    return cases, controls

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check',action='store_true')
    args=parser.parse_args()
    for path,rows in zip((CASES,CONTROLS),build()):
        text=''.join(json.dumps(row,separators=(',',':'))+'\n' for row in rows)
        if args.check:
            if path.read_bytes()!=text.encode():
                raise SystemExit('generator drift: '+str(path))
        else:
            path.write_text(text,encoding='utf8',newline='\n')
        print(path.name,len(rows))
if __name__=='__main__':
    main()
