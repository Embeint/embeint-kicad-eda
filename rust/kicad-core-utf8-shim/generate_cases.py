#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for unit libs.core.application.ui.p001.

Writes port/cases/<unit>.jsonl (requests for the libs/core/utf8.cpp bodies) and
port/oracle/fixtures/core-utf8-p001-controls.jsonl (requests both programs must refuse, with the
refusal). No result is written anywhere: both programs compute every reply.

Byte strings are lower-case hex, wxString/wchar_t text its wchar_t units (signed 32-bit). The
cases cover every lead byte of uni_forward with each kind of continuation, every second byte
after the leads with a range check (E0, ED, F0, F4), truncations and embedded NULs; IsUTF8 over
valid, overlong, surrogate, beyond-Unicode and broken sequences; the strict wx encoder through
the wxString and wchar_t constructors, operator= and operator+= with codes at every length
boundary, surrogates, 0xFFFF, U+10FFFF, U+110000, values from 0x80000000 (masked to 31 bits) and
NUL units; the strict decoder through wx_str and operator wxString; and operator<< on streams in
every state, exception mask, adjustment, width, fill and buffer configuration.

Every evaluation these requests reach is defined in C++, so the only controls are malformed
requests and requests beyond the harness bounds (4096 bytes, units, code points, width or buffer
capacity). Random values come from random.Random(SEED) integers only, so the output is
byte-identical on every host. --check compares the committed files' exact bytes.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.core.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/core-utf8-p001-controls.jsonl'
SEED = 20261202
INT_MIN, INT_MAX = -2**31, 2**31 - 1
U32_MAX = 2**32 - 1

# Code points and wchar_t units at the encoder's and decoder's boundaries.
BOUNDARY_CODES = [0x01, 0x41, 0x7F, 0x80, 0xE9, 0x7FF, 0x800, 0xFFF, 0x1000, 0xD7FF, 0xD800,
                  0xDBFF, 0xDC00, 0xDFFF, 0xE000, 0xFFFD, 0xFFFE, 0xFFFF, 0x10000, 0x1F600,
                  0x10FFFF, 0x110000, 0x13FFFF, 0x7FFFFFFF]
BOUNDARY_UNITS = BOUNDARY_CODES + [0, -1, INT_MIN, INT_MIN + 0x41, INT_MIN + 0xE9,
                                   INT_MIN + 0x10FFFF, INT_MIN + 0x110000, -0x110000]


def hexs(data):
    return bytes(data).hex()


def encode(code):
    """UTF-8 bytes of a code up to 0x1FFFFF in the plain bit layout (surrogates included)."""
    if code < 0x80:
        return [code]
    if code < 0x800:
        return [0xC0 | code >> 6, 0x80 | code & 0x3F]
    if code < 0x10000:
        return [0xE0 | code >> 12, 0x80 | code >> 6 & 0x3F, 0x80 | code & 0x3F]
    return [0xF0 | code >> 18, 0x80 | code >> 12 & 0x3F, 0x80 | code >> 6 & 0x3F,
            0x80 | code & 0x3F]


class Builder:
    def __init__(self):
        self.rows = []
        self.counts = {}

    def add(self, op, data):
        n = self.counts.get(op, 0)
        self.counts[op] = n + 1
        self.rows.append({'unit': UNIT, 'case': f'{op.replace("_", "-")}-{n:04d}',
                          'input': dict({'op': op}, **data)})


def random_code(rng):
    bucket = rng.randrange(8)
    if bucket == 0:
        return rng.randrange(1, 0x80)
    if bucket == 1:
        return rng.randrange(0x80, 0x800)
    if bucket == 2:
        return rng.randrange(0x800, 0x10000)
    if bucket == 3:
        return rng.randrange(0xD800, 0xE000)
    if bucket == 4:
        return rng.randrange(0x10000, 0x110000)
    if bucket == 5:
        return rng.choice(BOUNDARY_CODES)
    if bucket == 6:
        return rng.randrange(0x110000, 0x200000)
    return rng.randrange(0x200000, 2**31)


def random_unit(rng):
    pick = rng.randrange(10)
    if pick < 7:
        return random_code(rng)
    if pick == 7:
        return rng.choice(BOUNDARY_UNITS)
    if pick == 8:
        return rng.randrange(INT_MIN, 0)
    return INT_MIN + rng.randrange(0x80)


def random_bytes(rng, max_len):
    """A byte string mixing valid sequences, overlong and beyond-Unicode forms and noise."""
    out = []
    for _ in range(rng.randrange(max_len + 1)):
        pick = rng.randrange(12)
        if pick < 5:
            code = random_code(rng)
            out += encode(code) if code < 0x200000 else [rng.randrange(256)]
        elif pick == 5:
            out += rng.choice([[0xC0, 0x80], [0xC1, 0xBF], [0xE0, 0x80, 0x80], [0xE0, 0x9F, 0xBF],
                               [0xF0, 0x80, 0x80, 0x80], [0xF0, 0x8F, 0xBF, 0xBF]])
        elif pick == 6:
            out += rng.choice([[0xF4, 0x90, 0x80, 0x80], [0xF4, 0xBF, 0xBF, 0xBF],
                               [0xF5, 0x80, 0x80, 0x80], [0xF8, 0x88, 0x80, 0x80, 0x80]])
        elif pick == 7:
            seq = encode(rng.randrange(0x80, 0x110000))
            out += seq[:rng.randrange(1, len(seq))]
        elif pick == 8:
            out.append(rng.randrange(0x80, 0xC0))
        elif pick == 9:
            out.append(0)
        else:
            out.append(rng.randrange(256))
    return out


def uni_forward_cases(b):
    tails = [[], [0x80], [0xBF], [0x80, 0x80], [0xBF, 0xBF], [0x80, 0x80, 0x80],
             [0xBF, 0xBF, 0xBF], [0x00, 0x80, 0x80], [0x41, 0x80, 0x80], [0xC0, 0x80, 0x80],
             [0x80, 0x00, 0x80], [0x80, 0x41, 0x80], [0x80, 0xC0, 0x80], [0x80, 0x80, 0x00],
             [0x80, 0x80, 0xFF], [0x9F, 0xBF, 0xBF], [0xA0, 0x80, 0x80], [0x8F, 0xBF, 0xBF],
             [0x90, 0x80, 0x80]]
    # A null aResult only changes the assertion and the stored value: fewer tails suffice. An
    # ASCII lead returns before any other byte is read, so two tails show that for each.
    unstored = ([], [0x80], [0x80, 0x80, 0x80], [0x41, 0x80, 0x80])
    for lead in range(256):
        if lead < 0x80:
            for tail, want in (([], True), ([0x80, 0x80, 0x80], True), ([0xC3], False)):
                b.add('uni_forward', {'bytes': hexs([lead] + tail), 'result': want})
            continue
        for tail in tails:
            b.add('uni_forward', {'bytes': hexs([lead] + tail), 'result': True})
        for tail in unstored:
            b.add('uni_forward', {'bytes': hexs([lead] + list(tail)), 'result': False})
    # Every second byte after the leads with an extra range check, and after C2 and EF.
    for lead in (0xC2, 0xE0, 0xED, 0xEF, 0xF0, 0xF4):
        for second in range(256):
            b.add('uni_forward', {'bytes': hexs([lead, second, 0x80, 0x80]), 'result': True})
    rng = random.Random(SEED + 1)
    for _ in range(600):
        data = [rng.randrange(256) for _ in range(rng.randrange(1, 6))]
        b.add('uni_forward', {'bytes': hexs(data), 'result': rng.randrange(2) == 0})


def is_utf8_cases(b):
    fixed = [[], [0], [0x41], [0x41, 0, 0xFF], [0xC3, 0xA9], [0xC3], [0xC3, 0x41],
             [0xE2, 0x82, 0xAC], [0xE2, 0x82], [0xED, 0xA0, 0x80], [0xED, 0xBF, 0xBF],
             [0xE0, 0x9F, 0xBF], [0xE0, 0xA0, 0x80], [0xEF, 0xBF, 0xBF], [0xF0, 0x90, 0x80, 0x80],
             [0xF0, 0x8F, 0xBF, 0xBF], [0xF4, 0x8F, 0xBF, 0xBF], [0xF4, 0x90, 0x80, 0x80],
             [0xF5, 0x80, 0x80, 0x80], [0xC0, 0x80], [0xC1, 0xBF], [0x80], [0xBF], [0xFE], [0xFF],
             [0x61, 0xF0, 0x9F, 0x98, 0x80, 0x62], [0x61, 0xF0, 0x9F, 0x98], list(range(1, 128)),
             encode(0x10FFFF) * 50, [0xC3, 0xA9] * 2000]
    for data in fixed:
        b.add('is_utf8', {'bytes': hexs(data)})
    for lead in range(0x80, 0x100):
        for tail in ([], [0x80], [0x80, 0x80], [0x80, 0x80, 0x80], [0x41]):
            b.add('is_utf8', {'bytes': hexs([0x61, lead] + tail + [0x62])})
    rng = random.Random(SEED + 2)
    for _ in range(800):
        b.add('is_utf8', {'bytes': hexs(random_bytes(rng, 24))})


def unit_lists(rng, count):
    lists = [[], [0], [0x41], [0x41, 0, 0x42], [0x41, 0, 0x110000], [0x110000],
             [0x41, 0x110000, 0x42], [0x41, -1], [INT_MIN], [0x41, INT_MIN, 0x42],
             [INT_MIN + 0x41], [0x7FFFFFFF], [0xD800, 0xDC00], [0xFFFF], [0x10FFFF],
             list(range(0x41, 0x5B)), [0x10FFFF] * 1024, BOUNDARY_UNITS]
    lists += [[u] for u in BOUNDARY_UNITS]
    for _ in range(count):
        lists.append([random_unit(rng) for _ in range(rng.randrange(1, 20))])
    return lists


def conversion_cases(b):
    rng = random.Random(SEED + 3)
    for op in ('from_wxstring', 'from_wchar'):
        for units in unit_lists(rng, 400):
            b.add(op, {'units': units})
    for units in unit_lists(rng, 300):
        initial = random_bytes(rng, 6)
        b.add('assign_wxstring', {'initial': hexs(initial), 'units': units})


def append_cases(b):
    rng = random.Random(SEED + 4)
    singles = list(range(0x00, 0x100)) + [0x7FF, 0x800, 0xD800, 0xDFFF, 0xFFFF, 0x10000,
                                          0x10FFFF, 0x110000, 0x7FFFFFFF, 0x80000000, 0x80000041,
                                          0x800000E9, 0x8010FFFF, 0x80110000, U32_MAX]
    for w in singles:
        b.add('append_unicode', {'initial': '78', 'ws': [w]})
    for _ in range(500):
        ws = []
        for _ in range(rng.randrange(1, 12)):
            pick = rng.randrange(6)
            if pick < 4:
                ws.append(random_code(rng))
            elif pick == 4:
                ws.append(rng.randrange(2**31, 2**32))
            else:
                ws.append(0x80000000 + random_code(rng) % 0x200000)
        b.add('append_unicode', {'initial': hexs(random_bytes(rng, 5)), 'ws': ws})


def decode_cases(b):
    rng = random.Random(SEED + 5)
    fixed = [[], [0], [0x41, 0, 0x42], [0xE0, 0x80, 0x80], [0x41, 0xE0, 0x80, 0x80, 0x42],
             [0xC0, 0x80], [0xED, 0xA0, 0x80], [0xF4, 0x90, 0x80, 0x80], [0xF4, 0xBF, 0xBF, 0xBF],
             [0xF0, 0x80, 0x80, 0x80], [0xF0, 0x80, 0x80, 0x81], [0xF5, 0x80, 0x80, 0x80],
             [0xC3], [0xE2, 0x82], [0x80], [0x41, 0xC3, 0xA9], list(range(1, 128)),
             encode(0x10FFFF) * 1000]
    for op in ('wx_str', 'to_wxstring'):
        for data in fixed:
            b.add(op, {'bytes': hexs(data)})
        for lead in range(0x80, 0x100):
            b.add(op, {'bytes': hexs([0x61, lead, 0x80, 0x80, 0x80])})
        for _ in range(400):
            b.add(op, {'bytes': hexs(random_bytes(rng, 16))})


def state(bad=False, eof=False, fail=False):
    return {'bad': bad, 'eof': eof, 'fail': fail}


def stream_cases(b):
    rng = random.Random(SEED + 6)
    states = [state(*(bool(i >> k & 1) for k in range(3))) for i in range(8)]
    flag_sets = [[], ['left'], ['right'], ['internal'], ['left', 'right'], ['left', 'internal'],
                 ['right', 'internal'], ['left', 'right', 'internal']]
    texts = [[], [0x61], [0x61, 0x00, 0x62], [0xC3, 0xA9, 0xFF], list(range(256))]
    for text in texts:
        for st in states:
            for mask in states:
                b.add('stream', {'bytes': hexs(text), 'stream': {
                    'state': st, 'exceptions': mask, 'flags': [], 'width': 0, 'fill': 32,
                    'buffer': {'capacity': None}}})
        for flags in flag_sets:
            for width in (-5, 0, 1, len(text), len(text) + 1, len(text) + 7, 300):
                b.add('stream', {'bytes': hexs(text), 'stream': {
                    'state': state(), 'exceptions': state(), 'flags': flags, 'width': width,
                    'fill': 42, 'buffer': {'capacity': None}}})
        for capacity in (0, 1, 2, 3, 8, 300):
            for width in (0, 4, 9):
                for mask in (state(), state(bad=True)):
                    b.add('stream', {'bytes': hexs(text), 'stream': {
                        'state': state(), 'exceptions': mask, 'flags': [], 'width': width,
                        'fill': 0, 'buffer': {'capacity': capacity}}})
        for mask in states:
            b.add('stream', {'bytes': hexs(text), 'stream': {
                'state': state(), 'exceptions': mask, 'flags': [], 'width': 2, 'fill': 32,
                'buffer': None}})
    for _ in range(400):
        b.add('stream', {'bytes': hexs(random_bytes(rng, 12)), 'stream': {
            'state': rng.choice(states), 'exceptions': rng.choice(states),
            'flags': rng.choice(flag_sets), 'width': rng.randrange(-20, 40),
            'fill': rng.randrange(256),
            'buffer': rng.choice([None, {'capacity': None},
                                  {'capacity': rng.randrange(0, 30)}])}})


def build():
    b = Builder()
    uni_forward_cases(b)
    is_utf8_cases(b)
    conversion_cases(b)
    append_cases(b)
    decode_cases(b)
    stream_cases(b)
    return b.rows


def good_stream(**changes):
    spec = {'state': state(), 'exceptions': state(), 'flags': [], 'width': 0, 'fill': 32,
            'buffer': {'capacity': None}}
    spec.update(changes)
    return spec


def controls():
    out = []

    def refuse(name, inp, message):
        out.append({'request': {'unit': UNIT, 'case': f'control-{name}', 'input': inp},
                    'error': {'kind': 'invalid_input', 'message': message}})

    refuse('op-missing', {'bytes': ''}, 'expected string: op')
    refuse('op-type', {'op': 3}, 'expected string: op')
    refuse('op-unknown', {'op': 'uni_backward'}, 'unknown operation')
    refuse('forward-keys', {'op': 'uni_forward', 'bytes': '41'}, 'unexpected or missing field')
    refuse('forward-extra', {'op': 'uni_forward', 'bytes': '41', 'result': True, 'x': 1},
           'unexpected or missing field')
    refuse('forward-hex-type', {'op': 'uni_forward', 'bytes': 65, 'result': True},
           'expected hex: bytes')
    refuse('forward-hex-odd', {'op': 'uni_forward', 'bytes': '414', 'result': True},
           'invalid hex: bytes')
    refuse('forward-hex-upper', {'op': 'uni_forward', 'bytes': 'C3A9', 'result': True},
           'invalid hex: bytes')
    refuse('forward-hex-long', {'op': 'uni_forward', 'bytes': '41' * 4097, 'result': True},
           'invalid hex: bytes')
    refuse('forward-result-type', {'op': 'uni_forward', 'bytes': '41', 'result': 1},
           'expected boolean: result')
    refuse('is-utf8-keys', {'op': 'is_utf8', 'bytes': '41', 'result': True},
           'unexpected or missing field')
    refuse('is-utf8-hex-long', {'op': 'is_utf8', 'bytes': '41' * 4097}, 'invalid hex: bytes')
    refuse('wxstring-units-type', {'op': 'from_wxstring', 'units': 'A'}, 'expected array: units')
    refuse('wxstring-units-long', {'op': 'from_wxstring', 'units': [65] * 4097},
           'expected array: units')
    refuse('wxstring-unit-float', {'op': 'from_wxstring', 'units': [65.0]},
           'expected integer: units')
    refuse('wxstring-unit-high', {'op': 'from_wxstring', 'units': [2**31]},
           'integer out of range: units')
    refuse('wchar-unit-low', {'op': 'from_wchar', 'units': [-2**31 - 1]},
           'integer out of range: units')
    refuse('wchar-units-long', {'op': 'from_wchar', 'units': [65] * 4097}, 'expected array: units')
    refuse('assign-initial-type', {'op': 'assign_wxstring', 'initial': None, 'units': []},
           'expected hex: initial')
    refuse('assign-units-type', {'op': 'assign_wxstring', 'initial': '', 'units': {}},
           'expected array: units')
    refuse('append-keys', {'op': 'append_unicode', 'initial': '', 'w': 65},
           'unexpected or missing field')
    refuse('append-ws-type', {'op': 'append_unicode', 'initial': '', 'ws': 65},
           'expected array: ws')
    refuse('append-ws-long', {'op': 'append_unicode', 'initial': '', 'ws': [65] * 4097},
           'expected array: ws')
    refuse('append-w-negative', {'op': 'append_unicode', 'initial': '', 'ws': [-1]},
           'integer out of range: ws')
    refuse('append-w-high', {'op': 'append_unicode', 'initial': '', 'ws': [2**32]},
           'integer out of range: ws')
    refuse('append-initial-odd', {'op': 'append_unicode', 'initial': '7', 'ws': []},
           'invalid hex: initial')
    refuse('wx-str-keys', {'op': 'wx_str'}, 'unexpected or missing field')
    refuse('to-wxstring-hex', {'op': 'to_wxstring', 'bytes': 'zz'}, 'invalid hex: bytes')
    refuse('stream-keys', {'op': 'stream', 'bytes': ''}, 'unexpected or missing field')
    refuse('stream-spec-type', {'op': 'stream', 'bytes': '', 'stream': []}, 'expected object')
    refuse('stream-spec-keys', {'op': 'stream', 'bytes': '', 'stream': {'state': state()}},
           'unexpected or missing field')
    refuse('stream-state-keys', {'op': 'stream', 'bytes': '',
                                 'stream': good_stream(state={'bad': False})},
           'unexpected or missing field')
    refuse('stream-state-type', {'op': 'stream', 'bytes': '',
                                 'stream': good_stream(exceptions=state() | {'eof': 0})},
           'expected boolean: eof')
    refuse('stream-flags-type', {'op': 'stream', 'bytes': '', 'stream': good_stream(flags='left')},
           'expected flags')
    refuse('stream-flags-unknown', {'op': 'stream', 'bytes': '',
                                    'stream': good_stream(flags=['unitbuf'])}, 'expected flags')
    refuse('stream-flags-twice', {'op': 'stream', 'bytes': '',
                                  'stream': good_stream(flags=['left', 'left'])}, 'expected flags')
    refuse('stream-flags-long', {'op': 'stream', 'bytes': '',
                                 'stream': good_stream(flags=['left', 'right', 'internal', 'left'])},
           'expected flags')
    refuse('stream-width-high', {'op': 'stream', 'bytes': '', 'stream': good_stream(width=4097)},
           'integer out of range: width')
    refuse('stream-width-low', {'op': 'stream', 'bytes': '', 'stream': good_stream(width=-4097)},
           'integer out of range: width')
    refuse('stream-fill-range', {'op': 'stream', 'bytes': '', 'stream': good_stream(fill=256)},
           'integer out of range: fill')
    refuse('stream-buffer-keys', {'op': 'stream', 'bytes': '',
                                  'stream': good_stream(buffer={'capacity': None, 'sync': 1})},
           'unexpected or missing field')
    refuse('stream-capacity-high', {'op': 'stream', 'bytes': '',
                                    'stream': good_stream(buffer={'capacity': 4097})},
           'integer out of range: capacity')
    refuse('stream-capacity-negative', {'op': 'stream', 'bytes': '',
                                        'stream': good_stream(buffer={'capacity': -1})},
           'integer out of range: capacity')
    refuse('stream-bytes-long', {'op': 'stream', 'bytes': '41' * 4097, 'stream': good_stream()},
           'invalid hex: bytes')
    return out


def render(rows):
    return ''.join(json.dumps(r, separators=(', ', ': '), ensure_ascii=True) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, refusals = build(), controls()
    names = [c['case'] for c in cases] + [c['request']['case'] for c in refusals]
    assert len(set(names)) == len(names), 'duplicate case'
    outputs = {CASES: render(cases), CONTROLS: render(refusals)}
    if args.check:
        for path, text in outputs.items():
            assert path.read_bytes() == text.encode(), f'{path} differs from the generator'
        print(f'{len(cases)} cases and {len(refusals)} controls match')
        return
    for path, text in outputs.items():
        path.write_bytes(text.encode())
    print(f'wrote {len(cases)} cases and {len(refusals)} controls')


if __name__ == '__main__':
    main()
