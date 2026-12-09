# SPDX-License-Identifier: GPL-3.0-or-later
"""Deterministic public header-foundation cases, byte strings and IEEE input words."""
import argparse
import json
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.text_eval.application.pure.p001'
CASE = ROOT / 'port/cases' / f'{UNIT}.jsonl'

def bits(n):
    return struct.pack('>d', n).hex()

def string(b):
    return {'string': b.hex()}

def number(n):
    return {'number': bits(n)}

def inputs():
    rng = random.Random(0xCA1C205)
    words = [bits(x) for x in [0.0, -0.0, 0.5, -0.5, 1.0, -1.0, 2.5, -2.5, 1e-10, 1e-4, 1e-5, 1e15, 1e16, 1e23, 1e-300, 1e300]]
    words += ['0000000000000001', '8000000000000001', '0010000000000000', '7fefffffffffffff', '7ff0000000000000', 'fff0000000000000', '7ff8000000001234', 'fff8000000004321', '7ff0000000000056', 'fff0000000000078']
    texts = [b'', b'0', b'-0', b'+0', b' 1', b'1 ', b'1\x00', b'.5', b'-.5', b'1.', b'1e+2', b'1e', b'nan', b'-NaN', b'nan(payload)', b'nan()', b'NaN(a-b)', b'inf', b'-INFINITY', b'0x1p2', b'0e999999', b'-1e-500', b'5e-324', b'1e309', b'\xff', '°µ猫😀'.encode()]
    values = [{'number': w} for w in words] + [string(b) for b in texts]
    ops = [ord(x) for x in '+-*/%^<>'] + [0, 1, 2, 3, 4, 127, 128, 255]
    for left in values:
        for op in ops:
            for right in [number(0), number(-2.5), string(b'bad'), {'number': '7ff8000000001234'}]:
                yield {'action': 'values', 'left': left, 'right': right, 'op': op}
    for _ in range(1600):
        a, b = [f'{rng.getrandbits(64):016x}' for _ in range(2)]
        yield {'action': 'values', 'left': {'number': a}, 'right': {'number': b}, 'op': rng.choice(ops)}
    for a in range(-2, 18):
        for b in range(-2, 18):
            for val in [1.0, -0.0, 1234.5]:
                s = rng.choice([b'ps/mm', b'ps/cm', b'mils', b'MM', b'mm', b'\x00', '°'.encode(), b''])
                yield {'action': 'units', 'text': s.hex(), 'from': a, 'to': b, 'eda': rng.choice([-2147483648, -1, *range(15), 2147483647]), 'value': bits(val)}
    for s in [b'ps/mm', b'ps/cm', b'ps/in', b'thou', b'deg', b'mm', b'cm', b'in', b'mil', b'mils', b'um', b'ps', b'fs', b'"', '°'.encode(), b'']:
        for eda in [-2147483648, -1, *range(15), 2147483647]:
            yield {'action': 'units', 'text': s.hex(), 'from': 14, 'to': 5, 'eda': eda, 'value': bits(1.0)}
    for n in [0, 1, 2, 1022, 1023, 1024, 1025, 4096]:
        for fill in [b'x', b'\xff', b'\x00', '😀'.encode()]:
            for nul in [False, True]:
                data = (fill*n)[:n]
                if nul:
                    data = data[:n//2]+b'\x00'+data[n//2:]
                yield {'action': 'token', 'string': data.hex(), 'number': rng.choice(words)}
    for _ in range(128):
        ops = []
        for j in range(rng.randrange(1, 50)):
            k = rng.choice(['error', 'warning', 'syntax', 'parse', 'clear'])
            op = {'op': k}
            if k in ('error', 'warning'):
                op['text'] = rng.choice([b'', b'e\x00w', bytes(range(256)), b'line\nnext']).hex()
            if k == 'syntax':
                op.update(line=rng.choice([-2147483648, -1, 0, 1, 2147483647]), column=rng.choice([-1, 0, 1, 2147483647]))
            ops.append(op)
        yield {'action': 'errors', 'ops': ops}
    for v in values:
        yield {'action': 'result', 'value': v, 'error': bytes(range(256)).hex()}
    def tree(depth):
        k = rng.choice(['text', 'var', 'string', 'number', 'calc', 'binop', 'function', 'null'] if depth else ['text', 'var', 'string', 'number', 'null'])
        if k == 'null':
            return None
        if k in ('text', 'var', 'string'):
            return {'kind': k, 'value': rng.choice(texts).hex()}
        if k == 'number':
            return {'kind': k, 'value': rng.choice(words)}
        if k == 'calc':
            return {'kind': k, 'left': tree(depth-1)}
        if k == 'binop':
            return {'kind': k, 'left': tree(depth-1), 'right': tree(depth-1), 'op': rng.randrange(256)}
        return {'kind': k, 'name': rng.choice(texts).hex(), 'args': [tree(depth-1) for _ in range(rng.randrange(5))]}
    for _ in range(240):
        nodes = [tree(3) for _ in range(rng.randrange(12))]
        for raw in [False, True]:
            yield {'action': 'ast', 'nodes': nodes, 'raw': raw, 'visitor': rng.choice([number(3.5), string(b'visitor\x00value'), {'error': b'visitor error'.hex()}])}
    for _ in range(96):
        ops = [{'op': 'error', 'text': b'no active context'.hex()}]
        live = []
        for j in range(30):
            if not live or rng.randrange(3) == 0:
                ops.append({'op': 'open', 'id': j, 'collector': rng.randrange(3)})
                live.append(j)
            elif rng.randrange(3) == 0:
                id_ = rng.choice(live)
                live.remove(id_)
                ops.append({'op': 'close', 'id': id_})
            else:
                ops.append({'op': 'error', 'text': rng.choice(texts).hex()})
        yield {'action': 'contexts', 'ops': ops}

    # Append payload/sign combinations to qualify the compiled GCC13.3 math profile.
    nan_words=['7ff80000000000aa','fff80000000000bb','7ff00000000000cc','fff00000000000dd']
    for a in nan_words:
        for b in nan_words:
            for op in [43,45,42,47,37,94]:
                yield {'action':'values','left':{'number':a},'right':{'number':b},'op':op}
    for w in words:
        yield {'action':'units','text':b'mils'.hex(),'from':7,'to':9,'eda':5,'value':w}

    # Independent review's decimal shortest-tie regressions, appended after all original IDs.
    for w in ['430c6bf52633fff2', 'c30c6bf52633fff2', '430c6bf52633fffa', 'c30c6bf52633fffa', '430c6bf526340002', 'c30c6bf526340002', '430c6bf52634000a', 'c30c6bf52634000a', '430c6bf526340012', 'c30c6bf526340012', '0b570d141632e422', '42e503c83da9d814', '42d974325fbb4fe8', '4319ddfbf15f5439', '043280d27d012f5d', 'ec16a0d493d4d890', 'c31ea11f01caaf79', '42e0218f74998fc4']:
        yield {'action':'values','left':{'number':w},'right':number(1.0),'op':43}

    # All x87 dual-NaN payload/sign/quietness pairs, including equal-payload sign ties.
    nan_words=[f'{sign|quiet|0x7ff0000000000000|payload:016x}'
               for sign in [0,1<<63] for quiet in [0,1<<51] for payload in [1,2,3,0x1234]]
    for a in nan_words:
        for b in nan_words:
            yield {'action':'values','left':{'number':a},'right':{'number':b},'op':37}

def generated():
    return ''.join(json.dumps({'unit': UNIT, 'case': f'foundation-{i:05d}', 'input': v}, separators=(',', ':'))+'\n' for i, v in enumerate(inputs())).encode()

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    data = generated()
    if args.check:
        if not CASE.exists() or CASE.read_bytes() != data:
            raise SystemExit('text evaluation corpus drift')
    else:
        CASE.write_bytes(data)
    print(f'{len(data.splitlines())} deterministic text evaluation requests')

if __name__ == '__main__':
    main()
