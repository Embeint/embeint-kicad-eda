#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Deterministic p006 corpus. Integer-only PRNG/input construction; no host libm.

Random programs use bounded coordinates so every evaluated integer operation is defined.
Boundary programs are selected per operation, not by excluding large shape states. Separate
controls cover each int intermediate, invalid index, malformed request and harness resource cap.
"""
import argparse
import json
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.include.geometry.application.ui.p006'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/shape-basic-controls.jsonl'
LO, HI = -(1 << 31), (1 << 31) - 1


class Random:
    def __init__(self):
        self.state = 0x23061987

    def n(self, low, high):
        self.state = (1664525 * self.state + 1013904223) & 0xffffffff
        return low + self.state % (high - low + 1)

    def point(self):
        return [self.n(-10000, 10000), self.n(-10000, 10000)]


def angle(n):
    return struct.pack('>d', n).hex()


def call(name, **kwargs):
    return {'call': name, **kwargs}


def request(name, shape, calls):
    return {'unit': UNIT, 'case': name, 'input': {'shape': shape, 'calls': calls}}


def rect(p=None, size=None, ctor='size', **extra):
    return {'kind': 'rect', 'ctor': ctor, 'position': p or [0, 0], 'size': size or [10, 20], **extra}


def segment(a=None, b=None, width=0, **extra):
    return {'kind': 'segment', 'ctor': 'points', 'a': a or [0, 0], 'b': b or [10, 0], 'width': width, **extra}


def simple(points=None, **extra):
    return {'kind': 'simple', 'ctor': 'chain', 'chain': {'points': points or [], **extra}}


def generate():
    cases, controls = [], []

    def add(name, shape, calls):
        cases.append(request(name, shape, calls))

    def refuse(name, shape, calls, message='undefined p006 operation'):
        controls.append({'request': request(name, shape, calls),
                         'error': {'kind': 'invalid_input', 'message': message},
                         'followup': request(name + '-continuation', {'kind': 'rect', 'ctor': 'default'},
                                             [call('inflate', offset=7), call('diagonal'), call('clone')])})

    for kind in ('rect', 'segment', 'simple'):
        base = {'kind': kind, 'ctor': 'default'}
        add(kind + '-default', base, [call('state'), call('bbox'), call('clone'),
                                     call('clone_mutate', vector=[3, -5]), call('state')])
        add(kind + '-clone-allocation-failure', {**base, 'allocation_failure': True},
            [call('clone_failure'), call('move', vector=[4, 9]), call('state'), call('bbox')])
        for name in ('collide_empty', 'collide_empty_mtv'):
            for clearance in (LO, -1, 0, 1, HI):
                for outs in ({}, {'actual': -987}, {'location': [123, 456]},
                             {'actual': 98, 'location': [123, -456]}):
                    add(f'{kind}-{name}-{clearance}-{len(cases)}', base,
                        [call(name, clearance=clearance, **outs), call('move', vector=[2, -3]), call('state')])

    # All constructor overloads, BOX2 extended->int narrowing, signed sizes and copy radius.
    for value in (LO, LO + 1, -100, -1, 0, 1, 100, HI - 1, HI):
        for ctor in ('size', 'coords', 'box'):
            add(f'rect-{ctor}-{value}', rect([value, 0], [value, -1], ctor),
                [call('state'), call('diagonal'), call('clone')])
        add(f'rect-inflation-radius-{value}', rect(), [call('set_radius', radius=value),
            call('inflate', offset=0), call('clone'), call('bbox'), call('state')])
        add(f'segment-width-{value}', segment([0, 0], [0, 0], value),
            [call('state'), call('length'), call('clone'), call('set_width', width=7), call('bbox')])
        add(f'segment-index-{value}', {'kind': 'segment', 'ctor': 'seg',
            'seg': {'a': [value, HI], 'b': [LO, value], 'index': value}},
            [call('clone'), call('set_seg', seg={'a': [9, 3], 'b': [2, 1], 'index': value}), call('state')])
    add('rect-box-wide', rect([0, 0], [(1 << 32) - 1, 1 << 32], 'box'), [call('state'), call('clone')])
    add('rect-copy', {'kind': 'rect', 'ctor': 'copy', 'source': rect([-5, 9], [-11, 19])},
        [call('set_radius', radius=7), call('clone'), call('inflate', offset=3), call('state')])
    add('rect-corners', {'kind': 'rect', 'ctor': 'corners', 'a': [12, 90], 'b': [-3, -40]},
        [call('bbox'), call('diagonal'), call('rotate', angle=angle(90)), call('state')])
    add('simple-clear-reopen-copy', simple([[0, 0], [50, 0], [0, 50]], width=7, closed=True),
        [call('clear'), call('state'), call('clone'), call('append', point=[1, 2]),
         call('append_xy', point=[3, 4]), call('append', point=[3, 4]), call('segment', index=0),
         call('clone'), call('segment', index=1), call('state')])
    for count in range(6):
        points = [[i * 10, i % 2 * 20] for i in range(count)]
        for index in range(-count - 2, count * 2 + 2):
            add(f'simple-segment-{count}-{index}', simple(points), [call('segment', index=index), call('clone')])
            adjusted = index + count if index < 0 else index - count if index >= count else index
            if 0 <= adjusted < count:
                add(f'simple-point-{count}-{index}', simple(points), [call('point', index=index), call('dpoint', index=index)])
            else:
                refuse(f'simple-point-ub-{count}-{index}', simple(points), [call('point', index=index)])
    add('simple-copy-constructor', {'kind': 'simple', 'ctor': 'copy',
        'source': simple([[0, 0], [10, 10], [5, 3]], width=-8)}, [call('state'), call('clone'), call('bbox')])

    # Every expression-level refusal has a fresh valid continuation in the same process.
    for value in (LO, HI):
        refuse(f'corner-difference-{value}', {'kind': 'rect', 'ctor': 'corners',
            'a': [value, 0], 'b': [HI if value == LO else LO, 0]}, [])
        refuse(f'rect-position-{value}', rect([value, 0]), [call('move', vector=[-1 if value == LO else 1, 0])])
        refuse(f'seg-position-{value}', segment([value, 0], [0, value]),
               [call('move', vector=[-1 if value == LO else 1, 0])])
    for offset in (LO, HI, (1 << 30), -(1 << 30) - 1):
        refuse(f'bbox-multiplication-{offset}', rect(), [call('bbox', clearance=offset)])
        refuse(f'inflate-multiplication-{offset}', rect(), [call('inflate', offset=offset)])
    refuse('radius-intermediate-overflow', rect(), [call('set_radius', radius=HI), call('inflate', offset=1)])
    refuse('rect-width-intermediate-overflow', rect(size=[HI, 0]), [call('bbox', clearance=1)])
    refuse('segment-half-width-overflow', segment(width=HI), [call('bbox')])
    refuse('segment-min-distance-overflow', segment(width=2), [call('collide_point', point=[0, 0], clearance=HI)])
    refuse('segment-endpoint-difference', segment([LO, 0], [HI, 0]), [call('angle')])
    refuse('segment-length-sum', segment([0, 0], [HI, 0], 1), [call('length')])
    refuse('simple-box-clearance-sum', simple([[0, 0]], width=HI), [call('bbox', clearance=1)])
    refuse('simple-move-overflow', simple([[HI, 0]]), [call('move', vector=[1, 0])])
    refuse('rect-rotate-corner-overflow', rect([HI, 0], [1, 0]), [call('rotate', angle=angle(0))])
    refuse('rect-rotate-abs-overflow', rect(size=[LO, 0]), [call('rotate', angle=angle(0))])
    refuse('segment-rotate-negate-min', segment([LO, 0], [0, 0]), [call('rotate', angle=angle(90))])
    refuse('chain-point-budget', simple([[0, 0]] * 257), [], 'harness allocation budget exceeded')
    refuse('call-budget', rect(), [call('state')] * 257, 'harness call budget exceeded')
    refuse('unknown-call', rect(), [call('bogus')], 'unknown call')
    refuse('invalid-hex', rect(), [call('rotate', angle='bad')], 'invalid hex: angle')
    refuse('extra-field', rect(), [call('bbox', extra=True)], 'unexpected or missing field')

    rng = Random()
    angles = [angle(n) for n in (0, 90, -90, 180, 270, 360, 45, 17.5, -72.25)]
    for i in range(600):
        p, q = rng.point(), rng.point()
        s = rect(p, [rng.n(-2000, 2000), rng.n(-2000, 2000)], 'coords' if i % 2 else 'size')
        add(f'rect-program-{i}', s, [call('set_radius', radius=rng.n(-50, 50)), call('clone'),
            call('inflate', offset=rng.n(-100, 100)), call('bbox', clearance=rng.n(-100, 100)),
            call('rotate', angle=angles[i % len(angles)], center=q), call('diagonal'),
            call('move', vector=rng.point()), call('state')])
        s = segment(p, q, rng.n(-50, 50))
        if i % 3 == 0:
            s = {'kind': 'segment', 'ctor': 'seg', 'seg': {'a': p, 'b': q, 'index': rng.n(LO, HI)},
                 'width': rng.n(-20, 20)}
        calls = [call('bbox', clearance=rng.n(-50, 50)), call('center'), call('angle'), call('length'),
                 call('clone_mutate', vector=rng.point())]
        for j in range(4):
            kwargs = {'clearance': rng.n(-200, 200)}
            if j % 2:
                kwargs['actual'] = rng.n(-100, 100)
            if j // 2:
                kwargs['location'] = rng.point()
            calls += [call('collide_point', point=(p if j == 0 else rng.point()), **kwargs),
                      call('collide_seg', seg={'a': rng.point(), 'b': rng.point()}, **kwargs)]
        calls += [call('rotate', angle=angles[i % len(angles)]), call('move', vector=rng.point()), call('state')]
        add(f'segment-program-{i}', s, calls)
        points = [rng.point() for _ in range(rng.n(0, 8))]
        if points and i % 3 == 0:
            points += [points[0]]
        s = simple(points, width=rng.n(-30, 30), closed=bool(i % 2))
        add(f'simple-program-{i}', s, [call('clone'), call('bbox', clearance=rng.n(-30, 30)),
            call('append', point=p), call('append_xy', point=q), call('point', index=-1),
            call('segment', index=-1), call('rotate', angle=angles[i % len(angles)]),
            call('move', vector=rng.point()), call('collide_seg', seg={'a':p,'b':q}, actual=-7, location=[3,5]),
            call('collide_point', point=rng.point(), clearance=rng.n(-20,20), actual=5), call('clear'),
            call('clone'), call('append', point=q), call('state')])
    # Additive genuine arc-chain construction fixtures exercise copied arc storage/lifecycle.
    for closed in (False,True):
        s=simple([],arc_fixture=True,closed=closed,width=7)
        add(f'simple-arc-copy-storage-{closed}',s,[call('clone'),call('move',vector=[3,-5]),
            call('rotate',angle=angle(90)),call('clone_mutate',vector=[-1,2]),call('state'),call('clear'),call('clone')])
    for closed in (False,True):
        s=simple([],arc_state_fixture=True,closed=closed,width=7)
        add(f'simple-explicit-arc-state-{closed}',s,[call('clone'),call('move',vector=[3,-5]),
            call('rotate',angle=angle(90)),call('clone_mutate',vector=[-1,2]),call('state'),call('clear'),call('clone')])
    add('accepted-arc-rect-caller-fixture',{'kind':'rect','ctor':'default'},
        [call('arc_rect_fixture'),call('clone'),call('bbox')])
    for i,p in enumerate(([2147483524,729778],[2147481629,2944747])):
        add(f'segment-root-no-actual-{i}',segment([0,0],[0,0]),
            [call('collide_point',point=p,clearance=LO,location=[9,8]),call('state')])
        refuse(f'segment-root-cast-overflow-{i}',segment([0,0],[0,0]),
            [call('collide_point',point=p,clearance=LO,actual=17,location=[9,8])])
    for actual in (False,True):
        kwargs={'actual':7} if actual else {}
        shape=segment([0,0],[0,0],LO+1)
        calls=[call('collide_point',point=[1073741825,0],clearance=-1073741825,location=[2,3],**kwargs)]
        if actual:
            refuse('segment-actual-subtraction-overflow',shape,calls)
        else:
            add('segment-actual-subtraction-not-evaluated',shape,calls)
    for p in ([0,0],[0,1],[0,2],[0,3]):
        add(f'segment-strict-clearance-{p[1]}',segment([0,0],[10,0],1),
            [call('collide_point',point=p,clearance=1,actual=-5,location=[9,9]),
             call('collide_seg',seg={'a':p,'b':p},clearance=1,actual=-7,location=[8,8])])
    # Defined clamping logs only the real evaluation, never a preflight walk.
    shapes = [rect([HI, HI], [0, 0]), segment([HI, HI], [HI, HI]), simple([[HI, HI]])]
    for kind, shape in zip(('rect', 'segment', 'simple'), shapes):
        for bits in ('4046800000000000', '7ff0000000000000', '7ff8000000000000',
                     '0000000000000001', '7fefffffffffffff'):
            add(f'guard-rotation-assertions-{kind}-{bits}', shape,
                [call('rotate', angle=bits), call('state'), call('clone')])
    for width in (0, -1):
        add(f'guard-length-assertions-{width}', segment([0, 0], [HI, HI], width),
            [call('length'), call('state'), call('clone')])
    return cases, controls


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, controls = generate()
    for path, values in ((CASES, cases), (CONTROLS, controls)):
        payload = ''.join(json.dumps(v, separators=(',', ':'), sort_keys=True) + '\n' for v in values)
        if args.check:
            assert path.read_text(encoding='utf-8') == payload, path
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(payload, encoding='utf-8', newline='\n')
    print(f'{len(cases)} public programs; {len(controls)} controls with valid continuations')


if __name__ == '__main__':
    main()
