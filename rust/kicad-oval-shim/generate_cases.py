#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public oval cases; no design/customer data."""
import argparse
import json
from pathlib import Path
import random

UNIT = 'libs.kimath.src.geometry.oval.application.ui.p001'
PATH = Path(__file__).resolve().parents[2] / 'port/cases' / (UNIT + '.jsonl')

def requests():
    rows = []
    def add(name, op, a, b, width, **extra):
        rows.append(dict(unit=UNIT, case=name, input=dict(op=op, a=a, b=b, width=width, **extra)))
    directions = [(1000,0),(0,1000),(-1000,0),(0,-1000),(1000,1000),(-1000,1000),
                  (-1000,-1000),(1000,-1000),(997,173),(-19,37),(0,0)]
    # Every low-byte mask: all six real flags and both ignored bits, in every quadrant.
    for i, delta in enumerate(directions):
        for flags in range(256):
            add(f'flags-{i}-{flags}', 'key_points', [19,-23],
                [19+delta[0],-23+delta[1]], 31, flags=flags)
    for width in [-2147483648,-999999,-31,-3,-1,0,1,2,3,4,5,31,1000000,2147483647]:
        for i, delta in enumerate(directions):
            # The full-width extremes use a singleton so total length remains representable.
            if abs(width) > 2000000000 and delta != (0,0):
                continue
            add(f'width-{width}-{i}', 'key_points', [0,0], list(delta), width, flags=0xffffffff)
    for n in [-2147483648,-2147483647,-1000000000,0,1000000000,2147483646,2147483647]:
        for flags in [0,1,64,128,0x80000000,0xffffffff]:
            add(f'extreme-{n}-{flags}', 'key_points', [n,n], [n,n], 0, flags=flags)
    rng = random.Random(0x0A1C2026)
    for i in range(1800):
        a=[rng.randint(-1000000,1000000) for _ in range(2)]
        b=[rng.randint(-1000000,1000000) for _ in range(2)]
        add(f'seeded-{i}', 'key_points', a,b,rng.randint(-100000,100000),flags=rng.getrandbits(32))
    # Tiny caps take the real successful one-segment polygonization path. Larger caps
    # retain geometry_utils owner deferrals until that dependency is accepted.
    for i, delta in enumerate(directions):
        for width in [-31,-3,-1,0,1,2,3,4,5,31,1001]:
            add(f'chain-{i}-{width}', 'chain', [19,-23], [19+delta[0],-23+delta[1]],width)
    for i in range(100):
        a=[rng.randint(-10000,10000) for _ in range(2)]
        b=[rng.randint(-10000,10000) for _ in range(2)]
        add(f'chain-seeded-{i}', 'chain',a,b,rng.choice([0,1,2,3,4,17,100,1000]))
    return rows

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');a=p.parse_args()
    data=''.join(json.dumps(row,separators=(',',':'))+'\n' for row in requests()).encode()
    if a.check:
        if PATH.read_bytes()!=data: raise SystemExit('oval corpus differs from fixed-seed generator')
    else: PATH.write_bytes(data)
    print(len(requests()),'public oval requests')
if __name__=='__main__': main()
