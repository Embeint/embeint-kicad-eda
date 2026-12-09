# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed token programs for the original fixed-stack Lemon parser.

Inputs are tokens, not a substitute tokenizer. Incomplete and erroneous programs
are public cases too: their actual parser state and diagnostics are observable.
"""
import argparse
import json
from pathlib import Path
import random
import re
import struct
import subprocess

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'build.common.text_eval.generated.pure.p001'
CASE = ROOT / 'port/cases' / f'{UNIT}.jsonl'
LT, GT, LE, GE, EQ, NE, PLUS, MINUS, MUL, DIV, MOD, UMINUS, POWER, COMMA, TEXT, AT, CLOSE, LP, RP, NUMBER, STRING, IDENT, DOLLAR = range(1, 24)


def word(n):
    return struct.pack('>d', n).hex()


def feed(major, text=b'', number=0.0, is_string=True, slot=0, collector=0):
    return {'op': 'feed', 'major': major,
            'token': {'text': text.hex(), 'number': word(number) if isinstance(number, float) else number,
                      'is_string': is_string}, 'slot': slot, 'collector': collector}


def program(tokens, eof=True):
    return {'action': 'parse', 'ops': [{'op': 'alloc', 'success': True},
                                     *tokens, *([feed(0)] if eof else []), {'op': 'free'}]}


def calculation(tokens):
    return [feed(AT), *tokens, feed(CLOSE)]


def expression(rng, depth=0):
    choices = 4 if depth >= 3 else 9
    choice = rng.randrange(choices)
    if choice == 0:
        return [feed(NUMBER, rng.choice([b'0', b'-0', b'1.5', b'0x1.ap-4', b'inf', b'nan(3)', b'invalid']))]
    if choice == 1:
        return [feed(NUMBER, number=f'{rng.getrandbits(64):016x}', is_string=False)]
    if choice == 2:
        return [feed(STRING, rng.choice([b'', b'abc', b'\xff', b'abc\x00tail']))]
    if choice == 3:
        return [feed(DOLLAR), feed(IDENT, rng.choice([b'var', b'', b'\x80name'])), feed(CLOSE)]
    if choice == 4:
        return [feed(LP), *expression(rng, depth + 1), feed(RP)]
    if choice == 5:
        return [feed(rng.choice([PLUS, MINUS])), *expression(rng, depth + 1)]
    if choice == 6:
        return [*expression(rng, depth + 1), feed(rng.choice([LT, GT, LE, GE, EQ, NE, PLUS, MINUS, MUL, DIV, MOD, POWER])), *expression(rng, depth + 1)]
    args = []
    for i in range(rng.randrange(4)):
        if i:
            args.append(feed(COMMA))
        args.extend(expression(rng, depth + 1))
    return [feed(IDENT, rng.choice([b'f', b'', b'long_function'])), feed(LP), *args, feed(RP)]


def table(name):
    # Consume the canonical source directly, independently of the Rust projection.
    source = subprocess.check_output(['git', 'show', 'HEAD:port/extractor/generated/sources/common/text_eval/text_eval.c'], cwd=ROOT).decode()
    match = re.search(r'\b' + name + r'\[\]\s*=\s*\{(.*?)\};', source, re.S)
    if match is None:
        raise ValueError('missing original parser table: ' + name)
    return [int(s) for s in re.findall(r'-?\d+', re.sub(r'/\*.*?\*/', '', match.group(1), flags=re.S))]


def inputs():
    rng = random.Random(0x1EAA0206)
    # Every operator body, pairwise precedence/associativity and unary context.
    yield program([])
    yield program([feed(TEXT, b'plain')])
    yield program([feed(DOLLAR), feed(IDENT, b'x'), feed(CLOSE)])
    ops = [LT, GT, LE, GE, EQ, NE, PLUS, MINUS, MUL, DIV, MOD, POWER]
    for op in ops:
        for second in ops:
            yield program(calculation([feed(NUMBER, b'1'), feed(op), feed(NUMBER, b'2'), feed(second), feed(NUMBER, b'3')]))
        for unary in [PLUS, MINUS]:
            yield program(calculation([feed(unary), feed(NUMBER, b'1'), feed(op), feed(NUMBER, b'2')]))
    # Empty and multiple argument lists, nested calls, grouping, and both factory paths.
    for count in range(7):
        args = []
        for i in range(count):
            if i:
                args.append(feed(COMMA))
            args.extend([feed(NUMBER, str(i).encode())])
        yield program(calculation([feed(IDENT, b'function'), feed(LP), *args, feed(RP)]))
    for n in range(24):
        yield program(calculation([feed(LP)] * n + [feed(NUMBER, b'2')] + [feed(RP)] * n))
    texts = [b'', b'a', b'\xff\x80', b'head\x00tail', 'degree \u00b0 micro \u00b5 cat \u732b'.encode()]
    texts += [b'x' * n for n in [1022, 1023, 1024, 1025, 16384]]
    for text in texts:
        for terminal in [TEXT, NUMBER, STRING, IDENT]:
            seq = [feed(terminal, text)]
            if terminal == IDENT:
                seq += [feed(LP), feed(RP)]
            yield program(seq if terminal == TEXT else calculation(seq))
        yield program([feed(DOLLAR), feed(IDENT, text), feed(CLOSE)])
    # Successful std::stod and its genuine catch branch, prefixes, NaN payload and errno boundaries.
    decimals = [b'', b' ', b'\t\r\n -2.5tail', b'1e', b'1e+', b'1e-3tail', b'.5', b'-.5', b'+', b'0', b'-0', b'-0e-99999', b'-1e-500', b'1e309', b'1e-309', b'5e-324', b'4.9406564584124654e-324', b'2.2250738585072012e-308', b'2.2250738585072014e-308', b'1.7976931348623157e308', b'1.7976931348623159e308', b'0x', b'0x1p', b'0x1p+', b'0x1.8p+2junk', b'0x1p-1074', b'0x1.0000000000001p-1074', b'0x1p-1075', b'0x1.fffffffffffffp-1023', b'0x1.fffffffffffff8p-1023', b'inf', b'-INFINITYsuffix', b'nan', b'-NaN(0x123)', b'nan()', b'nan(077)', b'nan(1_2)', b'nan(18446744073709551616)', b'nan(invalid)', b'\xff', b'1\x002']
    for text in decimals:
        for collector in [-1, 0, 2]:
            value = program(calculation([feed(NUMBER, text)]))
            for op in value['ops']:
                if op['op'] == 'feed':
                    op['collector'] = collector
            yield value
    for exponent in [-1076, -1075, -1074, -1073, -1023, -1022, -1021, -1, 0, 1023, 1024]:
        for mantissa in ['0', '1', '1.00000000000008', '1.fffffffffffff', '1.fffffffffffff8']:
            yield program(calculation([feed(NUMBER, f'-0x{mantissa}p{exponent}'.encode())]))
    # All terminal low bytes, including int representations that are not true EOF.
    for terminal in range(24):
        for wrap in [-256, 0, 256, 2147483392, -2147483648]:
            yield program([feed(terminal + wrap, b'2')])
    # Deliberately incomplete/erroneous streams, with recovery and suppression transitions.
    for terminal in range(24):
        yield program(calculation([feed(NUMBER, b'1'), feed(terminal, b'x'), feed(NUMBER, b'2')]))
        yield program([feed(terminal, b'x')], eof=False)
    for n in range(8):
        yield program([feed(RP)] * n + [feed(TEXT, b'good'), feed(RP), feed(TEXT, b'a'), feed(TEXT, b'b'), feed(TEXT, b'c'), feed(RP)])
    # Lifecycle callback order, null free, failed allocations, repeated finalization and reset.
    yield {'action': 'parse', 'ops': [{'op': 'free'}, {'op': 'alloc', 'success': False}, {'op': 'free'}, {'op': 'alloc', 'success': True}, {'op': 'finalize'}, {'op': 'finalize'}, {'op': 'init'}, {'op': 'free'}]}
    for prefix in [[], [feed(TEXT, b'a')], [feed(AT), feed(NUMBER, b'1')], calculation([feed(IDENT, b'f'), feed(LP), feed(NUMBER, b'1')])]:
        for reset in ['init', 'finalize']:
            yield {'action': 'parse', 'ops': [{'op': 'alloc', 'success': True}, *prefix, {'op': reset}, feed(TEXT, b'after'), feed(0), {'op': 'free'}]}
    for slot in range(3):
        for collector in [-1, 0, 1, 2]:
            tokens = [feed(TEXT, b'first', slot=slot, collector=collector), feed(0, slot=slot, collector=collector), feed(AT, slot=(slot+1)%3, collector=collector), feed(NUMBER, b'invalid', slot=(slot+1)%3, collector=collector), feed(CLOSE, slot=(slot+2)%3, collector=collector), feed(0, slot=(slot+2)%3, collector=collector)]
            yield program(tokens, eof=False)
    # Exact fixed-stack boundary and recovery after an overflow.
    for n in [94, 95, 96, 97, 98, 99, 100, 101, 120]:
        yield program(calculation([feed(LP)] * n + [feed(NUMBER, b'3')] + [feed(RP)] * n) + [feed(0), feed(TEXT, b'recovered')])
    # Direct helper queries cover every valid table entry without inventing results.
    queries = [{'op': 'lookup', 'kind': 'shift', 'state': state, 'token': token} for state in range(39) for token in range(24)]
    queries += [{'op': 'lookup', 'kind': 'shift', 'state': state, 'token': token} for state in range(39, 256) for token in [0, 23, 24, 34, 255]]
    lookahead, actions, offsets = table('yy_lookahead'), table('yy_action'), table('yy_reduce_ofst')
    queries += [{'op': 'lookup', 'kind': 'reduce', 'state': state, 'token': token} for state, offset in enumerate(offsets) for token in range(256) if token != 34 and 0 <= offset+token < len(actions) and lookahead[offset+token] == token]
    queries += [{'op': 'fallback', 'token': token} for token in [-2147483648, -257, -256, -1, *range(256), 256, 257, 2147483647]]
    for i in range(0, len(queries), 64):
        yield {'action': 'parse', 'ops': queries[i:i+64]}
    for _ in range(600):
        seq = []
        for _ in range(rng.randrange(1, 5)):
            if rng.randrange(4) == 0:
                seq += [feed(TEXT, rng.choice([b'', b'hello', b'\xff']))]
            else:
                seq += calculation(expression(rng))
        yield program(seq)
    for _ in range(450):
        seq = [feed(rng.randrange(24), rng.choice([b'1', b'x', b'', b'invalid']), collector=rng.choice([-1, 0, 1, 2]), slot=rng.randrange(3)) for _ in range(rng.randrange(1, 29))]
        yield program(seq, eof=bool(rng.randrange(2)))
    # Appended target-glibc regressions preserve every original case identity.
    payloads = [b'18446744073709551615', b'18446744073709551616', b'18446744073709551616x',
                b'0xffffffffffffffff', b'0x10000000000000000', b'0x10000000000000000_',
                b'01777777777777777777777', b'02000000000000000000000', b'020000000000000000000008',
                b'18446744073709551616-', b'1_2', b'0x', b'9'*100]
    texts = [sign + b'nan(' + payload + b')' for sign in [b'', b'-', b'+'] for payload in payloads]
    for exp in [-1075, -1074, -1073, -1050, -1023, -1022]:
        for mantissa in ['1', '1.00000000000007ff', '1.00000000000008', '1.00000000000008001', '1.0000000000001', '1.8']:
            texts += [(sign+'0x'+mantissa+'p'+str(exp)).encode() for sign in ['', '-']]
    # Exact decimal representations of a tiny value with only the initial
    # normal-precision half bit, plus its immediate decimal neighbors.
    for word in [1, 2, (1<<20)+1, 1<<51, (1<<52)-2]:
        shift = 53 - (word.bit_length()-1)
        scale = 1074 + shift
        coefficient = ((word << shift)+1) * 5**scale
        for delta in [-1, 0, 1]:
            texts += [(sign+str(coefficient+delta)+'e-'+str(scale)).encode() for sign in ['', '-']]
    for text in texts:
        for collector in [-1, 0, 2]:
            yield program([feed(AT, collector=collector), feed(NUMBER, text, collector=collector),
                           feed(CLOSE, collector=collector), feed(0, collector=collector)], eof=False)


def generated():
    return ''.join(json.dumps({'unit': UNIT, 'case': f'parser-{i:05d}', 'input': value}, separators=(',', ':')) + '\n' for i, value in enumerate(inputs())).encode()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    data = generated()
    if args.check:
        if not CASE.exists() or CASE.read_bytes() != data:
            raise SystemExit('text parser corpus drift')
    else:
        CASE.write_bytes(data)
    print(f'{len(data.splitlines())} deterministic text parser requests')


if __name__ == '__main__':
    main()
