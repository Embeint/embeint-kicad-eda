#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for unit common.gal.application.ui.p001.

Writes port/cases/<unit>.jsonl (requests for the common/gal/color4d.cpp bodies, then the
appended gal_display_options.cpp, bitmap_texture.cpp and cursors.cpp families) and
port/oracle/fixtures/common-gal-p001-controls.jsonl (requests both programs must refuse, with the
refusal; the new controls follow the color4d ones). No result is written anywhere.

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

For the appended families the controls are an Unsubscribe step before the options have a
subscription list, an RgbToRgba whose loop would access outside its buffers (with no
std::length_error or certain std::bad_alloc first, and an allocation of at most 1 MiB), and
wxImage::Scale's int overflows (ResampleBoxPrecalc's accumulator, the hot-spot product), plus
malformed requests and the harness limits: the image size bound of the fixture and an RgbToRgba
allocation between 1 MiB and 2^56 bytes (std::bad_alloc or an undefined loop, depending on the
reference's memory). FitImageToTexture's path is computed here as the pinned body and wxWidgets
3.2.4's Scale take it (KiROUND, std::clamp, the resampler wxIMAGE_QUALITY_HIGH selects); the
cases that scale carry seeded, uniform or run-length pixels. ResampleBicubic's unsigned char
conversions are evaluated exactly (bicubic_conversions) for every bicubic request with a varying
alpha; none leaves 0..255, as FitImageToTexture keeps one side's size when it resamples
bicubically (the proof is in port/findings/common-gal-p001-remaining-sources-port.md).

Random values are random.Random(SEED) integer bits (random.Random(REST_SEED) for the appended
families) (an in-range value is a 53-bit integer over
2^53, exact), so the output is byte-identical on every host. --check verifies the committed files.
"""
import argparse
import json
import math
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


# ---------------------------------------------------------------------------------------------
# gal_display_options.cpp, bitmap_texture.cpp and cursors.cpp (appended families; the color4d
# families above keep their ids and programs). Their random values come from REST_SEED, so the
# color4d random stream is unchanged.

REST_SEED = 20261202
OBSERVERS = 8
MAX_IMAGE_PIXELS = 1 << 22
FIT_SEED = 20261203
PTRDIFF_MAX = 2**63 - 1
ALLOCATION_BOUND = 1 << 56
RESOURCE_BOUND = 1 << 20
REMOVE_WITHOUT_LIST = 'OBSERVABLE_BASE::remove_observer without a list'
RGBA_ACCESS = 'RgbToRgba access outside its buffers'
RGBA_ALLOCATION = 'harness limit: RgbToRgba allocation'
BOX_OVERFLOW = 'undefined: wxImage::ResampleBox int overflow'
HOTSPOT_OVERFLOW = 'undefined: wxImage::Scale hotspot int overflow'
BICUBIC_CAST = 'undefined: wxImage resample unsigned char conversion'
BICUBIC_SEED = 20261204
NONE_ACTIONS = ['none'] * OBSERVERS


def notify_request(program, actions=None, trace=True, width='3ff8000000000000'):
    return {'op': 'notify_changed', 'trace': trace, 'grid_line_width': width,
            'actions': list(actions or NONE_ACTIONS), 'program': program}


def program_defined(program):
    """False when an Unsubscribe step runs before the options have a subscription list (from
    the first subscription to the end of the next notification, which releases an unmanaged
    list)."""
    has_list = False
    for step in program:
        if 'subscribe' in step or 'subscribe_null' in step:
            has_list = True
        elif 'unsubscribe' in step and not has_list:
            return False
        elif 'notify' in step:
            has_list = False
    return True


def rgba_refusal(rgb_len, alpha_len, count):
    """The refusal of an RgbToRgba request, None when it is compared. alpha_len is None for a
    null alpha pointer (an absent or empty alpha: an empty std::vector's data() is null).
    std::length_error and the certain std::bad_alloc come first; then a loop that would access
    outside the vector or a buffer is undefined after an allocation of at most RESOURCE_BOUND
    bytes, and a harness limit above it (std::bad_alloc or the undefined loop, by memory)."""
    if alpha_len == 0:
        alpha_len = None
    size = (count * 4) % 2**64
    if size > PTRDIFF_MAX or size >= ALLOCATION_BOUND:
        return None
    fits = count * 4 < 2**64 and count * 3 <= rgb_len and (alpha_len is None or count <= alpha_len)
    if fits:
        return None
    return RGBA_ALLOCATION if size > RESOURCE_BOUND else 'undefined: ' + RGBA_ACCESS


def seeded(seed, index):
    """Byte index of a seeded fill: the top byte of ((index + 1) * 0x9e3779b97f4a7c15) ^ seed."""
    return (((index + 1) * 0x9e3779b97f4a7c15) % 2**64 ^ seed) >> 56


def llround(x):
    """std::llround: to nearest, halfway cases away from zero (exact: x - trunc(x) is exact)."""
    t = math.trunc(x)
    if abs(x - t) >= 0.5:
        t += 1 if x > 0 else -1
    return t


def fit_path(w, h, m):
    """FitImageToTexture( w x h, m ): None when it returns the image, else (newWidth,
    newHeight, resampler), the resampler wxImage::Scale( ..., wxIMAGE_QUALITY_HIGH ) runs."""
    if m <= 0 or (w <= m and h <= m):
        return None
    scale = min(m / w, m / h)
    nw = min(max(llround(w * scale), 1), m)
    nh = min(max(llround(h * scale), 1), m)
    if nw == w and nh == h:
        return None
    return nw, nh, 'box' if nw < w and nh < h else 'bicubic'


def fill_bytes(fill, count):
    """The count bytes of a fill: {'seed': n}, {'value': byte} or {'runs': [[length, byte],
    ...]}."""
    if 'seed' in fill:
        return [seeded(fill['seed'], i) for i in range(count)]
    if 'value' in fill:
        return [fill['value']] * count
    out = []
    for length, value in fill['runs']:
        out += [value] * length
    assert len(out) == count and 1 <= len(fill['runs']) <= 64
    return out


def spline_cube(v):
    return 0.0 if v <= 0.0 else v * v * v


def spline_weight(v):
    return (spline_cube(v + 2) - 4 * spline_cube(v + 1) + 6 * spline_cube(v)
            - 4 * spline_cube(v - 1)) / 6


def bicubic_precalcs(old, new):
    """ResampleBicubicPrecalc and DoCalc: (weights, offsets) per destination pixel."""
    def calc(src):
        dd = src - int(src)
        return ([spline_weight(k - dd) for k in (-1, 0, 1, 2)],
                [0 if src + k < 0.0 else old - 1 if src + k >= old else int(src + k)
                 for k in (-1, 0, 1, 2)])
    if new > 1:
        scale_factor = (old - 1) / (new - 1)
        return [calc(float(d) * scale_factor) for d in range(new)]
    return [calc((old - 1) / 2.0)]


def bicubic_conversions(w, h, nw, nh, data, alpha):
    """ResampleBicubic( nw, nh ) of a w x h image in wxWidgets 3.2.4's operation order (IEEE
    binary64, as Python's floats): (whether every unsigned char conversion truncates into 0..255,
    the least alpha sum)."""
    defined = lambda x: -1.0 < x < 256.0
    ok, least = True, 0.0
    for v_weights, v_offsets in bicubic_precalcs(h, nh):
        for h_weights, h_offsets in bicubic_precalcs(w, nw):
            sum_r = sum_g = sum_b = sum_a = 0.0
            for v_weight, y in zip(v_weights, v_offsets):
                for h_weight, x in zip(h_weights, h_offsets):
                    index = y * w + x
                    pixel_weight = v_weight * h_weight
                    r, g, b = data[3 * index:3 * index + 3]
                    if alpha is None:
                        sum_r += r * pixel_weight
                        sum_g += g * pixel_weight
                        sum_b += b * pixel_weight
                    else:
                        a = alpha[index]
                        sum_r += r * pixel_weight * a
                        sum_g += g * pixel_weight * a
                        sum_b += b * pixel_weight * a
                        sum_a += a * pixel_weight
            if alpha is None:
                ok = ok and defined(sum_r + 0.5) and defined(sum_g + 0.5) and defined(sum_b + 0.5)
            else:
                if sum_a != 0:
                    ok = ok and all(defined(c / sum_a + 0.5) for c in (sum_r, sum_g, sum_b))
                ok = ok and defined(sum_a)
                least = min(least, sum_a)
    return ok, least


def fit_refusal(w, h, m, pixels=None):
    """The refusal of a fit_image_to_texture request, None when it is compared."""
    path = fit_path(w, h, m)
    if path is None:
        return None
    nw, nh, resampler = path
    if resampler == 'box' and (w * nw > INT_MAX or h * nh > INT_MAX):
        return BOX_OVERFLOW
    alpha = (pixels or {}).get('alpha')
    if resampler == 'bicubic' and alpha is not None and len(set(fill_bytes(alpha, w * h))) > 1:
        ok, _ = bicubic_conversions(w, h, nw, nh, fill_bytes(pixels['data'], 3 * w * h),
                                    fill_bytes(alpha, w * h))
        if not ok:
            return BICUBIC_CAST
    for k, n in enumerate((nw, nh)):
        spot = ((pixels or {}).get('hotspot') or [None, None])[k]
        if spot is not None and not INT_MIN <= spot * n <= INT_MAX:
            return HOTSPOT_OVERFLOW
    return None


def hexbytes(data):
    return bytes(data).hex()


def rest_cases():
    rng = random.Random(REST_SEED)
    out = []

    def add(name, inp):
        out.append({'unit': UNIT, 'case': name, 'input': inp})

    # GAL_DISPLAY_OPTIONS().
    add('display-new', {'op': 'display_options_new'})

    # NotifyChanged.
    sub = lambda k: {'subscribe': k}
    unsub = lambda k: {'unsubscribe': k}
    null = {'subscribe_null': True}
    notify = {'notify': True}
    scenarios = [
        ('empty', [notify], None),
        ('one', [sub(0), notify], None),
        ('twice-released', [sub(0), notify, notify], None),
        ('resubscribe', [sub(0), notify, sub(1), notify], None),
        ('all', [sub(k) for k in range(OBSERVERS)] + [notify], None),
        ('null-entries', [null, sub(2), null, sub(5), notify], None),
        ('unsubscribe', [sub(0), sub(1), sub(2), unsub(1), notify], None),
        ('unsubscribe-absent', [sub(0), unsub(4), notify], None),
        ('unsubscribe-all', [sub(0), unsub(0), notify], None),
        ('duplicate', [sub(3), sub(3), notify], None),
        ('duplicate-unsubscribe', [sub(3), sub(4), sub(3), unsub(3), notify], None),
        ('remove-later', [sub(0), sub(1), sub(2)] + [notify],
         [{'unsubscribe': 2}] + ['none'] * 7),
        ('remove-earlier', [sub(0), sub(1), sub(2), notify],
         ['none', 'none', {'unsubscribe': 0}] + ['none'] * 5),
        ('remove-self', [sub(0), sub(1), notify, sub(1), notify],
         ['none', {'unsubscribe': 1}] + ['none'] * 6),
        ('remove-absent', [sub(0), sub(1), notify], [{'unsubscribe': 6}] + ['none'] * 7),
        ('throw-first', [sub(0), sub(1), notify], ['throw'] + ['none'] * 7),
        ('throw-middle', [sub(2), sub(0), sub(1), notify, sub(1), notify],
         ['throw'] + ['none'] * 7),
        ('throw-after-remove', [sub(0), sub(1), sub(2), notify],
         [{'unsubscribe': 2}, 'throw'] + ['none'] * 6),
    ]
    for name, program, actions in scenarios:
        assert program_defined(program)
        for trace in (True, False):
            add(f'notify-{name}-{"trace" if trace else "quiet"}',
                notify_request(program, actions, trace))
    for i, width in enumerate(SPECIAL):
        add(f'notify-width-{i}', notify_request([sub(i % OBSERVERS), notify], width=width))
    for i in range(120):
        actions = []
        for _ in range(OBSERVERS):
            r = rng.randrange(10)
            actions.append('throw' if r == 0 else {'unsubscribe': rng.randrange(OBSERVERS)}
                           if r < 3 else 'none')
        program, has_list = [], False
        for _ in range(rng.randrange(1, 17)):
            r = rng.randrange(10)
            if r < 5:
                program.append(sub(rng.randrange(OBSERVERS)))
                has_list = True
            elif r == 5:
                program.append(null)
                has_list = True
            elif r < 8 and has_list:
                program.append(unsub(rng.randrange(OBSERVERS)))
            else:
                program.append(notify)
                has_list = False
        if notify not in program:
            program.append(notify)
        assert program_defined(program)
        add(f'notify-random-{i}', notify_request(program, actions, rng.randrange(2) == 0,
                                                 any_bits(rng)))

    # FitImageToTexture.
    fits = [(10, 10, 0), (10, 10, -1), (10, 10, INT_MIN), (10, 10, 10), (10, 10, 11), (1, 1, 1),
            (4000, 9, 4000), (MAX_IMAGE_PIXELS, 1, INT_MAX), (1, MAX_IMAGE_PIXELS, 0),
            (11, 10, 10), (10, 11, 10), (20, 20, 10), (4000, 1000, 2000), (1000, 4000, 2000),
            (1, 10000, 4000), (10000, 1, 4000), (3, 4, 2), (4, 3, 2), (3, 7, 2), (5, 4, 2),
            (7, 5, 3), (MAX_IMAGE_PIXELS, 1, 16384), (1, MAX_IMAGE_PIXELS, 16384),
            (2048, 2048, 1024), (2049, 2047, 2048), (1023, 4097, 1), (1, 2, 1), (2, 1, 1),
            (65535, 64, 8192), (100, 301, 3), (999, 1000, 333)]
    # A case that scales carries pixels from its own stream (FIT_SEED), so REST_SEED's stream
    # and the cases that return the image are unchanged; one whose Scale is undefined is a
    # control (fit_controls).
    fit_rng = random.Random(FIT_SEED)

    def fit(name, w, h, m, pixels=None):
        assert w * h <= MAX_IMAGE_PIXELS
        inp = {'op': 'fit_image_to_texture', 'width': w, 'height': h, 'max': m}
        path = fit_path(w, h, m)
        assert path is not None or pixels is None, name
        if path is not None and pixels is None:
            pixels = fit_pixels(fit_rng, w, h, path)
        if path is not None:
            inp['pixels'] = pixels
        refusal = fit_refusal(w, h, m, pixels)
        if refusal is None:
            add(name, inp)
        else:
            fit_controls.append((name, inp, refusal))

    for i, (w, h, m) in enumerate(fits):
        fit(f'fit-{i}', w, h, m)
    for i in range(100):
        w = rng.randrange(1, 1 << rng.randrange(1, 22))
        h = rng.randrange(1, max(2, MAX_IMAGE_PIXELS // w + 1))
        m = rng.randrange(-4, max(w, h) + 4)
        fit(f'fit-random-{i}', w, h, m)

    seed = {'seed': 0x0123456789abcdef}
    plain = {'data': seed, 'alpha': None, 'mask': None, 'hotspot': None}
    fit('fit-probe', 4, 2, 2, plain)
    fit('fit-box-alpha-zero', 6, 4, 3, dict(plain, alpha={'value': 0}))
    fit('fit-box-alpha-seed', 9, 7, 4, dict(plain, alpha={'seed': 77}))
    fit('fit-box-alpha-opaque', 9, 7, 4, dict(plain, alpha={'value': 255}))
    fit('fit-bicubic-alpha-zero', 1, 9, 4, dict(plain, alpha={'value': 0}))
    fit('fit-bicubic-alpha-opaque', 1, 9, 4, dict(plain, alpha={'value': 255}))
    fit('fit-bicubic-alpha-half', 3, 11, 5, dict(plain, alpha={'value': 128}))
    fit('fit-bicubic-white', 2, 13, 5, dict(plain, data={'value': 255}))
    fit('fit-bicubic-black', 13, 2, 5, dict(plain, data={'value': 0}))
    fit('fit-bicubic-centre', 1, 3, 1, plain)
    fit('fit-box-one', 2, 3, 1, plain)
    fit('fit-mask', 8, 8, 3, dict(plain, mask=[1, 2, 3]))
    fit('fit-mask-alpha', 8, 8, 3, dict(plain, alpha={'seed': 5}, mask=[200, 100, 0]))
    fit('fit-hotspot', 10, 6, 5, dict(plain, hotspot=[7, 5]))
    fit('fit-hotspot-x', 10, 6, 5, dict(plain, hotspot=[-7, None]))
    fit('fit-hotspot-y', 6, 10, 5, dict(plain, hotspot=[None, -9]))
    fit('fit-hotspot-large', 4, 4, 2, dict(plain, hotspot=[2**30 - 1, -2**30]))
    fit('fit-box-largest', 2048, 2048, 1023, plain)
    fit('fit-bicubic-wide', MAX_IMAGE_PIXELS, 1, 4096, plain)
    # More scaling images (fit-random draws some whose box resampling overflows), smaller ones.
    extra = 0
    while extra < 40:
        w = fit_rng.randrange(1, 1 << fit_rng.randrange(1, 13))
        h = fit_rng.randrange(1, max(2, (1 << 20) // w + 1))
        m = fit_rng.randrange(1, max(w, h) + 1)
        if fit_path(w, h, m) is None or fit_refusal(w, h, m) is not None:
            continue
        fit(f'fit-scale-random-{extra}', w, h, m)
        extra += 1

    # Bicubic resampling (one side keeps its size) of a varying alpha, with each unsigned char
    # conversion evaluated exactly by fit_refusal. fit-bicubic-alpha-seed was a harness-limit
    # control before.
    def varying(data, alpha, mask=None, hotspot=None):
        return {'data': data, 'alpha': alpha, 'mask': mask, 'hotspot': hotspot}

    def bicubic(name, w, h, m, pixels):
        assert fit_path(w, h, m)[2] == 'bicubic', name
        fit(name, w, h, m, pixels)

    bicubic('fit-bicubic-alpha-seed', 1, 9, 4, varying({'seed': 1}, {'seed': 3}))
    bicubic('fit-bicubic-alpha-seed-wide', 9, 1, 4, varying({'seed': 12}, {'seed': 11}))
    bicubic('fit-bicubic-alpha-seed-rows', 5, 40, 38, varying({'seed': 13}, {'seed': 14}))
    bicubic('fit-bicubic-alpha-seed-columns', 40, 6, 37, varying({'value': 200}, {'seed': 15}))
    bicubic('fit-bicubic-alpha-seed-mask', 7, 64, 60,
            varying({'seed': 16}, {'seed': 17}, [10, 20, 30], [3, -20]))
    bicubic('fit-bicubic-alpha-runs', 4, 48, 42,
            varying({'seed': 18}, {'runs': [[20, 0], [10, 255], [30, 0], [4, 1], [128, 128]]}))
    bicubic('fit-bicubic-alpha-centre', 1, 9, 1, varying({'seed': 19}, {'seed': 20}))
    bicubic('fit-bicubic-alpha-centre-half', 1, 10, 1, varying({'seed': 19}, {'seed': 20}))
    # 3 x 31167 into 3 x 31166: destination row 1 has source row 3's spline weight rounded below
    # zero, and only row 3 is not transparent there, so its alpha sum is negative (converted to
    # 0) and its colour a ratio of negative sums.
    negative_pixels = 3 * 31167
    negative = {'runs': [[9, 0], [3, 200], [negative_pixels - 12, 255]]}
    bicubic('fit-bicubic-alpha-negative-weight', 3, 31167, 31166, varying({'seed': 21}, negative))
    negative = {'runs': [[9, 0], [3, 1], [negative_pixels - 12, 0]]}
    bicubic('fit-bicubic-alpha-negative-weight-white', 3, 31167, 31166,
            varying({'value': 255}, negative))
    for name in ('fit-bicubic-alpha-negative-weight', 'fit-bicubic-alpha-negative-weight-white'):
        inp = next(c['input'] for c in out if c['case'] == name)
        data = fill_bytes(inp['pixels']['data'], 3 * negative_pixels)
        alpha = fill_bytes(inp['pixels']['alpha'], negative_pixels)
        assert bicubic_conversions(3, 31167, 3, 31166, data, alpha)[1] < 0, name
    bicubic_rng = random.Random(BICUBIC_SEED)
    extra = 0
    while extra < 16:
        w, h = bicubic_rng.randrange(1, 65), bicubic_rng.randrange(1, 65)
        m = bicubic_rng.randrange(max(1, 3 * max(w, h) // 4), max(w, h) + 1)
        path = fit_path(w, h, m)
        if path is None or path[2] != 'bicubic' or w * h < 2:
            continue
        data = ({'seed': bicubic_rng.getrandbits(63)} if bicubic_rng.randrange(4)
                else {'value': bicubic_rng.randrange(256)})
        if bicubic_rng.randrange(2):
            alpha = {'seed': bicubic_rng.getrandbits(63)}
        else:
            cuts = sorted(bicubic_rng.sample(range(1, w * h), min(w * h - 1,
                                                                 bicubic_rng.randrange(1, 8))))
            bounds = [0] + cuts + [w * h]
            alpha = {'runs': [[b - a, bicubic_rng.choice([0, 0, 1, 255, bicubic_rng.randrange(256)])]
                              for a, b in zip(bounds, bounds[1:])]}
        if len(set(fill_bytes(alpha, w * h))) < 2:
            continue
        mask = [bicubic_rng.randrange(256) for _ in range(3)] if bicubic_rng.randrange(2) else None
        hotspot = ([bicubic_rng.randrange(-w, w + 1), bicubic_rng.randrange(-h, h + 1)]
                   if bicubic_rng.randrange(3) == 0 else None)
        bicubic(f'fit-bicubic-alpha-random-{extra}', w, h, m, varying(data, alpha, mask, hotspot))
        extra += 1

    # RgbToRgba.
    def rgba(name, rgb, alpha, count):
        assert rgba_refusal(len(rgb), None if alpha is None else len(alpha), count) is None
        add(f'rgba-{name}', {'op': 'rgb_to_rgba', 'rgb': hexbytes(rgb),
                             'alpha': None if alpha is None else hexbytes(alpha),
                             'count': count})

    rgba('empty', [], None, 0)
    rgba('empty-alpha', [], [], 0)
    rgba('extra', [1, 2, 3, 4, 5], None, 1)
    rgba('zero-count', [9, 9, 9], [7], 0)
    rgba('one', [10, 20, 30], None, 1)
    rgba('alpha', [10, 20, 30, 40, 50, 60], [0, 255], 2)
    rgba('alpha-long', [10, 20, 30], [128, 1, 2], 1)
    rgba('length-error', [], None, 2**61)
    rgba('length-error-alpha', [1, 2, 3], [4], 2**61)
    rgba('length-error-max', [], None, 2**64 - 1)
    rgba('length-error-wrap', [], None, 2**62 + 2**61)
    rgba('length-error-top', [], None, 2**63 - 1)
    rgba('bad-alloc-bound', [], None, 2**54 + 1)
    rgba('bad-alloc', [], None, 2**60)
    rgba('bad-alloc-largest', [], None, 2**61 - 1)
    # An empty alpha is a null pointer: the opaque branch.
    rgba('empty-alpha-null', [1, 2, 3], [], 1)
    # Exactly 2^56 bytes: std::bad_alloc before any access.
    rgba('bad-alloc-at-bound', [], None, 2**54)
    for i in range(60):
        count = rng.randrange(0, 1 << rng.randrange(0, 12))
        rgb = [rng.randrange(256) for _ in range(3 * count + rng.randrange(3))]
        alpha = None if rng.randrange(2) else [rng.randrange(256) for _ in
                                               range(count + rng.randrange(3))]
        rgba(f'random-{i}', rgb, alpha, count)

    # ImageToRgba.
    def image(name, w, h, data, alpha=None, mask=None):
        add(f'image-rgba-{name}', {'op': 'image_to_rgba', 'width': w, 'height': h,
                                   'data': hexbytes(data),
                                   'alpha': None if alpha is None else hexbytes(alpha),
                                   'mask': mask})

    image('one', 1, 1, [1, 2, 3])
    image('mask-hit', 2, 1, [1, 2, 3, 4, 5, 6], None, [4, 5, 6])
    image('mask-miss', 2, 1, [1, 2, 3, 4, 5, 6], None, [4, 5, 7])
    image('mask-partial', 1, 2, [4, 5, 6, 4, 5, 6], None, [4, 5, 0])
    image('mask-all', 2, 2, [0] * 12, None, [0, 0, 0])
    image('alpha', 2, 1, [1, 2, 3, 4, 5, 6], [9, 250])
    image('alpha-and-mask', 2, 1, [1, 2, 3, 4, 5, 6], [9, 250], [4, 5, 6])
    image('wide', 4096, 1, [k % 256 for k in range(3 * 4096)], None, [0, 1, 2])
    image('tall', 1, 4096, [255 - k % 256 for k in range(3 * 4096)], [k % 256 for k in range(4096)])
    for i in range(60):
        w = rng.randrange(1, 65)
        h = rng.randrange(1, 4096 // w + 1)
        palette = [[rng.randrange(256) for _ in range(3)] for _ in range(3)]
        data = []
        for _ in range(w * h):
            data += palette[rng.randrange(3)]
        alpha = [rng.randrange(256) for _ in range(w * h)] if rng.randrange(3) == 0 else None
        mask = palette[rng.randrange(3)] if rng.randrange(2) else None
        image(f'random-{i}', w, h, data, alpha, mask)

    # GetStockCursor, every enumerator and other ints.
    for k in range(55):
        add(f'stock-cursor-{k}', {'op': 'get_stock_cursor', 'cursor': k})
    for i, k in enumerate([-1, 55, 56, 1000, INT_MIN, INT_MAX]):
        add(f'stock-cursor-other-{i}', {'op': 'get_stock_cursor', 'cursor': k})
    for i in range(20):
        add(f'stock-cursor-random-{i}', {'op': 'get_stock_cursor',
                                         'cursor': rng.randrange(INT_MIN, INT_MAX + 1)})

    # GetCursor: the store is constructed, then Pgm() (deferred).
    for i, (k, hidpi) in enumerate([(0, None), (1, None), (3, None), (7, False), (7, True),
                                    (11, True), (13, False), (53, True), (54, False),
                                    (-5, None), (INT_MAX, True), (21, None)]):
        add(f'get-cursor-{i}', {'op': 'get_cursor', 'cursor': k, 'hidpi': hidpi})
    return out


def fit_pixels(rng, w, h, path):
    """Pixels for a case that scales: seeded or uniform data and alpha (a seeded alpha only where
    Scale box-averages; varying alphas resampled bicubically are the named and random
    fit-bicubic-alpha-* cases), a mask colour and hot spots whose products fit an int."""
    nw, nh, resampler = path
    data = {'seed': rng.getrandbits(63)} if rng.randrange(5) else {'value': rng.choice(
        [0, 128, 255, rng.randrange(256)])}
    r = rng.randrange(6)
    if r < 2:
        alpha = None
    elif r < 4 and resampler == 'box':
        alpha = {'seed': rng.getrandbits(63)}
    else:
        alpha = {'value': rng.choice([0, 255, rng.randrange(256)])}
    mask = [rng.randrange(256) for _ in range(3)] if rng.randrange(2) else None
    hotspot = None
    if rng.randrange(3) == 0:
        hotspot = [rng.randrange(-w, w + 1) if rng.randrange(4) else None,
                   rng.randrange(-h, h + 1) if rng.randrange(4) else None]
        for k, n in enumerate((nw, nh)):
            if hotspot[k] is not None and not INT_MIN <= hotspot[k] * n <= INT_MAX:
                hotspot[k] = rng.randrange(-1000, 1001)
            if hotspot[k] is not None and not INT_MIN <= hotspot[k] * n <= INT_MAX:
                hotspot[k] = 0
    return {'data': data, 'alpha': alpha, 'mask': mask, 'hotspot': hotspot}


# Fit requests whose Scale is refused, collected by rest_cases() for rest_controls().
fit_controls = []


def rest_controls():
    out = []

    def refuse(name, inp, message):
        out.append({'request': {'unit': UNIT, 'case': f'control-{name}', 'input': inp},
                    'error': {'kind': 'invalid_input', 'message': message}})

    # Undefined evaluations.
    for name, program in [('first', [{'unsubscribe': 0}]),
                          ('after-notify', [{'subscribe': 0}, {'notify': True},
                                            {'unsubscribe': 0}]),
                          ('after-empty-notify', [{'notify': True}, {'unsubscribe': 3}])]:
        assert not program_defined(program)
        refuse(f'notify-unsubscribe-{name}', notify_request(program),
               'undefined: ' + REMOVE_WITHOUT_LIST)
    # alpha-short reads past a non-null alpha that holds fewer bytes than pixels.
    for name, rgb, alpha, count in [('short', [1, 2], None, 1), ('short-pixel', [1, 2, 3], None, 2),
                                    ('alpha-short', [1, 2, 3, 4, 5, 6], [1], 2),
                                    ('wrap-zero', [], None, 2**62),
                                    ('wrap-four', [1, 2, 3], None, 2**62 + 1),
                                    ('wrap-top', [], None, 2**63),
                                    ('large', [], None, 2**40),
                                    ('resource-bound', [], None, 2**18),
                                    ('above-resource-bound', [], None, 2**18 + 1),
                                    ('below-bound', [], None, 2**54 - 1)]:
        refusal = rgba_refusal(len(rgb), None if alpha is None else len(alpha), count)
        assert refusal is not None
        refuse(f'rgba-{name}', {'op': 'rgb_to_rgba', 'rgb': hexbytes(rgb),
                                'alpha': None if alpha is None else hexbytes(alpha),
                                'count': count}, refusal)
    for name, inp, refusal in fit_controls:
        refuse(name, inp, refusal)
    seed = {'seed': 1}
    plain = {'data': seed, 'alpha': None, 'mask': None, 'hotspot': None}
    for name, (w, h, m), pixels in [
            ('fit-box-overflow', (1 << 21, 2, 1 << 20), plain),
            ('fit-box-overflow-height', (2, 1 << 21, 1 << 20), plain),
            ('fit-hotspot-overflow', (4, 4, 2), dict(plain, hotspot=[INT_MAX, None])),
            ('fit-hotspot-overflow-y', (4, 4, 2), dict(plain, hotspot=[0, INT_MIN]))]:
        refusal = fit_refusal(w, h, m, pixels)
        assert refusal is not None
        refuse(name, {'op': 'fit_image_to_texture', 'width': w, 'height': h, 'max': m,
                      'pixels': pixels}, refusal)

    # Malformed requests and harness limits.
    good = notify_request([{'subscribe': 0}, {'notify': True}])
    refuse('notify-keys', {k: v for k, v in good.items() if k != 'trace'},
           'unexpected or missing field')
    refuse('notify-trace', dict(good, trace=1), 'expected boolean: trace')
    refuse('notify-width', dict(good, grid_line_width=1.5), 'expected hex')
    refuse('notify-actions', dict(good, actions=['none'] * 7), 'expected actions')
    refuse('notify-program', dict(good, program=[{'notify': True}] * 65), 'expected program')
    refuse('notify-action', dict(good, actions=['none'] * 7 + ['explode']), 'expected action')
    refuse('notify-action-target', dict(good, actions=[{'unsubscribe': 8}] + ['none'] * 7),
           'integer out of range: unsubscribe')
    refuse('notify-step', dict(good, program=[{'subscribe': 0, 'notify': True}]), 'expected step')
    refuse('notify-step-kind', dict(good, program=[{'destroy': True}]), 'expected step')
    refuse('notify-step-false', dict(good, program=[{'notify': False}]), 'expected step')
    refuse('notify-null-false', dict(good, program=[{'subscribe_null': 0}]), 'expected step')
    refuse('notify-subscribe-range', dict(good, program=[{'subscribe': -1}]),
           'integer out of range: subscribe')
    refuse('fit-width', {'op': 'fit_image_to_texture', 'width': 0, 'height': 1, 'max': 1},
           'integer out of range: width')
    refuse('fit-height', {'op': 'fit_image_to_texture', 'width': 1, 'height': 2**31, 'max': 1},
           'integer out of range: height')
    refuse('fit-pixels', {'op': 'fit_image_to_texture', 'width': 2049, 'height': 2048, 'max': 1},
           'harness limit: image pixels')
    refuse('fit-max', {'op': 'fit_image_to_texture', 'width': 1, 'height': 1, 'max': 2**31},
           'integer out of range: max')
    good_fit = {'op': 'fit_image_to_texture', 'width': 4, 'height': 2, 'max': 2,
                'pixels': {'data': {'seed': 1}, 'alpha': None, 'mask': None, 'hotspot': None}}
    pixels = good_fit['pixels']
    refuse('fit-pixels-keys', dict(good_fit, pixels={'data': {'seed': 1}}),
           'unexpected or missing field')
    refuse('fit-fill', dict(good_fit, pixels=dict(pixels, data={'seed': 1, 'value': 2})),
           'expected fill: data')
    refuse('fit-fill-kind', dict(good_fit, pixels=dict(pixels, data={'random': 1})),
           'expected fill: data')
    refuse('fit-fill-seed', dict(good_fit, pixels=dict(pixels, data={'seed': -1})),
           'integer out of range: data')
    refuse('fit-fill-value', dict(good_fit, pixels=dict(pixels, alpha={'value': 256})),
           'integer out of range: alpha')
    for name, runs, message in [('empty', [], 'expected fill: alpha'),
                                ('many', [[1, 0]] * 65, 'expected fill: alpha'),
                                ('pair', [[8]], 'expected fill: alpha'),
                                ('short', [[7, 1]], 'expected fill: alpha'),
                                ('long', [[5, 1], [4, 2]], 'expected fill: alpha'),
                                ('zero', [[0, 1], [8, 1]], 'integer out of range: alpha'),
                                ('length', [[9, 1]], 'integer out of range: alpha'),
                                ('byte', [[8, 256]], 'integer out of range: alpha')]:
        refuse(f'fit-runs-{name}', dict(good_fit, pixels=dict(pixels, alpha={'runs': runs})),
               message)
    refuse('fit-runs-data', dict(good_fit, pixels=dict(pixels, data={'runs': [[23, 1]]})),
           'expected fill: data')
    refuse('fit-mask', dict(good_fit, pixels=dict(pixels, mask=[1, 2])), 'expected mask')
    refuse('fit-hotspot', dict(good_fit, pixels=dict(pixels, hotspot=[1])), 'expected hotspot')
    refuse('fit-hotspot-range', dict(good_fit, pixels=dict(pixels, hotspot=[2**31, None])),
           'integer out of range: hotspot')
    refuse('rgba-hex', {'op': 'rgb_to_rgba', 'rgb': 'ABCDEF', 'alpha': None, 'count': 0},
           'expected bytes: rgb')
    refuse('rgba-odd', {'op': 'rgb_to_rgba', 'rgb': '0', 'alpha': None, 'count': 0},
           'expected bytes: rgb')
    refuse('rgba-alpha-type', {'op': 'rgb_to_rgba', 'rgb': '', 'alpha': [1], 'count': 0},
           'expected bytes: alpha')
    refuse('rgba-count', {'op': 'rgb_to_rgba', 'rgb': '', 'alpha': None, 'count': -1},
           'integer out of range: count')
    refuse('image-data', {'op': 'image_to_rgba', 'width': 2, 'height': 1, 'data': '010203',
                          'alpha': None, 'mask': None}, 'expected bytes: data')
    refuse('image-alpha', {'op': 'image_to_rgba', 'width': 1, 'height': 1, 'data': '010203',
                           'alpha': '0102', 'mask': None}, 'expected bytes: alpha')
    refuse('image-mask', {'op': 'image_to_rgba', 'width': 1, 'height': 1, 'data': '010203',
                          'alpha': None, 'mask': [1, 2]}, 'expected mask')
    refuse('image-mask-range', {'op': 'image_to_rgba', 'width': 1, 'height': 1, 'data': '010203',
                                'alpha': None, 'mask': [1, 2, 256]}, 'integer out of range: mask')
    refuse('image-pixels', {'op': 'image_to_rgba', 'width': 4097, 'height': 1, 'data': '',
                            'alpha': None, 'mask': None}, 'harness limit: image pixels')
    refuse('stock-cursor-type', {'op': 'get_stock_cursor', 'cursor': 'HAND'},
           'integer out of range: cursor')
    refuse('cursor-hidpi', {'op': 'get_cursor', 'cursor': 1, 'hidpi': 1},
           'expected boolean: hidpi')
    refuse('cursor-keys', {'op': 'get_cursor', 'cursor': 1}, 'unexpected or missing field')
    return out


def render(rows):
    return ''.join(json.dumps(r, separators=(', ', ': '), ensure_ascii=True) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, refusals = build() + rest_cases(), controls() + rest_controls()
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
