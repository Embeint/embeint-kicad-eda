#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Public integer boundaries and fixed-seed requests; never computes reference replies.

Logging requests carry binary64 values as exact bit patterns, built from integers, exact
power-of-two scalings and decimal literals or quotients CPython rounds correctly (no host libm
operation), so the corpus is the same on every host.
"""
import argparse
import itertools
import json
import math
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = "libs.kimath.src.math.util.application.ui.p001"
PATH = ROOT / "port/cases" / (UNIT + ".jsonl")


def generate():
    records = []
    counts = {"arithmetic": 0, "refusal": 0, "log": 0}
    def add(group, inp, message=None):
        case = f"{group}-{counts[group]:05d}"
        record = {"unit": UNIT, "case": case, "input": inp}
        if group == "refusal":
            record = {"request": record, "error": {"kind": "invalid_input", "message": message}}
        records.append(record)
        counts[group] += 1
    def hypot(x, y):
        add("arithmetic", {"op": "hypot_wide", "x": x, "y": y})
    def scale(op, n, v, d):
        add("refusal" if d == 0 else "arithmetic",
            {"op": op, "numerator": n, "value": v, "denominator": d}, "zero denominator")
    state = 0x64A17E0328BD591F
    def word():
        nonlocal state
        state = (state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return state
    unsigned = [0, 1, 2, 3, 4, 5, (1 << 32)-1, 1 << 32, (1 << 32)+1,
                3037000499, 3037000500, 6074000999, 6074001000,
                (1 << 63)-1, 1 << 63, (1 << 63)+1, (1 << 64)-2, (1 << 64)-1]
    for x, y in itertools.product(unsigned, repeat=2):
        hypot(x, y)
    # Both sides of u128 sum wrap and the u64 rounded-root wrap, in both orders.
    for delta in range(-16, 17):
        for y in [(1 << 32)+delta, 6074001000+delta]:
            hypot((1 << 64)-1, y)
            hypot(y, (1 << 64)-1)
    for _ in range(2048):
        hypot(word(), word())
    for width, op in [(32, "rescale_i32"), (64, "rescale_i64_int128")]:
        lo, hi = -(1 << (width-1)), (1 << (width-1))-1
        values = [lo, lo+1, -65537, -3, -2, -1, 0, 1, 2, 3, 65537, hi-1, hi]
        for n, v, d in itertools.product(values, repeat=3):
            scale(op, n, v, d)
        # Natural signed domain; quotient narrowing is exercised, not filtered out.
        def signed():
            value = word() >> (64-width)
            return value if value <= hi else value-(1 << width)
        for _ in range(2048):
            scale(op, signed(), signed(), signed())
        for field in ["numerator", "value", "denominator"]:
            for invalid in [lo-1, hi+1, 1.0, True, None, "1", [], {}]:
                inp = {"op": op, "numerator": 1, "value": 2, "denominator": 3}
                inp[field] = invalid
                add("refusal", inp, f"integer out of range: {field}")
    for field in ["x", "y"]:
        for invalid in [-1, 1 << 64, 1.0, True, None, "1", [], {}]:
            inp = {"op": "hypot_wide", "x": 1, "y": 2}
            inp[field] = invalid
            add("refusal", inp, f"integer out of range: {field}")
    for inp in [{}, {"op": 1}, {"op": "unknown"}, {"op": "hypot_wide", "x": 0},
                {"op": "hypot_wide", "x": 0, "y": 1, "extra": 0},
                {"op": "log_debug", "format": "", "args": [], "log_level": 6, "logging": True,
                 "extra": 0},
                {"op": "log_overflow", "bits": "F"*16, "type_name": "i"},
                {"op": "log_overflow", "bits": "0"*15, "type_name": "i"},
                {"op": "log_overflow", "bits": "0"*16, "type_name": None}]:
        message = ("expected string: op" if not isinstance(inp.get("op"), str) else
                   "unknown operation" if inp["op"] == "unknown" else
                   "unexpected or missing field" if inp["op"] == "hypot_wide" else
                   "unexpected or missing field" if inp["op"] == "log_debug" else
                   "expected string: type_name" if inp.get("type_name", "i") is None else
                   "invalid hex: bits")
        add("refusal", inp, message)
    log_cases(add)
    def encode(items):
        return "".join(json.dumps(r, separators=(",", ":"), allow_nan=False)+"\n" for r in items)
    return (encode(r for r in records if "request" not in r),
            encode(r for r in records if "request" in r), counts)


def bits(value):
    """The binary64 bit pattern of an exactly representable Python float, as 16 hex digits."""
    return struct.pack(">d", value).hex()


def raw(pattern):
    return f"{pattern:016x}"


def log_cases(add):
    """kimathLogOverflow and kimathLogDebug: value formatting, type names, level gating."""
    def overflow(pattern, name="i"):
        add("log", {"op": "log_overflow", "bits": pattern, "type_name": name})
    # Every typeid name KiROUND and KiCheckedCast pass on Linux, plus names wx converts
    # specially: empty, a NUL that ends the C string, bytes above 0x7F (wxConvLibc fails in
    # the C locale and the name is empty), printf-looking text (an argument, never a format).
    for name in ["a", "h", "s", "t", "i", "j", "l", "m", "x", "y", "",
                 "a\u0000b", "\u00e9", "i\u00e9", "%s%f%n", "N5KIGFX5COLORE", "x" * 300]:
        overflow(bits(2147483648.0), name)
    specials = [0, 1 << 63, 0x7FF0000000000000, 0xFFF0000000000000, 0x7FF8000000000000,
                0xFFF8000000000000, 0x7FF0000000000001, 0xFFF0000000000001, 0x7FFFFFFFFFFFFFFF,
                0xFFFFFFFFFFFFFFFF, 1, 0x800FFFFFFFFFFFFF, 0x0010000000000000,
                0x7FEFFFFFFFFFFFFF, 0xFFEFFFFFFFFFFFFF]
    for pattern in specials:
        overflow(raw(pattern))
    # The values KiROUND logs at: the half beyond each target's range, its limits, NaN.
    for low, high in [(-128, 127), (0, 255), (-32768, 32767), (0, 65535),
                      (-(1 << 31), (1 << 31) - 1), (0, (1 << 32) - 1),
                      (-(1 << 63), (1 << 63) - 1)]:
        for value in [high + 0.5, high + 1.0, low - 0.5, low - 1.0, float(high), float(low)]:
            overflow(bits(value))
    # Six-digit rounding: exact ties (odd multiples of 2^-7 sit on a sixth-digit half), the
    # values either side of them, and carries through every digit.
    for m in range(1, 64, 2):
        for scale in [128, -128, 1 << 20]:
            overflow(bits(m / scale))
    for pattern in [0x3FEFFFFFFFFFFFFF, 0x3FF0000000000001, 0x3EB0C6F7A0B5ED8D,
                    0x3EB0C6F7A0B5ED8C, 0x3EB0C6F7A0B5ED8E, 0x412E847FFFFFFFFF]:
        overflow(raw(pattern))
    for exponent in range(-30, 1024, 7):
        overflow(bits(math.ldexp(1.0, exponent)))
        overflow(bits(-math.ldexp(1.5, exponent)))
    state = 0x2F6B1C94A3D07E55
    for _ in range(384):
        state = (state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        overflow(raw(state))

    def debug(fmt, args, level=10000, logging=True):
        add("log", {"op": "log_debug", "format": fmt, "args": args, "log_level": level,
                    "logging": logging})
    rescale = "Overflow in rescale (%lld * %lld + %lld) / %lld"
    limits = [-(1 << 63), -(1 << 63) + 1, -1, 0, 1, (1 << 63) - 1]
    for a, b in itertools.product(limits, repeat=2):
        debug(rescale, [{"lld": a}, {"lld": b}, {"lld": -a // 2}, {"lld": b or 1}])
    for level in [0, 1, 2, 5, 6, 7, 100, 10000]:
        for logging in [True, False]:
            debug(rescale, [{"lld": 1}, {"lld": 2}, {"lld": 3}, {"lld": 4}], level, logging)
            # Below wxLOG_Debug, or disabled, nothing is formatted: missing arguments are fine.
            if level < 6 or not logging:
                debug(rescale, [], level, logging)
                debug("%f %lld", [{"lld": 1}], level, logging)
    for fmt, args in [("", []), ("plain", []), ("%%", []), ("100%% %lld", [{"lld": -7}]),
                      ("line\nbreak", []), ("%f", [{"f": bits(0.0078125)}]),
                      ("%f|%f", [{"f": raw(0x7FF8000000000000)}, {"f": raw(1 << 63)}]),
                      ("%lld%f", [{"lld": 3}, {"f": bits(-2.5)}]),
                      ("excess", [{"lld": 1}, {"f": bits(1.0)}]),
                      ("%lld", [{"lld": 5}, {"lld": 6}, {"lld": 7}, {"lld": 8}]),
                      ("~ !\"#$&'()*+,-./09:;<=>?@AZ[\\]^_`az{|}", [])]:
        debug(fmt, args)
    printf_cases(debug)

    def refuse(inp, message):
        add("refusal", inp, message)
    base = {"op": "log_debug", "format": "", "args": [], "log_level": 10000, "logging": True}
    refuse({**base, "format": 1}, "expected string: format")
    for args, message in [({}, "invalid args"), ([1], "invalid args"), ([{}], "invalid args"),
                          ([{"lld": 1, "f": "0" * 16}], "invalid args"),
                          ([{"lld": 1}] * 5, "invalid args"),
                          ([{"lld": 1 << 63}], "integer out of range: lld"),
                          ([{"lld": 1.0}], "integer out of range: lld"),
                          ([{"f": 1}], "expected string: f"),
                          ([{"f": "0" * 15}], "invalid hex: f"),
                          ([{"f": "F" * 16}], "invalid hex: f")]:
        refuse({**base, "args": args}, message)
    for level in [-1, 10001, 1.0, True, None]:
        refuse({**base, "log_level": level}, "integer out of range: log_level")
    for logging in [1, None, "true"]:
        refuse({**base, "logging": logging}, "expected boolean: logging")
    for fmt, args in [("%lld", []), ("%f", [{"lld": 1}]), ("%lld", [{"f": "0" * 16}]),
                      ("%lld %lld", [{"lld": 1}]), (rescale, [{"lld": 1}] * 3)]:
        for level in [6, 10000]:
            refuse({**base, "format": fmt, "args": args, "log_level": level},
                   "undefined format arguments")
    for fmt, args, message in UNDEFINED_PRINTF:
        refuse({**base, "format": fmt, "args": args}, message)


I, F = (lambda v: {"lld": v}), (lambda v: {"f": bits(v)})
NAN, NEG_NAN, INF = raw(0x7FF8000000000000), raw(0xFFF8000000000000), raw(0x7FF0000000000000)
CONVERSION, ARGUMENTS = "undefined conversion specification", "undefined format arguments"
# Calls C leaves undefined once the message is formatted (ISO C 7.21.6.1, POSIX fprintf, the
# glibc manual for its extensions); every program refuses them. The first group is an invalid
# or incomplete specification, the second a vararg that is missing, of another type than the
# conversion takes, or (unsigned conversions) a negative long long.
UNDEFINED_PRINTF = [(fmt, [], CONVERSION) for fmt in [
    "%", "a%", "%l", "%ll", "%-", "%5", "%.", "%y", "%lq", "%5%", "%-%", "%.0%", "%l%",
    "%#lld", "%#llu", "%'llx", "%'llo", "%'e", "%'a", "%If", "%Illx", "%0m", "%'m", "%lm",
    "%Im", "%hf", "%hhf", "%llf", "%qf", "%jf", "%zf", "%tf", "%w32f", "%w7d", "%wd",
    "%wf12d", "%0$lld", "%-5$lld", "%*5lld", "%1$%", "%$", "%!", "%v", "%k", "%r",
    "%lld %y", "%Q", "%H", "%D"]] + [(fmt, args, ARGUMENTS) for fmt, args in [
    ("%d", [I(1)]), ("%i", [I(1)]), ("%u", [I(1)]), ("%x", [I(1)]), ("%ld", [I(1)]),
    ("%lu", [I(1)]), ("%hd", [I(1)]), ("%hhd", [I(1)]), ("%jd", [I(1)]), ("%zd", [I(1)]),
    ("%Zd", [I(1)]), ("%td", [I(1)]), ("%w64d", [I(1)]), ("%wf64d", [I(1)]), ("%w32d", [I(1)]),
    ("%Lf", [F(1.0)]), ("%Le", [F(1.0)]), ("%La", [F(1.0)]), ("%s", [I(1)]), ("%c", [I(65)]),
    ("%lc", [I(65)]), ("%ls", [I(1)]), ("%S", [I(1)]), ("%C", [I(1)]), ("%p", [I(1)]),
    ("%n", [I(1)]), ("%lln", [I(1)]), ("%*lld", [I(5), I(1)]), ("%.*f", [I(5), F(1.0)]),
    ("%1$*2$lld", [I(1), I(5)]), ("%*m", [I(5)]), ("%lld", [F(1.0)]), ("%f", [I(1)]),
    ("%llu", [I(-1)]), ("%llx", [I(-(1 << 63))]), ("%#llo", [I(-8)]), ("%llb", [I(-2)]),
    ("%qX", [I(-1)]), ("%lld %lld", [I(1)]), ("%f %f", [F(1.0)]), ("%2$lld", [I(1), I(2)]),
    ("%3$lld %1$lld", [I(1), I(2), I(3)]), ("%1$lld %lld", [I(1), I(2)]),
    ("%lld %1$lld", [I(1), I(2)]), ("%1$lld %m", [I(1)]), ("%1$m", [I(1)]),
    ("%5$lld", [I(1)] * 4), ("%1$lld %1$f", [I(1)]), ("%1$f %1$lld", [F(1.0)]),
    ("%1$llu", [I(-1)]), ("%99999999999$lld", [I(1)]), ("%1$lld %2$s", [I(1), I(2)]),
    ("%1$lld %1$qd", [I(1)]), ("%1$Lx|%1$llx|%1$qu", [I(5)]), ("%2$f %1$lli %1$qd", [I(1), F(1.0)]),
    ("%s", []), ("%lld", []), ("%m%lld", [F(1.0)]), ("%%%lld", [])]]


def printf_cases(debug):
    """Defined kimathLogDebug formats reaching glibc's vswprintf: the review's examples, every
    conversion, flag, width, precision and length the long long and double varargs take,
    numbered arguments, %m, wx's buffer growth and its limit, glibc's EOVERFLOW, and a
    fixed-seed sweep. Binary64 values are exact bit patterns or correctly rounded literals."""
    # The independent review's examples: a tab, a precision, a format ending at a NUL, and an
    # undefined format that is never formatted below wxLOG_Debug or with logging disabled.
    debug("\t", [])
    debug("%.3f", [F(1.25)])
    debug("hello\u0000%lld", [])
    for level, logging in [(0, True), (5, True), (6, False), (10000, False)]:
        gated = [(fmt, args) for fmt, args, _ in UNDEFINED_PRINTF[::7]]
        for fmt, args in gated + [("%s", []), ("%", []), ("%*lld", [])]:
            debug(fmt, args, level, logging)
    # Formats the earlier adapters refused as outside their grammar.
    for fmt, args in [("%lf", [F(2.5)]), ("%5f", [F(-0.5)]), ("%-lld|", [I(-3)]),
                      ("é %lld", [I(1)]), ("\u0000", []), ("a\u0000%", []),
                      ("%%%%", []), ("\x01\x1f\x7f\r\x0b\x0c", []), ("%lé", [])]:
        debug(fmt, args)
    int_values = [0, 1, 7, 8, 9, 10, 15, 16, 255, 256, 1000, 1234567, (1 << 31) - 1, 1 << 31,
                  (1 << 32) - 1, 1 << 32, (1 << 53) + 1, (1 << 63) - 1]
    signed_values = int_values + [-v for v in int_values if v] + [-(1 << 63)]
    for conversion in "diuoxXbB":
        values = signed_values if conversion in "di" else int_values
        flag_sets = (["", "-", "+", " ", "0", "'", "I", "-+", "+ ", "0+", "-0", "' I0"]
                     if conversion in "diu" else
                     ["", "-", "+", " ", "0", "#", "#0", "-#", "#-0", "+ #"])
        for n, value in enumerate(values):
            flags = flag_sets[n % len(flag_sets)]
            length = ["ll", "L", "q"][n % 3]
            for field in ["", "1", "8", "25", ".0", ".1", ".5", ".25", "12.4", ".", "3.0", "30.20"]:
                debug(f"[%{flags}{field}{length}{conversion}]", [I(value)])
        for flags in flag_sets:
            debug(f"%{flags}.0ll{conversion}|%{flags}5.0ll{conversion}|%{flags}ll{conversion}",
                  [I(0), I(0), I(0)])
    float_values = [0.0, -0.0, 1.0, -1.0, 0.5, 1.5, 2.5, 0.125, 9.5, 99.5, 999999.5, 0.1, 1e-5,
                    9.9999995e-5, 0.000099999, 1e15, 1e16, 1e21, 1e22, 1e300, 123.456,
                    float.fromhex("0x1.fffffffffffffp1023"), float.fromhex("0x1p-1022"),
                    float.fromhex("0x0.0000000000001p-1022"), float.fromhex("0x0.fffffffffffffp-1022"),
                    float.fromhex("0x1.8p0"), float.fromhex("0x1.08p0"), float.fromhex("0x1.18p0"),
                    float.fromhex("0x1.0000000000008p0"), float.fromhex("0x1.fffffffffffffp0"),
                    float.fromhex("0x1.f8p0"), float.fromhex("0x1.ff8p0"), float.fromhex("0x1.9p0"),
                    float.fromhex("0x1.98p0"), float.fromhex("0x1.a8p3"), float.fromhex("0x0.8p-1022"),
                    float.fromhex("0x0.18p-1022"), float.fromhex("0x0.f8p-1022")]
    float_flags = ["", "-", "+", " ", "0", "#", "#0", "-+", "+0", "' ", "-#", "0 #"]
    for conversion in "fFeEgGaA":
        for n, value in enumerate(float_values):
            flags = float_flags[n % len(float_flags)]
            if "'" in flags and conversion not in "fFgG":
                flags = flags.replace("'", "")
            length = ["", "l"][n % 2]
            for field in ["", "1", "12", "30", ".0", ".1", ".2", ".3", ".6", ".13", ".14", ".17",
                          "20.10", "."]:
                debug(f"[%{flags}{field}{length}{conversion}]", [F(value)])
        for pattern in [NAN, NEG_NAN, INF, raw(0xFFF0000000000000), raw(0x7FF0000000000001),
                        raw(0xFFF4000000000000)]:
            for flags in ["", "+", " ", "-", "0", "#", "-+", "0 "]:
                debug(f"[%{flags}8{conversion}]", [{"f": pattern}])
    # Rounding at every hex digit position, ties to even, carries into the leading digit.
    for mantissa in [0x8000000000000, 0x8000000000001, 0x1800000000000, 0x2800000000000,
                     0xF800000000000, 0xFF80000000000, 0xFFFFFFFFFFFFF, 0x0000000000008,
                     0x0000000000018, 0x7FFFFFFFFFFF8, 0x9800000000000, 0xA800000000000]:
        for exponent_field in [0, 1, 1023, 2046]:
            pattern = raw((exponent_field << 52) | mantissa)
            debug("|".join(f"%1$.{p}a" for p in range(0, 14)) + "|%1$.20A|%1$#.0a", [{"f": pattern}])
    # %g's style choice at the exponents -5, -4, P - 1 and P after rounding, and %e/%f carries.
    for p in [0, 1, 2, 3, 6, 10, 17]:
        scale = 10 ** max(p, 1)
        for value in [9.5e-5, 9.4999e-5, 0.0001, 0.00099995, 1e-4, scale - 0.5, float(scale),
                      float(scale // 10), 9.999999e5, 0.95, 0.995, 99.95]:
            debug(f"%1$.{p}g|%1$#.{p}g|%1$.{p}e|%1$.{p}f|%1$#.{p}G", [F(value)])
    # Every digit of the extremes: precisions beyond the exact expansions are zeros.
    for fmt in ["%.1074f", "%.1100f", "%.1101f", "%.1200e", "%.766e", "%.767e", "%.800e", "%.801e",
                "%.900g", "%#.900g", "%.800g", "%.767g", "%.17g", "%.40a", "%.320f", "%#.1g"]:
        for value in [float.fromhex("0x0.0000000000001p-1022"), float.fromhex("0x1.fffffffffffffp1023"),
                      float.fromhex("0x1.fffffffffffffp-1"), 0.1, -2.5]:
            debug(fmt, [F(value)])
    # glibc's %m: strerror( 0 ) (wx sets errno to 0 first) and, with #, the number 0.
    for fmt in ["%m", "%10m", "%-10m|", "%.3m", "%.0m|", "%+ m", "%#m", "%+#m", "% #5m",
                "%#.0m|", "%-#4m|", "%#.3m", "%12.4m|", "%m%%%m", "%lld %m %f"]:
        debug(fmt, [I(-12), F(0.25)])
    # Numbered arguments: reuse, reordering, %% among them, excess arguments.
    for fmt, args in [("%2$lld %1$f %2$lld %%", [F(0.5), I(7)]), ("%1$lld|%1$llx|%1$#llo", [I(255)]),
                      ("%3$f %2$lld %1$a", [F(1.5), I(-2), F(-0.0)]), ("%1$lld", [I(1), I(2), F(3.0)]),
                      ("%4$lld%3$lld%2$lld%1$lld", [I(1), I(2), I(3), I(4)]),
                      ("%1$-8lld|%1$08.3lld|%1$+lld", [I(42)]), ("%01$lld", [I(9)]),
                      # glibc's positional parser fetches L and q integers as int.
                      ("%1$qd %1$lld", [I(-(1 << 40) - 5)]), ("%1$Ld|%1$qu|%1$Lx", [I((1 << 35) + 7)]),
                      ("%2$qi %1$f %2$qo", [F(0.5), I((1 << 62) + (1 << 31))]),
                      ("%1$qd|%1$lld", [I(-2147483649)])]:
        debug(fmt, args)
    # wx's buffer: 1024 wide characters, doubled until the message and its NUL fit, up to
    # MAX_BUFFER_SIZE (128 Mi); a longer message, glibc's EOVERFLOW (a width or precision above
    # INT_MAX in an unnumbered format) and EINVAL leave it empty. The positional parser keeps
    # an oversized width or precision unset instead.
    for width in [1022, 1023, 1024, 1025, 2046, 2047, 2048, 4095, 4096, 70000]:
        debug(f"%{width}lld|", [I(-1)])
    debug("%.3000f", [F(1e300)])
    debug("%-1500lld%1500f", [I(3), F(0.5)])
    debug("%134217728lld", [I(1)])
    for fmt, args in [("%2147483648lld", [I(1)]), ("%.2147483648f", [F(1.0)]),
                      ("x%lld%99999999999999999999lld", [I(1), I(2)]), ("%2147483647.2147483648f", [F(1.0)]),
                      ("%1$2147483648lld|", [I(5)]), ("%1$.2147483648f|", [F(2.0)]),
                      ("%2$lld %1$99999999999f", [F(1.0), I(4)])]:
        debug(fmt, args)
    # The formats the shim's unit tests assert.
    for fmt, args in [("%#g|%#.2g|%g", [F(999999.5), F(99.5), F(999999.5)]),
                      ("%#g|%#.3g", [F(1e6), F(0.9995)]), ("%.0a|%.1a|%A", [F(1.5), F(1.96875), F(-0.0)]),
                      ("%a|%.0a", [F(5e-324), F(5e-324)]),
                      ("%+05lld|%-#6llx|%#.0llo|%llb", [I(-3), I(255), I(0), I(5)]),
                      ("%'lld|%Illd|%'.1f", [I(1234567), I(-5), F(1234.25)]), ("%m|%#m|%-9m|%.3m", []),
                      ("%1$qd|%1$Lx|%1$lld", [I((1 << 32) + 5)]),
                      ("%F|%-5e|%05f", [F(float("inf")), {"f": NEG_NAN}, {"f": NAN}]),
                      ("%67108864lld%67108864lld", [I(1), I(1)]),
                      ("%1$2147483648lld|%1$.2147483648lld", [I(1)])]:
        debug(fmt, args)
    sweep(debug)


def sweep(debug):
    """Fixed-seed formats over the defined grammar: one to four specifications between random
    ASCII text, random flags (in any order, repeated), widths, precisions, length spellings and
    values, unnumbered or numbered."""
    state = 0x5DEECE66D0B1A3C7
    def word():
        nonlocal state
        state = (state * 6364136223846793005 + 1442695040888963407) % (1 << 64)
        return state >> 11
    def pick(items):
        return items[word() % len(items)]
    edge_ints = [0, 1, -1, 7, -8, 255, 4096, 999999, -1000000, (1 << 63) - 1, -(1 << 63)]
    edge_floats = [0.0, -0.0, 1.0, 0.5, 2.5, -1.5, 0.1, 1e-7, 9.5, 99.995, 123456789.0, 1e100,
                   5e-324, 2.2250738585072014e-308, 1.7976931348623157e308]
    def int_value(unsigned):
        value = pick(edge_ints) if word() % 3 == 0 else (word() << 11 | word() % 2048) - (1 << 63)
        if word() % 2:
            value >>= word() % 63
        # An unsigned conversion takes a nonnegative long long.
        return value & ((1 << 63) - 1) if unsigned else value
    def float_arg():
        choice = word() % 4
        if choice == 0:
            return F(pick(edge_floats))
        if choice == 1:
            return {"f": raw((word() << 11 | word() % 2048) % (1 << 64))}
        if choice == 2:
            # A short decimal-looking binary64: k / 2^n, whose ties sit on printed digits.
            return F(((word() % 200001) - 100000) / (1 << (word() % 24)))
        return F(float.fromhex(f"0x1.{word() % (1 << 52):013x}p{(word() % 80) - 40}"))
    text_chars = [chr(c) for c in range(1, 128) if c != ord("%")]
    for _ in range(6000):
        count = 1 + word() % 4
        numbered = word() % 5 == 0
        pieces, args, kinds = [], [], []
        # Numbered: whether the last L/q (int fetch) or ll specification names each argument.
        last_quad, long_reader = {}, set()
        for _ in range(count):
            conversion = pick("diuoxXbBdlfFeEgGaAfgem%")
            if conversion == "l":
                conversion = "d"
            if conversion in "diuoxXbB":
                allowed = "-+ 0'I" if conversion in "diu" else "-+ 0#"
                length = pick(["ll", "ll", "L", "q"])
                kind = "u" if conversion in "uoxXbB" else "i"
            elif conversion == "m":
                if numbered:
                    conversion, allowed, length, kind = "%", "", "", None
                else:
                    allowed, length, kind = "-+ #", "", None
            elif conversion == "%":
                allowed, length, kind = "", "", None
            else:
                allowed = "-+ 0#'" if conversion in "fFgG" else "-+ 0#"
                length = pick(["", "", "l"])
                kind = "f"
            flags = "".join(pick(allowed) for _ in range(word() % 4)) if allowed else ""
            width = precision = ""
            if conversion != "%":
                if word() % 5 < 2:
                    width = str(1 + word() % (40 if word() % 8 else 1100))
                if word() % 5 < 2:
                    limit = 60 if kind == "f" and word() % 6 == 0 else 20
                    precision = "." + ("" if word() % 10 == 0 else str(word() % limit))
            position = ""
            if kind and numbered:
                if kinds and word() % 4 == 0:
                    index = word() % len(kinds)
                    if kinds[index] != ("f" if kind == "f" else "i"):
                        index = None
                else:
                    index = None
                if index is None:
                    kinds.append("f" if kind == "f" else "i")
                    index = len(kinds) - 1
                    args.append(float_arg() if kind == "f" else I(int_value(False)))
                if kind == "u" and args[index]["lld"] < 0:
                    args[index] = I(int_value(True))
                position = f"{index + 1}$"
                if kind != "f":
                    last_quad[index] = length != "ll"
                    if length == "ll":
                        long_reader.add(index)
            elif kind:
                args.append(float_arg() if kind == "f" else I(int_value(kind == "u")))
            text = "".join(pick(text_chars) for _ in range(word() % 6))
            pieces.append(f"{text}%{position}{flags}{width}{precision}{length}{conversion}")
        # An int-fetched argument read by a long long specification is undefined.
        if numbered and (len(kinds) > 4 or any(last_quad[i] for i in long_reader)):
            continue
        if not numbered and len(args) < 4 and word() % 6 == 0:
            args.append(pick([I(5), F(0.5)]))
        if len(args) > 4:
            continue
        debug("".join(pieces) + "".join(pick(text_chars) for _ in range(word() % 4)), args)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    data, controls, counts = generate()
    controls_path = ROOT / "port/oracle/fixtures/math-util-controls.jsonl"
    if args.check:
        if PATH.read_text() != data or controls_path.read_text() != controls:
            raise SystemExit("corpus differs from deterministic generator")
    else:
        # LF on every host, so a Windows checkout regenerates the same bytes.
        PATH.write_bytes(data.encode())
        controls_path.write_bytes(controls.encode())
    print(json.dumps({"cases": sum(counts.values()), **counts}, sort_keys=True))
