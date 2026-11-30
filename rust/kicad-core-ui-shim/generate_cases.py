#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for unit libs.core.include.core.application.ui.p001.

Writes port/cases/<unit>.jsonl (requests for the kicad_algo.h, multivector.h, raii.h, utf8.h and
json_serializers.h bodies) and port/oracle/fixtures/core-ui-headers-p001-controls.jsonl (requests
both programs must refuse, with the refusal). No result is written anywhere.

Public cases are defined by construction. The MULTIVECTOR and UTF8 scripts are generated against
small models kept here (bucket sizes and keys, libstdc++ vector capacity, iterator positions and
invalidation; string sizes and uni_iter offsets), independent of both implementations, so a
script never dereferences or erases an end position, never uses an invalidated iterator and
never steps a uni_iter past the end. A UTF8 step whose body is in utf8.cpp (deferred in Rust)
is only ever the last step of its script. Cases reaching a wx assertion are public too: the
production Rust wxOnAssert defers them and a returning assertion host continues.

Controls are the refusals: malformed requests, undefined inputs (a float-to-int conversion out of
range, a wrap loop that never terminates, invalidated or dangling iterators, end positions, null
windows and uni_iters) and harness limits (a terminating wrap loop beyond 2^28 iterations, inputs
beyond the harness's bounds, and uni_iter orderings across two strings, whose C++ result is
unspecified). uni_iter == and != across strings are defined and are public cases. No control
reaches a wx assertion before its refusal, so both assertion hosts refuse it identically.

The cases and controls added after the first published set are appended (review_cases and
review_controls) so every earlier id keeps its program; utf8-cmp-strings moved from the controls
to the cases unchanged.

Values come from fixed lists and a splitmix64 generator (exact integer arithmetic; doubles are bit
strings), so the output is byte-identical on every host. --check verifies the committed files.
"""
import argparse
import json
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.core.include.core.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/core-ui-headers-p001-controls.jsonl'
SEED = 20261130
I32_MIN, I32_MAX = -2**31, 2**31 - 1
I64_MIN, I64_MAX = -2**63, 2**63 - 1
U64_MAX = 2**64 - 1
WRAP_LIMIT = 2**28


class Rng:
    """splitmix64: deterministic everywhere."""

    def __init__(self, seed):
        self.state = seed & U64_MAX

    def next(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) & U64_MAX
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & U64_MAX
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & U64_MAX
        return z ^ (z >> 31)

    def below(self, n):
        return self.next() % n

    def between(self, lo, hi):
        return lo + self.below(hi - lo + 1)

    def pick(self, items):
        return items[self.below(len(items))]

    def chance(self, numerator, denominator):
        return self.below(denominator) < numerator


def bits(v):
    return struct.pack('>d', v).hex()


def value_of(h):
    return struct.unpack('>d', bytes.fromhex(h))[0]


SPECIAL_DOUBLES = [
    '0000000000000000', '8000000000000000', '3ff0000000000000', 'bff0000000000000',
    '3fe0000000000000', '4076800000000000', 'c076800000000000', '4066800000000000',
    '0000000000000001', '8000000000000001', '3fefffffffffffff', '3ff0000000000001',
    '7fefffffffffffff', 'ffefffffffffffff', '7ff0000000000000', 'fff0000000000000',
    '7ff8000000000000', 'fff8000000000000', '7ff0000000000001', '41dfffffffc00000',
    'c1e0000000000000', '41e0000000000000', 'c1e0000000200000', '400921fb54442d18',
    '3cb0000000000000', 'bcb0000000000000',
]


def rand_double(rng):
    kind = rng.below(4)
    if kind == 0:
        return rng.pick(SPECIAL_DOUBLES)
    if kind == 1:
        return bits(float(rng.between(-1000, 1000)))
    if kind == 2:
        return bits(rng.between(-10**6, 10**6) / 64.0)
    return '%016x' % rng.next()


def rand_int(rng, lo=I32_MIN, hi=I32_MAX):
    choice = rng.below(5)
    if choice == 0:
        return rng.pick([lo, hi, 0, -1, 1, lo + 1, hi - 1])
    if choice == 1:
        return rng.between(max(lo, -16), min(hi, 16))
    return rng.between(lo, hi)


def hexs(data):
    return bytes(data).hex()


class Out:
    def __init__(self):
        self.cases = []
        self.controls = []
        self.names = set()

    def case(self, name, inp):
        assert name not in self.names, name
        self.names.add(name)
        self.cases.append({'unit': UNIT, 'case': name, 'input': inp})

    def control(self, name, inp, message):
        assert name not in self.names, name
        self.names.add(name)
        self.controls.append({'request': {'unit': UNIT, 'case': name, 'input': inp},
                              'error': {'kind': 'invalid_input', 'message': message}})


# ---------------------------------------------------------------------------------------------
# kicad_algo.h

def algo_cases(out, rng):
    n = 0

    def add(inp):
        nonlocal n
        out.case(f'algo-{inp["op"]}-{n:05d}', inp)
        n += 1

    for pair in ([0, 0], [1, -1], [I64_MIN, I64_MAX], [-5, 7]):
        add({'op': 'run_on_pair', 'pair': pair})
    for _ in range(12):
        add({'op': 'run_on_pair', 'pair': [rand_int(rng, I64_MIN, I64_MAX) for _ in range(2)]})
    for op in ('adjacent_pairs', 'for_all_pairs'):
        for values in ([], [1], [1, 2], [3, 3, 3], [I32_MIN, I32_MAX, -1]):
            add({'op': op, 'values': values})
        for _ in range(12):
            add({'op': op, 'values': [rand_int(rng) for _ in range(rng.below(12))]})
    for _ in range(20):
        values = [rng.between(-5, 5) for _ in range(rng.below(8))]
        value = rng.between(-6, 6)
        add({'op': 'contains', 'kind': 'int', 'values': values, 'value': value})
    for values, value in ((['7ff8000000000000'], '7ff8000000000000'),
                          (['8000000000000000'], '0000000000000000'),
                          (['3ff0000000000000', '7ff0000000000000'], '7ff0000000000000'),
                          ([], '0000000000000000')):
        add({'op': 'contains', 'kind': 'double', 'values': values, 'value': value})
    for _ in range(12):
        values = [rand_double(rng) for _ in range(rng.below(6))]
        value = rng.pick(values) if values and rng.chance(1, 2) else rand_double(rng)
        add({'op': 'contains', 'kind': 'double', 'values': values, 'value': value})
    # pair_contains, every instantiation; the int32 cast of a double only where defined.
    for _ in range(10):
        a, b = rand_int(rng, I64_MIN, I64_MAX), rand_int(rng, I64_MIN, I64_MAX)
        v = rng.pick([a, b, rand_int(rng, I64_MIN, I64_MAX)])
        add({'op': 'pair_contains', 'kind': 'i64_i64', 'pair': [a, b], 'value': v})
        add({'op': 'pair_contains', 'kind': 'i64_i32', 'pair': [a, b], 'value': rand_int(rng)})
    for _ in range(10):
        a, b = rand_int(rng), rand_int(rng)
        add({'op': 'pair_contains', 'kind': 'i32_i64', 'pair': [a, b],
             'value': rng.pick([a, b, a + 2**32, b - 2**32, rand_int(rng, I64_MIN, I64_MAX)])})
        add({'op': 'pair_contains', 'kind': 'i32_u32', 'pair': [a, b],
             'value': rng.pick([a % 2**32, b % 2**32, rng.between(0, 2**32 - 1)])})
    for a, b, v in ((1, 2, '4004000000000000'), (-3, 0, 'c008cccccccccccd'),
                    (0, 5, '8000000000000000'), (I32_MIN, I32_MAX, '41dfffffffc00000'),
                    (I32_MIN, 0, 'c1e00000001fffff'), (7, 9, '3fefffffffffffff'),
                    (0, 1, '0000000000000001'), (2, I32_MIN, 'c1e0000000000000')):
        add({'op': 'pair_contains', 'kind': 'i32_f64', 'pair': [a, b], 'value': v})
    # within_wrapped_range: ints in closed form, doubles step by step, non-positive wraps assert.
    for kind, lo, hi in (('int', I32_MIN, I32_MAX), ('int64', I64_MIN, I64_MAX)):
        for val, mn, mx, wrap in ((370, 350, 10, 360), (180, 350, 10, 360), (-5, -10, 10, 360),
                                  (0, 0, 0, 1), (5, 5, 5, 5), (-360, 0, 359, 360),
                                  (720, 0, 0, 360), (10, 20, 10, 360), (3, 1, 2, 0),
                                  (3, 1, 2, -360), (1, 0, 2, lo), (hi, hi - 1, hi, hi),
                                  (lo, lo, lo + 5, hi)):
            add({'op': 'within_wrapped_range', 'kind': kind, 'val': val, 'min': mn, 'max': mx,
                 'wrap': wrap})
        for _ in range(24):
            wrap = rng.pick([360, 1000, 7, rng.between(1, 10**6), hi, rng.between(-5, 0)])
            span = rng.pick([wrap * 3, 10**6, 2**20])
            vals = [max(lo, min(hi, rng.between(-span, span))) for _ in range(3)]
            add({'op': 'within_wrapped_range', 'kind': kind, 'val': vals[0], 'min': vals[1],
                 'max': vals[2], 'wrap': wrap})
        add({'op': 'within_wrapped_range', 'kind': kind, 'val': WRAP_LIMIT, 'min': 0,
             'max': 0, 'wrap': 1})
    doubles = [('4076800000000000', 'c03e000000000000', '4024000000000000', '4076800000000000'),
               ('bbdb7cdfd9d7bdbb', '0000000000000000', '0000000000000000', '4076800000000000'),
               ('7ff8000000000000', '0000000000000000', '4076800000000000', '4076800000000000'),
               ('0000000000000000', '0000000000000000', '0000000000000000', '7ff8000000000000'),
               ('0000000000000000', '0000000000000000', '0000000000000000', '8000000000000000'),
               ('7ff0000000000000', '0000000000000000', '0000000000000000', '7ff0000000000000'),
               ('4059000000000000', '4049000000000000', '4024000000000000', '7ff0000000000000'),
               ('c08f400000000000', '4000000000000000', '4010000000000000', '400921fb54442d18'),
               ('4130000000000000', '0000000000000000', '4076800000000000', '4076800000000000')]
    for val, mn, mx, wrap in doubles:
        add({'op': 'within_wrapped_range', 'kind': 'double', 'val': val, 'min': mn, 'max': mx,
             'wrap': wrap})
    for _ in range(24):
        wrap = rng.pick(['4076800000000000', '401921fb54442d18', bits(rng.between(1, 1000) / 8.0)])
        w = value_of(wrap)
        vals = [bits(rng.between(-4000, 4000) * w / 997.0) for _ in range(3)]
        add({'op': 'within_wrapped_range', 'kind': 'double', 'val': vals[0], 'min': vals[1],
             'max': vals[2], 'wrap': wrap})
    for values in ([], [1], [1, 1], [1, 1, 2, 2, 2, 3, 1, 1], [5, 4, 4, 5, 5]):
        add({'op': 'remove_duplicates', 'values': values})
    for _ in range(12):
        add({'op': 'remove_duplicates', 'values': [rng.between(-3, 3) for _ in range(rng.below(16))]})
    for _ in range(16):
        add({'op': 'remove_duplicates_by', 'values': [rand_int(rng) for _ in range(rng.below(12))],
             'modulus': rng.pick([1, 2, 3, 7, 1000])})
    for kind, values in (('i8', [-128, -1, 0, 127]), ('i32', [I32_MIN, -1, 0, I32_MAX]),
                         ('i64', [I64_MIN, -1, 0, I64_MAX]), ('u32', [0, 2**31, 2**32 - 1]),
                         ('u64', [0, 2**63, U64_MAX])):
        for value in values:
            add({'op': 'signbit', 'kind': kind, 'value': value})
    for a, b in (([], [1]), ([1, 2, 3, 4], [9, 2, 3, 7]), ([1, 1, 1], [1, 1]), ([5], [6])):
        add({'op': 'longest_common_subset', 'kind': 'int', 'a': a, 'b': b})
    for _ in range(10):
        a = [rng.between(0, 3) for _ in range(rng.below(20))]
        b = [rng.between(0, 3) for _ in range(rng.below(20))]
        add({'op': 'longest_common_subset', 'kind': 'int', 'a': a, 'b': b})
    for _ in range(6):
        a = [rng.between(0, 1) for _ in range(rng.between(100, 512))]
        add({'op': 'longest_common_subset', 'kind': 'int', 'a': a, 'b': a[rng.below(50):]})
    for a, b in (('', ''), ('6162', '62'), ('00ff00', 'ff00')):
        add({'op': 'longest_common_subset', 'kind': 'string', 'a': a, 'b': b})
    for _ in range(6):
        add({'op': 'longest_common_subset', 'kind': 'string',
             'a': hexs(rng.below(3) for _ in range(rng.below(30))),
             'b': hexs(rng.below(3) for _ in range(rng.below(30)))})
    for kind in ('int_int', 'double_double', 'int_double', 'char_char', 'uchar_uchar'):
        for _ in range(14):
            def side():
                count = rng.below(5)
                if kind in ('char_char', 'uchar_uchar'):
                    return hexs(rng.pick([0, 1, 0x7f, 0x80, 0xff, 0x41]) for _ in range(count))
                if kind == 'int_int':
                    return [rng.between(-2, 2) for _ in range(count)]
                return [rng.pick(['0000000000000000', '8000000000000000', '3ff0000000000000',
                                  '7ff8000000000000', 'bff0000000000000', '7ff0000000000000'])
                        for _ in range(count)]
            a = side()
            if kind == 'int_double':
                a = [rng.between(-1, 1) for _ in range(rng.below(5))]
            add({'op': 'lexicographical_compare_three_way', 'kind': kind, 'a': a, 'b': side()})


def algo_controls(out):
    c = out.control
    c('algo-unknown-op', {'op': 'sort'}, 'unknown operation')
    c('algo-no-op', {'pair': [1, 2]}, 'expected string: op')
    c('algo-pair-extra', {'op': 'run_on_pair', 'pair': [1, 2], 'x': 0}, 'unexpected or missing field')
    c('algo-pair-short', {'op': 'run_on_pair', 'pair': [1]}, 'expected pair')
    c('algo-pair-range', {'op': 'run_on_pair', 'pair': [1, 2**63]}, 'integer out of range: pair')
    c('algo-values-type', {'op': 'adjacent_pairs', 'values': [1.5]}, 'expected integer: values')
    c('algo-values-not-array', {'op': 'for_all_pairs', 'values': 3}, 'expected array: values')
    c('algo-for-all-limit', {'op': 'for_all_pairs', 'values': list(range(257))},
      'harness limit: too many values')
    c('algo-contains-kind', {'op': 'contains', 'kind': 'float', 'values': [], 'value': 0},
      'unknown kind')
    c('algo-contains-bits', {'op': 'contains', 'kind': 'double', 'values': ['3FF0000000000000'],
                             'value': '0000000000000000'}, 'invalid bits: values')
    c('algo-pair-contains-nan', {'op': 'pair_contains', 'kind': 'i32_f64', 'pair': [0, 1],
                                 'value': '7ff8000000000000'},
      'undefined: static_cast<int>( double ) out of range')
    c('algo-pair-contains-high', {'op': 'pair_contains', 'kind': 'i32_f64', 'pair': [0, 1],
                                  'value': '41e0000000000000'},
      'undefined: static_cast<int>( double ) out of range')
    c('algo-pair-contains-low', {'op': 'pair_contains', 'kind': 'i32_f64', 'pair': [0, 1],
                                 'value': 'c1e0000000200000'},
      'undefined: static_cast<int>( double ) out of range')
    c('algo-pair-contains-inf', {'op': 'pair_contains', 'kind': 'i32_f64', 'pair': [0, 1],
                                 'value': 'fff0000000000000'},
      'undefined: static_cast<int>( double ) out of range')
    c('algo-pair-contains-kind', {'op': 'pair_contains', 'kind': 'u8_u8', 'pair': [0, 1],
                                  'value': 0}, 'unknown kind')
    c('algo-pair-contains-pair', {'op': 'pair_contains', 'kind': 'i32_u32', 'pair': [0, 1, 2],
                                  'value': 0}, 'expected array: pair')
    c('algo-pair-contains-u32', {'op': 'pair_contains', 'kind': 'i32_u32', 'pair': [0, 1],
                                 'value': -1}, 'integer out of range: value')
    for name, val, mn, mx, wrap in (
            ('huge', '7e37e43c8800759c', '0000000000000000', '3ff0000000000000', '3ff0000000000000'),
            ('inf', '0000000000000000', '0000000000000000', '7ff0000000000000', '4076800000000000'),
            ('neg-inf', 'fff0000000000000', '0000000000000000', '3ff0000000000000', '4076800000000000'),
            ('tiny-wrap', '3ff0000000000000', '0000000000000000', '3ff0000000000000', '0000000000000001')):
        c(f'algo-wrap-never-{name}', {'op': 'within_wrapped_range', 'kind': 'double', 'val': val,
                                      'min': mn, 'max': mx, 'wrap': wrap},
          'undefined: a wrap loop makes no progress and never terminates')
    c('algo-wrap-limit-int', {'op': 'within_wrapped_range', 'kind': 'int', 'val': WRAP_LIMIT + 1,
                              'min': 0, 'max': 0, 'wrap': 1},
      'harness limit: a wrap loop exceeds 2^28 iterations')
    c('algo-wrap-limit-int64', {'op': 'within_wrapped_range', 'kind': 'int64', 'val': 0,
                                'min': I64_MIN, 'max': 0, 'wrap': 3},
      'harness limit: a wrap loop exceeds 2^28 iterations')
    c('algo-wrap-limit-double', {'op': 'within_wrapped_range', 'kind': 'double',
                                 'val': '0000000000000000', 'min': '0000000000000000',
                                 'max': '41b0000002000000', 'wrap': '3ff0000000000000'},
      'harness limit: a wrap loop exceeds 2^28 iterations')
    c('algo-wrap-kind', {'op': 'within_wrapped_range', 'kind': 'float', 'val': 0, 'min': 0,
                         'max': 0, 'wrap': 1}, 'unknown kind')
    c('algo-wrap-range', {'op': 'within_wrapped_range', 'kind': 'int', 'val': 2**31, 'min': 0,
                          'max': 0, 'wrap': 1}, 'integer out of range: val')
    c('algo-dedup-modulus', {'op': 'remove_duplicates_by', 'values': [1], 'modulus': 0},
      'integer out of range: modulus')
    c('algo-signbit-range', {'op': 'signbit', 'kind': 'i8', 'value': 128}, 'integer out of range: value')
    c('algo-signbit-u64', {'op': 'signbit', 'kind': 'u64', 'value': -1},
      'expected unsigned integer: value')
    c('algo-signbit-kind', {'op': 'signbit', 'kind': 'bool', 'value': 0}, 'unknown kind')
    c('algo-lcs-limit', {'op': 'longest_common_subset', 'kind': 'int', 'a': [0] * 513, 'b': [0]},
      'harness limit: containers above 512 elements')
    c('algo-lcs-hex', {'op': 'longest_common_subset', 'kind': 'string', 'a': 'abc', 'b': ''},
      'invalid hex: a')
    c('algo-lex-kind', {'op': 'lexicographical_compare_three_way', 'kind': 'int_char', 'a': [],
                        'b': []}, 'unknown kind')


# ---------------------------------------------------------------------------------------------
# multivector.h

INSTANCES = {'A': (1, 4), 'B': (10, 12)}


class MvModel:
    """A container: bucket keys in order, the libstdc++ capacity of each bucket."""

    def __init__(self, inst):
        self.inst = inst
        self.first, self.last = INSTANCES[inst]
        self.count = self.last - self.first + 1
        self.keys = [[] for _ in range(self.count)]
        self.cap = [0] * self.count
        self.alive = True

    def slot(self, t):
        return 0 if t < self.first or t > self.last else t - self.first

    def in_range(self, t):
        return self.first <= t <= self.last

    def first_type(self):
        for i, b in enumerate(self.keys):
            if b:
                return self.first + i
        return self.first

    def last_type(self):
        for i in range(self.count - 1, -1, -1):
            if self.keys[i]:
                return self.first + i
        return self.first


class MvScript:
    def __init__(self, rng):
        self.rng = rng
        self.steps = []
        self.containers = {}
        self.iters = {}
        self.next_item = 1
        self.asserts = False

    def new(self, cid, inst):
        self.containers[cid] = MvModel(inst)
        self.steps.append({'call': 'new', 'c': cid, 'inst': inst})

    def invalidate(self, cid, slot, start):
        for it in self.iters.values():
            if it['c'] == cid and it['slot'] == slot and it['pos'] >= start:
                it['singular'] = True

    def push(self, cid, t, key):
        m = self.containers[cid]
        s = m.slot(t)
        size = len(m.keys[s])
        if size == m.cap[s]:
            m.cap[s] = size + max(size, 1)
            self.invalidate(cid, s, 0)
        else:
            self.invalidate(cid, s, size)
        if not m.in_range(t):
            self.asserts = True
        m.keys[s].append(key)
        item = self.next_item
        self.next_item += 1
        self.steps.append({'call': 'push_back', 'c': cid, 'item': [item, t, key]})

    def set_iter(self, iid, cid, cur, filt, pos, const):
        m = self.containers[cid]
        self.iters[iid] = {'c': cid, 'cur': cur, 'filter': filt, 'pos': pos, 'const': const,
                           'slot': m.slot(cur), 'singular': False, 'inst': m.inst}

    def make(self, call, cid, t, const, iid):
        m = self.containers[cid]
        bucket = t if t != 0 else (m.last_type() if call == 'end' else m.first_type())
        if not m.in_range(bucket):
            self.asserts = True
        pos = len(m.keys[m.slot(bucket)]) if call == 'end' else 0
        self.set_iter(iid, cid, bucket, t != 0, pos, const)
        self.steps.append({'call': call, 'c': cid, 'type': t, 'const': const, 'i': iid})

    def validate(self, it):
        m = self.containers[it['c']]
        if it['filter']:
            return
        if not m.in_range(it['cur']):
            self.asserts = True
        if it['pos'] != len(m.keys[m.slot(it['cur'])]):
            return
        n = it['cur']
        while True:
            n += 1
            if not (n <= m.last and not m.keys[m.slot(n)]):
                break
        if n <= m.last:
            it['cur'] = n
            it['pos'] = 0
            it['slot'] = m.slot(n)

    def inc(self, iid):
        it = self.iters[iid]
        m = self.containers[it['c']]
        if not m.in_range(it['cur']):
            self.asserts = True
        if it['pos'] != len(m.keys[m.slot(it['cur'])]):
            it['pos'] += 1
        self.validate(it)
        self.steps.append({'call': 'inc', 'i': iid})

    def usable(self, iid):
        it = self.iters.get(iid)
        return it is not None and not it['singular'] and self.containers[it['c']].alive

    def at_item(self, iid):
        it = self.iters[iid]
        return it['pos'] < len(self.containers[it['c']].keys[it['slot']])

    def erase(self, target, iid, jid):
        it = self.iters[iid]
        m = self.containers[it['c']]
        if not m.in_range(it['cur']):
            self.asserts = True
        self.invalidate(it['c'], it['slot'], it['pos'])
        del m.keys[it['slot']][it['pos']]
        new = dict(it)
        new['singular'] = False
        self.iters[jid] = new
        self.validate(new)
        self.steps.append({'call': 'erase', 'c': target, 'i': iid, 'j': jid})

    def clear(self, cid, t):
        m = self.containers[cid]
        if t != 0:
            if not m.in_range(t):
                self.asserts = True
            self.invalidate(cid, m.slot(t), 0)
            m.keys[m.slot(t)] = []
        else:
            for s in range(m.count):
                self.invalidate(cid, s, 0)
                m.keys[s] = []
        self.steps.append({'call': 'clear', 'c': cid, 'type': t})

    def sort(self, cid):
        m = self.containers[cid]
        for s in range(m.count):
            m.keys[s].sort()
        self.steps.append({'call': 'sort', 'c': cid})

    def unique(self, cid):
        m = self.containers[cid]
        for s in range(m.count):
            if len(m.keys[s]) > 1:
                kept = []
                for k in m.keys[s]:
                    if not kept or kept[-1] != k:
                        kept.append(k)
                m.keys[s] = kept
                self.invalidate(cid, s, len(kept))
        self.steps.append({'call': 'unique', 'c': cid})

    def walk(self, cid, t, const, iid, eid):
        """begin/end, then ne/deref/inc until the iterators meet."""
        self.make('begin', cid, t, const, iid)
        self.make('end', cid, t, const, eid)
        for _ in range(64):
            a, b = self.iters[iid], self.iters[eid]
            ne = (a['c'], a['filter'], a['cur'], a['pos']) != (b['c'], b['filter'], b['cur'], b['pos'])
            self.steps.append({'call': 'ne', 'i': iid, 'j': eid})
            if not ne:
                return
            if self.at_item(iid):
                self.steps.append({'call': self.rng.pick(['deref', 'arrow']), 'i': iid})
            self.inc(iid)


def type_choice(rng, m):
    roll = rng.below(10)
    if roll < 7:
        return rng.between(m.first, m.last)
    return rng.pick([0, -1, m.first - 1, m.last + 1, I32_MAX, I32_MIN])


def mv_script(rng, assert_free):
    s = MvScript(rng)
    count = 1 + rng.below(2)
    for cid in range(1, count + 1):
        s.new(cid, rng.pick(['A', 'B']))
    next_iter = 1
    for _ in range(rng.between(4, 40)):
        cid = rng.between(1, count)
        m = s.containers[cid]
        if not m.alive:
            continue
        op = rng.below(16)
        if op < 5:
            t = type_choice(rng, m) if not assert_free else rng.between(m.first, m.last)
            s.push(cid, t, rng.between(-3, 3))
        elif op == 5:
            t = 0 if assert_free or rng.chance(1, 2) else type_choice(rng, m)
            if assert_free and t != 0 and not m.in_range(t):
                t = 0
            s.walk(cid, t, rng.chance(1, 2), next_iter, next_iter + 1)
            next_iter += 2
        elif op == 6:
            t = rng.between(m.first, m.last) if assert_free else rng.pick([0, type_choice(rng, m)])
            s.make(rng.pick(['begin', 'end']), cid, t, rng.chance(1, 2), next_iter)
            next_iter += 1
        elif op == 7:
            live = [i for i in s.iters if s.usable(i) and not s.iters[i]['const']
                    and s.at_item(i) and (not assert_free or s.containers[s.iters[i]['c']].in_range(s.iters[i]['cur']))]
            if live:
                iid = rng.pick(live)
                same = [c for c, mm in s.containers.items()
                        if mm.alive and mm.inst == s.iters[iid]['inst']]
                s.erase(rng.pick(same), iid, next_iter)
                next_iter += 1
        elif op == 8:
            live = [i for i in s.iters if s.usable(i)]
            if live:
                iid = rng.pick(live)
                it = s.iters[iid]
                if assert_free and not s.containers[it['c']].in_range(it['cur']):
                    continue
                s.inc(iid)
        elif op == 9:
            t = rng.pick([0, rng.between(m.first, m.last)]) if assert_free else type_choice(rng, m)
            s.clear(cid, t)
        elif op == 10:
            t = rng.pick([0, rng.between(m.first, m.last)]) if assert_free else type_choice(rng, m)
            if t != 0 and not m.in_range(t):
                s.asserts = True
            s.steps.append({'call': rng.pick(['size', 'empty']), 'c': cid, 'type': t})
        elif op == 11:
            s.sort(cid)
        elif op == 12:
            s.unique(cid)
        elif op == 13:
            t = rng.between(m.first, m.last) if assert_free else type_choice(rng, m)
            if not m.in_range(t):
                s.asserts = True
            s.steps.append({'call': 'index', 'c': cid, 'type': t, 'const': rng.chance(1, 2)})
        elif op == 14:
            live = [i for i in s.iters if s.usable(i)]
            if live:
                iid = rng.pick(live)
                s.iters[next_iter] = dict(s.iters[iid])
                s.steps.append({'call': 'copy', 'i': iid, 'j': next_iter})
                next_iter += 1
        elif op == 15 and rng.chance(1, 4):
            m.alive = False
            s.steps.append({'call': 'destroy', 'c': cid})
    return s


def mv_cases(out, rng):
    for n in range(260):
        s = mv_script(rng, assert_free=n % 4 != 3)
        out.case(f'multivector-{n:05d}', {'op': 'multivector', 'steps': s.steps})
    # Fixed scenarios: sort and unique over equal keys, cross-container erase, flat iteration
    # over empty buckets, validate's skip, const iterators.
    fixed = [
        [{'call': 'new', 'c': 1, 'inst': 'A'}]
        + [{'call': 'push_back', 'c': 1, 'item': [i, 1 + i % 4, (i * 7) % 5]} for i in range(1, 41)]
        + [{'call': 'sort', 'c': 1}, {'call': 'index', 'c': 1, 'type': 2, 'const': False},
           {'call': 'unique', 'c': 1}, {'call': 'index', 'c': 1, 'type': 3, 'const': True},
           {'call': 'size', 'c': 1, 'type': 0}],
        [{'call': 'new', 'c': 1, 'inst': 'B'}, {'call': 'new', 'c': 2, 'inst': 'B'},
         {'call': 'push_back', 'c': 1, 'item': [1, 12, 0]},
         {'call': 'push_back', 'c': 1, 'item': [2, 12, 1]},
         {'call': 'begin', 'c': 1, 'type': 0, 'const': False, 'i': 1},
         {'call': 'erase', 'c': 2, 'i': 1, 'j': 2}, {'call': 'deref', 'i': 2},
         {'call': 'erase', 'c': 1, 'i': 2, 'j': 3},
         {'call': 'end', 'c': 1, 'type': 0, 'const': False, 'i': 4}, {'call': 'ne', 'i': 3, 'j': 4},
         {'call': 'size', 'c': 2, 'type': 0}],
        [{'call': 'new', 'c': 1, 'inst': 'A'}, {'call': 'begin', 'c': 1, 'type': 0, 'const': True, 'i': 1},
         {'call': 'end', 'c': 1, 'type': 0, 'const': True, 'i': 2}, {'call': 'ne', 'i': 1, 'j': 2},
         {'call': 'empty', 'c': 1, 'type': 0}, {'call': 'inc', 'i': 1}, {'call': 'ne', 'i': 1, 'j': 2}],
    ]
    for n, steps in enumerate(fixed):
        out.case(f'multivector-fixed-{n:03d}', {'op': 'multivector', 'steps': steps})


def mv_controls(out):
    c = out.control
    base = [{'call': 'new', 'c': 1, 'inst': 'A'}, {'call': 'push_back', 'c': 1, 'item': [1, 2, 0]}]

    def mv(name, steps, message):
        c(f'multivector-{name}', {'op': 'multivector', 'steps': base + steps}, message)

    mv('deref-end', [{'call': 'end', 'c': 1, 'type': 2, 'const': False, 'i': 1},
                     {'call': 'deref', 'i': 1}], 'undefined: dereferencing the end of a bucket')
    mv('erase-end', [{'call': 'end', 'c': 1, 'type': 2, 'const': False, 'i': 1},
                     {'call': 'erase', 'c': 1, 'i': 1, 'j': 2}], 'undefined: erasing the end of a bucket')
    mv('realloc', [{'call': 'begin', 'c': 1, 'type': 2, 'const': False, 'i': 1},
                   {'call': 'push_back', 'c': 1, 'item': [2, 2, 0]}, {'call': 'deref', 'i': 1}],
       'undefined: invalidated iterator')
    # Size 3 in capacity 4: no reallocation, so only the past-the-end iterator is invalidated.
    mv('past-end-push', [{'call': 'push_back', 'c': 1, 'item': [2, 2, 0]},
                         {'call': 'push_back', 'c': 1, 'item': [3, 2, 0]},
                         {'call': 'begin', 'c': 1, 'type': 2, 'const': False, 'i': 2},
                         {'call': 'end', 'c': 1, 'type': 2, 'const': False, 'i': 1},
                         {'call': 'push_back', 'c': 1, 'item': [4, 2, 0]},
                         {'call': 'deref', 'i': 2}, {'call': 'inc', 'i': 1}],
       'undefined: invalidated iterator')
    mv('erased', [{'call': 'begin', 'c': 1, 'type': 2, 'const': False, 'i': 1},
                  {'call': 'erase', 'c': 1, 'i': 1, 'j': 2}, {'call': 'copy', 'i': 1, 'j': 3}],
       'undefined: invalidated iterator')
    mv('cleared-ne', [{'call': 'begin', 'c': 1, 'type': 2, 'const': False, 'i': 1},
                      {'call': 'copy', 'i': 1, 'j': 2}, {'call': 'clear', 'c': 1, 'type': 0},
                      {'call': 'ne', 'i': 1, 'j': 2}], 'undefined: invalidated iterator')
    mv('unique-tail', [{'call': 'push_back', 'c': 1, 'item': [2, 2, 0]},
                       {'call': 'end', 'c': 1, 'type': 2, 'const': True, 'i': 1},
                       {'call': 'unique', 'c': 1}, {'call': 'inc', 'i': 1}],
       'undefined: invalidated iterator')
    mv('destroyed-iter', [{'call': 'begin', 'c': 1, 'type': 2, 'const': False, 'i': 1},
                          {'call': 'destroy', 'c': 1}, {'call': 'inc', 'i': 1}],
       'undefined: iterator of a destroyed container')
    mv('destroyed-container', [{'call': 'destroy', 'c': 1}, {'call': 'size', 'c': 1, 'type': 0}],
       'undefined: using a destroyed container')
    mv('unknown-container', [{'call': 'size', 'c': 9, 'type': 0}], 'unknown container')
    mv('unknown-iterator', [{'call': 'inc', 'i': 9}], 'unknown iterator')
    mv('duplicate-item', [{'call': 'push_back', 'c': 1, 'item': [1, 2, 0]}], 'duplicate item id')
    mv('container-in-use', [{'call': 'new', 'c': 1, 'inst': 'B'}], 'container id in use')
    mv('instantiation', [{'call': 'new', 'c': 2, 'inst': 'C'}], 'unknown instantiation')
    mv('unknown-call', [{'call': 'resize', 'c': 1}], 'unknown call')
    mv('extra-field', [{'call': 'sort', 'c': 1, 'x': 1}], 'unexpected or missing field')
    mv('item-shape', [{'call': 'push_back', 'c': 1, 'item': [5, 2]}], 'expected item')
    mv('const-erase', [{'call': 'begin', 'c': 1, 'type': 2, 'const': True, 'i': 1},
                       {'call': 'erase', 'c': 1, 'i': 1, 'j': 2}], 'iterator types differ')
    mv('cross-inst-erase', [{'call': 'new', 'c': 2, 'inst': 'B'},
                            {'call': 'begin', 'c': 1, 'type': 2, 'const': False, 'i': 1},
                            {'call': 'erase', 'c': 2, 'i': 1, 'j': 2}], 'iterator types differ')
    mv('ne-types', [{'call': 'begin', 'c': 1, 'type': 2, 'const': True, 'i': 1},
                    {'call': 'begin', 'c': 1, 'type': 2, 'const': False, 'i': 2},
                    {'call': 'ne', 'i': 1, 'j': 2}], 'iterator types differ')
    mv('const-type', [{'call': 'begin', 'c': 1, 'type': 2, 'const': 1, 'i': 1}],
       'expected boolean: const')
    mv('id-range', [{'call': 'size', 'c': 2**20 + 1, 'type': 0}], 'integer out of range: c')
    c('multivector-steps-type', {'op': 'multivector', 'steps': {}}, 'expected array: steps')
    c('multivector-limit', {'op': 'multivector', 'steps': [{'call': 'new', 'c': 1, 'inst': 'A'}]
                            + [{'call': 'push_back', 'c': 1, 'item': [i, 1, 0]} for i in range(4097)]},
      'expected array: steps')


# ---------------------------------------------------------------------------------------------
# utf8.h

DEFERRING = ['uinc', 'upostinc', 'uderef', 'uarrow', 'wx_str', 'to_wxstring', 'stream',
             'append_unicode', 'assign_wxstring', 'is_utf8', 'uni_forward', 'new-wxstring',
             'new-wchar']


def rand_bytes(rng, size=None):
    size = rng.below(9) if size is None else size
    return [rng.pick([0x61, 0x62, 0x63, 0x00, 0x80, 0xc3, 0xa9, 0xe2, 0x82, 0xac, 0xff, 0x7f,
                      0xf0, 0x9f]) for _ in range(size)]


def utf8_script(rng, final, cross=False):
    steps = []
    strings = {}
    iters = {}
    used = set()

    def touch(sid):
        for it in iters.values():
            if it['owner'] == sid:
                it['valid'] = False

    def new_string(sid):
        used.add(sid)
        kind = rng.below(4)
        data = rand_bytes(rng)
        if kind == 0 or not strings:
            steps.append({'call': 'new', 's': sid, 'from': 'string', 'bytes': hexs(data)})
            strings[sid] = list(data)
        elif kind == 1:
            steps.append({'call': 'new', 's': sid, 'from': 'cstr', 'bytes': hexs(data)})
            strings[sid] = list(data[:data.index(0)] if 0 in data else data)
        elif kind == 2:
            steps.append({'call': 'new', 's': sid, 'from': 'default'})
            strings[sid] = []
        else:
            src = rng.pick(sorted(strings))
            steps.append({'call': 'new', 's': sid, 'from': 'copy', 'src': src})
            strings[sid] = list(strings[src])

    def add_iter(call, sid):
        nonlocal next_u
        steps.append({'call': call, 's': sid, 'u': next_u})
        iters[next_u] = {'owner': sid, 'off': 0 if call == 'ubegin' else len(strings[sid]),
                         'valid': True}
        next_u += 1

    def compare_any():
        # Any two live iterators (cross scripts); orderings only where the C++ result is
        # reproducible (not between positions in two different strings).
        live = [u for u in iters if iters[u]['valid']]
        a, b = rng.pick(live), rng.pick(live)
        oa, ob = iters[a]['owner'], iters[b]['owner']
        apart = oa is not None and ob is not None and oa != ob
        steps.append({'call': 'ucmp', 'u': a, 'v': b,
                      'cmp': rng.pick(['eq', 'ne'] if apart else ['eq', 'ne', 'lt', 'le', 'gt', 'ge'])})

    for sid in range(1, 2 + rng.below(3)):
        new_string(sid)
    next_u = 1
    for _ in range(rng.between(3, 24)):
        sid = rng.pick(sorted(strings))
        s = strings[sid]
        op = rng.below(22)
        if op == 0:
            steps.append({'call': rng.pick(['c_str', 'empty', 'length', 'size', 'as_string', 'bytes']),
                          's': sid})
        elif op == 1:
            steps.append({'call': 'find', 's': sid, 'c': rng.pick([0, 0x61, 0x80, 0xff])})
        elif op == 2:
            steps.append({'call': 'find_from', 's': sid, 'c': rng.pick([0, 0x61, 0x62]),
                          'pos': rng.pick([0, 1, len(s), len(s) + 1, U64_MAX])})
        elif op == 3:
            steps.append({'call': rng.pick(['compare', 'eq_string', 'eq_cstr']), 's': sid,
                          'bytes': hexs(rng.pick([s, rand_bytes(rng), s[:-1], s + [0]]))})
        elif op == 4:
            steps.append({'call': rng.pick(['eq_utf8', 'ne_utf8', 'lt_utf8', 'gt_utf8']), 's': sid,
                          't': rng.pick(sorted(strings))})
        elif op == 5:
            call = rng.pick(['find_first_of', 'find_first_of_from'])
            step = {'call': call, 's': sid, 'bytes': hexs(rand_bytes(rng, rng.below(3)))}
            if call == 'find_first_of_from':
                step['pos'] = rng.pick([0, 2, len(s), U64_MAX])
            steps.append(step)
        elif op == 6:
            t = rng.pick(sorted(strings))
            steps.append({'call': 'append_utf8', 's': sid, 't': t})
            touch(sid)
            strings[sid] = s + strings[t]
        elif op == 7:
            c = rng.pick([0, 0x41, 0x80, 0xff])
            call = rng.pick(['append_char', 'assign_char'])
            steps.append({'call': call, 's': sid, 'c': c})
            touch(sid)
            strings[sid] = (s + [c]) if call == 'append_char' else [c]
        elif op == 8:
            data = rand_bytes(rng)
            call = rng.pick(['append_cstr', 'assign_cstr', 'assign_string'])
            steps.append({'call': call, 's': sid, 'bytes': hexs(data)})
            touch(sid)
            cut = data[:data.index(0)] if 0 in data else data
            strings[sid] = s + cut if call == 'append_cstr' else (cut if call == 'assign_cstr' else data)
        elif op == 9:
            t = rng.pick(sorted(strings))
            steps.append({'call': 'assign', 's': sid, 't': t})
            touch(sid)
            strings[sid] = list(strings[t])
        elif op == 10:
            t = rng.pick(sorted(strings))
            steps.append({'call': 'move_assign', 's': sid, 't': t})
            if t != sid:
                touch(sid)
                touch(t)
                strings[sid] = strings[t]
                strings[t] = []
        elif op == 11:
            form = rng.below(3)
            step = {'call': 'substr', 's': sid}
            if form >= 1:
                step['pos'] = rng.pick([0, 1, len(s), len(s) + 1, U64_MAX])
            if form == 2:
                step['len'] = rng.pick([0, 1, 2, U64_MAX])
            steps.append(step)
        elif op == 12:
            steps.append({'call': 'clear', 's': sid})
            touch(sid)
            strings[sid] = []
        elif op in (13, 14):
            call = rng.pick(['ubegin', 'uend'])
            steps.append({'call': call, 's': sid, 'u': next_u})
            iters[next_u] = {'owner': sid, 'off': 0 if call == 'ubegin' else len(s), 'valid': True}
            next_u += 1
        elif op == 15:
            steps.append({'call': 'unew', 'u': next_u})
            iters[next_u] = {'owner': None, 'off': None, 'valid': True}
            next_u += 1
        elif op == 16:
            live = [u for u in iters if iters[u]['valid']]
            if live:
                u = rng.pick(live)
                steps.append({'call': 'ucopy', 'u': u, 'v': next_u})
                iters[next_u] = dict(iters[u])
                next_u += 1
        elif op == 17:
            live = [u for u in iters if iters[u]['valid']]
            if live:
                u = rng.pick(live)
                it = iters[u]
                if it['owner'] is None:
                    n = 0
                else:
                    size = len(strings[it['owner']])
                    n = it['off'] - rng.between(0, size)
                steps.append({'call': 'uminus', 'u': u, 'n': n, 'v': next_u})
                iters[next_u] = {'owner': it['owner'],
                                 'off': None if it['owner'] is None else it['off'] - n, 'valid': True}
                next_u += 1
        elif op == 18:
            live = [u for u in iters if iters[u]['valid']]
            if len(live) >= 1 and cross:
                compare_any()
            elif len(live) >= 1:
                a = rng.pick(live)
                same = [u for u in live if iters[u]['owner'] in (iters[a]['owner'], None)
                        or iters[a]['owner'] is None]
                b = rng.pick(same)
                steps.append({'call': 'ucmp', 'u': a, 'v': b,
                              'cmp': rng.pick(['eq', 'ne', 'lt', 'le', 'gt', 'ge'])})
        elif op == 19:
            sid2 = max(used) + 1
            if sid2 <= 8:
                new_string(sid2)
        elif op == 20 and len(strings) > 1:
            steps.append({'call': 'destroy', 's': sid})
            touch(sid)
            del strings[sid]
        else:
            steps.append({'call': 'size', 's': sid})
    if cross:
        for sid in sorted(strings):
            add_iter('ubegin', sid)
            add_iter('uend', sid)
        for _ in range(12):
            compare_any()
    if final:
        live = [u for u in iters if iters[u]['valid'] and iters[u]['owner'] is not None]
        sid = rng.pick(sorted(strings))
        kind = rng.pick(DEFERRING)
        if kind in ('uinc', 'upostinc'):
            live = [u for u in live if iters[u]['off'] < len(strings[iters[u]['owner']])]
        if kind in ('uinc', 'upostinc', 'uderef', 'uarrow') and live:
            step = {'call': kind, 'u': rng.pick(live)}
            if kind == 'upostinc':
                step['v'] = next_u
            steps.append(step)
        elif kind in ('wx_str', 'to_wxstring', 'stream'):
            steps.append({'call': kind, 's': sid})
        elif kind == 'append_unicode':
            steps.append({'call': kind, 's': sid, 'w': rng.pick([0x41, 0xe9, 0x20ac, 0x1f600, 0xd800, 0x110000])})
        elif kind == 'assign_wxstring':
            steps.append({'call': kind, 's': sid, 'units': [0x41, 0xe9, 0, 0x1f600]})
        elif kind == 'is_utf8':
            steps.append({'call': kind, 'bytes': hexs(rand_bytes(rng))})
        elif kind == 'uni_forward':
            steps.append({'call': kind, 'bytes': hexs(rand_bytes(rng)), 'result': rng.chance(1, 2)})
        else:
            steps.append({'call': 'new', 's': max(used) + 1,
                          'from': 'wxstring' if kind == 'new-wxstring' else 'wchar',
                          'units': [0x61, 0xe9, 0x20ac]})
    return steps


def utf8_cases(out, rng):
    for n in range(220):
        out.case(f'utf8-{n:05d}', {'op': 'utf8', 'steps': utf8_script(rng, final=n % 5 == 4)})
    # compare() returns glibc memcmp's value, which depends on the length class of its SSE2
    # code: every length from 1 to 40, then longer ones, with the first difference anywhere.
    lengths = list(range(1, 41)) + [47, 48, 63, 64, 65, 95, 96, 97, 100, 128, 200, 300]
    for n, size in enumerate(lengths):
        steps = []
        for k in range(6):
            a = [rng.pick([0x00, 0x41, 0x7f, 0x80, 0xff]) for _ in range(size)]
            b = list(a)
            if k < 5:
                at = rng.below(size) if k else size - 1
                b[at] = rng.pick([v for v in (0x00, 0x01, 0x41, 0x7f, 0x80, 0xfe, 0xff) if v != a[at]])
            extra = rng.pick([[], [0x61]]) if k == 5 else []
            steps.append({'call': 'new', 's': k + 1, 'from': 'string', 'bytes': hexs(a + extra)})
            steps.append({'call': 'compare', 's': k + 1, 'bytes': hexs(b)})
        out.case(f'utf8-compare-{n:03d}', {'op': 'utf8', 'steps': steps})


def utf8_controls(out):
    c = out.control
    base = [{'call': 'new', 's': 1, 'from': 'string', 'bytes': '6162'}]

    def u(name, steps, message):
        c(f'utf8-{name}', {'op': 'utf8', 'steps': base + steps}, message)

    u('inc-end', [{'call': 'uend', 's': 1, 'u': 1}, {'call': 'uinc', 'u': 1}],
      'undefined: uni_iter steps past the end')
    u('postinc-end', [{'call': 'uend', 's': 1, 'u': 1}, {'call': 'upostinc', 'u': 1, 'v': 2}],
      'undefined: uni_iter steps past the end')
    u('inc-null', [{'call': 'unew', 'u': 1}, {'call': 'uinc', 'u': 1}],
      'undefined: uni_forward reads through a null uni_iter')
    u('deref-null', [{'call': 'unew', 'u': 1}, {'call': 'uderef', 'u': 1}],
      'undefined: uni_forward reads through a null uni_iter')
    u('minus-null', [{'call': 'unew', 'u': 1}, {'call': 'uminus', 'u': 1, 'n': 1, 'v': 2}],
      'undefined: pointer arithmetic outside the string')
    u('minus-before', [{'call': 'ubegin', 's': 1, 'u': 1}, {'call': 'uminus', 'u': 1, 'n': 1, 'v': 2}],
      'undefined: pointer arithmetic outside the string')
    u('minus-after', [{'call': 'uend', 's': 1, 'u': 1}, {'call': 'uminus', 'u': 1, 'n': -1, 'v': 2}],
      'undefined: pointer arithmetic outside the string')
    u('invalidated', [{'call': 'ubegin', 's': 1, 'u': 1}, {'call': 'append_char', 's': 1, 'c': 65},
                      {'call': 'ucopy', 'u': 1, 'v': 2}], 'undefined: invalidated uni_iter')
    u('moved-from', [{'call': 'new', 's': 2, 'from': 'default'}, {'call': 'ubegin', 's': 2, 'u': 1},
                     {'call': 'move_assign', 's': 1, 't': 2}, {'call': 'ucopy', 'u': 1, 'v': 2}],
      'undefined: invalidated uni_iter')
    u('destroyed', [{'call': 'new', 's': 2, 'from': 'default'}, {'call': 'destroy', 's': 1},
                    {'call': 'size', 's': 1}], 'undefined: using a destroyed string')
    u('unknown-string', [{'call': 'size', 's': 5}], 'unknown string')
    u('in-use', [{'call': 'new', 's': 1, 'from': 'default'}], 'string id in use')
    u('constructor', [{'call': 'new', 's': 2, 'from': 'utf16'}], 'unknown constructor')
    u('unknown-call', [{'call': 'reverse', 's': 1}], 'unknown call')
    u('missing-s', [{'call': 'reverse'}], 'unexpected or missing field')
    u('bad-hex', [{'call': 'compare', 's': 1, 'bytes': '6'}], 'invalid hex: bytes')
    u('char-range', [{'call': 'append_char', 's': 1, 'c': 256}], 'integer out of range: c')
    u('pos-type', [{'call': 'find_from', 's': 1, 'c': 0, 'pos': -1}], 'expected unsigned integer: pos')
    u('cmp-name', [{'call': 'ubegin', 's': 1, 'u': 1}, {'call': 'ucmp', 'u': 1, 'v': 1, 'cmp': 'spaceship'}],
      'unknown comparison')
    u('units', [{'call': 'new', 's': 2, 'from': 'wxstring', 'units': [2**31]}],
      'integer out of range: units')
    u('substr-extra', [{'call': 'substr', 's': 1, 'pos': 0, 'len': 1, 'x': 2}],
      'unexpected or missing field')


# ---------------------------------------------------------------------------------------------
# raii.h and json_serializers.h

def raii_cases(out, rng):
    for n, ptr in enumerate([0, 1, 0x7fff12345678, U64_MAX, 2**63]):
        out.case(f'raii-nuller-{n:03d}', {'op': 'nuller', 'ptr': ptr})
    for n, frozen in enumerate([[False], [True, False], [True, True, True, False],
                                [True] * 40 + [False]]):
        out.case(f'raii-thawer-{n:03d}', {'op': 'window_thawer', 'window': {'frozen': frozen}})
    for n in range(8):
        steps = [rng.pick(['suspend', 'resume']) for _ in range(rng.below(5))]
        out.case(f'raii-disabler-{n:03d}', {'op': 'window_disabler', 'window': n % 3 != 0,
                                            'steps': steps})


def raii_controls(out):
    c = out.control
    c('raii-thawer-null', {'op': 'window_thawer', 'window': None}, 'undefined: dereferencing a null wxWindow')
    c('raii-thawer-missing', {'op': 'window_thawer', 'window': {'frozen': [True]}}, 'missing IsFrozen reply')
    c('raii-thawer-unused', {'op': 'window_thawer', 'window': {'frozen': [False, True]}},
      'unused IsFrozen reply')
    c('raii-thawer-type', {'op': 'window_thawer', 'window': {'frozen': [0]}}, 'expected boolean: frozen')
    c('raii-thawer-shape', {'op': 'window_thawer', 'window': 3}, 'expected object')
    c('raii-disabler-steps', {'op': 'window_disabler', 'window': True, 'steps': ['modal']},
      'invalid steps')
    c('raii-disabler-window', {'op': 'window_disabler', 'window': None, 'steps': []},
      'expected boolean: window')
    c('raii-nuller-ptr', {'op': 'nuller', 'ptr': -1}, 'expected unsigned integer: ptr')


UNITS = [0x41, 0x7f, 0x80, 0x7ff, 0x800, 0xe9, 0x20ac, 0xd800, 0xdfff, 0xfffe, 0xffff, 0x10000,
         0x1f600, 0x10ffff, 0, -1, 0x110000, -2**31, 2**31 - 1]


def rand_tree(rng, depth=0):
    kind = rng.below(10 if depth < 2 else 7)
    if kind == 0:
        return ['null']
    if kind == 1:
        return ['boolean', rng.chance(1, 2)]
    if kind == 2:
        return ['integer', rand_int(rng, I64_MIN, I64_MAX)]
    if kind == 3:
        return ['unsigned', rng.pick([0, 1, U64_MAX, 2**63])]
    if kind == 4:
        return ['float', rand_double(rng) if rng.chance(1, 2) else rng.pick(SPECIAL_DOUBLES[:16])]
    if kind == 5:
        return ['string', hexs(rand_bytes(rng))]
    if kind == 6:
        return ['binary', hexs(rand_bytes(rng, 3))]
    if kind == 7:
        return ['array', [rand_tree(rng, depth + 1) for _ in range(rng.below(3))]]
    keys = sorted({hexs(rand_bytes(rng, rng.below(3))) for _ in range(rng.below(3))})
    return ['object', [[k, rand_tree(rng, depth + 1)] for k in reversed(keys)]]


def json_cases(out, rng):
    n = 0

    def add(inp):
        nonlocal n
        out.case(f'json-{inp["op"]}-{n:05d}', inp)
        n += 1

    for value in (0, 0x41, 0xffff, 0x10ffff, 0x110000, 2**32 - 1):
        add({'op': 'char_traits', 'fn': 'to_int_type', 'value': value})
        add({'op': 'char_traits', 'fn': 'to_char_type', 'value': value})
    add({'op': 'char_traits', 'fn': 'eof'})
    for units in ([], [0x41], [0x41, 0, 0x42], [0xd800], [0xffff], [0x10ffff], [-1], [-2**31, 0x41],
                  [0x41, 0x110000], [0x110000, 0x41, 0]):
        add({'op': 'wxstring_to_json', 'units': units, 'initial': ['integer', 3]})
    for _ in range(20):
        units = [rng.pick(UNITS[:16]) for _ in range(rng.below(6))]
        add({'op': 'wxstring_to_json', 'units': units, 'initial': rand_tree(rng)})
    for tree in (['string', '414243'], ['string', '41004243'], ['string', 'c3a9'], ['string', 'c0af'],
                 ['string', 'eda080'], ['string', 'f4bfbfbf'], ['string', ''], ['null'],
                 ['boolean', True], ['integer', 1], ['unsigned', 1], ['float', '3ff0000000000000'],
                 ['array', []], ['object', []], ['binary', '00']):
        add({'op': 'wxstring_from_json', 'json': tree, 'initial': [0x78]})
    for _ in range(12):
        add({'op': 'wxstring_from_json', 'json': ['string', hexs(rand_bytes(rng))], 'initial': []})
    typed = {
        'wxstring': lambda: rng.pick([None, [], [0x41, 0xe9], [0x110000], [0x41, 0, 0x42]]),
        'string': lambda: rng.pick([None, '', '41', '410042', 'ff']),
        'bool': lambda: rng.pick([None, True, False]),
        'optional_wxstring': lambda: rng.pick([None, {'inner': None}, {'inner': [0x61]},
                                               {'inner': [0x110000]}]),
    }
    for t, make in typed.items():
        for _ in range(10):
            add({'op': 'optional_to_json', 't': t, 'value': make(), 'initial': rand_tree(rng)})
        for _ in range(14):
            tree = rng.pick([['null'], ['string', hexs(rand_bytes(rng))], ['boolean', False],
                             ['integer', -1], rand_tree(rng)])
            add({'op': 'optional_from_json', 't': t, 'json': tree, 'initial': make()})


def json_controls(out):
    c = out.control
    c('json-traits-fn', {'op': 'char_traits', 'fn': 'length', 'value': 0}, 'unknown function')
    c('json-traits-range', {'op': 'char_traits', 'fn': 'to_int_type', 'value': 2**32},
      'integer out of range: value')
    c('json-traits-extra', {'op': 'char_traits', 'fn': 'eof', 'value': 0}, 'unexpected or missing field')
    c('json-tree-tag', {'op': 'wxstring_from_json', 'json': ['number', 1], 'initial': []},
      'invalid JSON tree')
    c('json-tree-shape', {'op': 'wxstring_from_json', 'json': 'null', 'initial': []}, 'invalid JSON tree')
    c('json-tree-null', {'op': 'wxstring_from_json', 'json': ['null', 1], 'initial': []},
      'invalid JSON tree')
    deep = ['null']
    for _ in range(34):
        deep = ['array', [deep]]
    c('json-tree-deep', {'op': 'wxstring_from_json', 'json': deep, 'initial': []}, 'JSON tree too deep')
    c('json-tree-duplicate', {'op': 'wxstring_from_json',
                              'json': ['object', [['61', ['null']], ['61', ['null']]]], 'initial': []},
      'duplicate key')
    c('json-tree-integer', {'op': 'wxstring_from_json', 'json': ['integer', 2**63], 'initial': []},
      'integer out of range: integer')
    c('json-tree-float', {'op': 'wxstring_from_json', 'json': ['float', 1.0], 'initial': []},
      'expected bits: float')
    c('json-units', {'op': 'wxstring_to_json', 'units': 'A', 'initial': ['null']}, 'expected units')
    c('json-optional-type', {'op': 'optional_to_json', 't': 'int', 'value': None, 'initial': ['null']},
      'unknown type')
    c('json-optional-bool', {'op': 'optional_from_json', 't': 'bool', 'json': ['null'], 'initial': 1},
      'expected boolean: value')
    c('json-optional-nested', {'op': 'optional_to_json', 't': 'optional_wxstring', 'value': {'x': None},
                               'initial': ['null']}, 'unexpected or missing field')


# ---------------------------------------------------------------------------------------------
# Appended after the first published set (see the module notes)

CMP_STRINGS = [{'call': 'new', 's': 1, 'from': 'string', 'bytes': '6162'},
               {'call': 'new', 's': 2, 'from': 'default'}, {'call': 'ubegin', 's': 1, 'u': 1},
               {'call': 'ubegin', 's': 2, 'u': 2}]


def cross_compare(pairs, cmps=('eq', 'ne')):
    return [{'call': 'ucmp', 'u': a, 'v': b, 'cmp': c} for a, b in pairs for c in cmps]


def string_size(shape, step):
    if step['from'] == 'default':
        return 0
    if step['from'] == 'copy':
        return string_size(shape, shape[step['src'] - 1])
    data = bytes.fromhex(step['bytes'])
    if step['from'] == 'cstr' and 0 in data:
        return data.index(0)
    return len(data)


def review_cases(out, rng):
    # Formerly a control: == between the beginnings of two live strings is defined (false).
    out.case('utf8-cmp-strings', {'op': 'utf8', 'steps': CMP_STRINGS + [
        {'call': 'ucmp', 'u': 1, 'v': 2, 'cmp': 'eq'}]})
    # == and != across strings: every pair of positions of two strings, both orders.
    shapes = [
        # Two nonempty strings, contents differing, then equal (a copy has its own storage).
        [{'call': 'new', 's': 1, 'from': 'string', 'bytes': '6162'},
         {'call': 'new', 's': 2, 'from': 'cstr', 'bytes': '6364'}],
        [{'call': 'new', 's': 1, 'from': 'string', 'bytes': '61c3a962'},
         {'call': 'new', 's': 2, 'from': 'copy', 'src': 1}],
        # Two empty strings (default, and a C string that ends at once).
        [{'call': 'new', 's': 1, 'from': 'default'},
         {'call': 'new', 's': 2, 'from': 'cstr', 'bytes': '0061'}],
        # Empty against nonempty (embedded NULs); long (heap) strings.
        [{'call': 'new', 's': 1, 'from': 'default'},
         {'call': 'new', 's': 2, 'from': 'string', 'bytes': '000000'}],
        [{'call': 'new', 's': 1, 'from': 'string', 'bytes': '61' * 40},
         {'call': 'new', 's': 2, 'from': 'string', 'bytes': '61' * 40}],
    ]
    for n, shape in enumerate(shapes):
        steps = list(shape)
        ids = {1: [], 2: []}
        next_u = 1
        for sid in (1, 2):
            for call in ('ubegin', 'uend'):
                steps.append({'call': call, 's': sid, 'u': next_u})
                ids[sid].append(next_u)
                next_u += 1
            if string_size(shape, shape[sid - 1]) >= 2:
                # A middle position: uend() - 1.
                steps.append({'call': 'uminus', 'u': ids[sid][1], 'n': 1, 'v': next_u})
                ids[sid].append(next_u)
                next_u += 1
        pairs = [(a, b) for a in ids[1] for b in ids[2]]
        pairs += [(b, a) for a, b in pairs]
        out.case(f'utf8-cross-{n:03d}', {'op': 'utf8', 'steps': steps + cross_compare(pairs)})
    # Identity follows the string, not its contents or history: after a move, an assignment of
    # equal contents, a clear and a destroyed neighbour, fresh iterators still differ.
    out.case('utf8-cross-005', {'op': 'utf8', 'steps': [
        {'call': 'new', 's': 1, 'from': 'string', 'bytes': '6162'},
        {'call': 'new', 's': 2, 'from': 'string', 'bytes': '6364'},
        {'call': 'new', 's': 3, 'from': 'string', 'bytes': '6162'},
        {'call': 'move_assign', 's': 1, 't': 2},
        {'call': 'assign', 's': 3, 't': 1},
        {'call': 'ubegin', 's': 1, 'u': 1}, {'call': 'ubegin', 's': 2, 'u': 2},
        {'call': 'ubegin', 's': 3, 'u': 3}, {'call': 'uend', 's': 2, 'u': 4},
        {'call': 'clear', 's': 3}, {'call': 'ubegin', 's': 3, 'u': 5},
        {'call': 'new', 's': 4, 'from': 'default'}, {'call': 'destroy', 's': 4},
        {'call': 'new', 's': 5, 'from': 'default'}, {'call': 'ubegin', 's': 5, 'u': 6}]
        + cross_compare([(1, 2), (2, 1), (2, 4), (1, 5), (5, 1), (2, 6), (5, 6), (6, 5), (4, 6)])})
    # The null uni_iter against positions of two strings and against itself, with every
    # comparison (null orders first: the reference's address order), then the two strings.
    out.case('utf8-cross-006', {'op': 'utf8', 'steps': [
        {'call': 'new', 's': 1, 'from': 'string', 'bytes': '6162'},
        {'call': 'new', 's': 2, 'from': 'default'},
        {'call': 'unew', 'u': 1}, {'call': 'unew', 'u': 2},
        {'call': 'ubegin', 's': 1, 'u': 3}, {'call': 'uend', 's': 2, 'u': 4}]
        + cross_compare([(1, 2), (1, 3), (3, 1), (1, 4), (4, 1)],
                        ('eq', 'ne', 'lt', 'le', 'gt', 'ge'))
        + cross_compare([(3, 4), (4, 3)])})
    # Random scripts whose comparisons pair any two live iterators.
    for n in range(40):
        out.case(f'utf8-cross-rand-{n:03d}',
                 {'op': 'utf8', 'steps': utf8_script(rng, final=False, cross=True)})


def review_controls(out):
    # Orderings across two strings: the C++ result is unspecified (the order of two
    # allocations), so the harness refuses them.
    for cmp in ('lt', 'le', 'gt', 'ge'):
        out.control(f'utf8-cmp-strings-{cmp}', {'op': 'utf8', 'steps': CMP_STRINGS + [
            {'call': 'ucmp', 'u': 1, 'v': 2, 'cmp': cmp}]},
            'harness limit: ordering pointers into different strings is unspecified')
    out.control('utf8-cmp-strings-ends', {'op': 'utf8', 'steps': [
        {'call': 'new', 's': 1, 'from': 'string', 'bytes': '6162'},
        {'call': 'new', 's': 2, 'from': 'string', 'bytes': '6364'},
        {'call': 'uend', 's': 1, 'u': 1}, {'call': 'ubegin', 's': 2, 'u': 2},
        {'call': 'ucmp', 'u': 1, 'v': 2, 'cmp': 'eq'},
        {'call': 'ucmp', 'u': 2, 'v': 1, 'cmp': 'lt'}]},
        'harness limit: ordering pointers into different strings is unspecified')


def build():
    out = Out()
    rng = Rng(SEED)
    algo_cases(out, rng)
    mv_cases(out, rng)
    utf8_cases(out, rng)
    raii_cases(out, rng)
    json_cases(out, rng)
    algo_controls(out)
    mv_controls(out)
    utf8_controls(out)
    raii_controls(out)
    json_controls(out)
    review_cases(out, rng)
    review_controls(out)
    return out


def render(rows):
    return ''.join(json.dumps(r, separators=(', ', ': ')) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    out = build()
    outputs = {CASES: render(out.cases), CONTROLS: render(out.controls)}
    if args.check:
        for path, text in outputs.items():
            assert path.read_bytes() == text.encode(), f'{path} differs from the generator'
        print(f'{len(out.cases)} cases and {len(out.controls)} controls match')
        return
    for path, text in outputs.items():
        path.write_bytes(text.encode())
    print(f'wrote {len(out.cases)} cases and {len(out.controls)} controls')


if __name__ == '__main__':
    main()
