#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public fixed-seed geometry only. Undefined operations stay in separate refusal controls."""
import argparse
import itertools
import json
import random
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.convex_hull.application.ui.p001'
CASES = ROOT / 'port/cases' / (UNIT + '.jsonl')
CONTROLS = ROOT / 'port/oracle/fixtures/convex-hull-controls.jsonl'
LO, HI = -(1 << 31), (1 << 31) - 1


def bits(value):
    return struct.pack('>d', value).hex()


def defined(points):
    """Classify only the reached integer subtractions; two points never evaluate a cross."""
    p = sorted(map(tuple, points))
    if len(p) < 2:
        return True
    def cross(o, a, b):
        d = [a[0]-o[0], b[1]-o[1], a[1]-o[1], b[0]-o[0]]
        if not all(LO <= x <= HI for x in d):
            raise OverflowError
        return d[0]*d[1]-d[2]*d[3]
    h = []
    try:
        for q in p:
            while len(h) >= 2 and cross(h[-2], h[-1], q) <= 0:
                h.pop()
            h.append(q)
        t = len(h)+1
        for q in reversed(p[:-1]):
            while len(h) >= t and cross(h[-2], h[-1], q) <= 0:
                h.pop()
            h.append(q)
    except OverflowError:
        return False
    return True


def generate():
    public, controls = [], []
    def request(name, data):
        return dict(unit=UNIT, case=name, input=data)
    def add(name, data):
        public.append(request(name, data))
    def refuse(name, data, message='undefined convex hull operation'):
        controls.append(dict(request=request(name, data), error=dict(kind='invalid_input', message=message)))
    specials = [[], [[1,2]], [[HI,LO]], [[0,0],[0,0]], [[1,1]]*6,
                [[LO,LO],[HI,HI]], [[HI,LO],[LO,HI]],
                [[0,0],[2,0],[2,2],[0,2],[1,1]],
                [[0,0],[1,0],[2,0],[3,0]], [[2,1],[0,1],[1,1],[0,1]],
                [[LO,0],[LO+1,1],[LO+2,0]], [[HI,HI],[HI-1,HI-1],[HI-2,HI]]]
    for i,p in enumerate(specials):
        for initial in [[], [[17,-19],[23,29]]]:
            add(f'special-{i}-{len(initial)}', dict(op='points', points=p, initial=initial))
    for i,p in enumerate(specials):
        add(f"aliased-{i}",dict(op="in_place",initial=p))
    # Every ordering of degenerate and ordinary small point multisets.
    grid = [[-1,-1],[0,0],[1,-1],[1,1],[-1,1]]
    for i,p in enumerate(itertools.product(grid, repeat=4)):
        add(f'grid-{i}', dict(op='points', points=p, initial=[[99,88]]))
    rng = random.Random(0xC0A7E173)
    for i in range(900):
        n = rng.randrange(0, 100)
        origin = rng.choice([0, LO+50000, HI-50000])
        p = [[origin+rng.randrange(-20000,20001),rng.randrange(-20000,20001)] for _ in range(n)]
        rng.shuffle(p)
        add(f'random-{i}', dict(op='points', points=p))
    for n in [256,1024,4096]:
        add(f'large-{n}', dict(op='points', points=[[i,(i*i)%101] for i in range(n)]))
    # Exact-domain boundary: classify full int range without a conservative coordinate bound.
    values = [LO,LO+1,-1,0,1,HI-1,HI]
    for i in range(350):
        p = [[rng.choice(values),rng.choice(values)] for _ in range(rng.randrange(2,10))]
        data = dict(op='points', points=p)
        if defined(p): add(f'int-limits-{i}',data)
        else: refuse(f'int-overflow-{i}',data)
    outlines = [[], [[]], [[[7,-5]]], [[[0,0],[20,0],[10,20]]],
                [[[0,0],[1,0],[1,1]], [[30,30],[40,40],[50,30]]],
                [[[0,0],[20,0],[10,20]], [[100,100],[101,100],[100,101]]]]
    for i, polylines in enumerate(outlines):
        polygons = [[line] for line in polylines]
        for initial in [[], [[3,5],[-7,11]]]:
            add(f'polygon-default-{i}-{len(initial)}',dict(op='polygons',polygons=polygons,initial=initial))
            for a in [0.,-0.,45.,90.,180.,270.,360.,-90.,450.,30.,1e300,1e-300]:
                add(f'polygon-transform-{i}-{len(initial)}-{bits(a)}',dict(op='transformed',polygons=polygons,initial=initial,position=[11,-7],angle=bits(a)))
    # Holes are ignored even when their points would overflow hull arithmetic if visited.
    for i in range(250):
        polygons = []
        for _ in range(rng.randrange(0,7)):
            outline = [[rng.randrange(-10000,10001),rng.randrange(-10000,10001)] for _ in range(rng.randrange(0,30))]
            polygons.append([outline, [[LO,HI],[HI,LO]]])
        add(f'holes-{i}',dict(op='transformed',polygons=polygons,initial=[[13,17]],position=[9,-11],angle=bits(rng.uniform(-2000,2000))))
    for x in [float('nan'),float('inf'),-float('inf')]:
        add(f'nonfinite-unused-{bits(x)}',dict(op='transformed',polygons=[],position=[HI,LO],angle=bits(x)))
        for diagnostic in [False,True]:
            add(f'nonfinite-used-{bits(x)}-{diagnostic}',dict(op='transformed',polygons=[],initial=[[1,2]],position=[0,0],angle=bits(x),diagnostic_host=diagnostic))
    for i,(p,a) in enumerate([([LO,0],90.),([0,LO],180.),([0,LO],270.)]):
        refuse(f'rotate-negation-{i}',dict(op='transformed',polygons=[],initial=[p],position=[0,0],angle=bits(a)))
    for i,(p,pos) in enumerate([([HI,0],[1,0]),([LO,0],[-1,0]),([0,HI],[0,1]),([0,LO],[0,-1])]):
        refuse(f'translate-overflow-{i}',dict(op='transformed',polygons=[],initial=[p],position=pos,angle=bits(0.)))
    refuse('missing-outline',dict(op='polygons',polygons=[[]]))
    refuse('missing-outline-later',dict(op='polygons',polygons=[[[[1,2]]],[]]))
    # Overflow logs are defined, with a real host continuation as a separate observation.
    for i,p in enumerate([[HI,HI],[LO,LO],[HI,LO],[LO,HI]]):
        for diagnostic in [False,True]:
            add(f'rotation-log-{i}-{diagnostic}',dict(op='transformed',polygons=[],initial=[p,[1,2]],position=[0,0],angle=bits(45.),diagnostic_host=diagnostic))
        position = [[-1,7],[1,7],[7,1],[7,-1]][i]
        for diagnostic in [False,True]:
            add(f'rotation-log-translation-{i}-{diagnostic}',dict(op='transformed',polygons=[],initial=[[1,2],p,[3,4]],position=position,angle=bits(45.),diagnostic_host=diagnostic))
    for i,(p,pos) in enumerate([([HI,HI],[1,0]),([LO,LO],[-1,0])]):
        for diagnostic in [False,True]:
            refuse(f'undefined-after-log-{i}-{diagnostic}',dict(op='transformed',polygons=[],initial=[p],position=pos,angle=bits(45.),diagnostic_host=diagnostic))
            if not diagnostic:
                controls[-1]['rust_unported'] = dict(kind='unported',unit='libs.kimath.src.math.util.application.ui.p001',upstream='wxOnAssert')
    malformed=[({'op':'bad'},'unknown operation'),({'op':'points','points':[True]},'expected point'),
               ({'op':'points','points':[[True,0]]},'integer out of range'),
               ({'op':'points','points':[[HI+1,0]]},'integer out of range'),
               ({'op':'points','points':[[0,0]]*4097},'too many points'),
               ({'op':'points'},'unexpected or missing field'),
               ({'op':'transformed','polygons':[],'position':[0,0],'angle':'nan'},'invalid hex: angle'),
               ({'op':'transformed','polygons':[],'position':[0,0],'angle':bits(0.),'diagnostic_host':0},'expected bool: diagnostic_host')]
    for i,(data,message) in enumerate(malformed): refuse(f'malformed-{i}',data,message)
    assert len({r['case'] for r in public}) == len(public)
    assert len({c['request']['case'] for c in controls}) == len(controls)
    return public, controls


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--check',action='store_true');args=parser.parse_args()
    public, controls=generate()
    for path,rows in [(CASES,public),(CONTROLS,controls)]:
        text=''.join(json.dumps(r,separators=(',',':'),allow_nan=False)+'\n' for r in rows)
        if args.check:
            assert path.read_bytes()==text.encode(),f'generated file differs: {path}'
        else:
            path.write_text(text,encoding='utf-8',newline='\n')
    print(f'{len(public)} public cases, {len(controls)} separate controls')


if __name__=='__main__': main()
