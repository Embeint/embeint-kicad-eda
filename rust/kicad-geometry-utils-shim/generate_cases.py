#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public fixed-seed geometry; reference UB/liveness cases stay separate controls."""
import argparse
import json
import random
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.geometry_utils.application.ui.p001'
CASES = ROOT / 'port/cases' / (UNIT + '.jsonl')
CONTROLS = ROOT / 'port/oracle/fixtures/geometry-utils-controls.jsonl'
DIAGNOSTICS = ROOT / 'port/oracle/fixtures/geometry-utils-long-clip-diagnostics.jsonl'
LO, HI = -(1 << 31), (1 << 31) - 1
DOMAIN = 'undefined geometry utils operation'


def bits(value):
    return struct.pack('>d', value).hex()


def box(x=0, y=0, w=10, h=10):
    return dict(origin=[x, y], size=[w, h])


def clip_domain(data, explore_limit=None):
    """Only classify reached C++ arithmetic/cycles; this does not generate replies."""
    origin = list(data['box']['origin'])
    size = data['box']['size']
    values = list(data['values'])
    refs = data['refs']
    def check(n, width=32):
        if not -(1 << (width - 1)) <= n < (1 << (width - 1)):
            raise OverflowError
        return n
    def narrow(n):
        return (n + (1 << 31)) % (1 << 32) - (1 << 31)
    def read(i):
        r = refs[i]
        return origin[r == 'origin_y'] if isinstance(r, str) else values[r]
    def write(i, n):
        r = refs[i]
        if isinstance(r, str): origin[r == 'origin_y'] = n
        else: values[r] = n
    def outcode(x, y):
        c = 2 if y < origin[1] else 1 if y > narrow(check(origin[1] + size[1], 64)) else 0
        if x < origin[0]: c |= 4
        elif x > narrow(check(origin[0] + size[0], 64)): c |= 8
        return c
    try:
        codes = [outcode(read(0), read(1)), outcode(read(2), read(3))]
        seen = set()
        while codes[0] or codes[1]:
            if codes[0] & codes[1]: return None
            key = tuple(origin + values + codes)
            if key in seen: return 'nonterminating ClipLine operation'
            seen.add(key)
            if explore_limit is not None and len(seen) > explore_limit:
                raise RuntimeError(json.dumps(data))
            chosen = codes[0] or codes[1]
            x1, y1, x2, y2 = [read(i) for i in range(4)]
            if chosen & 3:
                y = narrow(check(origin[1]+size[1], 64)) if chosen & 1 else origin[1]
                a, b, divisor = check(x2-x1), check(y-y1), check(y2-y1)
                base = x1
            else:
                x = narrow(check(origin[0]+size[0], 64)) if chosen & 8 else origin[0]
                a, b, divisor = check(y2-y1), check(x-x1), check(x2-x1)
                base = y1
            product = check(a*b, 64)
            if divisor == 0 or (product == -(1 << 63) and divisor == -1):
                raise OverflowError
            quotient = abs(product) // abs(divisor)
            if (product < 0) != (divisor < 0): quotient = -quotient
            result = narrow(check(base+quotient, 64))
            if chosen & 3: x = result
            else: y = result
            endpoint = 0 if chosen == codes[0] else 2
            write(endpoint, x)
            write(endpoint+1, y)
            codes[endpoint // 2] = outcode(read(endpoint), read(endpoint+1))
    except OverflowError:
        return DOMAIN
    return None


def generate():
    public, controls, diagnostics = [], [], []
    def request(name, data): return dict(unit=UNIT, case=name, input=data)
    def add(name, data): public.append(request(name, data))
    def refuse(name, data, message=DOMAIN):
        controls.append(dict(request=request(name, data), error=dict(kind='invalid_input', message=message)))
    def clip(name, data):
        try:
            message = clip_domain(data, explore_limit=1000)
        except RuntimeError:
            # Preserve every candidate exceeding generator exploration separately.
            # This is neither a C++ refusal nor a liveness classification. Native
            # validation must resolve these requests; no parity is claimed here.
            diagnostics.append(request(name, data))
            return
        if message: refuse(name,data,message)
        else: add(name,data)
    radii = [LO, -1000, -1, 0, 1, 2, 10, 1000, 1000000, HI]
    errors = [LO, -1, 0, 1, 2, 3, 10, 1000, HI]
    angles = [0., -0., 1., -1., 45., -90., 180., 360., 720., 1e-300, 1e20, float('nan'), float('inf'), -float('inf')]
    for i, (r,e) in enumerate((r,e) for r in radii for e in errors):
        for j,a in enumerate(angles):
            add(f'arc-{i}-{j}',dict(op='arc_count',radius=r,error=e,angle=bits(a)))
            if j >= 10:
                add(f'arc-diagnostic-{i}-{j}',dict(op='arc_count',radius=r,error=e,angle=bits(a),diagnostic_host=True))
    for r in radii:
        for n in [LO,-1,0,1,2,3,4,8,16,1000,1000000,HI]:
            add(f'delta-{r}-{n}',dict(op='delta_radius',radius=r,count=n))
    add('scope-nested-copy-assign',dict(op='correction_scope',steps=[
        dict(op='query',error=-17),dict(op='construct',id=0),dict(op='query',error=17),
        dict(op='construct',id=1),dict(op='destroy',id=1),dict(op='query',error=17),
        dict(op='copy',id=2,source=0),dict(op='query',error=17),dict(op='construct',id=3),
        dict(op='assign',id=3,source=2),dict(op='query',error=17),dict(op='destroy',id=2),
        dict(op='query',error=17),dict(op='destroy',id=0),dict(op='destroy',id=3),dict(op='query',error=HI)]))
    rng = random.Random(0x6E0177)
    for i in range(200):
        steps, live = [], set()
        for _ in range(rng.randrange(1,100)):
            empty = sorted(set(range(16))-live)
            if not live or (empty and rng.randrange(3)==0):
                k = rng.choice(empty)
                if live and rng.randrange(2): steps.append(dict(op='copy',id=k,source=rng.choice(sorted(live))))
                else: steps.append(dict(op='construct',id=k))
                live.add(k)
            elif rng.randrange(3)==0:
                k = rng.choice(sorted(live)); steps.append(dict(op='destroy',id=k)); live.remove(k)
            else:
                steps.append(dict(op='assign',id=rng.choice(sorted(live)),source=rng.choice(sorted(live))))
            steps.append(dict(op='query',error=rng.choice([LO,-1,0,1,HI])))
        add(f'scope-random-{i}',dict(op='correction_scope',steps=steps))
    for i in range(1600):
        b = box(*(rng.randrange(-1000,1001) for _ in range(4)))
        values = [rng.randrange(-2000,2001) for _ in range(4)]
        refs = [rng.choice([0,1,2,3,'origin_x','origin_y']) for _ in range(4)] if i % 2 else [0,1,2,3]
        data = dict(op='clip',box=b,values=values,refs=refs)
        clip(f'clip-{i}',data)
    boundary = [LO,LO+1,-1,0,1,HI-1,HI]
    for i in range(500):
        b = box(*(rng.choice(boundary) for _ in range(4)))
        data = dict(op='clip',box=b,values=[rng.choice(boundary) for _ in range(4)],refs=[rng.choice([0,1,2,3,'origin_x','origin_y']) for _ in range(4)])
        clip(f'clip-limit-{i}',data)
    for i in range(800):
        b = box(*(rng.randrange(-1000,1001) for _ in range(4)))
        p = [rng.randrange(-2000,2001),rng.randrange(-2000,2001)]
        add(f'outcode-{i}',dict(op='outcode',box=b,point=p))
        add(f'hit-point-{i}',dict(op='hit_point',box=b,point=p,accuracy=rng.randrange(-100,101)))
        add(f'hit-box-{i}',dict(op='hit_box',hitter=b,hittee=box(*(rng.randrange(-1000,1001) for _ in range(4))),contained=bool(i%2),accuracy=rng.randrange(-100,101)))
    for i, data in enumerate([
        dict(op='clip',box=box(0,0,(1<<63)-1,10),values=[1,0,2,0],refs=[0,1,2,3]),
        dict(op='outcode',box=box(1,0,(1<<63)-1,10),point=[1,0]),
        dict(op='hit_point',box=box(0,0,-(1<<63),10),point=[0,0],accuracy=0),
        dict(op='hit_box',hitter=box(0,0,10,10),hittee=box(1,0,(1<<63)-1,10),contained=True,accuracy=0),
    ]):
        if i in (0,2): add(f'integer64-defined-{i}',data)
        else: refuse(f'integer64-domain-{i}',data)
    # Exact short-circuit controls: overflowing far bounds remain unused here.
    add('outcode-unused-far',dict(op='outcode',box=box(1,1,(1<<63)-1,(1<<63)-1),point=[0,0]))
    add('contains-unused-far',dict(op='hit_box',hitter=box(0,0,10,10),hittee=box(20,20,(1<<63)-1,(1<<63)-1),contained=True,accuracy=0))
    chains = [dict(points=p,closed=c) for p in [[], [[0,0]], [[0,0],[10,0]],
        [[0,0],[20,0],[20,20],[0,20]], [[0,0],[0,0],[0,0]],
        [[-20,5],[30,5],[5,-20],[5,30]]] for c in [False,True]]
    shapes = [dict(kind='null'),dict(kind='circle',center=[5,5],radius=2),
        dict(kind='circle',center=[50,50],radius=1),dict(kind='circle',center=[0,0],radius=-1),
        dict(kind='segment',a=[2,2],b=[8,8],width=0),
        dict(kind='segment',a=[-5,5],b=[25,5],width=3),
        dict(kind='segment',a=[2,2],b=[2,2],width=-2),
        dict(kind='rect',box=box(3,3,4,4)),dict(kind='rect',box=box(8,8,-4,-4)),
        *[dict(kind='chain',chain=c) for c in chains],
        *[dict(kind='simple',chain=c) for c in chains],
        dict(kind='compound',children=[]),
        dict(kind='compound',children=[dict(kind='null'),dict(kind='circle',center=[5,5],radius=2)]),
        dict(kind='compound',children=[dict(kind='compound',children=[dict(kind='null')])])]
    for i,c in enumerate(chains):
        for contained in [False,True]:
            for j,s in enumerate(shapes):
                add(f'hit-shape-{i}-{j}-{contained}',dict(op='hit_shape',hitter=c,shape=s,contained=contained))
            add(f'compound-null-contained-{i}',dict(op='hit_shape',hitter=dict(c,closed=True),shape=dict(kind='compound',children=[None]),contained=True)) if contained else None
            for j,b in enumerate([box(),box(5,5,-10,-10),box(2,3,0,0)]):
                add(f'hit-chain-box-{i}-{j}-{contained}',dict(op='hit_chain_box',hitter=c,box=b,contained=contained))
                for a in [0.,-0.,90.,180.,270.,-90.,360.,30.,-45.,180.0001,float('nan'),float('inf')]:
                    add(f'hit-rotated-{i}-{j}-{contained}-{bits(a)}',dict(op='hit_rotated_box',hitter=c,box=b,angle=bits(a),center=[2,-3],contained=contained))
    # Both sides of the real native chain-pair spatial-index crossover are
    # reached; the guard must keep actual candidate order and early exits.
    for n in [63,64,65,100,256]:
        a=dict(points=[[i,(i%2)*10] for i in range(n)],closed=True)
        b=dict(points=[[i,100+(i%2)*10] for i in range(n)],closed=True)
        add(f'indexed-chain-separated-{n}',dict(op='hit_shape',hitter=a,shape=dict(kind='chain',chain=b),contained=False))
        b=dict(points=[[i,-5+(i%2)*20] for i in range(n)],closed=True)
        add(f'indexed-chain-crossing-{n}',dict(op='hit_shape',hitter=a,shape=dict(kind='chain',chain=b),contained=False))
    # Protocol, constructor-budget and reference-identity errors are distinct
    # from reached C++ arithmetic/liveness controls.
    for i,(data,message) in enumerate([
        ({},'expected string: op'),
        (dict(op='missing'),'unknown operation'),
        (dict(op='arc_count',radius=1,error=1,angle='nan'),'invalid hex: angle'),
        (dict(op='clip',box=box(),values=[0,0,1,1],refs=[0,1,2,4]),'invalid reference'),
        (dict(op='clip',box=box(),values=[0],refs=[0,1,2,3]),'expected four values'),
        (dict(op='correction_scope',steps=[dict(op='destroy',id=0)]),'scope slot empty'),
        (dict(op='correction_scope',steps=[dict(op='construct',id=64)]),'invalid scope id'),
        (dict(op='hit_shape',hitter=dict(points=[[0,0]]*4097,closed=False),shape=dict(kind='null'),contained=False),'input budget exceeded'),
    ]): refuse(f'protocol-{i}',data,message)
    # Reached callee arithmetic, before any unavailable collision overload.
    refuse('circle-nearest-overflow',dict(op='hit_shape',hitter=dict(points=[[LO,0],[HI,0]],closed=False),shape=dict(kind='circle',center=[0,0],radius=1),contained=False))
    refuse('segment-half-width-overflow',dict(op='hit_shape',hitter=dict(points=[[0,0],[1,1]],closed=False),shape=dict(kind='segment',a=[0,0],b=[1,0],width=HI),contained=False))
    for a in [30.,90.]:
        refuse(f'rotated-origin-overflow-{bits(a)}',dict(op='hit_rotated_box',hitter=dict(points=[],closed=False),box=box(LO,0,1,1),angle=bits(a),center=[1,0],contained=False))
    add('zero-rotation-unused-far-size',dict(op='hit_rotated_box',hitter=dict(points=[],closed=False),box=box(1,0,(1<<63)-1,10),angle=bits(0.),center=[LO,0],contained=False))
    # AddShape permits a direct null, while flattening dereferences each child.
    # Retain all original streams as prefixes and isolate the construction UB.
    empty_hitter = dict(points=[],closed=False)
    for name, children in [
        ('direct-null', [None]),
        ('nested-empty', [dict(kind='compound',children=[])]),
        ('nested-nonnull', [dict(kind='compound',children=[dict(kind='null')])]),
    ]:
        add('construction-'+name,dict(op='hit_shape',hitter=empty_hitter,shape=dict(kind='compound',children=children),contained=False))
    for name, children in [
        ('null', [None]),
        ('nonnull-then-null', [dict(kind='null'),None]),
        ('deeper-null', [dict(kind='compound',children=[None])]),
    ]:
        refuse('flatten-'+name,dict(op='hit_shape',hitter=empty_hitter,shape=dict(kind='compound',children=[dict(kind='compound',children=children)]),contained=False))
    return public, controls, diagnostics


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check',action='store_true')
    args = parser.parse_args()
    for path, rows in zip([CASES,CONTROLS,DIAGNOSTICS],generate()):
        content = ''.join(json.dumps(row,separators=(',',':'),allow_nan=False)+'\n' for row in rows)
        if args.check:
            if path.read_bytes() != content.encode(): raise SystemExit(f'generated bytes differ: {path}')
        else:
            path.write_text(content,encoding='utf-8',newline='\n')
        print(f'{path.name}: {len(rows)} rows')


if __name__ == '__main__':
    main()
