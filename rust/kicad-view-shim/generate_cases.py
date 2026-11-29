#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the include/view header unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/view-headers-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined pinned evaluation or a malformed input). No result is written anywhere.

Only exact integer arithmetic is evaluated, with Python integers and a splitmix64 generator
(seed SEED), so the output is identical on every host. Doubles are written as IEEE bit
patterns, never computed.

The BOX2I replay classifies every box a program passes: GetRight()/GetBottom() evaluate
ecoord_type( coord ) + size in int64_t, and BOX2::operator== (reached by every Query) negates a
negative size and moves the origin by it, also in int64_t. A program is a control exactly when
one of those leaves int64_t; the C++ adapter refuses it at that step and so does Rust.

DYNAMIC_RTREE's own int64_t area and overlap arithmetic is not guarded by the C++ adapter (as in
the accepted dynamic_rtree unit), so public programs stay inside a domain where it cannot
overflow: trees that ever hold more than MAXNODES = 16 entries (or are bulk loaded with more)
keep every corner within +-2**27, so an extent is below 2**28, an area below 2**56 and a sum of
17 areas or overlaps below 2**61. Trees that never exceed one leaf use the full int range:
a root leaf with spare room is filled, emptied and searched without area arithmetic.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.view.application.thin.replacement.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/view-headers-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
I64_MIN, I64_MAX = -2**63, 2**63 - 1
LIMIT = 4096
MAXNODES = 16
SMALL = 2**26
SEED = 0x766965775F703031
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined view operation'}


class Rng:
    """splitmix64."""

    def __init__(self, seed):
        self.state = seed % 2**64

    def next(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) % 2**64
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) % 2**64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) % 2**64
        return z ^ (z >> 31)

    def below(self, n):
        """Uniform in [0, n) by rejection, exact for every n <= 2**64."""
        assert 0 < n <= 2**64
        limit = 2**64 - 2**64 % n
        while True:
            v = self.next()
            if v < limit:
                return v % n

    def between(self, lo, hi):
        return lo + self.below(hi - lo + 1)

    def choice(self, seq):
        return seq[self.below(len(seq))]

    def chance(self, num, den):
        return self.below(den) < num


class Undefined(Exception):
    """The pinned evaluation reaches signed overflow."""


def L(v):
    if not I64_MIN <= v <= I64_MAX:
        raise Undefined
    return v


def corners(box):
    """The GetX/GetRight/GetY/GetBottom sums every VIEW_RTREE member evaluates."""
    if box in ('default', 'max'):
        return
    x, y, w, h = box
    L(x + w)
    L(y + h)


def normalize(box):
    """BOX2::Normalize() on a copy, as operator== evaluates it (height, then width)."""
    if box in ('default', 'max'):
        return
    x, y, w, h = box
    for coord, size in ((y, h), (x, w)):
        if size < 0:
            L(-size)
            L(coord - (-size))


def defined(program):
    """True when no step of an rtree program reaches undefined BOX2I arithmetic."""
    try:
        for step in program:
            op = step['op']
            if op == 'insert':
                corners(step['box'])
            elif op == 'remove' and step['box'] is not None:
                corners(step['box'])
            elif op == 'query':
                corners(step['box'])
                normalize(step['box'])
            elif op == 'bulk_load':
                for _, box in step['entries']:
                    corners(box)
    except Undefined:
        return False
    return True


# Forced transparency values: signed zeros, ordinary and extreme finite values, subnormals,
# infinities, quiet and signalling NaNs with payloads (stored and returned bit for bit).
SPECIAL_BITS = [
    0x0000000000000000, 0x8000000000000000, 0x3FF0000000000000, 0xBFF0000000000000,
    0x3FE0000000000000, 0x3FB999999999999A, 0x3FEFFFFFFFFFFFFF, 0x3FF0000000000001,
    0x7FEFFFFFFFFFFFFF, 0xFFEFFFFFFFFFFFFF, 0x0010000000000000, 0x000FFFFFFFFFFFFF,
    0x0000000000000001, 0x8000000000000001, 0x7FF0000000000000, 0xFFF0000000000000,
    0x7FF8000000000000, 0xFFF8000000000000, 0x7FF8000000000001, 0x7FFFFFFFFFFFFFFF,
    0xFFFFFFFFFFFFFFFF, 0x7FF0000000000001, 0x7FF4000000000000, 0xFFF4000000000001,
    0x7FF7FFFFFFFFFFFF, 0x4059000000000000, 0xC0590CCCCCCCCCCD,
]
LAYERS = [INT_MIN, INT_MIN + 1, -1000, -1, 0, 1, 2, 63, 64, 125, 1000, INT_MAX - 1, INT_MAX]
ARGS = [[], [False], [True], [False, False], [False, True], [True, False], [True, True]]


def hexbits(v):
    return f'{v:016x}'


def item_step(rng):
    op = rng.choice(['is_sch_item', 'is_board_item', 'view_priv_data', 'set_forced_transparency',
                     'get_forced_transparency', 'view_get_lod', 'view_draw'])
    if op == 'set_forced_transparency':
        bits = rng.choice(SPECIAL_BITS) if rng.chance(1, 2) else rng.next()
        return {'op': op, 'value': hexbits(bits)}
    if op in ('view_get_lod', 'view_draw'):
        layer = rng.choice(LAYERS) if rng.chance(1, 2) else rng.between(INT_MIN, INT_MAX)
        return {'op': op, 'layer': layer}
    return {'op': op}


def item_cases(rng):
    out = []
    full = [{'op': 'is_sch_item'}, {'op': 'is_board_item'}, {'op': 'view_priv_data'},
            {'op': 'get_forced_transparency'}, {'op': 'view_get_lod', 'layer': 0},
            {'op': 'view_draw', 'layer': 0}]
    for args in ARGS:
        out.append({'op': 'item', 'args': args, 'steps': full})
    for bits in SPECIAL_BITS:
        out.append({'op': 'item', 'args': [], 'steps': [
            {'op': 'set_forced_transparency', 'value': hexbits(bits)},
            {'op': 'get_forced_transparency'},
            {'op': 'view_priv_data'}]})
    for _ in range(24):
        a, b = rng.next(), rng.next()
        out.append({'op': 'item', 'args': rng.choice(ARGS), 'steps': [
            {'op': 'set_forced_transparency', 'value': hexbits(a)},
            {'op': 'get_forced_transparency'},
            {'op': 'set_forced_transparency', 'value': hexbits(b)},
            {'op': 'get_forced_transparency'},
            {'op': 'get_forced_transparency'}]})
    for layer in LAYERS:
        out.append({'op': 'item', 'args': rng.choice(ARGS), 'steps': [
            {'op': 'view_get_lod', 'layer': layer}, {'op': 'view_draw', 'layer': layer},
            {'op': 'view_get_lod', 'layer': layer}]})
    out.append({'op': 'item', 'args': [True, True], 'steps': []})
    for _ in range(160):
        steps = [item_step(rng) for _ in range(rng.between(1, 24))]
        out.append({'op': 'item', 'args': rng.choice(ARGS), 'steps': steps})
    return out


def coord(rng, scale):
    if scale is None:
        if rng.chance(1, 6):
            return rng.choice([INT_MIN, INT_MIN + 1, -1, 0, 1, INT_MAX - 1, INT_MAX])
        return rng.between(INT_MIN, INT_MAX)
    return rng.between(-scale, scale)


def size(rng, scale):
    if scale is None:
        r = rng.below(8)
        if r == 0:
            # Beyond int: GetRight's KiCheckedCast narrows modulo 2**32 on this target.
            return rng.between(-2**40, 2**40)
        if r == 1:
            return rng.choice([0, 1, -1, INT_MAX, -INT_MAX, 2 * INT_MAX, -2 * INT_MAX,
                               2**32, -2**32, 2**62, -2**62])
        return rng.between(-2**32, 2**32)
    if rng.chance(1, 10):
        return 0
    return rng.between(-scale, scale)


def box(rng, scale):
    """[x, y, w, h], whose corners stay within +-2*scale when scale is set."""
    r = rng.below(40)
    if r == 0:
        return 'default'
    if r == 1 and scale is None:
        return 'max'
    return [coord(rng, scale), coord(rng, scale), size(rng, scale), size(rng, scale)]


def query_box(rng, scale):
    r = rng.below(20)
    if r == 0:
        return 'max'
    if r == 1:
        return 'default'
    if r == 2:
        # Equal to SetMaximum() only after Normalize: the full-tree search through operator==.
        return [INT_MAX, INT_MAX, -2 * INT_MAX, -2 * INT_MAX]
    if r == 3:
        # One unit short of the maximum box: searched by its own corners.
        return [-INT_MAX, -INT_MAX, 2 * INT_MAX - 1, 2 * INT_MAX]
    if r == 4:
        return [INT_MIN, INT_MIN, 2**32 - 1, 2**32 - 1]
    if r < 8:
        return box(rng, None)
    return box(rng, scale)


class Program:
    """Builds one rtree program, tracking what the tree holds so removals can hit or miss."""

    def __init__(self, rng, scale, capacity):
        self.rng = rng
        self.scale = scale
        self.capacity = capacity
        self.steps = []
        self.held = []
        self.inserted = 0

    def item(self):
        r = self.rng.below(12)
        if r == 0:
            return None
        if r == 1 and self.held:
            return self.rng.choice(self.held)[0]
        return self.rng.below(LIMIT)

    def insert(self):
        if self.inserted >= self.capacity:
            return False
        item, b = self.item(), box(self.rng, self.scale)
        self.steps.append({'op': 'insert', 'item': item, 'box': b})
        self.held.append((item, b))
        self.inserted += 1
        return True

    def remove(self):
        rng = self.rng
        r = rng.below(6)
        if self.held and r < 3:
            i = rng.below(len(self.held))
            item, b = self.held.pop(i)
            # The stored box, no box (full search) or a different box (fallback search).
            which = rng.below(3)
            rb = b if which == 0 else None if which == 1 else box(rng, self.scale)
            self.steps.append({'op': 'remove', 'item': item, 'box': rb})
        elif r == 3:
            self.steps.append({'op': 'remove', 'item': self.item(), 'box': None})
        else:
            self.steps.append({'op': 'remove', 'item': self.item(),
                               'box': box(rng, self.scale)})

    def query(self):
        rng = self.rng
        stop = 0 if rng.chance(2, 3) else rng.between(1, 6)
        self.steps.append({'op': 'query', 'box': query_box(rng, self.scale), 'stop': stop})

    def bulk(self, count):
        entries = [[self.item(), box(self.rng, self.scale)] for _ in range(count)]
        self.steps.append({'op': 'bulk_load', 'entries': entries})
        self.held = [(i, b) for i, b in entries]
        self.inserted = count

    def clear(self):
        self.steps.append({'op': 'remove_all'})
        self.held = []

    def random_step(self, weights):
        r = self.rng.below(sum(weights))
        for kind, w in zip(('insert', 'remove', 'query', 'empty', 'clear'), weights):
            if r < w:
                break
            r -= w
        if kind == 'insert':
            if not self.insert():
                self.query()
        elif kind == 'remove':
            self.remove()
        elif kind == 'query':
            self.query()
        elif kind == 'empty':
            self.steps.append({'op': 'is_empty'})
        else:
            self.clear()


def rtree_cases(rng):
    out = []
    # The empty tree.
    for b in ['max', 'default', [0, 0, 0, 0], [INT_MIN, INT_MIN, 2**32, 2**32],
              [INT_MAX, INT_MAX, -2 * INT_MAX, -2 * INT_MAX], [5, 5, -10, -10]]:
        out.append([{'op': 'is_empty'}, {'op': 'query', 'box': b, 'stop': 0},
                    {'op': 'remove', 'item': 0, 'box': None},
                    {'op': 'remove', 'item': None, 'box': b if b != 'max' else None},
                    {'op': 'remove_all'}, {'op': 'is_empty'}])
    out.append([{'op': 'bulk_load', 'entries': []}, {'op': 'is_empty'},
                {'op': 'query', 'box': 'max', 'stop': 0}])
    # Visitor stop values on one leaf of overlapping boxes.
    base = [{'op': 'insert', 'item': i, 'box': [i, i, 10, 10]} for i in range(12)]
    for stop in range(0, 14):
        out.append(base + [{'op': 'query', 'box': [5, 5, 0, 0], 'stop': stop},
                           {'op': 'query', 'box': 'max', 'stop': stop}])
    # Null items, duplicates of one item and removal by identity.
    out.append([{'op': 'insert', 'item': None, 'box': [0, 0, 5, 5]},
                {'op': 'insert', 'item': 7, 'box': [0, 0, 5, 5]},
                {'op': 'insert', 'item': 7, 'box': [1, 1, 5, 5]},
                {'op': 'insert', 'item': None, 'box': [2, 2, 5, 5]},
                {'op': 'query', 'box': 'max', 'stop': 0},
                {'op': 'remove', 'item': 7, 'box': None},
                {'op': 'query', 'box': 'max', 'stop': 0},
                {'op': 'remove', 'item': None, 'box': [9, 9, 1, 1]},
                {'op': 'query', 'box': 'max', 'stop': 0},
                {'op': 'remove', 'item': 7, 'box': [1, 1, 5, 5]},
                {'op': 'remove', 'item': None, 'box': None},
                {'op': 'is_empty'}, {'op': 'query', 'box': 'max', 'stop': 0}])
    # Single-leaf trees over the full coordinate range.
    for _ in range(260):
        p = Program(rng, None, MAXNODES)
        if rng.chance(1, 5):
            p.bulk(rng.between(0, MAXNODES))
        for _ in range(rng.between(1, 40)):
            p.random_step((5, 3, 5, 1, 1))
        p.query()
        out.append(p.steps)
    # Multi-level trees: splits, forced reinsertion, condensation and fallback removal.
    for count, programs in ((40, 60), (120, 30), (400, 10), (1200, 3)):
        for _ in range(programs):
            p = Program(rng, SMALL, count)
            if rng.chance(1, 3):
                p.bulk(rng.between(MAXNODES + 1, count))
            while p.inserted < count:
                p.random_step((10, 4, 2, 1, 0) if rng.chance(9, 10) else (10, 4, 2, 1, 1))
            for _ in range(rng.between(1, 8)):
                p.query()
            for _ in range(rng.between(0, count)):
                p.random_step((1, 6, 2, 1, 0))
            p.query()
            p.steps.append({'op': 'is_empty'})
            out.append(p.steps)
    # Deep trees drained by exact removals, so internal nodes underflow and their orphans are
    # reinserted; a query every 200 steps observes the intermediate trees.
    for count in (300, 700, 1200, 2000):
        p = Program(rng, SMALL, count)
        while p.inserted < count:
            p.insert()
        p.query()
        drained = 0
        while p.held:
            i = rng.below(len(p.held))
            item, b = p.held.pop(i)
            p.steps.append({'op': 'remove', 'item': item, 'box': b})
            drained += 1
            if drained % 200 == 0:
                p.query()
        p.steps.append({'op': 'is_empty'})
        p.query()
        out.append(p.steps)
    # Bulk loads alone, then mutation of the packed tree.
    for count in (1, 2, 15, 16, 17, 31, 32, 33, 255, 256, 257, 1000, 4096):
        p = Program(rng, SMALL, count + 64)
        p.bulk(count)
        for _ in range(6):
            p.query()
        for _ in range(64):
            p.random_step((4, 4, 2, 0, 0))
        p.query()
        out.append(p.steps)
    return out


def group_cases(rng):
    """VIEW_GROUP( nullptr ), then SetLayer and ViewGetLayers (which returns { m_layer })."""
    out = [[], [{'op': 'view_get_layers'}]]
    for layer in LAYERS:
        out.append([{'op': 'set_layer', 'layer': layer}, {'op': 'view_get_layers'}])
    for _ in range(30):
        steps = []
        for _ in range(rng.between(1, 12)):
            if rng.chance(1, 2):
                layer = rng.choice(LAYERS) if rng.chance(1, 3) else rng.between(INT_MIN, INT_MAX)
                steps.append({'op': 'set_layer', 'layer': layer})
            else:
                steps.append({'op': 'view_get_layers'})
        out.append(steps)
    return out


def colour(rng):
    return [hexbits(rng.choice(SPECIAL_BITS) if rng.chance(1, 2) else rng.next())
            for _ in range(4)]


def overlay_cases(rng):
    """VIEW_OVERLAY(), then its colour getters and setters."""
    getters = [{'op': 'get_stroke_color'}, {'op': 'get_fill_color'}]
    out = [[], getters]
    for bits in SPECIAL_BITS:
        c = [hexbits(bits)] * 4
        out.append([{'op': 'set_stroke_color', 'color': c}] + getters
                   + [{'op': 'set_fill_color', 'color': c}] + getters)
    for _ in range(30):
        steps = []
        for _ in range(rng.between(1, 12)):
            r = rng.below(4)
            if r < 2:
                steps.append(getters[r])
            else:
                op = 'set_stroke_color' if r == 2 else 'set_fill_color'
                steps.append({'op': op, 'color': colour(rng)})
        out.append(steps)
    return out


def build():
    rng = Rng(SEED)
    cases, controls = [], []

    def add(prefix, inp):
        cases.append({'unit': UNIT, 'case': f'{prefix}-{sum(c["case"].startswith(prefix + "-") for c in cases):05d}',
                      'input': inp})

    add('constants', {'op': 'constants'})
    for inp in item_cases(rng):
        add('item', inp)
    for steps in rtree_cases(rng):
        assert defined(steps), steps
        assert len(steps) <= LIMIT
        add('rtree', {'op': 'rtree', 'steps': steps})
    for steps in group_cases(rng):
        add('group', {'op': 'group', 'steps': steps})
    for steps in overlay_cases(rng):
        add('overlay', {'op': 'overlay', 'steps': steps})

    def control(name, inp, error):
        controls.append({'request': {'unit': UNIT, 'case': f'control-{name}', 'input': inp},
                         'error': error})

    def undefined(name, steps):
        assert not defined(steps), name
        control(name, {'op': 'rtree', 'steps': steps}, UNDEFINED)

    ok = [{'op': 'insert', 'item': 1, 'box': [0, 0, 10, 10]},
          {'op': 'query', 'box': 'max', 'stop': 0}]
    undefined('insert-right', [{'op': 'insert', 'item': 0, 'box': [1, 0, I64_MAX, 0]}])
    undefined('insert-right-low', [{'op': 'insert', 'item': 0, 'box': [-1, 0, I64_MIN, 0]}])
    undefined('insert-bottom', [{'op': 'insert', 'item': None, 'box': [0, INT_MAX, 0, I64_MAX]}])
    undefined('insert-after-steps', ok + [{'op': 'insert', 'item': 2, 'box': [INT_MIN, 0, I64_MIN, 0]}])
    undefined('remove-right', ok + [{'op': 'remove', 'item': 1, 'box': [5, 0, I64_MAX - 4, 0]}])
    undefined('remove-bottom', [{'op': 'remove', 'item': 1, 'box': [0, -2, 0, I64_MIN + 1]}])
    undefined('query-right', ok + [{'op': 'query', 'box': [1, 1, I64_MAX, 1], 'stop': 0}])
    undefined('query-bottom', [{'op': 'query', 'box': [0, -5, 0, I64_MIN], 'stop': 1}])
    # Corners are defined; operator=='s Normalize negates INT64_MIN.
    undefined('query-normalize-width', ok + [{'op': 'query', 'box': [5, 0, I64_MIN, 0], 'stop': 0}])
    undefined('query-normalize-height', [{'op': 'query', 'box': [0, 7, 3, I64_MIN], 'stop': 0}])
    undefined('bulk-second-entry', [{'op': 'bulk_load', 'entries': [
        [0, [0, 0, 1, 1]], [1, [INT_MAX, 0, I64_MAX, 0]], [2, [0, 0, 1, 1]]]}])
    undefined('bulk-after-steps', ok + [{'op': 'bulk_load', 'entries': [
        [None, [0, INT_MIN, 0, I64_MIN]]]}])

    def malformed(name, inp, message):
        control(name, inp, {'kind': 'invalid_input', 'message': message})

    ins = {'op': 'insert', 'item': 0, 'box': [0, 0, 1, 1]}
    malformed('unknown-op', {'op': 'view'}, 'unknown operation')
    malformed('no-op', {'steps': []}, 'expected op string')
    malformed('op-type', {'op': 1}, 'expected op string')
    malformed('constants-extra', {'op': 'constants', 'x': 1}, 'unexpected or missing field')
    malformed('item-missing', {'op': 'item', 'args': []}, 'unexpected or missing field')
    malformed('item-extra', {'op': 'item', 'args': [], 'steps': [], 'x': 0},
              'unexpected or missing field')
    malformed('item-args-type', {'op': 'item', 'args': {}, 'steps': []}, 'expected array')
    malformed('item-args-many', {'op': 'item', 'args': [True, True, 1], 'steps': []},
              'too many arguments')
    malformed('item-args-bool', {'op': 'item', 'args': [True, 0], 'steps': []}, 'expected bool')
    malformed('item-steps-type', {'op': 'item', 'args': [], 'steps': 3}, 'expected array')
    malformed('item-steps-many', {'op': 'item', 'args': [], 'steps': [{'op': 'is_sch_item'}] * (LIMIT + 1)},
              'too many steps')
    malformed('item-step-object', {'op': 'item', 'args': [], 'steps': [1]}, 'expected object')
    malformed('item-step-op', {'op': 'item', 'args': [], 'steps': [{'layer': 1}]},
              'expected op string')
    malformed('item-step-unknown', {'op': 'item', 'args': [], 'steps': [{'op': 'view_bbox'}]},
              'unknown operation')
    malformed('item-step-extra', {'op': 'item', 'args': [], 'steps': [{'op': 'is_sch_item', 'x': 1}]},
              'unexpected or missing field')
    malformed('item-hex-upper', {'op': 'item', 'args': [], 'steps': [
        {'op': 'set_forced_transparency', 'value': '3FF0000000000000'}]}, 'invalid hex')
    malformed('item-hex-short', {'op': 'item', 'args': [], 'steps': [
        {'op': 'set_forced_transparency', 'value': '3ff'}]}, 'invalid hex')
    malformed('item-hex-type', {'op': 'item', 'args': [], 'steps': [
        {'op': 'set_forced_transparency', 'value': 1.0}]}, 'expected hex')
    malformed('item-layer-range', {'op': 'item', 'args': [], 'steps': [
        {'op': 'view_get_lod', 'layer': INT_MAX + 1}]}, 'integer out of range')
    malformed('item-layer-float', {'op': 'item', 'args': [], 'steps': [
        {'op': 'view_draw', 'layer': 0.5}]}, 'integer out of range')
    malformed('item-after-steps', {'op': 'item', 'args': [True], 'steps': [
        {'op': 'is_sch_item'}, {'op': 'view_draw', 'layer': INT_MIN - 1}]}, 'integer out of range')
    malformed('rtree-extra', {'op': 'rtree', 'steps': [], 'x': 1}, 'unexpected or missing field')
    malformed('rtree-steps-many', {'op': 'rtree', 'steps': [{'op': 'is_empty'}] * (LIMIT + 1)},
              'too many steps')
    malformed('rtree-step-unknown', {'op': 'rtree', 'steps': [{'op': 'nearest'}]},
              'unknown operation')
    malformed('rtree-item-range', {'op': 'rtree', 'steps': [{**ins, 'item': LIMIT}]}, 'invalid item')
    malformed('rtree-item-negative', {'op': 'rtree', 'steps': [{**ins, 'item': -1}]}, 'invalid item')
    malformed('rtree-item-float', {'op': 'rtree', 'steps': [{**ins, 'item': 1.5}]}, 'invalid item')
    malformed('rtree-box-length', {'op': 'rtree', 'steps': [{**ins, 'box': [0, 0, 1]}]},
              'expected box')
    malformed('rtree-box-name', {'op': 'rtree', 'steps': [{**ins, 'box': 'maximum'}]},
              'expected box')
    malformed('rtree-box-null', {'op': 'rtree', 'steps': [{**ins, 'box': None}]}, 'expected box')
    malformed('rtree-box-x', {'op': 'rtree', 'steps': [{**ins, 'box': [INT_MAX + 1, 0, 1, 1]}]},
              'integer out of range')
    malformed('rtree-box-w', {'op': 'rtree', 'steps': [{**ins, 'box': [0, 0, I64_MAX + 1, 1]}]},
              'integer out of range')
    malformed('rtree-box-h-float', {'op': 'rtree', 'steps': [{**ins, 'box': [0, 0, 1, 1.0]}]},
              'integer out of range')
    malformed('rtree-remove-missing', {'op': 'rtree', 'steps': [{'op': 'remove', 'item': 0}]},
              'unexpected or missing field')
    malformed('rtree-stop-range', {'op': 'rtree', 'steps': [
        {'op': 'query', 'box': 'max', 'stop': LIMIT + 1}]}, 'integer out of range')
    malformed('rtree-stop-negative', {'op': 'rtree', 'steps': [
        {'op': 'query', 'box': 'max', 'stop': -1}]}, 'integer out of range')
    # The box is read before the stop value.
    malformed('rtree-query-order', {'op': 'rtree', 'steps': [
        {'op': 'query', 'box': [0], 'stop': -1}]}, 'expected box')
    malformed('rtree-bulk-type', {'op': 'rtree', 'steps': [{'op': 'bulk_load', 'entries': {}}]},
              'expected array')
    malformed('rtree-bulk-many', {'op': 'rtree', 'steps': [
        {'op': 'bulk_load', 'entries': [[0, 'default']] * (LIMIT + 1)}]}, 'too many entries')
    malformed('rtree-bulk-entry', {'op': 'rtree', 'steps': [
        {'op': 'bulk_load', 'entries': [[0, 'default', 1]]}]}, 'expected entry')
    malformed('rtree-bulk-entry-type', {'op': 'rtree', 'steps': [
        {'op': 'bulk_load', 'entries': [5]}]}, 'expected array')
    # Every entry is parsed before any box is evaluated.
    malformed('rtree-bulk-parse-first', {'op': 'rtree', 'steps': [
        {'op': 'bulk_load', 'entries': [[0, [1, 0, I64_MAX, 0]], [LIMIT, 'default']]}]},
              'invalid item')
    # The C++ adapter refuses these after constructing the group or overlay; Rust defers at the
    # constructor, which comes first.
    for name, inp, message, upstream in (
            ('group-step-unknown', {'op': 'group', 'steps': [{'op': 'add', 'item': 0}]},
             'unknown operation', 'KIGFX::VIEW_GROUP::VIEW_GROUP'),
            ('overlay-color-length', {'op': 'overlay', 'steps': [
                {'op': 'set_fill_color', 'color': ['0000000000000000'] * 3}]},
             'expected color', 'KIGFX::VIEW_OVERLAY::VIEW_OVERLAY')):
        controls.append({'request': {'unit': UNIT, 'case': f'control-{name}', 'input': inp},
                         'error': {'kind': 'invalid_input', 'message': message},
                         'rust_unported': {'upstream': upstream,
                                           'unit': 'common.view.application.ui.p002'}})
    malformed('group-extra', {'op': 'group', 'steps': [], 'layer': 0},
              'unexpected or missing field')
    malformed('rtree-after-steps', {'op': 'rtree', 'steps': ok + [{'op': 'is_empty', 'x': 0}]},
              'unexpected or missing field')
    return cases, controls


def render(rows):
    return ''.join(json.dumps(r, separators=(', ', ': ')) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, controls = build()
    names = [c['case'] for c in cases] + [c['request']['case'] for c in controls]
    assert len(set(names)) == len(names), 'duplicate case'
    outputs = {CASES: render(cases), CONTROLS: render(controls)}
    if args.check:
        for path, text in outputs.items():
            assert path.read_bytes() == text.encode(), f'{path} differs from the generator'
        print(f'{len(cases)} cases and {len(controls)} controls match')
        return
    for path, text in outputs.items():
        path.write_bytes(text.encode())
    print(f'wrote {len(cases)} cases and {len(controls)} controls')


if __name__ == '__main__':
    main()
