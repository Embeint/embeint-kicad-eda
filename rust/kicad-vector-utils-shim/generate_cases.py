#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed defined operations and separate reached-UB/protocol controls."""
import argparse
import json
import random
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.vector_utils.application.pure.p001'
MIN, MAX = -2**31, 2**31-1


def generate():
    public, controls = [], []

    def add(value, error=None):
        rows = controls if error else public
        request = dict(unit=UNIT, case=('control-' if error else 'vector-')+str(len(rows)), input=value)
        rows.append(dict(request=request, error=dict(kind='invalid_input', message=error)) if error else request)

    def checked(x):
        if not MIN <= x <= MAX:
            raise ArithmeticError
        return x

    def trunc(x, g):
        if g == 0 or (x == MIN and g == -1):
            raise ArithmeticError
        return (abs(x)//abs(g)) * (-1 if (x < 0) != (g < 0) else 1)

    def round_guard(x, g, op):
        if op == 'round_grid':
            v = checked(x + (trunc(checked(-g), 2) if x < 0 else trunc(g, 2)))
        elif op == 'round_nw':
            v = checked(checked(x-g)+1) if x < 0 else x
        else:
            v = x if x < 0 else checked(checked(x+g)-1)
        checked(trunc(v,g)*g)

    boundary = [MIN,MIN+1,-1001,-11,-10,-5,-2,-1,0,1,2,5,10,11,1001,MAX-1,MAX]
    grids = [MIN,MIN+1,-1000,-11,-3,-2,-1,0,1,2,3,11,1000,MAX-1,MAX]
    for op in ['round_grid','round_nw','round_se']:
        for x in boundary:
            for g in grids:
                p=[x, boundary[(boundary.index(x)+7)%len(boundary)]]
                try:
                    for n in p:
                        round_guard(n,g,op)
                    error=None
                except ArithmeticError:
                    error='undefined vector utils operation'
                add(dict(op=op,point=p,grid=g),error)
    rng=random.Random(0x17820261207)
    segments=[[[0,0],[0,0]],[[0,0],[3,4]],[[10,0],[0,0]],[[0,0],[1,1]],[[1,-1],[-1,1]],[[100,100],[100,100]],[[0,0],[MAX,0]],[[MIN,0],[-1,0]]]
    points=[[0,0],[1,1],[3,4],[5,0],[0,5],[-1,-1],[10,10]]
    ops=['direction','projects','length_ratio','projected_ratio','nearest_endpoint']
    for seg in segments:
        for p in points:
            for op in ops:
                error=None
                if op == 'length_ratio' and any(not MIN <= p[i]-seg[0][i] <= MAX for i in range(2)):
                    error='undefined vector utils operation'
                add(dict(op=op,segment=seg,point=p),error)
    for i in range(1200):
        seg=[[rng.randint(-1000000,1000000) for _ in range(2)] for _ in range(2)]
        p=[rng.randint(-1000000,1000000) for _ in range(2)]
        if i%13==0:
            seg[1]=seg[0][:]
        if i%7==0:
            p=seg[i%2][:]
        for op in ops:
            add(dict(op=op,segment=seg,point=p))
    # Widened Distance is defined over the full int domain and ties select A.
    for a in [[MIN,MIN],[MAX,MAX],[MIN,MAX],[0,0]]:
        for b in [[MIN,MIN],[MAX,MAX],[MAX,MIN],[0,0]]:
            for p in [[MIN,MAX],[MAX,MIN],[0,0],a,b]:
                add(dict(op='nearest_endpoint',segment=[a,b],point=p))
    domain='undefined vector utils operation'
    for op in ['direction','length_ratio']:
        add(dict(op=op,segment=[[MIN,0],[MAX,0]],point=[MAX,MAX]),domain)
    for op in ['projects','projected_ratio']:
        add(dict(op=op,segment=[[MIN,MIN],[MAX,MAX]],point=[0,0]),domain)
    for value,message in [
        ({},'expected string: op'), ({'op':'unknown'},'unknown operation'),
        ({'op':'round_grid','point':[0,0]},'unexpected or missing field'),
        ({'op':'round_grid','point':[0],'grid':1},'expected point'),
        ({'op':'round_nw','point':[0,0],'grid':True},'integer out of range'),
        ({'op':'projects','segment':[],'point':[0,0]},'expected segment'),
        ({'op':'projects','segment':[[0,0],[1,1]],'point':[MAX+1,0]},'integer out of range'),
    ]:
        add(value,message)
    return public,controls


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--check',action='store_true');args=p.parse_args()
    public,controls=generate()
    for path,rows in [(ROOT/'port/cases'/(UNIT+'.jsonl'),public),
                      (ROOT/'port/oracle/fixtures/vector-utils-controls.jsonl',controls)]:
        text=''.join(json.dumps(r,separators=(',',':'))+'\n' for r in rows)
        if args.check:
            assert path.read_bytes()==text.encode(),str(path)+' is stale'
        else:
            path.write_text(text,newline='\n')
        print(path.name,len(rows))


if __name__=='__main__':
    main()
