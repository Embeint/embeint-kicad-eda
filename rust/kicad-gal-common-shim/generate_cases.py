#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for unit common.gal.application.ui.p001.

Writes port/cases/<unit>.jsonl (requests for the common/gal/color4d.cpp bodies) and
port/oracle/fixtures/common-gal-p001-controls.jsonl (requests both programs must refuse, with the
refusal). No result is written anywhere.

A colour is assigned field by field, so any IEEE bits reach the bodies; NaNs stay bit strings.
Strings are wchar_t units. The wxColour::FromString script ("wx_colour") is part of a request:
both programs replay it, so no toolkit parse is predicted here.

Controls are the malformed requests and exactly the inputs whose C++ evaluation is undefined (or
above the port's hue loop bound). This generator decides that from the request alone, by the
pinned code's own conditions, before and independently of any program: a double converted to
unsigned char (ToColour; ToCSSString, operator<< and to_json without a text) or unsigned
(LegacyMix) out of range or NaN, FromHSV's hue loop (stagnant or above 360 * 2^24) and its (int)
conversion, Saturate's FromHSV on the hue of ToHSV( h, s, v, true ), a signed overflow in
FindNearestLegacyColor, and an EDA_COLOR_T outside its 21-bit range. Floating predicates use
Python's IEEE binary64 arithmetic (the same on every host); NaNs are recognised from their bits.

Random values are random.Random(SEED) integer bits (an in-range value is a 53-bit integer over
2^53, exact), so the output is byte-identical on every host. --check verifies the committed files.
"""
import argparse
import json
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'common.gal.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/common-gal-p001-controls.jsonl'
SEED = 20261201

HUE_LOOP_BOUND = 6039797760.0
CHANNEL_CAST = 'static_cast<wxColourBase::ChannelType>( x * 255 + 0.5 )'
UNSIGNED_CAST = '(unsigned) ( 255.0 * x )'
HUE_LOOP = 'while( hh >= 360.0 ) hh -= 360.0'
HUE_CAST = '(int) hh'
DISTANCE = 'int distance in FindNearestLegacyColor'
INT_MIN, INT_MAX = -2**31, 2**31 - 1


def bits(v):
    return struct.pack('>d', v).hex()


def is_nan(b):
    n = int(b, 16)
    return (n >> 52) & 0x7ff == 0x7ff and n & ((1 << 52) - 1) != 0


def value(b):
    """The float of a non-NaN bit string (NaNs are classified from their bits instead)."""
    assert not is_nan(b)
    return struct.unpack('>d', bytes.fromhex(b))[0]


NAN = float('nan')


def num(b):
    return NAN if is_nan(b) else value(b)


SPECIAL = [
    '0000000000000000',  # 0.0
    '8000000000000000',  # -0.0
    '3fe0000000000000',  # 0.5
    '3ff0000000000000',  # 1.0
    '3fd0000000000000',  # 0.25
    '3fb999999999999a',  # 0.1
    '3fe6666666666666',  # 0.7
    '0000000000000001',  # least subnormal
    '8000000000000001',  # -least subnormal
    '3fefffffffffffff',  # 1 - ulp
    '3ff0000000000001',  # 1 + ulp
    'bfe0000000000000',  # -0.5
    'bff0000000000000',  # -1.0
    '4000000000000000',  # 2.0
    '7fefffffffffffff',  # greatest finite
    'ffefffffffffffff',  # -greatest finite
    '7ff0000000000000',  # inf
    'fff0000000000000',  # -inf
    '7ff8000000000000',  # quiet NaN
    'fff8000000000000',  # -quiet NaN (the SSE2 default NaN)
    '7ff800000000abcd',  # quiet NaN with payload
    'fff8000000001234',  # -quiet NaN with payload
    '7ff0000000000001',  # signalling NaN
    'fff00000000000ef',  # -signalling NaN with payload
]

# Channels whose x * 255 + 0.5 is inside ( -1, 256 ), by a clear margin at the ends.
IN_CHANNEL = [
    '0000000000000000', '8000000000000000', '3fe0000000000000', '3ff0000000000000',
    '3fd0000000000000', '3fb999999999999a', '3fe6666666666666', '0000000000000001',
    '8000000000000001', '3fefffffffffffff', '3ff0000000000001',
    bits(-0.005), bits(1.0019), bits(127.4 / 255), bits(127.6 / 255), bits(254.5 / 255),
]


def unit_bits(rng):
    return bits(rng.getrandbits(53) / 2.0**53)


def any_bits(rng):
    return format(rng.getrandbits(64), '016x')


def color(r, g, b, a, text=None):
    return {'r': r, 'g': g, 'b': b, 'a': a, 'text': text}


def units(s):
    return [ord(c) for c in s]


def channel_defined(b):
    if is_nan(b):
        return False
    v = value(b) * 255 + 0.5
    return -1.0 < v < 256.0


def colour_defined(c):
    return all(channel_defined(c[k]) for k in 'rgba')


def unsigned_defined(b):
    if is_nan(b):
        return False
    v = 255.0 * value(b)
    return -1.0 < v < 4294967296.0


def hsv_refusal(h, s):
    """FromHSV( h, s, v )'s refusal, or None (h and s are floats, NaN allowed)."""
    if s <= 0.0:
        return None
    hh = h
    if hh >= 360.0:
        if hh - 360.0 == hh:
            return 'undefined: ' + HUE_LOOP
        if hh > HUE_LOOP_BOUND:
            return 'harness limit: ' + HUE_LOOP
        return None  # the loop ends in [0, 360)
    hh = hh / 60.0
    if not (-2147483649.0 < hh < 2147483648.0):
        return 'undefined: ' + HUE_CAST
    return None


def to_hsv_hue(r, g, b):
    """The hue of ToHSV( h, s, v, true ) (floats, NaN allowed)."""
    mn = r if r < g else g
    mn = mn if mn < b else b
    mx = r if r > g else g
    mx = mx if mx > b else b
    delta = mx - mn
    if not mx > 0.0:
        return 0.0
    if delta != 0.0:
        if r >= mx:
            hue = (g - b) / delta
        elif g >= mx:
            hue = 2.0 + (b - r) / delta
        else:
            hue = 4.0 + (r - g) / delta
        hue *= 60.0
        if hue < 0.0:
            hue += 360.0
        return hue
    return 0.0


def saturate_refusal(c, factor):
    r, g, b = num(c['r']), num(c['g']), num(c['b'])
    if r == g and r == b:
        return None
    return hsv_refusal(to_hsv_hue(r, g, b), num(factor))


def nearest_refusal(r, g, b):
    refs = [(0, 0, 0), (72, 72, 72), (132, 132, 132), (194, 194, 194), (255, 255, 255),
            (194, 255, 255), (191, 229, 255), (72, 0, 0), (0, 72, 0), (72, 72, 0), (0, 0, 72),
            (72, 0, 72), (0, 72, 72), (0, 77, 128), (132, 0, 0), (0, 132, 0), (132, 132, 0),
            (0, 0, 132), (132, 0, 132), (0, 132, 132), (0, 102, 204), (194, 0, 0), (0, 194, 0),
            (194, 194, 0), (0, 0, 194), (194, 0, 194), (0, 194, 194), (0, 133, 221),
            (255, 0, 0), (0, 255, 0), (255, 255, 0), (0, 0, 255), (255, 0, 255), (0, 255, 255),
            (0, 153, 255)]
    for blue, green, red in refs:
        total = None
        for target, channel in ((r, red), (g, green), (b, blue)):
            d = target - channel
            if not INT_MIN <= d <= INT_MAX or not INT_MIN <= d * d <= INT_MAX:
                return 'undefined: ' + DISTANCE
            total = d * d if total is None else total + d * d
            if not INT_MIN <= total <= INT_MAX:
                return 'undefined: ' + DISTANCE
    return None


DEFAULT_STREAM = {'state': {'bad': False, 'eof': False, 'fail': False},
                  'exceptions': {'bad': False, 'eof': False, 'fail': False},
                  'flags': [], 'width': 0, 'fill': 32, 'buffer': {'capacity': None}}


def stream(**changes):
    s = json.loads(json.dumps(DEFAULT_STREAM))
    s.update(changes)
    return s


TEXTS = ['', 'red', 'Red', 'nonsense', 'rgb(1, 2, 3)', 'café', 'a\u0000b', '中文',
         '#FF8000', ' x ', '\U0001F600']

HEX_STRINGS = [
    '#FF8000', '#ff8000', '#FF800080', '#ff800080', ' #00ff00 ', '\t#00FF00\n', '#123456789',
    '#12345', '#1234567', '#12', '#', 'FF8000', '##FF8000', '#0x1234', '#0X1234', '#0xg23456',
    '#-1ABCD', '#+1ABCD', '#-', '# 1234567', '#  ff8000', '#\t\n12345', '#g00000', '#FF80 00',
    '#FFFFFFFFFFFFFFFF', '#10000000000000000', '#-10000000000000000', '#FFFFFFFFFFFFFFFFFF',
    '#00000000', '#0000000', '#ffffffffff', '#000000ff', '\u000b#abcdef\u000c', '#abc\u0000def',
    ' #abcdef', '# abcdef', '#　abcdef', '#\u0085abcdef', '# abcdef',
    '#0Ｘ123456', '#０123456', '#0x', '#0x\u0000123', '#abcdefgh', '   #1   ', '#7fffffff',
    '#80000000', '#ffffffff', '#100000000', '#DEADBEEFCAFE', '#cafe', '#٣٣٣٣٣٣',
]


def build():
    rng = random.Random(SEED)
    out = []

    def add(name, inp):
        out.append({'unit': UNIT, 'case': name, 'input': inp})

    half = '3fe0000000000000'
    good = color(half, '3fd0000000000000', '3fe8000000000000', '3ff0000000000000')
    texted = color(half, half, half, half, units('text'))

    add('color-refs', {'op': 'color_refs'})
    add('statics', {'op': 'statics'})

    for v in [-1048576, -1000, -2, *range(-1, 37), 524288, 524288 + 3, 524288 + 35, 1048575]:
        add(f'eda-{v}', {'op': 'from_eda_color', 'value': v})

    colours = [(0, 0, 0, 0), (255, 255, 255, 255), (1, 2, 3, 4), (128, 64, 32, 255)]
    colours += [tuple(rng.randrange(256) for _ in range(4)) for _ in range(28)]
    for i, (r, g, b, a) in enumerate(colours):
        add(f'wx-colour-{i}', {'op': 'from_wx_colour', 'colour': {'r': r, 'g': g, 'b': b, 'a': a}})

    scripts = [None, {'r': 255, 'g': 0, 'b': 0, 'a': 255}, {'r': 1, 'g': 2, 'b': 3, 'a': 4},
               {'r': 0, 'g': 0, 'b': 0, 'a': 0}]
    for i, t in enumerate(TEXTS + HEX_STRINGS):
        for j, script in enumerate(scripts):
            add(f'wx-string-{i}-{j}', {'op': 'from_wx_string', 'text': units(t),
                                        'wx_colour': script})
    for i, t in enumerate(TEXTS):
        for j, script in enumerate(scripts):
            for k, base in enumerate([good, texted]):
                add(f'set-wx-{i}-{j}-{k}', {'op': 'set_from_wx_string', 'color': base,
                                            'text': units(t), 'wx_colour': script})
    odd_units = [[0x23] + [-1] * 7, [0x23, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x110000],
                 [0x23, 0x110000, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36],
                 [-2147483648, 0x23, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37]]
    for i, t in enumerate(HEX_STRINGS):
        for k, base in enumerate([good, texted]):
            add(f'hex-{i}-{k}', {'op': 'set_from_hex_string', 'color': base, 'text': units(t)})
    for i, u in enumerate(odd_units):
        add(f'hex-units-{i}', {'op': 'set_from_hex_string', 'color': texted, 'text': u})
    for i in range(40):
        digits = ''.join(rng.choice('0123456789abcdefABCDEF') for _ in range(rng.choice([6, 8, 9, 12, 16, 17])))
        add(f'hex-random-{i}', {'op': 'set_from_hex_string', 'color': good, 'text': units('#' + digits)})

    # Channel conversions: defined inputs only (the rest are controls).
    def channel_colour(r):
        c = color(*(rng.choice(IN_CHANNEL) if r else unit_bits(rng) for _ in range(4)))
        return c
    defined = [good, texted, color(*(['3ff0000000000000'] * 4)), color(*(['0000000000000000'] * 4))]
    defined += [color(a, b, c, d) for a, b, c, d in zip(IN_CHANNEL, IN_CHANNEL[3:] + IN_CHANNEL[:3],
                                                         IN_CHANNEL[7:] + IN_CHANNEL[:7],
                                                         IN_CHANNEL[11:] + IN_CHANNEL[:11])]
    defined += [channel_colour(i % 2 == 0) for i in range(60)]
    for i, c in enumerate(defined):
        assert colour_defined(c)
        add(f'css-{i}', {'op': 'to_css_string', 'color': c})
        add(f'colour-{i}', {'op': 'to_colour', 'color': c})
        add(f'json-{i}', {'op': 'to_json', 'color': c})
    for i in range(256):
        add(f'css-alpha-{i}', {'op': 'to_css_string',
                               'color': color(half, half, half, bits(i / 255.0))})

    anything = SPECIAL + [any_bits(rng) for _ in range(8)] + [unit_bits(rng) for _ in range(8)]
    for i, x in enumerate(anything):
        add(f'hex-string-{i}', {'op': 'to_hex_string',
                                'color': color(x, anything[(i + 5) % len(anything)],
                                               anything[(i + 11) % len(anything)],
                                               anything[(i + 17) % len(anything)])})
    for i in range(40):
        add(f'hex-string-random-{i}', {'op': 'to_hex_string',
                                       'color': color(*(unit_bits(rng) for _ in range(4)))})

    # LegacyMix: defined channels; alpha any bits (both NaN: the operand order shows).
    mix_channels = [x for x in IN_CHANNEL + [bits(1e6), bits(16843009.0), bits(-0.0039)]
                    if unsigned_defined(x)]
    for i in range(80):
        c1 = color(rng.choice(mix_channels), rng.choice(mix_channels), rng.choice(mix_channels),
                   rng.choice(SPECIAL))
        c2 = color(rng.choice(mix_channels), rng.choice(mix_channels), rng.choice(mix_channels),
                   rng.choice(SPECIAL), rng.choice([None, units('t')]))
        assert all(unsigned_defined(c[k]) for c in (c1, c2) for k in 'rgb')
        add(f'legacy-mix-{i}', {'op': 'legacy_mix', 'color': c1, 'other': c2})

    def any_colour(text=None):
        pick = rng.random()
        if pick < 0.4:
            return color(*(rng.choice(SPECIAL) for _ in range(4)), text)
        if pick < 0.7:
            return color(*(unit_bits(rng) for _ in range(4)), text)
        return color(*(rng.choice(SPECIAL + [unit_bits(rng)]) for _ in range(4)), text)

    for i in range(300):
        add(f'to-hsl-{i}', {'op': 'to_hsl', 'color': any_colour()})
        add(f'to-hsv-{i}', {'op': 'to_hsv', 'color': any_colour(), 'always': i % 2 == 1})
        add(f'desaturate-{i}', {'op': 'desaturate',
                                'color': any_colour(rng.choice([None, units('t')]))})
        add(f'distance-{i}', {'op': 'distance', 'color': any_colour(), 'other': any_colour()})
        add(f'luminance-{i}', {'op': 'relative_luminance', 'color': any_colour()})
        add(f'contrast-{i}', {'op': 'contrast_ratio', 'color': any_colour(),
                              'other': any_colour()})
    hues = SPECIAL + [bits(v) for v in (30.0, 59.999, 60.0, 119.0, 180.0, 240.0, 300.0, 359.9,
                                         360.0, 720.5, 1e5, -30.0, -1e6, 6039797760.0,
                                         -128849018820.0, -128849018940.0)]
    for i in range(300):
        h = rng.choice(hues + [bits(rng.random() * 360.0)])
        s = rng.choice(SPECIAL + [unit_bits(rng)])
        l = rng.choice(SPECIAL + [unit_bits(rng)])
        add(f'from-hsl-{i}', {'op': 'from_hsl', 'color': any_colour(rng.choice([None, units('t')])),
                              'h': h, 's': s, 'l': l})
    for i in range(400):
        h = rng.choice(hues + [bits(rng.random() * 360.0)])
        s = rng.choice(SPECIAL + [unit_bits(rng)])
        v = rng.choice(SPECIAL + [unit_bits(rng)])
        if hsv_refusal(num(h), num(s)) is None:
            add(f'from-hsv-{i}', {'op': 'from_hsv',
                                  'color': any_colour(rng.choice([None, units('t')])),
                                  'h': h, 's': s, 'v': v})
    for i in range(400):
        c = any_colour(rng.choice([None, units('t')]))
        factor = rng.choice(SPECIAL + [unit_bits(rng)])
        if saturate_refusal(c, factor) is None:
            add(f'saturate-{i}', {'op': 'saturate', 'color': c, 'factor': factor})

    ints = [0, 1, 72, 128, 194, 254, 255, 256, -1, -255, 1000, 46340, 46341, -46085, INT_MAX,
            INT_MIN, INT_MIN + 255, INT_MIN + 256]
    for r in ints:
        for g in ints:
            for b in (0, 255, 300, -7, INT_MAX):
                if nearest_refusal(r, g, b) is None:
                    add(f'nearest-{r}-{g}-{b}', {'op': 'find_nearest', 'r': r, 'g': g, 'b': b})
    for i in range(60):
        r, g, b = (rng.randrange(-20, 276) for _ in range(3))
        add(f'nearest-random-{i}', {'op': 'find_nearest', 'r': r, 'g': g, 'b': b})
    for i in range(80):
        r, g, b = (rng.choice(ints) for _ in range(3))
        add(f'css-rgba-{i}', {'op': 'from_css_rgba',
                              'color': any_colour(rng.choice([None, units('t')])),
                              'r': r, 'g': g, 'b': b, 'alpha': rng.choice(SPECIAL)})

    texts = [None, None, None, units(''), units('a'), units('b'), units('ab'), units('é'),
             [-1], [0]]
    for i in range(300):
        c1 = any_colour(rng.choice(texts))
        c2 = any_colour(rng.choice(texts)) if i % 5 else json.loads(json.dumps(c1))
        for op in ('compare', 'equals', 'not_equals', 'less'):
            add(f'{op}-{i}', {'op': op, 'color': c1, 'other': c2})

    insert_colours = [good, color(half, half, half, '3fe8000000000000'), texted,
                      color(half, half, half, half, units('café')),
                      color(half, half, half, half, units('a\u0000b')),
                      color(half, half, half, half, [0x110000, 0x41]),
                      color(half, half, half, half, [-5]),
                      color(half, half, half, half, units('\U0001F600')),
                      color(half, half, half, half, [])]
    streams = [DEFAULT_STREAM, stream(width=24), stream(width=24, flags=['left']),
               stream(width=24, flags=['internal'], fill=42), stream(buffer=None),
               stream(buffer={'capacity': 3}), stream(state={'bad': False, 'eof': False,
                                                              'fail': True}),
               stream(state={'bad': False, 'eof': True, 'fail': False}),
               stream(exceptions={'bad': True, 'eof': False, 'fail': False}, buffer=None),
               stream(exceptions={'bad': False, 'eof': False, 'fail': True},
                      state={'bad': False, 'eof': False, 'fail': True}),
               stream(width=-3), stream(buffer={'capacity': 0},
                                        exceptions={'bad': True, 'eof': False, 'fail': False})]
    for i, c in enumerate(insert_colours):
        for j, s in enumerate(streams):
            add(f'insert-{i}-{j}', {'op': 'insert', 'color': c, 'stream': s})
    for i, t in enumerate(TEXTS):
        add(f'json-text-{i}', {'op': 'to_json', 'color': color(half, half, half, half, units(t))})
    for i, c in enumerate([color(*(['7ff8000000000000'] * 4), units('kept'))]):
        add(f'json-text-nan-{i}', {'op': 'to_json', 'color': c})

    json_values = ['red', '#FF0000', '', 'café', 'a\u0000b', None, 0, 1, -1, 2.5, True,
                   False, [], ['red'], {}, {'r': 1}, 18446744073709551615]
    for i, j in enumerate(json_values):
        for k, script in enumerate(scripts[:2]):
            add(f'from-json-{i}-{k}', {'op': 'from_json', 'color': texted, 'json': j,
                                       'wx_colour': script})
    return out


def controls():
    out = []

    def refuse(name, inp, message):
        out.append({'request': {'unit': UNIT, 'case': f'control-{name}', 'input': inp},
                    'error': {'kind': 'invalid_input', 'message': message}})

    half = '3fe0000000000000'
    good = color(half, half, half, half)

    # Undefined evaluations.
    for i, x in enumerate(['bff0000000000000', '4000000000000000', '7ff0000000000000',
                           '7ff8000000000000', 'fff00000000000ef', bits(-0.006), bits(1.0021)]):
        for k in 'rgba':
            c = dict(good, **{k: x})
            assert not colour_defined(c)
            refuse(f'colour-{i}-{k}', {'op': 'to_colour', 'color': c}, 'undefined: ' + CHANNEL_CAST)
        c = dict(good, a=x)
        refuse(f'css-{i}', {'op': 'to_css_string', 'color': c}, 'undefined: ' + CHANNEL_CAST)
        refuse(f'json-{i}', {'op': 'to_json', 'color': c}, 'undefined: ' + CHANNEL_CAST)
        refuse(f'insert-{i}', {'op': 'insert', 'color': c, 'stream': DEFAULT_STREAM},
               'undefined: ' + CHANNEL_CAST)
    for i, x in enumerate(['7ff8000000000000', bits(1e8), bits(-0.0040), '7ff0000000000000',
                           'fff0000000000000']):
        for k in 'rgb':
            c1 = dict(good, **{k: x})
            assert not unsigned_defined(x)
            refuse(f'legacy-mix-{i}-{k}', {'op': 'legacy_mix', 'color': c1, 'other': good},
                   'undefined: ' + UNSIGNED_CAST)
            refuse(f'legacy-mix-other-{i}-{k}', {'op': 'legacy_mix', 'color': good, 'other': c1},
                   'undefined: ' + UNSIGNED_CAST)
    hsv = [('7ff0000000000000', half), ('7fefffffffffffff', half), (bits(2.0**62), half),
           (bits(6039797760.5), half), (bits(1e12), '3ff0000000000000'),
           ('7ff8000000000000', half), ('fff0000000000000', half),
           (bits(-128849018940.0), half), (bits(-1e300), '7ff8000000000000')]
    for i, (h, s) in enumerate(hsv):
        message = hsv_refusal(num(h), num(s))
        assert message is not None
        refuse(f'from-hsv-{i}', {'op': 'from_hsv', 'color': good, 'h': h, 's': s, 'v': half},
               message)
    saturates = [color('0000000000000000', '7ff0000000000000', '7ff0000000000000', half),
                 color('7ff0000000000000', '0000000000000000', '7ff0000000000000', half),
                 color('7ff0000000000000', 'fff0000000000000', '0000000000000000', half)]
    for i, c in enumerate(saturates):
        message = saturate_refusal(c, half)
        assert message is not None, c
        refuse(f'saturate-{i}', {'op': 'saturate', 'color': c, 'factor': half}, message)
    for i, (r, g, b) in enumerate([(INT_MIN, 0, 0), (0, INT_MIN, 0), (0, 0, INT_MIN),
                                   (46341, 0, 0), (40000, 40000, 0), (30000, 30000, 30000),
                                   (INT_MAX, INT_MAX, INT_MAX)]):
        message = nearest_refusal(r, g, b)
        assert message is not None
        refuse(f'nearest-{i}', {'op': 'find_nearest', 'r': r, 'g': g, 'b': b}, message)
    for i, v in enumerate([1048576, -1048577, INT_MIN, INT_MAX]):
        refuse(f'eda-{i}', {'op': 'from_eda_color', 'value': v},
               'undefined: static_cast<EDA_COLOR_T>')
    refuse('limit-hsv', {'op': 'from_hsv', 'color': good, 'h': bits(1e10), 's': half, 'v': half},
           'harness limit: ' + HUE_LOOP)

    # Malformed requests.
    refuse('op-unknown', {'op': 'brighten', 'color': good}, 'unknown operation')
    refuse('op-missing', {'color': good}, 'expected string: op')
    refuse('op-type', {'op': 7}, 'expected string: op')
    refuse('refs-extra', {'op': 'color_refs', 'x': 1}, 'unexpected or missing field')
    refuse('color-type', {'op': 'to_hsl', 'color': [1, 2]}, 'expected object')
    refuse('color-missing', {'op': 'to_hsl', 'color': {'r': half, 'g': half, 'b': half,
                                                       'a': half}},
           'unexpected or missing field')
    refuse('color-hex', {'op': 'to_hsl', 'color': dict(good, g='3FE0000000000000')},
           'invalid hex')
    refuse('color-hex-type', {'op': 'to_hsl', 'color': dict(good, b=0.5)}, 'expected hex')
    refuse('color-text-type', {'op': 'to_hsl', 'color': dict(good, text='abc')},
           'expected units: text')
    refuse('color-text-unit', {'op': 'to_hsl', 'color': dict(good, text=[2**31])},
           'integer out of range: text')
    refuse('color-text-long', {'op': 'to_hsl', 'color': dict(good, text=[65] * 4097)},
           'expected units: text')
    refuse('eda-type', {'op': 'from_eda_color', 'value': 1.5}, 'integer out of range: value')
    refuse('eda-big', {'op': 'from_eda_color', 'value': 2**31}, 'integer out of range: value')
    refuse('colour-type', {'op': 'from_wx_colour', 'colour': [1, 2, 3, 4]},
           'expected channels: colour')
    refuse('colour-range', {'op': 'from_wx_colour', 'colour': {'r': 256, 'g': 0, 'b': 0, 'a': 0}},
           'integer out of range: colour')
    refuse('script-range', {'op': 'from_wx_string', 'text': [], 'wx_colour': {'r': 0, 'g': -1,
                                                                             'b': 0, 'a': 0}},
           'integer out of range: wx_colour')
    refuse('script-keys', {'op': 'from_wx_string', 'text': [], 'wx_colour': {'r': 0}},
           'unexpected or missing field')
    refuse('always-type', {'op': 'to_hsv', 'color': good, 'always': 1}, 'expected boolean: always')
    refuse('nearest-type', {'op': 'find_nearest', 'r': '1', 'g': 0, 'b': 0},
           'integer out of range: r')
    refuse('insert-flags', {'op': 'insert', 'color': good, 'stream': stream(flags=['unitbuf'])},
           'expected flags')
    refuse('insert-flag-twice', {'op': 'insert', 'color': good,
                                 'stream': stream(flags=['left', 'left'])}, 'expected flags')
    refuse('insert-width', {'op': 'insert', 'color': good, 'stream': stream(width=4097)},
           'integer out of range: width')
    refuse('insert-capacity', {'op': 'insert', 'color': good,
                               'stream': stream(buffer={'capacity': 4097})},
           'integer out of range: capacity')
    refuse('insert-buffer-keys', {'op': 'insert', 'color': good,
                                  'stream': stream(buffer={'capacity': None, 'sync_fails': False})},
           'unexpected or missing field')
    refuse('from-json-missing', {'op': 'from_json', 'color': good, 'json': 'red'},
           'unexpected or missing field')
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
