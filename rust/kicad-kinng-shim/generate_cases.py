#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and refusal controls for the libs/kinng units.

Writes port/cases/<unit>.jsonl for each kinng unit (requests whose pinned evaluation is defined)
and port/oracle/fixtures/kinng-controls.jsonl (malformed requests both programs must refuse,
with the refusal). No result is written anywhere. Every value is an integer or a byte string, so
the output is identical on every host. --check verifies the committed files equal the output.
"""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER_UNIT = 'libs.kinng.include.application.pure.p001'
CONTROLS = ROOT / 'port/oracle/fixtures/kinng-controls.jsonl'
SEED = 20261129
MAX_BYTES = 4096
MAX_STEPS = 64
KICAD_URL = b'ipc:///tmp/kicad/api.sock'


class SplitMix64:
    def __init__(self, seed):
        self.state = seed & 0xFFFFFFFFFFFFFFFF

    def next(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
        return z ^ (z >> 31)

    def below(self, n):
        return self.next() % n

    def bytes(self, n):
        return bytes(self.below(256) for _ in range(n))


def line(unit, case, payload):
    return json.dumps({'unit': unit, 'case': case, 'input': payload},
                      separators=(',', ':'), ensure_ascii=False)


def sized(rng, limit):
    """A length biased towards the edges: 0, 1, the 15-byte short-string boundary, the maximum."""
    edges = [0, 1, 14, 15, 16, 31, 32, limit - 1, limit]
    return edges[rng.below(len(edges))] if rng.below(3) == 0 else rng.below(limit + 1)


def header_cases():
    cases = []

    def add(case, payload):
        cases.append(line(HEADER_UNIT, case, payload))

    urls = {
        'empty': b'',
        'kicad-api': KICAD_URL,
        'kicad-api-windows': b'ipc://\\\\.\\pipe\\kicad-api',
        'tcp': b'tcp://127.0.0.1:5555',
        'embedded-nul': b'ipc:///tmp/a\x00b',
        'leading-nul': b'\x00ipc:///tmp/x',
        'only-nul': b'\x00',
        'non-utf8': bytes([0xff, 0xfe, 0x80, 0xc0, 0x00, 0x7f]),
        'all-bytes': bytes(range(256)),
        'short-15': b'ipc:///abcdefgh',
        'short-16': b'ipc:///abcdefghi',
        'max': bytes((i * 7 + 3) & 0xff for i in range(MAX_BYTES)),
    }
    for name, url in urls.items():
        add(f'construct-{name}', {'op': 'construct', 'url': url.hex()})

    fixed = {
        'empty-steps': [],
        'invoke-without-callback': [{'invoke': '6869'}],
        'set-then-invoke': [{'set': 3}, {'invoke': '68656c6c6f'}],
        'replace': [{'set': 0}, {'invoke': '00'}, {'set': 7}, {'invoke': '01'}],
        'clear': [{'set': 1}, {'set': None}, {'invoke': 'ff'}],
        'clear-then-set': [{'set': None}, {'set': 2}, {'invoke': ''}],
        'same-tag-twice': [{'set': 5}, {'set': 5}, {'invoke': '0000'}],
        'invoke-repeated': [{'set': 4}] + [{'invoke': bytes([i]).hex()} for i in range(6)],
        'binary-message': [{'set': 6}, {'invoke': bytes(range(256)).hex()}],
        'max-message': [{'set': 0}, {'invoke': bytes(range(256)).hex() * 16}],
        'socket-path-stable': [{'socket_path': True}, {'set': 1}, {'socket_path': True},
                               {'set': None}, {'socket_path': True}],
        'negative-zero-tag': [{'set': -0}, {'invoke': '2d30'}],
        'max-steps': [{'set': i % 8} if i % 2 == 0 else {'invoke': bytes([i]).hex()}
                      for i in range(MAX_STEPS)],
    }
    for name, steps in fixed.items():
        add(f'callbacks-{name}', {'op': 'callbacks', 'url': KICAD_URL.hex(), 'steps': steps})
    # JSON -0 is an integer zero tag on both sides; Python cannot spell it, so patch the token.
    for index, text in enumerate(cases):
        if '"case":"callbacks-negative-zero-tag"' in text:
            cases[index] = text.replace('{"set":0}', '{"set":-0}')
    add('callbacks-nul-url', {'op': 'callbacks', 'url': b'a\x00b'.hex(),
                              'steps': [{'socket_path': True}]})

    rng = SplitMix64(SEED)
    for index in range(80):
        url = rng.bytes(sized(rng, 64))
        steps = []
        for _ in range(rng.below(MAX_STEPS + 1)):
            kind = rng.below(5)
            if kind < 2:
                steps.append({'set': None if rng.below(4) == 0 else rng.below(8)})
            elif kind < 4:
                steps.append({'invoke': rng.bytes(sized(rng, 48)).hex()})
            else:
                steps.append({'socket_path': True})
        if index % 4 == 0:
            add(f'construct-random-{index}', {'op': 'construct', 'url': url.hex()})
        else:
            add(f'callbacks-random-{index}', {'op': 'callbacks', 'url': url.hex(), 'steps': steps})
    return cases


def controls():
    """Malformed requests with their refusal; every one is a header request."""
    result = []

    def refuse(case, payload, message):
        result.append(json.dumps({
            'request': {'unit': HEADER_UNIT, 'case': f'control-{case}', 'input': payload},
            'error': {'kind': 'invalid_input', 'message': message},
        }, separators=(',', ':'), ensure_ascii=False))

    url = KICAD_URL.hex()
    refuse('no-op', {'url': url}, 'unknown op')
    refuse('op-number', {'op': 1, 'url': url}, 'unknown op')
    refuse('op-unknown', {'op': 'Construct', 'url': url}, 'unknown op')
    refuse('construct-extra', {'op': 'construct', 'url': url, 'steps': []},
           'unexpected or missing field')
    refuse('construct-missing-url', {'op': 'construct'}, 'unexpected or missing field')
    refuse('callbacks-missing-steps', {'op': 'callbacks', 'url': url},
           'unexpected or missing field')
    for name, value in (('odd', 'abc'), ('upper', 'AB'), ('space', 'a b '), ('number', 12),
                        ('null', None), ('prefix', '0x00'), ('too-long', '00' * (MAX_BYTES + 1)),
                        ('unicode', 'éé')):
        refuse(f'url-{name}', {'op': 'construct', 'url': value}, 'invalid bytes: url')
    refuse('callbacks-url-odd', {'op': 'callbacks', 'url': '0', 'steps': []}, 'invalid bytes: url')
    refuse('steps-object', {'op': 'callbacks', 'url': url, 'steps': {}}, 'invalid steps')
    refuse('steps-too-many', {'op': 'callbacks', 'url': url,
                              'steps': [{'socket_path': True}] * (MAX_STEPS + 1)}, 'invalid steps')
    for name, step in (('array', []), ('empty', {}), ('two-keys', {'set': 1, 'invoke': ''}),
                       ('unknown', {'reply': ''}), ('path-false', {'socket_path': False}),
                       ('path-one', {'socket_path': 1}), ('path-null', {'socket_path': None})):
        refuse(f'step-{name}', {'op': 'callbacks', 'url': url, 'steps': [step]}, 'invalid step')
    for name, tag in (('eight', 8), ('negative', -1), ('float', 1.0), ('string', '1'),
                      ('bool', True), ('huge', 18446744073709551615), ('array', [1])):
        refuse(f'tag-{name}', {'op': 'callbacks', 'url': url, 'steps': [{'set': tag}]},
               'invalid tag')
    refuse('invoke-odd', {'op': 'callbacks', 'url': url, 'steps': [{'invoke': '0'}]},
           'invalid bytes: invoke')
    refuse('invoke-null', {'op': 'callbacks', 'url': url, 'steps': [{'invoke': None}]},
           'invalid bytes: invoke')
    # Every step is checked before any runs: a bad last step refuses the whole request.
    refuse('late-bad-step', {'op': 'callbacks', 'url': url,
                             'steps': [{'set': 1}, {'invoke': '00'}, {'set': 9}]}, 'invalid tag')
    return result


def outputs():
    return {
        ROOT / 'port/cases' / f'{HEADER_UNIT}.jsonl': header_cases(),
        CONTROLS: controls(),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='verify the committed files')
    args = parser.parse_args()
    stale = []
    for path, lines in outputs().items():
        data = ('\n'.join(lines) + '\n').encode('utf-8')
        if args.check:
            if not path.exists() or path.read_bytes() != data:
                stale.append(path)
        else:
            path.write_bytes(data)
            print(f'{path.relative_to(ROOT)}: {len(lines)} lines')
    if stale:
        raise SystemExit('stale generated files: ' + ', '.join(str(p.relative_to(ROOT)) for p in stale))


if __name__ == '__main__':
    main()
