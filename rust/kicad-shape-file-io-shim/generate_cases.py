#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the shape_file_io.cpp source unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/shape-file-io-controls.jsonl (requests both programs must refuse, with the
refusal: an undefined evaluation or a malformed input). No result is written anywhere.

A request is a sandbox (directories and files with their bytes) and up to four SHAPE_FILE_IO
objects used in turn (see port/oracle/shims/shape_file_io_p001.cpp). Two evaluations are
undefined: the file constructor with mode 3 and a non-empty name (m_file is left
uninitialised), and Write with a null shape on an open stream. The generator decides the first
from the request and the second with a model of fopen on the sandbox (the same one the Rust
shim's host implements); public cases never reach either. Writes of an arc (SHAPE::Format,
shape.cpp) or a circle (SHAPE_CIRCLE::Format, shape_segment.cpp) on an open stream reach bodies
the Rust port defers; a few cases keep those visible, and the same shapes on a null stream are
compared (Write returns before Format).

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'libs.kimath.src.geometry.shape_file_io.application.pure.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/shape-file-io-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined shape_file_io operation'}
SEED = 20261201


def chain(points, closed=False):
    return {'kind': 'line_chain', 'points': [list(p) for p in points], 'closed': closed}


ARC = {'kind': 'arc'}
CIRCLE = {'kind': 'circle', 'center': [3, -4], 'radius': 5}
SQUARE = chain([(0, 0), (1000, 0), (1000, 1000), (0, 1000)], True)
EXTREMES = chain([(INT_MIN, INT_MAX), (INT_MAX, INT_MIN), (0, -1)])


def file_(path, content=b''):
    return {'path': path, 'content': content.hex()}


def opened(path, mode=None):
    return {'path': path} if mode is None else {'path': path, 'mode': mode}


def session(open_, *ops):
    return {'open': open_, 'ops': list(ops)}


def begin(name=None):
    return {'op': 'begin_group'} if name is None else {'op': 'begin_group', 'name': name}


def write(shape, name=None):
    op = {'op': 'write', 'shape': shape}
    if name is not None:
        op['name'] = name
    return op


END = {'op': 'end_group'}
READ = {'op': 'read'}
OBSERVE = {'op': 'observe'}


def request(sessions, dirs=(), files=()):
    return {'sandbox': {'dirs': list(dirs), 'files': list(files)}, 'sessions': list(sessions)}


# ---------------------------------------------------------------------------------------------
# The fopen model: which streams open, to classify null-shape writes.

def c_str(s):
    return s.split('\0', 1)[0]


def simulate(inp):
    """Whether any Write passes a null shape to an open stream, and whether any reaches a
    deferred Format (an arc or circle on an open stream)."""
    nodes = {d: 'dir' for d in inp['sandbox']['dirs']}
    nodes.update({f['path']: 'file' for f in inp['sandbox']['files']})
    undefined = deferred = False
    for s in inp['sessions']:
        o = s['open']
        if o == 'default':
            is_open = True
        else:
            path, mode = o['path'], o.get('mode', 0)
            if path and mode == 3:
                return True, deferred
            is_open = False
            if path:
                p = c_str(path)
                parts = p.split('/') if p else []
                parents_ok = bool(p) and all(nodes.get('/'.join(parts[:i])) == 'dir'
                                             for i in range(1, len(parts)))
                if parents_ok:
                    kind = nodes.get(p)
                    if mode == 0:
                        is_open = kind is not None
                    elif kind != 'dir':
                        is_open = True
                        nodes.setdefault(p, 'file')
        for op in s['ops']:
            if op['op'] == 'write' and is_open:
                if op['shape'] is None:
                    undefined = True
                elif op['shape']['kind'] != 'line_chain':
                    deferred = True
    return undefined, deferred


# ---------------------------------------------------------------------------------------------

def build():
    cases, controls = [], []

    def add(name, inp):
        undefined, _ = simulate(inp)
        assert not undefined, name
        cases.append({'unit': UNIT, 'case': name, 'input': inp})

    def control(name, inp, error=UNDEFINED):
        if error == UNDEFINED:
            assert simulate(inp)[0], name
        controls.append({'request': {'unit': UNIT, 'case': name, 'input': inp}, 'error': error})

    # stdout (the default constructor) -------------------------------------------------------
    add('stdout-basic', request([session(
        'default', OBSERVE, write(SQUARE, 'sq'), OBSERVE, END, begin('g'), OBSERVE,
        write(EXTREMES, 'x'), READ, OBSERVE)]))
    add('stdout-default-names', request([session('default', begin(), write(SQUARE))]))
    add('stdout-write-without-group', request([session(
        'default', write(SQUARE), write(chain([])), OBSERVE)]))
    add('stdout-nested-begin', request([session(
        'default', begin('a'), begin('b'), OBSERVE, END, END, OBSERVE, write(SQUARE), END)]))
    add('stdout-end-without-begin', request([session('default', END, END, OBSERVE, READ)]))
    add('stdout-empty-session', request([session('default')]))
    add('stdout-destructor-ends-group', request([session('default', begin('open'))]))
    add('stdout-across-sessions', request([
        session('default', write(SQUARE), begin('left-open')),
        session('default', OBSERVE, begin('second'), OBSERVE, write(chain([(1, 2)]), 'p'),
                OBSERVE)]))
    add('stdout-four-sessions', request([
        session('default', begin('s1')), session('default', END, OBSERVE),
        session('default', write(SQUARE)), session('default', OBSERVE, READ)]))

    # names --------------------------------------------------------------------------------------
    names = {'empty': '', 'space': ' ', 'controls': 'a b\tc\nd', 'nul': 'x\0y', 'nul-first': '\0',
             'noname': '<noname>', 'unicode': 'Ω≈ç\U0001f600', 'max': 'n' * 64,
             'max-utf8': 'é' * 32, 'percent': '%d %s %n %%', 'quote': '"\\\''}
    for key, name in names.items():
        add(f'name-{key}', request([session('default', begin(name), write(SQUARE, name), END,
                                            write(SQUARE, name))]))

    # chains -------------------------------------------------------------------------------------
    add('chain-empty-closed', request([session('default', write(chain([], True)))]))
    add('chain-single', request([session('default', write(chain([(-7, 8)])))]))
    add('chain-extremes', request([session('default', write(EXTREMES), write(
        chain([(INT_MIN, INT_MIN), (INT_MAX, INT_MAX)], True)))]))
    rng = random.Random(SEED)
    add('chain-64', request([session('default', write(chain(
        [(rng.randint(INT_MIN, INT_MAX), rng.randint(INT_MIN, INT_MAX)) for _ in range(64)],
        True), 'big'))]))
    add('chain-duplicates', request([session('default', write(chain([(1, 1), (1, 1), (1, 1)])))]))

    # file modes ---------------------------------------------------------------------------------
    old = file_('a.txt', b'old contents\n')
    add('write-new', request([session(opened('out.txt', 2), OBSERVE, begin('g'), OBSERVE,
                                      write(SQUARE, 's'), OBSERVE, END, OBSERVE)]))
    add('write-truncates', request([session(opened('a.txt', 2), OBSERVE, write(SQUARE), OBSERVE)],
                                   files=[old]))
    add('write-truncates-unwritten', request([session(opened('a.txt', 2), READ)], files=[old]))
    add('append-existing', request([session(opened('a.txt', 1), OBSERVE, begin('more'), OBSERVE,
                                            write(SQUARE), OBSERVE)], files=[old]))
    add('append-new', request([session(opened('new.log', 1), write(SQUARE), OBSERVE)]))
    add('append-subdir', request([session(opened('d/a', 1), write(chain([(5, 5)])))], dirs=['d'],
                                 files=[file_('d/a', b'\x00\xff binary\r\n')]))
    add('read-existing', request([session(opened('a.txt', 0), OBSERVE, begin('g'), write(SQUARE),
                                          OBSERVE, END, READ, begin('h'), OBSERVE)], files=[old]))
    add('read-default-mode', request([session(opened('a.txt'), begin('g'), write(SQUARE))],
                                     files=[old]))
    add('read-missing', request([session(opened('missing.txt', 0), OBSERVE, begin('g'),
                                         write(SQUARE), write(None), END, READ)]))
    add('read-directory', request([session(opened('d', 0), OBSERVE, begin('g'), write(SQUARE), END,
                                           begin('again'))], dirs=['d']))
    add('read-default-directory', request([session(opened('d'), write(SQUARE), begin('g'))],
                                          dirs=['d', 'd/e']))
    for mode in (1, 2):
        add(f'mode{mode}-directory', request([session(opened('d', mode), OBSERVE, write(None),
                                                      begin('g'))], dirs=['d']))
        add(f'mode{mode}-missing-parent', request([session(opened('nodir/x', mode), OBSERVE,
                                                           write(None))]))
        add(f'mode{mode}-file-parent', request([session(opened('a.txt/x', mode), OBSERVE,
                                                        write(None))], files=[old]))
    add('read-file-parent', request([session(opened('a.txt/x', 0), OBSERVE, write(None))],
                                    files=[old]))
    for mode in (None, 0, 1, 2, 3):
        add(f'empty-name-mode-{mode}', request([session(opened('', mode), OBSERVE, begin('g'),
                                                        write(None), write(SQUARE), END, READ)]))
    for mode in (0, 1, 2):
        add(f'nul-first-mode-{mode}', request([session(opened('\0a.txt', mode), OBSERVE,
                                                       begin('g'), write(None))], files=[old]))
    add('nul-suffix-write', request([session(opened('out.txt\0junk/x', 2), write(SQUARE),
                                             OBSERVE)]))
    add('nul-suffix-read', request([session(opened('a.txt\0\0', 0), begin('g'), OBSERVE)],
                                   files=[old]))
    add('nested-depth-4', request([session(opened('d/e/f/g', 2), write(SQUARE), OBSERVE),
                                   session(opened('d/e/f/g', 0), OBSERVE)],
                                  dirs=['d', 'd/e', 'd/e/f']))
    add('write-then-append', request([
        session(opened('log', 2), write(SQUARE, 'first')),
        session(opened('log', 1), OBSERVE, write(chain([(9, 9)]), 'second'), OBSERVE),
        session(opened('log', 0), OBSERVE, begin('ignored'))]))
    add('write-twice-truncates', request([
        session(opened('log', 2), write(SQUARE), begin('x')),
        session(opened('log', 2), OBSERVE, END, OBSERVE)]))
    add('read-after-create', request([
        session(opened('made', 1), begin('g')),
        session(opened('made', 0), OBSERVE, write(SQUARE), OBSERVE)]))
    add('file-and-stdout', request([
        session(opened('f', 2), write(SQUARE, 'file')),
        session('default', write(SQUARE, 'out'), begin('open')),
        session(opened('f', 1), write(EXTREMES, 'again'), OBSERVE),
        session('default', OBSERVE)]))
    add('sandbox-untouched', request([session(opened('x', 0), begin('g'))],
                                     dirs=['d', 'd/e', 'z'],
                                     files=[file_('d/e/k', b'k'), file_('d/f', b''),
                                            file_('top', bytes(range(256)))]))
    add('content-1024', request([session(opened('big', 1), write(SQUARE), OBSERVE)],
                                files=[file_('big', bytes((i * 7) & 255 for i in range(1024)))]))

    # shapes whose Format is deferred: compared on a null stream, deferred on an open one
    for mode in (0, 1, 2, 3):
        add(f'null-stream-arc-circle-mode-{mode}', request([session(
            opened('', mode), write(ARC), write(CIRCLE, 'c'), begin(), write(ARC))]))
    add('null-stream-missing-arc', request([session(opened('missing', 0), write(ARC),
                                                    write(CIRCLE))]))
    add('deferred-arc-stdout', request([session('default', write(ARC))]))
    add('deferred-circle-file', request([session(opened('c.txt', 2), begin('g'),
                                                 write(CIRCLE, 'c'))]))
    add('deferred-arc-read-stream', request([session(opened('a.txt', 0), write(ARC))],
                                            files=[old]))

    # fixed-seed random requests --------------------------------------------------------------------
    name_chars = 'abcXYZ019 _-.<>%\t\n\0éΩ'
    paths = ['a.txt', 'out', 'd', 'd/x', 'd/e', 'd/e/y', 'nodir/z', 'a.txt/q', '', '\0a.txt',
             'out\0z']

    def rand_name():
        while True:
            n = ''.join(rng.choice(name_chars) for _ in range(rng.randint(0, 20)))
            if len(n.encode()) <= 64:
                return n

    def rand_chain():
        n = rng.choice([0, 1, 2, 3, 5, 8, 16])
        big = rng.random() < 0.2
        lo, hi = (INT_MIN, INT_MAX) if big else (-10**6, 10**6)
        return chain([(rng.randint(lo, hi), rng.randint(lo, hi)) for _ in range(n)],
                     rng.random() < 0.5)

    for k in range(160):
        dirs = ['d'] + (['d/e'] if rng.random() < 0.5 else [])
        files = [file_('a.txt', bytes(rng.randrange(256) for _ in range(rng.randint(0, 40))))]
        if rng.random() < 0.3:
            files.append(file_('out', b'previous\n'))
        sessions, budget = [], 24
        for _ in range(rng.randint(1, 4)):
            if rng.random() < 0.3:
                open_ = 'default'
            else:
                path = rng.choice(paths)
                mode = rng.choice([None, 0, 1, 2] + ([3] if path == '' else []))
                open_ = opened(path, mode)
            empty = open_ != 'default' and open_['path'] == ''
            ops = []
            for _ in range(rng.randint(0, min(budget, 8))):
                r = rng.random()
                if r < 0.25:
                    ops.append(begin(rand_name() if rng.random() < 0.8 else None))
                elif r < 0.4:
                    ops.append(END)
                elif r < 0.5:
                    ops.append(READ)
                elif r < 0.62:
                    ops.append(OBSERVE)
                else:
                    if empty and rng.random() < 0.4:
                        shape = rng.choice([None, ARC, CIRCLE])
                    else:
                        shape = rand_chain()
                    ops.append(write(shape, rand_name() if rng.random() < 0.8 else None))
            budget -= len(ops)
            sessions.append(session(open_, *ops))
        inp = request(sessions, dirs, files)
        undefined, deferred = simulate(inp)
        assert not deferred
        if undefined:
            continue
        add(f'random-{k}', inp)

    # controls: undefined evaluations ----------------------------------------------------------
    for key, path in (('name', 'a.txt'), ('missing', 'missing/x'), ('nul-first', '\0'),
                      ('directory', 'd')):
        control(f'undefined-mode3-{key}', request([session(opened(path, 3), begin('g'))],
                                                  dirs=['d'], files=[old]))
    control('undefined-mode3-after-sessions', request([
        session('default', write(SQUARE)), session(opened('x', 2), begin('g')),
        session(opened('x', 3))]))
    control('undefined-null-shape-stdout', request([session('default', write(None))]))
    control('undefined-null-shape-stdout-named', request([session(
        'default', begin('g'), write(SQUARE), write(None, 'n'))]))
    for key, open_ in (('write', opened('w', 2)), ('append', opened('a.txt', 1)),
                       ('read', opened('a.txt', 0)), ('read-default', opened('a.txt')),
                       ('read-directory', opened('d', 0)), ('nul-suffix', opened('a.txt\0q', 0))):
        control(f'undefined-null-shape-{key}', request([session(open_, write(None))],
                                                       dirs=['d'], files=[old]))
    control('undefined-null-shape-after-create', request([
        session(opened('made', 2)), session(opened('made', 0), write(None))]))

    # controls: malformed inputs ------------------------------------------------------------------
    good = [session('default', write(SQUARE))]

    def malformed(name, inp, message):
        control(f'malformed-{name}', inp, {'kind': 'invalid_input', 'message': message})

    def with_session(s):
        return request([s])

    malformed('extra', {**request(good), 'x': 1}, 'unexpected or missing field')
    malformed('no-sandbox', {'sessions': good}, 'unexpected or missing field')
    malformed('sandbox-type', {'sandbox': [], 'sessions': good}, 'expected object')
    malformed('sandbox-field', {'sandbox': {'dirs': []}, 'sessions': good},
              'unexpected or missing field')
    malformed('dirs-type', {'sandbox': {'dirs': 'd', 'files': []}, 'sessions': good},
              'expected array: dirs')
    malformed('dirs-many', request(good, dirs=[f'd{i}' for i in range(9)]), 'too many entries: dirs')
    malformed('dir-type', request(good, dirs=[1]), 'expected string: dir')
    for key, path in (('empty', ''), ('dot', '.'), ('dotdot', '..'), ('absolute', '/tmp'),
                      ('trailing', 'd/'), ('double', 'd//e'), ('char', 'a b'), ('nul', 'a\0'),
                      ('deep', 'a/b/c/d/e'), ('long', 'x' * 65), ('backslash', 'a\\b'),
                      ('unicode', 'é')):
        malformed(f'dir-path-{key}', request(good, dirs=[path]), 'invalid path')
    malformed('dir-parent', request(good, dirs=['d/e']), 'invalid path')
    malformed('dir-duplicate', request(good, dirs=['d', 'd']), 'invalid path')
    malformed('files-many', request(good, files=[file_(f'f{i}') for i in range(9)]),
              'too many entries: files')
    malformed('file-type', request(good, files=['a']), 'expected object')
    malformed('file-field', request(good, files=[{'path': 'a'}]), 'unexpected or missing field')
    malformed('file-path-type', request(good, files=[{'path': 1, 'content': ''}]),
              'expected string: path')
    malformed('file-path-dotdot', request(good, files=[file_('../x')]), 'invalid path')
    malformed('file-parent', request(good, files=[file_('d/x')]), 'invalid path')
    malformed('file-is-dir', request(good, dirs=['d'], files=[file_('d')]), 'invalid path')
    malformed('file-duplicate', request(good, files=[file_('a'), file_('a')]), 'invalid path')
    malformed('content-type', request(good, files=[{'path': 'a', 'content': 1}]),
              'expected string: content')
    malformed('content-odd', request(good, files=[{'path': 'a', 'content': 'abc'}]),
              'invalid hex')
    malformed('content-upper', request(good, files=[{'path': 'a', 'content': 'AB'}]),
              'invalid hex')
    malformed('content-long', request(good, files=[{'path': 'a', 'content': '00' * 1025}]),
              'invalid hex')
    malformed('sessions-type', {'sandbox': {'dirs': [], 'files': []}, 'sessions': {}},
              'expected array: sessions')
    malformed('sessions-empty', request([]), 'invalid session count')
    malformed('sessions-many', request([session('default')] * 5), 'invalid session count')
    malformed('session-type', request(['default']), 'expected object')
    malformed('session-field', request([{'open': 'default'}]), 'unexpected or missing field')
    malformed('open-name', with_session(session('stdout')), 'unknown open')
    malformed('open-type', with_session(session(1)), 'expected object')
    malformed('open-field', with_session(session({'path': 'a', 'mode': 0, 'x': 1})),
              'unexpected or missing field')
    malformed('open-no-path', with_session(session({'mode': 0})), 'unexpected or missing field')
    malformed('open-path-type', with_session(session({'path': None})), 'expected string: path')
    for key, path in (('dotdot', '../a'), ('absolute', '/etc/passwd'), ('trailing', 'a/'),
                      ('suffix-char', 'a\0b c'), ('long', 'a' * 65), ('prefix-dot', './a')):
        malformed(f'open-path-{key}', with_session(session(opened(path, 2))), 'invalid path')
    for key, mode in (('four', 4), ('negative', -1), ('float', 1.0), ('string', '0'),
                      ('huge', 2**40), ('bool', True)):
        malformed(f'mode-{key}', with_session(session(opened('a', mode))),
                  'integer out of range: mode')
    malformed('ops-type', with_session({'open': 'default', 'ops': {}}), 'expected array: ops')
    malformed('ops-many', with_session(session('default', *([END] * 25))), 'too many entries: ops')
    malformed('ops-total', request([session('default', *([END] * 12)),
                                    session('default', *([END] * 13))]), 'too many operations')
    malformed('op-type', with_session(session('default', 'read')), 'expected object')
    malformed('op-missing', with_session(session('default', {'name': 'g'})), 'expected string: op')
    malformed('op-name-type', with_session(session('default', {'op': 1})), 'expected string: op')
    malformed('op-unknown', with_session(session('default', {'op': 'flush'})), 'unknown operation')
    malformed('op-extra', with_session(session('default', {'op': 'read', 'name': 'x'})),
              'unexpected or missing field')
    malformed('begin-extra', with_session(session('default', {'op': 'begin_group', 'shape': None})),
              'unexpected or missing field')
    malformed('begin-name-type', with_session(session('default', begin(1))),
              'expected string: name')
    malformed('begin-name-long', with_session(session('default', begin('n' * 65))),
              'name too long')
    malformed('begin-name-long-utf8', with_session(session('default', begin('é' * 33))),
              'name too long')
    malformed('write-no-shape', with_session(session('default', {'op': 'write', 'name': 'n'})),
              'unexpected or missing field')
    malformed('write-name-long', with_session(session('default', write(SQUARE, 'w' * 65))),
              'name too long')
    malformed('shape-type', with_session(session('default', write([]))), 'expected object')
    malformed('shape-kind-missing', with_session(session('default', write({'points': []}))),
              'expected string: kind')
    malformed('shape-kind-type', with_session(session('default', write({'kind': 2}))),
              'expected string: kind')
    malformed('shape-kind-unknown', with_session(session('default', write({'kind': 'rect'}))),
              'unknown shape')
    malformed('arc-extra', with_session(session('default', write({'kind': 'arc', 'width': 1}))),
              'unexpected or missing field')
    malformed('chain-field', with_session(session('default', write(
        {'kind': 'line_chain', 'points': []}))), 'unexpected or missing field')
    malformed('chain-points-type', with_session(session('default', write(
        {'kind': 'line_chain', 'points': {}, 'closed': False}))), 'expected array: points')
    malformed('chain-points-many', with_session(session('default', write(
        chain([(0, 0)] * 65)))), 'too many entries: points')
    malformed('chain-point-arity', with_session(session('default', write(
        {'kind': 'line_chain', 'points': [[1]], 'closed': False}))), 'expected point')
    malformed('chain-point-range', with_session(session('default', write(
        chain([(0, INT_MAX + 1)])))), 'integer out of range')
    malformed('chain-point-float', with_session(session('default', write(
        {'kind': 'line_chain', 'points': [[0.5, 0]], 'closed': False}))), 'integer out of range')
    malformed('chain-closed-type', with_session(session('default', write(
        {'kind': 'line_chain', 'points': [], 'closed': 1}))), 'expected bool: closed')
    malformed('circle-center', with_session(session('default', write(
        {'kind': 'circle', 'center': [1, 2, 3], 'radius': 1}))), 'expected point')
    malformed('circle-radius', with_session(session('default', write(
        {'kind': 'circle', 'center': [1, 2], 'radius': INT_MIN - 1}))), 'integer out of range')
    # Validation precedes execution: a malformed later session wins over an undefined earlier one.
    malformed('after-undefined', request([session('default', write(None)),
                                          session('default', {'op': 'bogus'})]),
              'unknown operation')
    return cases, controls


def render(rows):
    return ''.join(json.dumps(r, separators=(', ', ': ')) + '\n' for r in rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, controls = build()
    names = [c['case'] for c in cases] + [c['request']['case'] for c in controls]
    assert len(set(names)) == len(names), 'duplicate case'
    outputs = {CASES: render(cases), CONTROLS: render(controls)}
    if args.check:
        for path, text in outputs.items():
            assert path.read_bytes() == text.encode(), f'{path} differs from the generator'
        print(f'{len(cases)} cases and {len(controls)} controls match')
        return
    for path, text in outputs.items():
        path.write_bytes(text.encode())
    print(f'wrote {len(cases)} cases and {len(controls)} controls')


if __name__ == '__main__':
    main()
