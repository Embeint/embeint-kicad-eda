#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for unit common.application.pure.p001.

Writes port/cases/common.application.pure.p001.jsonl (requests both adapters must answer) and
port/oracle/fixtures/common-p001-controls.jsonl (requests both must refuse, with the refusal).
No result is written anywhere.

A locale_io request is a control exactly when the adapters refuse it: a destruction with no
live LOCALE_IO object (checked before anything runs), a null reply to the constructor's query
setlocale( LC_NUMERIC, nullptr ) (its std::string assignment is undefined), or a reply script
shorter than the calls made. The split replays only the source's unsigned count transitions
(locale_count++ == 0, --locale_count == 0, modulo 2^32) to know which steps call setlocale; it
evaluates nothing else. Every other request is a public case. No floating point value is
evaluated, so the output is identical on every host.

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'common.application.pure.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/common-p001-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
UINT_MAX = 2**32 - 1
SEED = 2026112911
MAX_LAYERS, MAX_STEPS, MAX_REPLIES, MAX_TEXT_BYTES = 4096, 64, 64, 4096
UNDEFINED = 'undefined locale_io operation'
EXHAUSTED = 'setlocale reply script exhausted'
NO_LIVE = 'no live LOCALE_IO object'

# Public locale names (glibc forms) and byte strings, as hex.
NAMES = [b'C', b'POSIX', b'C.UTF-8', b'en_US.UTF-8', b'de_DE.UTF-8', b'fr_FR.ISO-8859-1',
         b'', b'de_DE@euro', b'\xc3\xa9t\xc3\xa9', b'\x80\xff\x01']


def h(data):
    return data.hex()


def replay(inp):
    """The refusal both adapters give, or None for a public case."""
    alive = inp['live']
    for step in inp['steps']:
        if step == 'construct':
            alive += 1
        elif alive == 0:
            return NO_LIVE
        else:
            alive -= 1
    if inp['config'] != 'setlocale':
        return None
    count, replies = inp['state']['count'], list(inp['replies'])
    for step in inp['steps']:
        undefined = exhausted = False
        if step == 'construct':
            previous, count = count, (count + 1) % 2**32
            if previous == 0:
                for call in ('query', 'set C'):
                    if not replies:
                        exhausted = True
                    elif replies.pop(0) is None and call == 'query':
                        undefined = True
        else:
            count = (count - 1) % 2**32
            if count == 0:
                if not replies:
                    exhausted = True
                else:
                    replies.pop(0)
        if undefined:
            return UNDEFINED
        if exhausted:
            return EXHAUSTED
    return None


def needed_calls(config, count, steps):
    """How many setlocale replies the steps consume (setlocale configuration)."""
    if config != 'setlocale':
        return 0
    calls = 0
    for step in steps:
        if step == 'construct':
            previous, count = count, (count + 1) % 2**32
            calls += 2 if previous == 0 else 0
        else:
            count = (count - 1) % 2**32
            calls += 1 if count == 0 else 0
    return calls


def locale_request(config, count, user, live, replies, steps, wx_locale=False):
    state = {'count': count, 'user_locale': h(user)}
    if config == 'wxlocale':
        state['wx_locale'] = wx_locale
    return {'op': 'locale_io', 'config': config, 'state': state, 'live': live,
            'replies': replies, 'steps': steps}


def build():
    rng = random.Random(SEED)
    requests = []

    def add(name, inp):
        requests.append((name, inp))

    for function in ('GetMaxScaleFactor', 'GetMinScaleFactor', 'GetDefaultScaleFactor'):
        add(f'dpi-{function}', {'op': 'dpi_scaling', 'function': function})
    for config in ('other', 'windows'):
        add(f'exe-{config}', {'op': 'executable_names', 'config': config})

    # TestLayers: equal layers (before any search), each side found or absent, first
    # occurrences of duplicates, both signs of every distance, the extremes of int and the
    # longest sequence the bounds allow.
    pool = [INT_MIN, -2, -1, 0, 1, 2, 4, 31, 32, 127, 128, INT_MAX]
    fixed = [[], [0], [0, 2], [2, 0], [0, 2, 4, 2, 0], [-1, -2, INT_MIN, INT_MAX],
             [0, 0, 0], list(range(0, 64, 2)), [128, 127, 126]]
    for i, layers in enumerate(fixed):
        probes = sorted(set(layers) | {3, -1, INT_MAX})
        for rhs in probes:
            for lhs in probes:
                add(f'layers-fixed-{i}-{rhs}-{lhs}',
                    {'op': 'test_layers', 'layers': layers, 'rhs': rhs, 'lhs': lhs})
    long_seq = [(k * 7919) % 100003 for k in range(MAX_LAYERS)]
    for rhs, lhs in ((long_seq[0], long_seq[-1]), (long_seq[-1], long_seq[0]),
                     (long_seq[0], -5), (-5, long_seq[0]), (-5, -6), (long_seq[2048], long_seq[2048]),
                     (long_seq[1], long_seq[4094])):
        add(f'layers-long-{rhs}-{lhs}',
            {'op': 'test_layers', 'layers': long_seq, 'rhs': rhs, 'lhs': lhs})
    for k in range(600):
        n = rng.randrange(0, 21)
        values = pool if k % 3 == 0 else list(range(-3, 9))
        layers = [rng.choice(values) for _ in range(n)]
        rhs, lhs = rng.choice(values + [99]), rng.choice(values + [99])
        add(f'layers-random-{k}', {'op': 'test_layers', 'layers': layers, 'rhs': rhs, 'lhs': lhs})

    # LOCALE_IO: hand-written histories in both configurations.
    C = h(b'C')
    hand = [
        ('single', 0, b'', 0, [h(b'de_DE.UTF-8'), C, C], ['construct', 'destruct']),
        ('nested', 0, b'', 0, [h(b'en_US.UTF-8'), C, h(b'en_US.UTF-8')],
         ['construct', 'construct', 'destruct', 'construct', 'destruct', 'destruct']),
        ('twice', 0, b'', 0, [h(b'fr_FR.ISO-8859-1'), C, C, h(b'POSIX'), None, None],
         ['construct', 'destruct', 'construct', 'destruct']),
        ('null-set-replies', 0, b'', 0, [C, None, None], ['construct', 'destruct']),
        ('empty-name', 0, b'', 0, [h(b''), C, h(b'')], ['construct', 'destruct']),
        ('bytes', 0, b'', 0, [h(b'\x80\xff\x01'), h(b'\xc3\xa9'), None], ['construct', 'destruct']),
        ('long-name', 0, b'', 0, [h(b'x' * MAX_TEXT_BYTES), C, None], ['construct', 'destruct']),
        ('unused-replies', 0, b'', 0, [C, C, C, C, C], ['construct', 'destruct']),
        ('no-steps', 0, b'', 0, [C], []),
        ('construct-only', 0, b'', 0, [h(b'de_DE@euro'), C], ['construct']),
        ('deep', 0, b'', 0, [h(b'C.UTF-8'), C, C], ['construct'] * 32 + ['destruct'] * 32),
        # Destruction at count 0 wraps to UINT_MAX and switches nothing; the next construction
        # wraps back to 0 without switching; the one after switches.
        ('destruct-first', 0, b'', 1, [h(b'POSIX'), C, None],
         ['destruct', 'construct', 'construct', 'destruct']),
        ('wrap-construct', UINT_MAX, b'', 0, [C, C, C], ['construct', 'construct', 'destruct']),
        ('wrap-destruct', 0, b'stale', 2, [], ['destruct', 'destruct']),
        # Injected histories: a user locale stored by an earlier construction is restored.
        ('restore-injected', 1, b'de_DE.UTF-8', 1, [None], ['destruct']),
        ('restore-empty', 1, b'', 1, [C], ['destruct']),
        ('high-count', 5, b'C', 3, [], ['destruct', 'destruct', 'construct']),
        ('max-live', 3, b'en_US.UTF-8', MAX_STEPS, [None, h(b'POSIX'), C],
         ['destruct'] * 3 + ['construct'] * 2),
    ]
    for name, count, user, live, replies, steps in hand:
        add(f'locale-setlocale-{name}',
            locale_request('setlocale', count, user, live, replies, steps))
        for wx_locale in (False, True):
            add(f'locale-wxlocale-{name}-{int(wx_locale)}',
                locale_request('wxlocale', count, user, live, replies, steps, wx_locale))

    for k in range(400):
        config = 'setlocale' if k % 2 == 0 else 'wxlocale'
        count = rng.choice([0, 0, 0, 1, 2, 3, UINT_MAX, UINT_MAX - 1, rng.randrange(0, 2**32)])
        live = rng.randrange(0, 4)
        steps, alive = [], live
        for _ in range(rng.randrange(0, 13)):
            # Mostly destroy only live objects; the rest are the no-live-object controls.
            destruct = rng.random() < 0.45 and (alive > 0 or rng.random() < 0.1)
            steps.append('destruct' if destruct else 'construct')
            alive += -1 if destruct else 1
        user = rng.choice(NAMES)
        need = needed_calls(config, count, steps)
        extra = rng.choice([0, 0, 0, 1, 2, -1])
        replies = []
        for _ in range(max(0, min(MAX_REPLIES, need + extra))):
            r = rng.random()
            replies.append(None if r < 0.08 else h(rng.choice(NAMES)))
        add(f'locale-random-{k}',
            locale_request(config, count, user, live, replies, steps, rng.random() < 0.5))

    cases, controls = [], []
    for name, inp in requests:
        request = {'unit': UNIT, 'case': name, 'input': inp}
        refusal = replay(inp) if inp['op'] == 'locale_io' else None
        if refusal is None:
            cases.append(request)
        else:
            controls.append({'request': request,
                             'error': {'kind': 'invalid_input', 'message': refusal}})

    def malformed(name, inp, message):
        controls.append({'request': {'unit': UNIT, 'case': f'malformed-{name}', 'input': inp},
                         'error': {'kind': 'invalid_input', 'message': message}})

    good = locale_request('setlocale', 0, b'', 0, [C, C, C], ['construct', 'destruct'])

    def bad(**changes):
        inp = json.loads(json.dumps(good))
        for key, value in changes.items():
            if key.startswith('state_'):
                inp['state'][key[6:]] = value
            else:
                inp[key] = value
        return inp

    malformed('op', {'op': 'set_locale'}, 'unknown operation')
    malformed('no-op', {'config': 'other'}, 'expected string: op')
    malformed('op-type', {'op': 3}, 'expected string: op')
    malformed('dpi-function', {'op': 'dpi_scaling', 'function': 'GetScaleFactor'},
              'unknown function')
    malformed('dpi-extra', {'op': 'dpi_scaling', 'function': 'GetMaxScaleFactor', 'x': 1},
              'unexpected or missing field')
    malformed('dpi-type', {'op': 'dpi_scaling', 'function': 1}, 'expected string: function')
    malformed('exe-config', {'op': 'executable_names', 'config': 'msw'}, 'unknown configuration')
    malformed('exe-missing', {'op': 'executable_names'}, 'unexpected or missing field')
    malformed('layers-missing', {'op': 'test_layers', 'layers': [], 'rhs': 0},
              'unexpected or missing field')
    malformed('layers-type', {'op': 'test_layers', 'layers': 0, 'rhs': 0, 'lhs': 0},
              'expected array: layers')
    malformed('layers-long', {'op': 'test_layers', 'layers': [0] * (MAX_LAYERS + 1), 'rhs': 0,
                              'lhs': 0}, 'too many entries: layers')
    malformed('layers-range', {'op': 'test_layers', 'layers': [INT_MAX + 1], 'rhs': 0, 'lhs': 0},
              'integer out of range: layers')
    malformed('layers-low', {'op': 'test_layers', 'layers': [INT_MIN - 1], 'rhs': 0, 'lhs': 0},
              'integer out of range: layers')
    malformed('layers-float', {'op': 'test_layers', 'layers': [0.5], 'rhs': 0, 'lhs': 0},
              'integer out of range: layers')
    malformed('layers-rhs', {'op': 'test_layers', 'layers': [1], 'rhs': 2**40, 'lhs': 0},
              'integer out of range: rhs')
    malformed('layers-lhs', {'op': 'test_layers', 'layers': [1], 'rhs': 0, 'lhs': 'F_Cu'},
              'integer out of range: lhs')
    malformed('layers-big', {'op': 'test_layers', 'layers': [], 'rhs': 2**64, 'lhs': 0},
              'integer out of range: rhs')
    malformed('locale-config', bad(config='msvc'), 'unknown configuration')
    malformed('locale-missing', {k: v for k, v in good.items() if k != 'live'},
              'unexpected or missing field')
    malformed('locale-state-type', bad(state=[0]), 'expected object: state')
    malformed('locale-state-keys', bad(state={'count': 0}), 'unexpected or missing field: state')
    malformed('locale-state-wx', bad(state_wx_locale=False), 'unexpected or missing field: state')
    wx = locale_request('wxlocale', 0, b'', 0, [], ['construct'])
    malformed('locale-wx-missing', {**wx, 'state': {'count': 0, 'user_locale': ''}},
              'unexpected or missing field: state')
    malformed('locale-wx-type', {**wx, 'state': {'count': 0, 'user_locale': '', 'wx_locale': 1}},
              'expected boolean: state.wx_locale')
    malformed('locale-count-range', bad(state_count=UINT_MAX + 1), 'integer out of range: state.count')
    malformed('locale-count-negative', bad(state_count=-1), 'integer out of range: state.count')
    malformed('locale-count-float', bad(state_count=1.5), 'integer out of range: state.count')
    malformed('locale-user-type', bad(state_user_locale=0), 'expected string: state.user_locale')
    malformed('locale-user-odd', bad(state_user_locale='abc'), 'invalid hex: state.user_locale')
    malformed('locale-user-upper', bad(state_user_locale='AB'), 'invalid hex: state.user_locale')
    malformed('locale-user-long', bad(state_user_locale='41' * (MAX_TEXT_BYTES + 1)),
              'invalid hex: state.user_locale')
    malformed('locale-user-nul', bad(state_user_locale='4300'), 'NUL byte: state.user_locale')
    malformed('locale-live-range', bad(live=MAX_STEPS + 1), 'integer out of range: live')
    malformed('locale-live-negative', bad(live=-3), 'integer out of range: live')
    malformed('locale-replies-type', bad(replies={}), 'expected array: replies')
    malformed('locale-replies-long', bad(replies=[C] * (MAX_REPLIES + 1)), 'too many entries: replies')
    malformed('locale-reply-type', bad(replies=[7]), 'expected string: replies')
    malformed('locale-reply-hex', bad(replies=['zz']), 'invalid hex: replies')
    malformed('locale-reply-nul', bad(replies=['00']), 'NUL byte: replies')
    malformed('locale-steps-type', bad(steps='construct'), 'expected array: steps')
    malformed('locale-steps-long', bad(steps=['construct'] * (MAX_STEPS + 1)),
              'too many entries: steps')
    malformed('locale-step-name', bad(steps=['construct', 'copy']), 'unknown step')
    malformed('locale-step-type', bad(steps=[True]), 'unknown step')
    return cases, controls


def render(rows):
    return ''.join(json.dumps(r, separators=(', ', ': ')) + '\n' for r in rows)


# Number tokens json.dumps cannot write: nlohmann's signed integer zero is accepted wherever an
# integer is (a public case), a fractional zero never is (a control).
RAW_CASE = ('{"unit": "%s", "case": "locale-setlocale-signed-zero", "input": {"op": "locale_io", '
            '"config": "setlocale", "state": {"count": -0, "user_locale": ""}, "live": -0, '
            '"replies": ["43", "43", "43"], "steps": ["construct", "destruct"]}}\n'
            '{"unit": "%s", "case": "layers-signed-zero", "input": {"op": "test_layers", '
            '"layers": [-0, 1], "rhs": -0, "lhs": 1}}\n') % (UNIT, UNIT)
RAW_CONTROL = ('{"request": {"unit": "%s", "case": "malformed-locale-count-fraction", "input": '
               '{"op": "locale_io", "config": "setlocale", "state": {"count": 0.0, '
               '"user_locale": ""}, "live": 0, "replies": [], "steps": []}}, "error": '
               '{"kind": "invalid_input", "message": "integer out of range: state.count"}}\n'
               '{"request": {"unit": "%s", "case": "malformed-layers-exponent", "input": '
               '{"op": "test_layers", "layers": [1e0], "rhs": 0, "lhs": 0}}, "error": '
               '{"kind": "invalid_input", "message": "integer out of range: layers"}}\n'
               ) % (UNIT, UNIT)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, controls = build()
    names = ([c['case'] for c in cases] + [c['request']['case'] for c in controls]
             + ['locale-setlocale-signed-zero', 'layers-signed-zero',
                'malformed-locale-count-fraction', 'malformed-layers-exponent'])
    assert len(set(names)) == len(names), 'duplicate case'
    outputs = {CASES: render(cases) + RAW_CASE, CONTROLS: render(controls) + RAW_CONTROL}
    if args.check:
        for path, text in outputs.items():
            assert path.read_bytes() == text.encode(), f'{path} differs from the generator'
        print(f'{len(cases) + 2} cases and {len(controls) + 2} controls match')
        return
    for path, text in outputs.items():
        path.write_bytes(text.encode())
    print(f'wrote {len(cases) + 2} cases and {len(controls) + 2} controls')


if __name__ == '__main__':
    main()
