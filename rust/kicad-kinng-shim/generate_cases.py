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
SOURCE_UNIT = 'libs.kinng.src.application.ui.p001'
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
    return result + source_controls()


# --- libs.kinng.src.application.ui.p001 --------------------------------------------------------

ETIMEDOUT = 5      # NNG_ETIMEDOUT
ECLOSED = 7        # NNG_ECLOSED
INT32_MIN, INT32_MAX = -2**31, 2**31 - 1
U32_MAX = 2**32 - 1
SIZE_MAX = 2**64 - 1   # size_t on the reference target
MAX_OPS = 8
MAX_CHAIN = 4      # targets in one callback chain
STOP = {'do': 'stop'}
KEEP = object()    # a callback target that makes no SetCallback of its own


def op_reply(data):
    return {'do': 'reply', 'data': data.hex()}


def at(point, *ops):
    """A barrier: hold the listener at point while other threads run ops."""
    return {'at': point, 'ops': list(ops)}


def recv(ret=0, data=b'', size=None):
    """An nng_recv reply; data None is a null buffer."""
    if size is None:
        size = 0 if data is None else len(data)
    return {'ret': ret, 'data': None if data is None else data.hex(), 'size': size}


class Schedule:
    """Builds a valid scenario: tracks where the listener blocks, only to choose admissible steps
    and to script exactly the nng results the listener will ask for. It produces no result."""

    def __init__(self):
        self.state = 'none'       # none | recv | wait | exited
        self.callback = None      # None | (tag, reply bytes or None, then: KEEP, None or a target)
        self.has_reply = False
        self.host = {'open': [], 'listener_create': [], 'socket_set_ms': [], 'listener_start': [],
                     'send': [], 'close': []}
        self.steps = []
        self.socket = 0

    def _close(self, ret=0):
        self.host['close'].append(ret)
        self.state = 'exited'

    def _step(self, step, during):
        if during is not None:
            step['during'] = during
        self.steps.append(step)
        return {b['at']: b['ops'] for b in during or []}

    def _ops(self, ops):
        """Runs a barrier's operations; returns whether one was Stop."""
        stopped = False
        for op in ops or []:
            if op['do'] == 'stop':
                stopped = True
            else:
                self.has_reply = True
        return stopped

    def _stopped(self):
        """A barrier's Stop: the listener runs to its exit and the join completes."""
        self._close()
        self.state = 'none'
        return self

    def start(self, open_ret=0, create_ret=0, set_ms_ret=0, start_ret=0, socket=None, listener=None,
              during=None):
        held = self._step({'do': 'start'}, during)
        if self.state != 'none':
            return self
        self.has_reply = False
        self.socket = socket if socket is not None else len(self.host['open']) + 1
        self.host['open'].append([open_ret, self.socket])
        if open_ret != 0:
            self.state = 'exited'
            return self
        self.host['listener_create'].append([create_ret, listener if listener is not None else 100 + self.socket])
        if create_ret != 0:
            self._close()
            return self
        self.host['socket_set_ms'].append(set_ms_ret)
        self.host['listener_start'].append(start_ret)
        if start_ret != 0:
            self._close()
            return self
        if self._ops(held.get('started')):
            return self._stopped()
        self.state = 'recv'
        return self

    def _message(self):
        if self.callback and self.callback[1] is not None:
            self.has_reply = True
        if self.has_reply:
            self._send()
        else:
            self.state = 'wait'

    def _send(self, ret=0):
        self.host['send'].append(ret)
        self.has_reply = False
        self.state = 'recv'

    def deliver(self, reply, send_ret=0, during=None):
        assert self.state == 'recv'
        held = self._step({'do': 'deliver', 'recv': reply}, during)
        stopped = self._ops(held.get('recv'))
        if reply['ret'] == ETIMEDOUT:
            return self._stopped() if stopped else self
        if reply['ret'] != 0:
            self._close()
            if stopped:
                self.state = 'none'
            return self
        if self.callback:
            stopped |= self._ops(held.get('callback'))
            if self.callback[1] is not None:
                self.has_reply = True
            stopped |= self._ops(held.get('callback_end'))
            self._called()
        if stopped:
            # The wait sees m_shutdown: `break` unlocks, then the loop is left.
            self._ops(held.get('unlocked'))
            return self._stopped()
        if self.has_reply:
            return self._sent(send_ret, held)
        self.state = 'wait'
        return self

    def _sent(self, send_ret, held):
        """nng_send with m_mutex held, the clear, the unlock and the next m_shutdown test."""
        self._send(send_ret)
        self._ops(held.get('send'))
        if self._ops(held.get('unlocked')):
            return self._stopped()
        return self

    def reply(self, data, send_ret=0, during=None):
        held = self._step({'do': 'reply', 'data': data.hex()}, during)
        if self.state == 'wait':
            return self._sent(send_ret, held)
        self.has_reply = True
        return self

    def _called(self):
        """The callback has run: its own SetCallback, if any, is what the next request calls."""
        then = self.callback[2]
        if then is not KEEP:
            self.callback = None if then is None else _target(*then)

    def set_callback(self, tag=None, reply=None, then=KEEP):
        """SetCallback from the driver: empty (tag None) or a target that replies if reply is
        set and, with then, calls SetCallback on its own server with None (clear) or another
        target (tag, reply[, then])."""
        if tag is None:
            self.callback = None
            self.steps.append({'do': 'set_callback', 'callback': None})
        else:
            self.callback = _target(tag, reply, then)
            self.steps.append({'do': 'set_callback', 'callback': _target_json(self.callback)})
        return self

    def query(self, kind):
        self.steps.append({'do': kind})
        return self

    def _stop(self, kind, replies):
        self.steps.append({'do': kind, 'recv': replies})
        if self.state == 'recv':
            first = replies[0] if replies else None
            # With no answer the scenario exhausts nng_recv: a control, never a public case.
            assert first is not None
            if first['ret'] == 0 and self.callback:
                if self.callback[1] is not None:
                    self.has_reply = True
                self._called()
            self._close()
        elif self.state == 'wait':
            self._close()
        self.state = 'none'
        return self

    def stop(self, replies=()):
        return self._stop('stop', list(replies))

    def destroy(self, replies=()):
        return self._stop('destroy', list(replies))

    def request(self, url=KICAD_URL, extra=None):
        host = {k: list(v) for k, v in self.host.items()}
        for k, v in (extra or {}).items():
            host[k] += v
        return {'op': 'scenario', 'url': url.hex(), 'host': host, 'steps': self.steps}


def _target(tag, reply=None, then=KEEP):
    return (tag, reply, then)


def _target_json(target):
    tag, reply, then = target
    value = {'tag': tag}
    if reply is not None:
        value['reply'] = reply.hex()
    if then is not KEEP:
        value['set_callback'] = None if then is None else _target_json(_target(*then))
    return value


def source_cases():
    cases = []

    def add(case, schedule, **kwargs):
        cases.append(line(SOURCE_UNIT, case, schedule.request(**kwargs)))

    S = Schedule
    msg = recv(0, b'{"cmd":"ping"}')
    timeout = recv(ETIMEDOUT, None)

    add('never-started', S().destroy())
    add('queries-before-start', S().query('running').query('socket_path').destroy())
    add('stop-before-start', S().stop().query('running').destroy())
    add('reply-before-start-is-cleared',
        S().reply(b'stale').start().set_callback(1).deliver(msg).reply(b'ok').destroy([timeout]))
    for code in (1, 2, 3, ECLOSED, 10, 1000, 0x10000000, -1, INT32_MIN, INT32_MAX):
        add(f'open-fails-{code}', S().start(open_ret=code).query('running').start().query('running')
            .stop().query('running').destroy())
    for code in (3, 10, 12, -7, INT32_MAX):
        add(f'listener-create-fails-{code}', S().start(create_ret=code).query('running').destroy())
    for code in (3, 10, 15, INT32_MIN):
        add(f'listener-start-fails-{code}', S().start(start_ret=code).stop().destroy())
    add('set-ms-result-ignored', S().start(set_ms_ret=3).destroy([timeout]))
    add('close-result-ignored', S().start(create_ret=10).destroy(), extra=None)
    s = S().start()
    s.host['close'] = [ECLOSED]
    add('close-error-ignored', s.destroy([timeout]))
    add('socket-and-listener-ids', S().start(socket=0, listener=0).destroy([timeout]))
    add('max-ids', S().start(socket=2**32 - 1, listener=2**32 - 1).destroy([timeout]))
    add('timeouts-loop', S().start().deliver(timeout).deliver(timeout).deliver(recv(ETIMEDOUT, b''))
        .destroy([timeout]))
    add('timeout-buffer-not-freed', S().start().deliver(recv(ETIMEDOUT, b'leak', 4)).destroy([timeout]))
    add('request-reply', S().set_callback(0).start().deliver(msg).reply(b'{"status":"ok"}')
        .destroy([timeout]))
    add('reply-in-callback', S().set_callback(2, b'pong').start().deliver(msg).deliver(msg)
        .destroy([timeout]))
    add('no-callback-then-reply', S().start().deliver(msg).query('running').reply(b'r')
        .destroy([timeout]))
    add('set-callback-while-waiting', S().start().deliver(recv(0, b'a')).set_callback(3)
        .reply(b'b').deliver(recv(0, b'c')).reply(b'd').destroy([timeout]))
    add('clear-callback-at-recv', S().set_callback(4).start().set_callback(None).deliver(msg)
        .reply(b'x').destroy([timeout]))
    add('stale-reply-at-recv', S().set_callback(5).start().reply(b'early').deliver(msg)
        .destroy([timeout]))
    add('second-reply-overwrites', S().start().reply(b'first').reply(b'second').deliver(msg)
        .destroy([timeout]))
    add('reply-twice-while-waiting', S().start().deliver(msg).reply(b'one').reply(b'two')
        .deliver(msg).destroy([timeout]))
    add('empty-reply', S().set_callback(6).start().deliver(msg).reply(b'').destroy([timeout]))
    add('binary-reply', S().start().deliver(msg).reply(bytes(range(256))).destroy([timeout]))
    add('max-reply', S().start().deliver(msg).reply(bytes((i * 31) & 0xff for i in range(MAX_BYTES)))
        .destroy([timeout]))
    for code in (1, ECLOSED, -2, INT32_MAX):
        add(f'send-fails-{code}', S().start().deliver(msg).reply(b'r', send_ret=code)
            .deliver(msg).reply(b's').destroy([timeout]))
    add('empty-message', S().set_callback(7).start().deliver(recv(0, b'')).reply(b'').destroy([timeout]))
    add('null-buffer-message', S().set_callback(7).start().deliver(recv(0, None, 0)).reply(b'z')
        .destroy([timeout]))
    add('size-below-data', S().set_callback(1).start().deliver(recv(0, b'abcdef', 3)).reply(b'k')
        .destroy([timeout]))
    add('size-zero-with-data', S().set_callback(1).start().deliver(recv(0, b'abc', 0)).reply(b'k')
        .destroy([timeout]))
    add('nul-message', S().set_callback(0).start().deliver(recv(0, b'\x00a\x00')).reply(b'\x00')
        .destroy([timeout]))
    add('all-bytes-message', S().set_callback(0).start().deliver(recv(0, bytes(range(256))))
        .reply(b'.').destroy([timeout]))
    add('max-message', S().set_callback(0).start().deliver(recv(0, bytes(range(256)) * 16))
        .reply(b'.').destroy([timeout]))
    for code in (1, 2, ECLOSED, 1000, -1, INT32_MIN):
        add(f'recv-fails-{code}', S().start().deliver(recv(code, None, 0)).query('running')
            .stop().query('running').destroy())
    add('recv-fails-with-buffer', S().start().deliver(recv(ECLOSED, b'xyz')).destroy())
    add('recv-fails-buffer-size', S().start().deliver(recv(2, b'xy', 4096)).destroy())
    add('recv-fails-null-size', S().start().deliver(recv(2, None, U32_MAX)).destroy())
    add('recv-fails-max-size', S().start().deliver(recv(2, b'', U32_MAX)).destroy())
    add('stop-while-waiting', S().start().deliver(msg).stop([timeout]).query('running').destroy())
    add('stop-at-recv-timeout', S().start().stop([timeout]).destroy())
    add('stop-at-recv-message', S().set_callback(3).start().stop([msg]).destroy())
    add('stop-at-recv-message-reply-callback', S().set_callback(3, b'late').start().stop([msg])
        .destroy())
    add('stop-at-recv-message-stale-reply', S().set_callback(3).start().reply(b'stale')
        .stop([msg]).destroy())
    add('stop-at-recv-error', S().start().stop([recv(ECLOSED, None)]).destroy())
    add('stop-at-recv-error-buffer', S().start().stop([recv(1, b'q')]).destroy())
    add('stop-unused-replies', S().start().stop([timeout, msg, timeout]).destroy([timeout]))
    add('stop-when-exited', S().start(open_ret=2).stop([timeout]).destroy())
    add('stop-twice', S().start().stop([timeout]).stop([timeout]).destroy())
    add('restart', S().set_callback(1).start().deliver(msg).reply(b'a').stop([timeout]).start()
        .deliver(msg).reply(b'b').destroy([timeout]))
    add('restart-after-failure', S().start(open_ret=2).stop().start().deliver(msg).reply(b'c')
        .destroy([timeout]))
    add('restart-clears-reply', S().start().reply(b'old').stop([timeout]).start().deliver(msg)
        .reply(b'new').destroy([timeout]))
    add('start-while-running', S().start().start().query('running').destroy([timeout]))
    add('start-while-waiting', S().start().deliver(msg).start().reply(b'r').destroy([timeout]))
    add('destroy-while-waiting', S().set_callback(2).start().deliver(msg).destroy([timeout]))
    add('destroy-at-recv-message', S().set_callback(2).start().destroy([msg]))
    add('destroy-when-exited', S().start(create_ret=3).destroy([timeout]))
    for name, url in (('nul', b'ipc:///tmp/a\x00b'), ('leading-nul', b'\x00ipc:///x'),
                      ('empty', b''), ('windows', b'ipc://\\\\.\\pipe\\kicad-api'),
                      ('tcp', b'tcp://127.0.0.1:5555'), ('long', b'ipc:///' + b'a' * 4000)):
        add(f'url-{name}', S().start().query('socket_path').destroy([timeout]), url=url)
    add('unused-host-entries', S().start().destroy([timeout]),
        extra={'open': [[0, 9]], 'send': [0, 1], 'close': [3]})
    add('many-requests', _cycle(S().set_callback(0).start(), 20).destroy([timeout]))

    rng = SplitMix64(SEED ^ 0x5EED)
    for index in range(120):
        cases.append(line(SOURCE_UNIT, f'random-{index}', _random_scenario(rng)))
    return cases + size_cases() + barrier_cases() + self_set_cases()


def size_cases():
    """nng_recv sizes in the whole 64-bit size_t range: only a successful receive reads them."""
    cases = []
    timeout = recv(ETIMEDOUT, None)
    for name, item in (('null-2pow32', recv(2, None, 2**32)), ('buffer-2pow32', recv(2, b'xy', 2**32)),
                       ('null-size-max', recv(2, None, SIZE_MAX)),
                       ('empty-size-max', recv(ECLOSED, b'', SIZE_MAX)),
                       ('negative-2pow63', recv(-1, b'z', 2**63)),
                       ('int32-min-2pow53', recv(INT32_MIN, None, 2**53 + 1))):
        cases.append(line(SOURCE_UNIT, f'recv-fails-size-{name}',
                          Schedule().start().deliver(item).query('running').destroy().request()))
    s = Schedule().set_callback(1).start()
    s.deliver(recv(ETIMEDOUT, None, 2**32)).deliver(recv(ETIMEDOUT, b'abc', SIZE_MAX))
    s.deliver(recv(0, b'ok')).reply(b'r')
    cases.append(line(SOURCE_UNIT, 'timeout-size-beyond-32-bits', s.destroy([timeout]).request()))
    cases.append(line(SOURCE_UNIT, 'stop-at-recv-error-size-2pow40',
                      Schedule().start().stop([recv(2, b'q', 2**40)]).destroy().request()))
    cases.append(line(SOURCE_UNIT, 'destroy-at-recv-error-size-max',
                      Schedule().start().destroy([recv(1, None, SIZE_MAX)]).request()))
    return cases


def barrier_cases():
    """Defined interleavings of other threads' Reply/Stop with the listener, made deterministic
    by holding the listener at a point (a barrier) while they run."""
    cases = []

    def add(case, schedule):
        cases.append(line(SOURCE_UNIT, f'barrier-{case}', schedule.request()))

    S = Schedule
    msg = recv(0, b'{"cmd":"ping"}')
    timeout = recv(ETIMEDOUT, None)
    r = op_reply

    # Reply while the callback runs or before the listener locks m_mutex: the last write wins.
    add('callback-reply-then-external-reply',
        S().set_callback(1, b'A').start().deliver(msg, during=[at('callback_end', r(b'B'))])
        .destroy([timeout]))
    add('external-reply-then-callback-reply',
        S().set_callback(1, b'A').start().deliver(msg, during=[at('callback', r(b'B'))])
        .destroy([timeout]))
    add('callback-waits-for-external-reply',
        S().set_callback(2).start().deliver(msg, during=[at('callback', r(b'from main'))])
        .destroy([timeout]))
    add('external-reply-at-callback-end',
        S().set_callback(2).start().deliver(msg, during=[at('callback_end', r(b'B'))])
        .destroy([timeout]))
    add('external-reply-after-receive',
        S().start().deliver(msg, during=[at('recv', r(b'B'))]).destroy([timeout]))
    add('external-reply-after-receive-callback',
        S().set_callback(3).start().deliver(msg, during=[at('recv', r(b'B'))]).destroy([timeout]))
    add('external-reply-after-receive-callback-reply',
        S().set_callback(3, b'A').start().deliver(msg, during=[at('recv', r(b'B'))])
        .destroy([timeout]))
    add('external-reply-at-timeout',
        S().set_callback(4).start().deliver(timeout, during=[at('recv', r(b'early'))])
        .deliver(msg).destroy([timeout]))
    add('external-reply-at-receive-error',
        S().start().deliver(recv(ECLOSED, None), during=[at('recv', r(b'lost'))]).query('running')
        .destroy())
    add('replies-overwrite-at-callback',
        S().set_callback(5, b'A').start().deliver(msg, during=[at('callback', r(b'B'), r(b'C'))])
        .destroy([timeout]))
    add('replies-overwrite-at-callback-end',
        S().set_callback(5, b'A').start()
        .deliver(msg, during=[at('callback_end', r(b'B'), r(b'C'))]).destroy([timeout]))
    add('reply-at-every-point',
        S().set_callback(6, b'A').start()
        .deliver(msg, during=[at('recv', r(b'R1')), at('callback', r(b'R2')),
                              at('callback_end', r(b'R3')), at('send', r(b'R4'))])
        .deliver(msg).destroy([timeout]))
    add('eight-replies-at-callback',
        S().set_callback(7).start()
        .deliver(msg, during=[at('callback', *[r(bytes([i])) for i in range(MAX_OPS)])])
        .destroy([timeout]))
    add('binary-replies-at-barriers',
        S().set_callback(0).start()
        .deliver(recv(0, bytes(range(256))),
                 during=[at('callback', r(bytes(range(256)))), at('callback_end', r(b''))])
        .destroy([timeout]))
    add('max-reply-at-barrier',
        S().start().deliver(msg, during=[at('recv', r(bytes((i * 13) & 0xff for i in range(MAX_BYTES))))])
        .destroy([timeout]))
    add('empty-during-lists',
        S().start(during=[]).deliver(msg, during=[]).reply(b'r', during=[]).destroy([timeout]))

    # Reply while the listener holds m_mutex in nng_send: it blocks until the listener has
    # cleared the sent reply and unlocked, so it is the next request's (stale) reply.
    add('reply-during-send-is-next',
        S().set_callback(1, b'A').start().deliver(msg, during=[at('send', r(b'B'))])
        .set_callback(2).deliver(msg).destroy([timeout]))
    add('reply-during-send-from-reply-step',
        S().start().deliver(msg).reply(b'r1', during=[at('send', r(b'r2'))]).deliver(msg)
        .destroy([timeout]))
    add('reply-during-failed-send',
        S().start().deliver(msg).reply(b'r1', send_ret=ECLOSED, during=[at('send', r(b'r2'))])
        .deliver(msg).destroy([timeout]))
    add('reply-during-send-then-stop',
        S().start().deliver(msg).reply(b'r1', during=[at('send', r(b'r2'))]).stop([msg]).destroy())

    # Stop at each point: m_shutdown is seen by the next test (the loop head, or the wait's
    # predicate, which wins over a pending reply).
    add('stop-at-started', S().start(during=[at('started', STOP)]).query('running').destroy())
    add('stop-at-started-then-restart',
        S().set_callback(1).start(during=[at('started', STOP)]).start().deliver(msg).reply(b'ok')
        .destroy([timeout]))
    add('reply-at-started-is-stale',
        S().start(during=[at('started', r(b'early'))]).deliver(msg).destroy([timeout]))
    add('reply-and-stop-at-started', S().start(during=[at('started', r(b'x'), STOP)]).destroy())
    add('stop-after-receive-message',
        S().set_callback(2).start().deliver(msg, during=[at('recv', STOP)]).query('running')
        .destroy())
    add('stop-after-receive-message-callback-reply',
        S().set_callback(2, b'A').start().deliver(msg, during=[at('recv', STOP)]).destroy())
    add('stop-after-receive-timeout', S().start().deliver(timeout, during=[at('recv', STOP)]).destroy())
    add('stop-after-receive-error',
        S().start().deliver(recv(1, b'q'), during=[at('recv', STOP)]).destroy())
    add('stop-in-callback-before-its-reply',
        S().set_callback(3, b'A').start().deliver(msg, during=[at('callback', STOP)]).destroy())
    add('stop-at-callback-end',
        S().set_callback(3, b'A').start().deliver(msg, during=[at('callback_end', STOP)]).destroy())
    add('stop-in-callback-without-reply',
        S().set_callback(3).start().deliver(msg, during=[at('callback', STOP)]).destroy())
    add('stop-then-reply-in-callback',
        S().set_callback(3).start().deliver(msg, during=[at('callback', STOP, r(b'late'))]).destroy())
    add('reply-then-stop-after-receive',
        S().start().deliver(msg, during=[at('recv', r(b'B'), STOP)]).destroy())
    add('stop-after-receive-reply-in-callback',
        S().set_callback(4).start()
        .deliver(msg, during=[at('recv', STOP), at('callback', r(b'B'))]).destroy())
    add('stop-at-barrier-then-restart',
        S().set_callback(1, b'A').start().deliver(msg, during=[at('callback_end', STOP)]).start()
        .deliver(msg).destroy([timeout]))
    add('stop-at-barrier-then-stop',
        S().set_callback(1).start().deliver(msg, during=[at('callback', STOP)]).stop()
        .query('running').destroy())
    add('stop-at-barrier-after-requests',
        _cycle(S().set_callback(0).start(), 3).deliver(msg, during=[at('callback', STOP)]).destroy())

    # After the listener unlocks m_mutex and before its next m_shutdown test: a Stop there is
    # seen at the loop head (no further nng_recv); a Reply is the next request's.
    add('stop-after-send-unlock',
        S().set_callback(1, b'A').start().deliver(msg, during=[at('unlocked', STOP)]).query('running')
        .destroy())
    add('stop-after-reply-step-unlock',
        S().start().deliver(msg).reply(b'r', during=[at('unlocked', STOP)]).destroy())
    add('stop-after-failed-send-unlock',
        S().start().deliver(msg).reply(b'r', send_ret=ECLOSED, during=[at('unlocked', STOP)]).destroy())
    add('reply-after-send-unlock-is-next',
        S().set_callback(1, b'A').start().deliver(msg, during=[at('unlocked', r(b'B'))])
        .set_callback(2).deliver(msg).destroy([timeout]))
    add('blocked-reply-then-unlocked-reply',
        S().start().deliver(msg).reply(b'r1', during=[at('send', r(b'B')), at('unlocked', r(b'C'))])
        .deliver(msg).destroy([timeout]))
    add('blocked-reply-then-unlocked-stop',
        S().start().deliver(msg).reply(b'r1', during=[at('send', r(b'B')), at('unlocked', STOP)])
        .destroy())
    add('replies-in-order-after-unlock',
        S().set_callback(3, b'A').start()
        .deliver(msg, during=[at('unlocked', r(b'B'), r(b'C'), r(b'D'))]).set_callback(4)
        .deliver(msg).destroy([timeout]))
    add('reply-after-shutdown-unlock',
        S().set_callback(5, b'A').start()
        .deliver(msg, during=[at('callback', STOP), at('unlocked', r(b'late'))]).destroy())
    add('stop-after-unlock-then-restart',
        S().set_callback(6, b'A').start().deliver(msg, during=[at('unlocked', STOP)]).start()
        .deliver(msg).destroy([timeout]))

    rng = SplitMix64(SEED ^ 0xBA221E2)
    for index in range(60):
        cases.append(line(SOURCE_UNIT, f'barrier-random-{index}', _random_barrier_scenario(rng)))
    return cases


def self_set_cases():
    """The running callback calls SetCallback on its own server from the listener thread: the
    replacement (or an empty function) is what the listener calls for the next request, and the
    running call completes. Defined for the C++ adapter's plain function-pointer targets."""
    cases = []

    def add(case, schedule):
        cases.append(line(SOURCE_UNIT, f'self-set-{case}', schedule.request()))

    S = Schedule
    timeout = recv(ETIMEDOUT, None)
    r = op_reply
    m1, m2, m3, m4 = (recv(0, f'request {i}'.encode()) for i in range(1, 5))

    # The reviewer's schedule: clear, reply; the next request has no callback and waits.
    add('clear-then-reply',
        S().set_callback(1, b'ok', then=None).start().deliver(m1).deliver(m2).query('running')
        .reply(b'second').destroy([timeout]))
    add('replace-then-reply',
        S().set_callback(1, b'one', then=(2, b'two')).start().deliver(m1).deliver(m2).deliver(m3)
        .destroy([timeout]))
    add('replace-without-reply',
        S().set_callback(1, None, then=(2,)).start().deliver(m1).reply(b'external').deliver(m2)
        .reply(b'external 2').destroy([timeout]))
    add('clear-without-reply',
        S().set_callback(6, None, then=None).start().deliver(m1).reply(b'r1').deliver(m2)
        .reply(b'r2').destroy([timeout]))
    add('replace-with-itself',
        S().set_callback(5, b'same', then=(5, b'same')).start().deliver(m1).deliver(m2)
        .destroy([timeout]))
    add('replace-with-replacing-target',
        S().set_callback(1, b'a', then=(2, b'b', (3, b'c'))).start().deliver(m1).deliver(m2)
        .deliver(m3).deliver(m4).destroy([timeout]))
    add('chain-of-four-then-clear',
        S().set_callback(1, b'a', then=(2, b'b', (3, None, (4, b'd', None)))).start()
        .deliver(m1).deliver(m2).deliver(m3).reply(b'for 3').deliver(m4).deliver(m1)
        .reply(b'after clear').destroy([timeout]))
    # No further request: Stop finds the listener in nng_recv (or waiting) with the callback
    # already cleared or replaced.
    add('clear-then-stop',
        S().set_callback(3, b'a', then=None).start().deliver(m1).stop([timeout]).query('running')
        .destroy())
    add('clear-then-stop-while-waiting',
        S().set_callback(3, None, then=None).start().deliver(m1).stop().destroy())
    add('replace-persists-across-restart',
        S().set_callback(1, b'a', then=(2, b'b')).start().deliver(m1).stop([timeout]).start()
        .deliver(m2).destroy([timeout]))
    add('clear-persists-across-restart',
        S().set_callback(1, b'a', then=None).start().deliver(m1).stop([timeout]).start()
        .deliver(m2).reply(b'external').destroy([timeout]))
    add('driver-sets-after-self-clear',
        S().set_callback(1, b'a', then=None).start().deliver(m1).set_callback(4, b'four')
        .deliver(m2).destroy([timeout]))
    add('driver-sets-while-waiting-after-self-replace',
        S().set_callback(1, None, then=(2, b'b')).start().deliver(m1).set_callback(3)
        .reply(b'external').deliver(m2).reply(b'for 3').destroy([timeout]))
    # The callback runs for the request nng_recv returns after m_shutdown is set (Stop's join,
    # or ~KINNG_REQUEST_SERVER's): its own SetCallback still applies.
    add('replace-during-stop',
        S().set_callback(2, b'z', then=(4, b'four')).start().stop([m1]).start().deliver(m2)
        .destroy([timeout]))
    add('clear-during-stop',
        S().set_callback(2, None, then=None).start().stop([m1]).start().deliver(m2)
        .reply(b'external').destroy([timeout]))
    add('clear-during-destroy', S().set_callback(2, b'z', then=None).start().destroy([m1]))
    add('replace-during-destroy', S().set_callback(2, None, then=(3,)).start().destroy([m1]))
    add('timeout-does-not-run-it',
        S().set_callback(1, b'a', then=None).start().deliver(timeout).deliver(m1).deliver(m2)
        .reply(b'r').destroy([timeout]))
    add('receive-error-does-not-run-it',
        S().set_callback(1, b'a', then=(2, b'b')).start().deliver(recv(2, None)).stop().start()
        .deliver(m1).deliver(m2).destroy([timeout]))
    add('send-error-after-self-clear',
        S().set_callback(1, b'a', then=None).start().deliver(m1, send_ret=3).deliver(m2)
        .reply(b'r', send_ret=1).destroy([timeout]))
    # With barriers: other threads' Reply and Stop around the self-clear or self-replace.
    add('clear-external-reply-in-callback',
        S().set_callback(1, b'A', then=None).start().deliver(m1, during=[at('callback', r(b'B'))])
        .deliver(m2).reply(b'C').destroy([timeout]))
    add('replace-external-reply-at-callback-end',
        S().set_callback(1, b'A', then=(2,)).start()
        .deliver(m1, during=[at('callback_end', r(b'B'))]).deliver(m2).reply(b'C')
        .destroy([timeout]))
    add('replace-without-reply-external-reply-in-callback',
        S().set_callback(1, None, then=(2, b'two')).start()
        .deliver(m1, during=[at('callback', r(b'from main'))]).deliver(m2).destroy([timeout]))
    add('clear-early-reply-at-recv',
        S().set_callback(1, None, then=None).start().deliver(m1, during=[at('recv', r(b'early'))])
        .deliver(m2).reply(b'late').destroy([timeout]))
    add('replace-stop-in-callback-then-restart',
        S().set_callback(1, b'A', then=(2, b'B')).start().deliver(m1, during=[at('callback', STOP)])
        .query('running').start().deliver(m2).destroy([timeout]))
    add('clear-stop-at-callback-end-then-restart',
        S().set_callback(1, b'A', then=None).start()
        .deliver(m1, during=[at('callback_end', STOP)]).start().deliver(m2).reply(b'r')
        .destroy([timeout]))
    add('clear-reply-blocked-in-send',
        S().set_callback(1, b'A', then=None).start().deliver(m1, during=[at('send', r(b'next'))])
        .deliver(m2).destroy([timeout]))
    add('replace-reply-after-unlock',
        S().set_callback(1, b'A', then=(2,)).start().deliver(m1, during=[at('unlocked', r(b'B'))])
        .deliver(m2).destroy([timeout]))
    add('replace-stop-after-unlock',
        S().set_callback(1, b'A', then=(2, b'B')).start()
        .deliver(m1, during=[at('unlocked', STOP)]).start().deliver(m2).destroy([timeout]))
    add('clear-every-barrier',
        S().set_callback(1, b'A', then=None).start()
        .deliver(m1, during=[at('recv', r(b'0')), at('callback', r(b'1')),
                             at('callback_end', r(b'2')), at('send', r(b'3')),
                             at('unlocked', r(b'4'))])
        .deliver(m2).deliver(m3).reply(b'5').destroy([timeout]))
    return cases


def _cycle(schedule, count):
    for i in range(count):
        schedule.deliver(recv(0, f'request {i}'.encode())).reply(f'reply {i}'.encode())
    return schedule


def _random_reply(rng, allow_error=True):
    kind = rng.below(10)
    if kind < 3:
        return recv(ETIMEDOUT, None if rng.below(2) else rng.bytes(rng.below(4)))
    if kind < 4 and allow_error:
        code = [1, 2, 3, ECLOSED, 1000, -1][rng.below(6)]
        data = None if rng.below(2) else rng.bytes(rng.below(8))
        return recv(code, data, rng.below(20) if data is None else None)
    data = None if rng.below(10) == 0 else rng.bytes(sized(rng, 40))
    if data is None:
        return recv(0, None, 0)
    return recv(0, data, rng.below(len(data) + 1) if rng.below(4) == 0 else len(data))


def _random_scenario(rng):
    s = Schedule()
    for _ in range(rng.below(24)):
        choice = rng.below(10)
        if s.state == 'recv' and choice < 4:
            s.deliver(_random_reply(rng), send_ret=0 if rng.below(5) else rng.below(4))
        elif choice < 5:
            if s.state == 'none' or rng.below(4) == 0:
                fail = rng.below(6)
                s.start(open_ret=2 if fail == 0 else 0, create_ret=10 if fail == 1 else 0,
                        start_ret=3 if fail == 2 else 0, set_ms_ret=rng.below(2))
            else:
                s.query('running')
        elif choice < 7:
            s.reply(rng.bytes(sized(rng, 24)), send_ret=0 if rng.below(5) else 1)
        elif choice < 8:
            kind = rng.below(3)
            s.set_callback(None if kind == 0 else rng.below(8),
                           rng.bytes(rng.below(6)) if kind == 2 else None)
        elif choice < 9:
            s.stop([_random_reply(rng) for _ in range(1 + rng.below(2))] if s.state == 'recv'
                   else [_random_reply(rng) for _ in range(rng.below(2))])
        else:
            s.query('socket_path' if rng.below(2) else 'running')
    s.destroy([_random_reply(rng) for _ in range(1 + rng.below(2))] if s.state == 'recv' else [])
    return s.request(url=rng.bytes(sized(rng, 48)) if rng.below(3) == 0 else KICAD_URL)


def _random_ops(rng, state, allow_stop):
    ops = []
    for _ in range(1 + rng.below(3)):
        if allow_stop and not state['stopped'] and rng.below(4) == 0:
            ops.append(STOP)
            state['stopped'] = True
        else:
            ops.append(op_reply(rng.bytes(sized(rng, 12))))
            state['has'] = True
    return ops


def _random_deliver_during(rng, s, reply):
    """Barriers at points the listener reaches for this delivery, chosen as it goes."""
    state = {'stopped': False, 'has': s.has_reply}
    during = []

    def pick(point):
        if rng.below(3) == 0:
            during.append(at(point, *_random_ops(rng, state, True)))

    pick('recv')
    if reply['ret'] == 0 and s.callback:
        pick('callback')
        if s.callback[1] is not None:
            state['has'] = True
        pick('callback_end')
    locks = reply['ret'] == 0 and (state['stopped'] or state['has'])
    if reply['ret'] == 0 and not state['stopped'] and state['has'] and rng.below(3) == 0:
        during.append(at('send', op_reply(rng.bytes(sized(rng, 12)))))
    if locks and rng.below(3) == 0:
        during.append(at('unlocked', *_random_ops(rng, state, True)))
    return during


def _random_barrier_scenario(rng):
    s = Schedule()
    for _ in range(rng.below(20)):
        choice = rng.below(10)
        if s.state == 'recv' and choice < 5:
            reply = _random_reply(rng)
            s.deliver(reply, send_ret=0 if rng.below(5) else 1,
                      during=_random_deliver_during(rng, s, reply))
        elif choice < 6:
            during = None
            if s.state == 'none' and rng.below(2) == 0:
                during = [at('started', *_random_ops(rng, {'stopped': False, 'has': False}, True))]
            s.start(during=during)
        elif choice < 8:
            during = None
            if s.state == 'wait' and rng.below(2) == 0:
                during = []
                if rng.below(2) == 0:
                    during.append(at('send', op_reply(rng.bytes(sized(rng, 12)))))
                if rng.below(2) == 0:
                    during.append(at('unlocked', *_random_ops(rng, {'stopped': False, 'has': True},
                                                              True)))
            s.reply(rng.bytes(sized(rng, 12)), send_ret=0 if rng.below(5) else 1, during=during)
        elif choice < 9:
            kind = rng.below(3)
            s.set_callback(None if kind == 0 else rng.below(8),
                           rng.bytes(rng.below(6)) if kind == 2 else None)
        else:
            s.stop([_random_reply(rng) for _ in range(1 + rng.below(2))] if s.state == 'recv'
                   else [])
    s.destroy([_random_reply(rng) for _ in range(1 + rng.below(2))] if s.state == 'recv' else [])
    return s.request()


def source_controls():
    """Malformed or undefined scenario requests with their refusal."""
    result = []

    def refuse(case, payload, message):
        result.append(json.dumps({
            'request': {'unit': SOURCE_UNIT, 'case': f'control-scenario-{case}', 'input': payload},
            'error': {'kind': 'invalid_input', 'message': message},
        }, separators=(',', ':'), ensure_ascii=False))

    timeout = recv(ETIMEDOUT, None)
    base = Schedule().start().destroy([timeout]).request()

    def variant(**changes):
        value = json.loads(json.dumps(base))
        for key, item in changes.items():
            value[key] = item
        return value

    def with_host(name, item):
        value = variant()
        value['host'][name] = item
        return value

    def with_steps(steps):
        return variant(steps=steps)

    refuse('no-op', {k: v for k, v in base.items() if k != 'op'}, 'unknown op')
    refuse('op-header', variant(op='construct'), 'unknown op')
    refuse('extra-key', variant(extra=1), 'unexpected or missing field')
    refuse('url-odd', variant(url='abc'), 'invalid bytes: url')
    refuse('host-array', variant(host=[]), 'invalid host')
    refuse('host-missing-close', variant(host={k: v for k, v in base['host'].items() if k != 'close'}),
           'invalid host')
    refuse('host-extra', with_host('recv', []), 'invalid host')
    refuse('host-open-object', with_host('open', {}), 'invalid host')
    refuse('host-open-scalar', with_host('open', [0]), 'invalid host')
    refuse('host-open-triple', with_host('open', [[0, 1, 2]]), 'invalid host')
    refuse('host-open-ret-big', with_host('open', [[INT32_MAX + 1, 1]]), 'invalid host')
    refuse('host-open-id-negative', with_host('open', [[0, -1]]), 'invalid host')
    refuse('host-open-id-big', with_host('open', [[0, 2**32]]), 'invalid host')
    refuse('host-send-float', with_host('send', [0.0]), 'invalid host')
    refuse('host-close-low', with_host('close', [INT32_MIN - 1]), 'invalid host')
    refuse('host-too-long', with_host('send', [0] * (MAX_STEPS + 1)), 'invalid host')
    refuse('steps-object', variant(steps={}), 'invalid steps')
    refuse('steps-too-many', with_steps([{'do': 'running'}] * MAX_STEPS + [{'do': 'destroy', 'recv': []}]),
           'invalid steps')
    for name, step in (('not-object', 1), ('no-do', {}), ('do-number', {'do': 1}),
                       ('unknown', {'do': 'join'}), ('start-extra', {'do': 'start', 'recv': []}),
                       ('deliver-missing', {'do': 'deliver'}), ('reply-missing', {'do': 'reply'}),
                       ('stop-missing', {'do': 'stop'}),
                       ('callback-missing', {'do': 'set_callback'})):
        refuse(f'step-{name}', with_steps([step, {'do': 'destroy', 'recv': []}]), 'invalid step')
    for name, item in (('object', {}), ('missing-size', {'ret': 0, 'data': ''}),
                       ('extra', {'ret': 0, 'data': '', 'size': 0, 'x': 1}),
                       ('ret-string', {'ret': '0', 'data': '', 'size': 0}),
                       ('ret-big', {'ret': INT32_MAX + 1, 'data': '', 'size': 0}),
                       ('data-odd', {'ret': 0, 'data': '0', 'size': 0}),
                       ('size-negative', {'ret': 0, 'data': '', 'size': -1}),
                       ('size-overflow', {'ret': 2, 'data': None, 'size': 2**64}),
                       ('size-float', {'ret': 2, 'data': None, 'size': 1.0})):
        refuse(f'recv-{name}', with_steps([{'do': 'start'}, {'do': 'deliver', 'recv': item},
                                           {'do': 'destroy', 'recv': []}]), 'invalid recv')
    refuse('recv-list-object', with_steps([{'do': 'destroy', 'recv': {}}]), 'invalid recv')
    refuse('recv-list-too-long', with_steps([{'do': 'destroy', 'recv': [timeout] * (MAX_STEPS + 1)}]),
           'invalid recv')
    # A successful nng_recv whose buffer has fewer than sz bytes: assign() would read past it.
    for name, item in (('null-sized', recv(0, None, 1)), ('short', recv(0, b'ab', 3)),
                       ('empty-sized', recv(0, b'', 1)), ('short-2pow32', recv(0, b'ab', 2**32)),
                       ('null-size-max', recv(0, None, SIZE_MAX))):
        refuse(f'undefined-{name}', with_steps([{'do': 'start'}, {'do': 'deliver', 'recv': item},
                                                {'do': 'destroy', 'recv': []}]),
               'undefined nng_recv reply')
    refuse('undefined-in-stop', with_steps([{'do': 'stop', 'recv': [recv(0, None, 5)]},
                                            {'do': 'destroy', 'recv': []}]), 'undefined nng_recv reply')
    refuse('reply-odd', with_steps([{'do': 'reply', 'data': 'f'}, {'do': 'destroy', 'recv': []}]),
           'invalid bytes: data')
    for name, item in (('array', []), ('empty', {}), ('no-tag', {'reply': ''}),
                       ('extra', {'tag': 1, 'reply': '', 'x': 0}), ('string', 'x')):
        refuse(f'callback-{name}', with_steps([{'do': 'set_callback', 'callback': item},
                                               {'do': 'destroy', 'recv': []}]), 'invalid callback')
    refuse('callback-tag', with_steps([{'do': 'set_callback', 'callback': {'tag': 8}},
                                       {'do': 'destroy', 'recv': []}]), 'invalid tag')
    refuse('callback-reply-odd', with_steps([{'do': 'set_callback', 'callback': {'tag': 1, 'reply': 'a'}},
                                             {'do': 'destroy', 'recv': []}]), 'invalid bytes: reply')
    refuse('no-steps', with_steps([]), 'destroy must be the last step')
    refuse('no-destroy', with_steps([{'do': 'running'}]), 'destroy must be the last step')
    refuse('destroy-not-last', with_steps([{'do': 'destroy', 'recv': []}, {'do': 'running'}]),
           'destroy must be the last step')
    refuse('destroy-twice', with_steps([{'do': 'destroy', 'recv': []}, {'do': 'destroy', 'recv': []}]),
           'destroy must be the last step')
    # Steps with no C++ meaning: there is no nng_recv to answer.
    msg = recv(0, b'm')
    refuse('deliver-unstarted', with_steps([{'do': 'deliver', 'recv': timeout},
                                            {'do': 'destroy', 'recv': []}]),
           'deliver needs a pending nng_recv')
    refuse('deliver-waiting', Schedule().start().deliver(msg).request() | {
        'steps': Schedule().start().deliver(msg).steps + [{'do': 'deliver', 'recv': timeout},
                                                          {'do': 'destroy', 'recv': [timeout]}]},
           'deliver needs a pending nng_recv')
    refuse('deliver-exited', with_steps([{'do': 'start'}, {'do': 'deliver', 'recv': recv(ECLOSED, None)},
                                         {'do': 'deliver', 'recv': timeout},
                                         {'do': 'destroy', 'recv': []}]),
           'deliver needs a pending nng_recv')
    # Host scripts too short for what the listener asks: the case fails after it has run.
    refuse('exhausted-open', variant(host={k: [] for k in base['host']}), 'host replies exhausted: nng_rep0_open')
    refuse('exhausted-recv', with_steps([{'do': 'start'}, {'do': 'destroy', 'recv': []}]),
           'host replies exhausted: nng_recv')
    s = Schedule().start().deliver(msg)
    s.steps += [{'do': 'reply', 'data': '00'}, {'do': 'destroy', 'recv': [timeout]}]
    refuse('exhausted-send', s.request(), 'host replies exhausted: nng_send')
    value = variant()
    value['host']['close'] = []
    refuse('exhausted-close', value, 'host replies exhausted: nng_close')
    value = variant()
    value['host']['socket_set_ms'] = []
    refuse('exhausted-set-ms', value, 'host replies exhausted: nng_socket_set_ms')
    value = variant()
    value['host']['listener_create'] = []
    refuse('exhausted-create', value, 'host replies exhausted: nng_listener_create')
    value = variant()
    value['host']['listener_start'] = []
    refuse('exhausted-start', value, 'host replies exhausted: nng_listener_start')
    result += barrier_controls()
    return result


def barrier_controls():
    """Malformed, racy or unreachable barrier schedules with their refusal."""
    result = []

    def refuse(case, schedule, message):
        result.append(json.dumps({
            'request': {'unit': SOURCE_UNIT, 'case': f'control-barrier-{case}',
                        'input': schedule.request()},
            'error': {'kind': 'invalid_input', 'message': message},
        }, separators=(',', ':'), ensure_ascii=False))

    msg = recv(0, b'm')
    timeout = recv(ETIMEDOUT, None)
    r = op_reply(b'r')

    def deliver_with(during, callback=None):
        s = Schedule()
        if callback is not None:
            s.set_callback(*callback)
        s.start()
        s.steps.append({'do': 'deliver', 'recv': msg, 'during': during})
        s.steps.append({'do': 'destroy', 'recv': [timeout]})
        s.host['send'] += [0]
        return s

    def raw(steps):
        s = Schedule()
        s.steps = steps + [{'do': 'destroy', 'recv': []}]
        return s

    for name, during in (('object', {}), ('too-long', [at(p, r) for p in
                                                        ('recv', 'callback', 'callback_end', 'send',
                                                         'unlocked', 'unlocked')]),
                         ('entry-array', [[]]), ('entry-extra', [{'at': 'recv', 'ops': [r], 'x': 1}]),
                         ('entry-missing-ops', [{'at': 'recv'}]), ('at-unknown', [at('wait', r)]),
                         ('at-number', [{'at': 1, 'ops': [r]}]), ('at-not-allowed', [at('started', r)]),
                         ('order', [at('callback', r), at('recv', r)]),
                         ('order-unlocked-send', [at('unlocked', r), at('send', r)]),
                         ('duplicate', [at('recv', r), at('recv', r)]),
                         ('ops-empty', [at('recv')]), ('ops-too-many', [at('recv', *[r] * (MAX_OPS + 1))]),
                         ('ops-object', [{'at': 'recv', 'ops': {}}]),
                         ('op-unknown', [at('recv', {'do': 'join'})]), ('op-no-do', [at('recv', {})]),
                         ('op-not-object', [at('recv', 'stop')]),
                         ('op-stop-extra', [at('recv', {'do': 'stop', 'data': '00'})]),
                         ('op-reply-missing-data', [at('recv', {'do': 'reply'})]),
                         ('op-reply-odd', [at('recv', {'do': 'reply', 'data': '0'})])):
        refuse(f'during-{name}', deliver_with(during, (1,)), 'invalid during')
    refuse('during-start-recv', raw([{'do': 'start', 'during': [at('recv', r)]}]), 'invalid during')
    refuse('during-reply-callback', raw([{'do': 'reply', 'data': '00', 'during': [at('callback', r)]}]),
           'invalid during')
    refuse('during-start-unlocked', raw([{'do': 'start', 'during': [at('unlocked', r)]}]),
           'invalid during')
    for name, step in (('running', {'do': 'running', 'during': []}),
                       ('stop', {'do': 'stop', 'recv': [], 'during': []}),
                       ('set-callback', {'do': 'set_callback', 'callback': None, 'during': []}),
                       ('start-extra', {'do': 'start', 'during': [], 'x': 1}),
                       ('deliver-missing-recv', {'do': 'deliver', 'during': []})):
        refuse(f'step-{name}', raw([step]), 'invalid step')
    # Interleavings whose C++ outcome the schedule cannot determine.
    for name, during in (('stop-in-send', [at('send', STOP)]),
                         ('two-replies-in-send', [at('send', r, r)]),
                         ('reply-stop-in-send', [at('send', r, STOP)]),
                         ('two-stops', [at('recv', STOP), at('callback', STOP)]),
                         ('two-stops-one-barrier', [at('recv', STOP, STOP)]),
                         ('two-stops-unlocked', [at('callback', STOP), at('unlocked', STOP)])):
        refuse(f'racy-{name}', deliver_with(during, (1, b'a')), 'racy schedule')
    # Barriers at points the listener does not reach in that step.
    refuse('unreached-callback-unset', deliver_with([at('callback', r)]), 'barrier not reached: callback')
    refuse('unreached-callback-end-unset', deliver_with([at('callback_end', r)]),
           'barrier not reached: callback_end')
    refuse('unreached-send-waiting', deliver_with([at('send', r)], (1,)), 'barrier not reached: send')
    refuse('unreached-unlocked-waiting', deliver_with([at('unlocked', STOP)], (1,)),
           'barrier not reached: unlocked')
    refuse('unreached-send-after-stop', deliver_with([at('recv', STOP), at('send', r)], (1, b'a')),
           'barrier not reached: send')
    s = Schedule().set_callback(1).start()
    s.steps.append({'do': 'deliver', 'recv': timeout, 'during': [at('callback', r)]})
    s.steps.append({'do': 'destroy', 'recv': [timeout]})
    refuse('unreached-callback-timeout', s, 'barrier not reached: callback')
    s = Schedule().start()
    s.steps.append({'do': 'deliver', 'recv': timeout, 'during': [at('unlocked', r)]})
    s.steps.append({'do': 'destroy', 'recv': [timeout]})
    refuse('unreached-unlocked-timeout', s, 'barrier not reached: unlocked')
    s = Schedule().set_callback(1, b'a').start()
    s.steps.append({'do': 'deliver', 'recv': recv(2, None), 'during': [at('send', r)]})
    s.steps.append({'do': 'destroy', 'recv': []})
    refuse('unreached-send-receive-error', s, 'barrier not reached: send')
    s = Schedule().start()
    s.steps.append({'do': 'start', 'during': [at('started', STOP)]})
    s.steps.append({'do': 'destroy', 'recv': [timeout]})
    refuse('unreached-started-running', s, 'barrier not reached: started')
    s = Schedule()
    s.host['open'].append([2, 1])
    s.steps = [{'do': 'start', 'during': [at('started', r)]}, {'do': 'destroy', 'recv': []}]
    refuse('unreached-started-open-fails', s, 'barrier not reached: started')
    s = Schedule().start()
    s.steps.append({'do': 'reply', 'data': '00', 'during': [at('send', r)]})
    s.steps.append({'do': 'destroy', 'recv': [timeout]})
    refuse('unreached-reply-not-waiting', s, 'barrier not reached: send')
    refuse('unreached-reply-unstarted', raw([{'do': 'reply', 'data': '00', 'during': [at('send', r)]}]),
           'barrier not reached: send')
    result += self_set_controls()
    return result


def self_set_controls():
    """Malformed callback targets that call SetCallback on their own server."""
    result = []

    def refuse(case, callback, message):
        result.append(json.dumps({
            'request': {'unit': SOURCE_UNIT, 'case': f'control-self-set-{case}',
                        'input': Schedule().request() | {
                            'steps': [{'do': 'set_callback', 'callback': callback},
                                      {'do': 'destroy', 'recv': []}]}},
            'error': {'kind': 'invalid_input', 'message': message},
        }, separators=(',', ':'), ensure_ascii=False))

    def chain(length, last=None):
        target = last
        for tag in range(length, 0, -1):
            target = {'tag': tag % 8, 'set_callback': target}
        return target

    refuse('string', {'tag': 1, 'set_callback': 'x'}, 'invalid callback')
    refuse('array', {'tag': 1, 'set_callback': []}, 'invalid callback')
    refuse('number', {'tag': 1, 'reply': '', 'set_callback': 0}, 'invalid callback')
    refuse('nested-empty', {'tag': 1, 'set_callback': {}}, 'invalid callback')
    refuse('nested-extra', {'tag': 1, 'set_callback': {'tag': 2, 'x': 0}}, 'invalid callback')
    refuse('nested-tag', {'tag': 1, 'set_callback': {'tag': 8}}, 'invalid tag')
    refuse('nested-reply-odd', {'tag': 1, 'set_callback': {'tag': 2, 'reply': 'a'}},
           'invalid bytes: reply')
    refuse('extra-beside', {'tag': 1, 'set_callback': None, 'x': 0}, 'invalid callback')
    # MAX_CHAIN targets are admitted (the last may still clear); a fifth is refused.
    refuse('too-long', chain(MAX_CHAIN, {'tag': 0}), 'invalid callback')
    refuse('too-long-deep-error', chain(MAX_CHAIN, {'tag': 9}), 'invalid callback')
    # Checked in order: the target's own tag and reply before its set_callback.
    refuse('tag-before-chain', {'tag': 9, 'set_callback': chain(MAX_CHAIN, {'tag': 0})},
           'invalid tag')
    refuse('reply-before-chain', {'tag': 1, 'reply': 'a', 'set_callback': {'tag': 9}},
           'invalid bytes: reply')
    return result


def outputs():
    return {
        ROOT / 'port/cases' / f'{HEADER_UNIT}.jsonl': header_cases(),
        ROOT / 'port/cases' / f'{SOURCE_UNIT}.jsonl': source_cases(),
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
