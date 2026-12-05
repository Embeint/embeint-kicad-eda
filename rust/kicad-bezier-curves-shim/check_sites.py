#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check that an oracle binary computes the bound NaN-order sites with the recorded provenance.

The Rust port follows the operand order GCC 13.3 chose for the out-of-line BEZIER_POLY::eval,
BEZIER_POLY::subdivide, BEZIER_POLY::thirdControlPointDeviation and TransformEllipseToBeziers<double>
(port/findings/bezier-curves-port.md). When two NaNs meet, SSE2 returns the first source operand
(the destination register of the two-operand form), so the guarded fact is, for every value these
functions return or store, which input reaches which operand of every operation on the way.

The script disassembles each function from a kicad-oracle binary with objdump and executes it
symbolically on every path, each instruction at most twice per path, so every loop body runs once
and again from its latch (a third arrival ends the path with `bound`). It follows register, stack
and forwarded-memory moves, so the record names where a value comes from and never a register, a
stack slot or an address:

- arguments by role (`arg.this`, `arg.t`, ...) and memory by its exact address expression: a base
  value plus the instruction's displacement (`ld8(ld8(arg.this+0x8@m0)+0x10@m0)` is control point
  P1.x). A load from memory outside the frame carries the number of stores and calls before it
  (`@m<k>`), since a store through another pointer may alias.
- Immediates exactly; RIP-relative read-only data by the bytes it holds (a string by its text, with
  any directory removed); writable data by its symbol (without objdump's version suffix).
- Every floating-point operation by lane in its operand order, `fadd(first, second)`. Packed and
  scalar forms are written alike. Comparisons, conversions and bit operations are written the same
  way.
- Calls by demangled callee with the values of their arguments (from the CALLEES signatures; a
  pointer argument by the value it points to). Outputs written through a pointer, and the return
  value, are projections of the call (`out(call, n, lane)`, `ret(call)`).
- Each path's branch conditions, its stores outside the frame, its calls and its return value. A
  branch whose comparison is already decided on the path (the same comparison assumed before, equal
  or constant operands) does not fork, so infeasible paths do not appear.

Paths rejoin. A state waits at an instruction while another state can still reach it in the same
iteration of every enclosing loop (natural loops from the depth-first back edges). States in the
same iterations then merge there, most recent fork first. Their branch events since the fork become
guards, `when(cond(cc, comparison), ...)`, and each value that differs becomes
`select(guard, value on that branch, value on the other)`. When a branch also stored or called,
its events are kept under its guard (`when n<k>:` blocks closed by `joined`). Remaining paths are
sorted by content and identical paths merged. Values are numbered (`n<k>`) in order of first use.

The record therefore changes when any stored, passed or returned value has another source, operand
order, constant, offset, callee or condition. It does not change with addresses, register
allocation or stack slot choice. It does change when the code's branch structure changes (another
join shape). An instruction outside the supported subset, an unknown callee or an indirect branch
fails.

`--write` records the given binary (only for a reviewed derivation); never re-record to accept
drift. `--self-test` checks the guard on mutated copies of the given genuine binary: a P1 load made
a P2 load in `eval` (provenance) and `Center + point` rewritten `point + Center` in the ellipse
(operand order) must fail; two temporaries exchanged in `thirdControlPointDeviation` (allocation)
and every address moved (layout) must still match.
"""
import argparse
import difflib
import hashlib
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
RECORD = HERE / 'reference-sites.txt'

ELLIPSE_D = ('void TransformEllipseToBeziers<double>(ELLIPSE<double> const&, '
             'std::vector<BEZIER<double>, std::allocator<BEZIER<double> > >&)')
# Function, its argument registers by role, and the returned register (None: void).
FUNCTIONS = [
    ('BEZIER_POLY::eval(double)', {'rdi': 'ret', 'rsi': 'this', 'xmm0': 't'}, 'rax'),
    ('BEZIER_POLY::subdivide(double, BEZIER_POLY&, BEZIER_POLY&)',
     {'rdi': 'this', 'xmm0': 't', 'rsi': 'left', 'rdx': 'right'}, None),
    ('BEZIER_POLY::thirdControlPointDeviation()', {'rdi': 'this'}, 'xmm0'),
    (ELLIPSE_D, {'rdi': 'ellipse', 'rsi': 'out'}, None),
]

# Callees: argument kinds in ABI order. 'i' integer register value, 'f' xmm double, 'p8' pointer
# whose 8 bytes are read, 'o8' / 'o16' pointer the callee writes, 'io8' read and written. 'mem':
# the callee reads memory beyond its arguments. 'ret': 'i' / 'f' / None. 'noreturn'.
CALLEES = {
    'wxOnAssert(char const*, int, char const*, char const*, char const*)':
        {'args': ['i', 'i32', 'i', 'i', 'i'], 'ret': None, 'mem': True},
    'sincos': {'args': ['f', 'o8', 'o8'], 'ret': None},
    'tan': {'args': ['f'], 'ret': 'f'},
    'RotatePoint(double*, double*, EDA_ANGLE const&)': {'args': ['io8', 'io8', 'p8'], 'ret': None},
    'BEZIER_POLY::eval(double)': {'args': ['o16', 'i', 'f'], 'ret': None, 'mem': True},
    'operator new(unsigned long)': {'args': ['i'], 'ret': 'i', 'mem': True},
    'operator delete(void*, unsigned long)': {'args': ['i', 'i'], 'ret': None, 'mem': True},
    '__stack_chk_fail': {'args': [], 'ret': None, 'noreturn': True},
    'std::__throw_length_error(char const*)': {'args': ['i'], 'ret': None, 'noreturn': True},
}
INT_ARGS = ['rdi', 'rsi', 'rdx', 'rcx', 'r8', 'r9']
CALLER_SAVED = ['rax', 'rcx', 'rdx', 'rsi', 'rdi', 'r8', 'r9', 'r10', 'r11']
VISITS = 2
MAX_PATHS = 20000
MASK = (1 << 64) - 1


class Fail(Exception):
    pass


# ---------------------------------------------------------------------------------------------------
# ELF sections (read-only data is bound to its bytes)

class Elf:
    def __init__(self, path, shift=0):
        data = Path(path).read_bytes()
        if data[:6] != b'\x7fELF\x02\x01':
            raise Fail(f'{path}: not a little-endian ELF64 file')
        shoff = struct.unpack_from('<Q', data, 0x28)[0]
        entsize, count, names = struct.unpack_from('<HHH', data, 0x3a)
        raw = [struct.unpack_from('<IIQQQQ', data, shoff + i * entsize) for i in range(count)]
        strtab = raw[names][4]
        self.sections = []
        for name, kind, flags, addr, offset, size in raw:
            if flags & 2:  # SHF_ALLOC
                end = data.index(b'\0', strtab + name)
                self.sections.append((data[strtab + name:end].decode(), kind, flags, addr, offset, size))
        self.data = data
        self.shift = shift

    def section(self, addr):
        addr -= self.shift
        for section in self.sections:
            if section[3] <= addr < section[3] + section[5]:
                return section
        raise Fail(f'address {addr:#x} is in no section')

    def writable(self, addr):
        return bool(self.section(addr)[2] & 1)

    def read(self, addr, size):
        name, kind, _, base, offset, length = self.section(addr)
        at = addr - self.shift - base
        if kind == 8 or at + size > length:
            raise Fail(f'cannot read {size} bytes at {addr:#x} ({name})')
        return self.data[offset + at:offset + at + size]

    def string(self, addr):
        name, kind, _, base, offset, length = self.section(addr)
        start = offset + addr - self.shift - base
        end = self.data.find(b'\0', start, offset + length)
        if kind == 8 or end < 0:
            raise Fail(f'no string at {addr:#x}')
        return self.data[start:end].decode('utf-8', 'replace')


# ---------------------------------------------------------------------------------------------------
# Interned expression nodes

class Node:
    __slots__ = ('op', 'args', 'digest')

    def __init__(self, op, args):
        self.op = op
        self.args = args
        h = hashlib.sha1(op.encode())
        for a in args:
            h.update(a.digest if isinstance(a, Node) else repr(a).encode())
            h.update(b'|')
        self.digest = h.digest()


INTERN = {}


def node(op, *args):
    key = (op,) + tuple(('#', id(a)) if isinstance(a, Node) else a for a in args)
    found = INTERN.get(key)
    if found is None:
        found = INTERN[key] = Node(op, args)
    return found


def k(value):
    return node('k', value & MASK)


SP = node('sp')
ZERO = k(0)
CLOBBERED = node('clobbered')


def split(n):
    if n.op == 'k':
        return None, n.args[0]
    if n.op == '+':
        return n.args[0], n.args[1].args[0]
    return n, 0


def iadd(a, b):
    ba, ka = split(a)
    bb, kb = split(b)
    off = (ka + kb) & MASK
    if ba is None and bb is None:
        return k(off)
    if ba is None or bb is None:
        base = ba if bb is None else bb
    else:
        base = node('add', *sorted([ba, bb], key=lambda n: n.digest))
    return base if off == 0 else node('+', base, k(off))


def isub(a, b):
    ba, ka = split(a)
    bb, kb = split(b)
    off = (ka - kb) & MASK
    if bb is None:
        return iadd(a, k(-kb)) if ba is not None else k(off)
    if ba is bb:
        return k(off)
    base = node('sub', ba if ba is not None else ZERO, bb)
    return base if off == 0 else node('+', base, k(off))


def width32(n):
    return n.op.endswith('32') or (n.op == 'k' and n.args[0] < 1 << 32)


def lo32(n):
    if n.op == 'k':
        return k(n.args[0] & 0xffffffff)
    return n if width32(n) else node('lo32', n)


# ---------------------------------------------------------------------------------------------------
# Instruction parsing

GPR = ['rax', 'rbx', 'rcx', 'rdx', 'rsi', 'rdi', 'rbp', 'rsp'] + [f'r{i}' for i in range(8, 16)]
ALIAS = {g: (g, 64) for g in GPR}
for full, d, w, b in [('rax', 'eax', 'ax', 'al'), ('rbx', 'ebx', 'bx', 'bl'), ('rcx', 'ecx', 'cx', 'cl'),
                      ('rdx', 'edx', 'dx', 'dl'), ('rsi', 'esi', 'si', 'sil'), ('rdi', 'edi', 'di', 'dil'),
                      ('rbp', 'ebp', 'bp', 'bpl'), ('rsp', 'esp', 'sp', 'spl')]:
    ALIAS.update({d: (full, 32), w: (full, 16), b: (full, 8)})
for i in range(8, 16):
    ALIAS.update({f'r{i}d': (f'r{i}', 32), f'r{i}w': (f'r{i}', 16), f'r{i}b': (f'r{i}', 8)})

CONDITIONS = {'e': 'ne', 'ne': 'e', 'b': 'ae', 'ae': 'b', 'be': 'a', 'a': 'be', 'l': 'ge', 'ge': 'l',
              'le': 'g', 'g': 'le', 's': 'ns', 'ns': 's', 'p': 'np', 'np': 'p'}
SYNONYMS = {'z': 'e', 'nz': 'ne', 'c': 'b', 'nc': 'ae', 'nae': 'b', 'nb': 'ae', 'na': 'be', 'nbe': 'a',
            'nge': 'l', 'nl': 'ge', 'ng': 'le', 'nle': 'g', 'pe': 'p', 'po': 'np'}
NOPS = ('nop', 'nopl', 'nopw', 'endbr64', 'xchg %ax,%ax', 'cs nopw')
# objdump prints a redundant operand-size prefix as `data16` before the instruction it modifies.
# It is stripped and the instruction executed; a bare `data16` is accepted only before a NOP.
PREFIX_DATA16 = 'data16'
LINE = re.compile(r'\s*([0-9a-f]+):\t(.*)$')
TARGET = re.compile(r'^([0-9a-f]+) <(.*)>$')
MEMORY = re.compile(r'^(?:%(fs|gs):)?(-?0x[0-9a-f]+|-?\d+)?(?:\((%\w+)?(?:,(%\w+)(?:,(\d))?)?\))?$')


def condition(cc):
    cc = SYNONYMS.get(cc, cc)
    if cc not in CONDITIONS:
        raise Fail(f'unknown condition {cc}')
    return cc


# The outcomes a comparison can have, and the outcomes each condition code accepts. Integer compares
# distinguish the signed and unsigned order; floating compares (comisd, ucomisd) have an unordered
# outcome. A path assumes conditions only while some outcome remains, so it never takes both edges of
# the same comparison, and a decided comparison (equal or constant operands) does not fork.
INT_WORLDS = frozenset(['eq', 'lt.lt', 'lt.gt', 'gt.lt', 'gt.gt'])
INT_CC = {
    'e': {'eq'}, 'b': {'lt.lt', 'gt.lt'}, 'be': {'eq', 'lt.lt', 'gt.lt'}, 'l': {'lt.lt', 'lt.gt'},
    'le': {'eq', 'lt.lt', 'lt.gt'},
}
FLOAT_WORLDS = frozenset(['lt', 'eq', 'gt', 'un'])
FLOAT_CC = {'e': {'eq', 'un'}, 'b': {'lt', 'un'}, 'be': {'lt', 'eq', 'un'}, 'p': {'un'}}
TEST_WORLDS = frozenset(['zero', 'pos', 'neg'])
TEST_CC = {'e': {'zero'}, 'b': set(), 'be': {'zero'}, 'l': {'neg'}, 'le': {'zero', 'neg'}, 's': {'neg'}}


def accepted(cc, worlds, table):
    if cc in table:
        return frozenset(table[cc])
    negated = CONDITIONS[cc]
    if negated in table:
        return worlds - table[negated]
    return None


def outcomes(flags, cc):
    """(all outcomes, condition table) of a flags node, or None when cc on it is not modelled."""
    model = _outcomes(flags)
    if model is None or accepted(cc, *model) is None:
        return None
    return model


def _outcomes(flags):
    if flags.op.startswith('cmp'):
        return INT_WORLDS, INT_CC
    if flags.op in ('comisd', 'ucomisd'):
        return FLOAT_WORLDS, FLOAT_CC
    if flags.op.startswith('test') or flags.op.startswith('logic') or flags.op == 'zero':
        return TEST_WORLDS, TEST_CC
    return None


def decided(flags, bits):
    """The outcome of a comparison whose operands are known, or None."""
    if flags.op == 'zero':
        return 'zero'
    if flags.op.startswith('cmp') and len(flags.args) == 2:
        a, b = flags.args
        if a is b:
            return 'eq'
        if a.op == 'k' and b.op == 'k':
            x, y = a.args[0] & ((1 << bits) - 1), b.args[0] & ((1 << bits) - 1)
            if x == y:
                return 'eq'
            sx = x - (1 << bits) if x >> (bits - 1) else x
            sy = y - (1 << bits) if y >> (bits - 1) else y
            return f'{"lt" if sx < sy else "gt"}.{"lt" if x < y else "gt"}'
    if flags.op.startswith('test') and all(a.op == 'k' for a in flags.args):
        v = flags.args[0].args[0]
        for a in flags.args[1:]:
            v &= a.args[0]
        v &= (1 << bits) - 1
        return 'zero' if v == 0 else ('neg' if v >> (bits - 1) else 'pos')
    return None


class Ins:
    def __init__(self, addr, text):
        self.addr = addr
        self.data16 = False
        comment = None
        if '#' in text:
            text, comment = text.split('#', 1)
        self.text = re.sub(r'\s+', ' ', text.strip())
        self.comment = comment.strip() if comment else None
        for prefix in ('notrack ', 'bnd '):
            if self.text.startswith(prefix):
                self.text = self.text[len(prefix):]
        while self.text == PREFIX_DATA16 or self.text.startswith(PREFIX_DATA16 + ' '):
            self.data16 = True
            if self.text == PREFIX_DATA16:
                break
            self.text = self.text[len(PREFIX_DATA16) + 1:]
        mnemonic, _, rest = self.text.partition(' ')
        self.mnemonic = mnemonic
        self.operands = split_operands(rest) if rest else []


def split_operands(text):
    out, depth, cur = [], 0, ''
    for ch in text:
        if ch == ',' and depth == 0:
            out.append(cur.strip())
            cur = ''
            continue
        depth += ch == '('
        depth -= ch == ')'
        cur += ch
    out.append(cur.strip())
    return out


def disassemble(binary, function):
    listing = subprocess.run(['objdump', '-d', '-C', '--no-show-raw-insn', f'--disassemble={function}', str(binary)],
                             check=True, capture_output=True, text=True).stdout
    return parse_listing(listing, function)


def parse_listing(listing, function):
    body = []
    for line in listing.splitlines():
        m = LINE.match(line)
        # (bad) is kept, not skipped: executing it fails, so an undecodable instruction on a
        # reachable path can never be ignored.
        if m and m.group(2).strip():
            body.append(Ins(int(m.group(1), 16), m.group(2)))
    if not body:
        raise Fail(f'{function}: not found')
    return body


# ---------------------------------------------------------------------------------------------------
# Symbolic execution

class State:
    def __init__(self):
        self.gpr = {}
        self.xmm = {}
        self.stack = {}
        self.memory = {}
        self.epoch = 0
        self.flags = None
        self.events = None
        self.visits = {}
        self.known = {}

    def copy(self):
        s = State()
        s.gpr, s.xmm, s.stack, s.memory = dict(self.gpr), dict(self.xmm), dict(self.stack), dict(self.memory)
        s.epoch, s.flags, s.events, s.visits = self.epoch, self.flags, self.events, dict(self.visits)
        s.known = dict(self.known)
        return s

    def assume(self, cc, flags):
        """Narrows the outcomes of flags to those cc accepts; False when none remains."""
        model = outcomes(flags, cc)
        if model is None:
            known = self.known.get(flags, frozenset())
            if CONDITIONS[cc] in known:
                return False
            self.known[flags] = known | {cc}
            return True
        worlds, table = model
        bits = int(re.sub(r'\D', '', flags.op) or 64)
        current = self.known.get(flags)
        if current is None:
            fixed = decided(flags, bits)
            current = frozenset([fixed]) if fixed else worlds
        remaining = current & accepted(cc, worlds, table)
        self.known[flags] = remaining
        return bool(remaining)

    def certain(self, cc, flags):
        """True when every remaining outcome of flags satisfies cc (the edge needs no event)."""
        model = outcomes(flags, cc)
        if model is None:
            return cc in self.known.get(flags, frozenset())
        worlds, table = model
        bits = int(re.sub(r'\D', '', flags.op) or 64)
        current = self.known.get(flags)
        if current is None:
            fixed = decided(flags, bits)
            current = frozenset([fixed]) if fixed else worlds
        return current <= accepted(cc, worlds, table)

    def event(self, *ev):
        self.events = (ev, self.events)


def history(st):
    """The state's event cells, newest first (cells are shared with the states it was copied from)."""
    cells = []
    cell = st.events
    while cell is not None:
        cells.append(cell)
        cell = cell[1]
    return cells


def divergence(a, b):
    """(depth of the shared history, a's events since, b's events since) of two states."""
    ca, cb = history(a), history(b)
    shared = {id(c) for c in ca}
    since_b = []
    for c in cb:
        if id(c) in shared:
            break
        since_b.append(c[0])
    else:
        c = None
    since_a = []
    for x in ca:
        if x is c:
            break
        since_a.append(x[0])
    return len(ca) - len(since_a), since_a[::-1], since_b[::-1]


def guard(events):
    """The branch conditions a path assumed since a fork (those inside nested forks excluded)."""
    return node('when', *[node('cond', ev[1], ev[2]) for ev in events if ev[0] == 'if'])


def mergeable(a, b, headers):
    """The merge plan of two states waiting at one instruction, or None.

    They merge when they are in the same iteration of every loop containing the instruction (equal
    visits of each header in headers) and no frame slot holds values of different sizes."""
    if any(a.visits.get(h, 0) != b.visits.get(h, 0) for h in headers):
        return None
    if any(a.stack[o][0] != b.stack[o][0] for o in set(a.stack) & set(b.stack)):
        return None
    depth, da, db = divergence(a, b)
    if not (da or db):
        return None
    return depth, da, db


def merge(a, b, da, db):
    """One state for both paths: each value that differs becomes select(guard of a, a's, b's)."""
    ga, gb = guard(da), guard(db)
    if gb.digest < ga.digest:
        a, b, da, db, ga = b, a, db, da, gb

    def pick(x, y):
        return x if x is y else node('select', ga, x, y)

    st = State()
    for reg in set(a.gpr) | set(b.gpr):
        st.gpr[reg] = pick(a.gpr.get(reg) or node('in', reg), b.gpr.get(reg) or node('in', reg))
    for reg in set(a.xmm) | set(b.xmm):
        default = (node('in', f'{reg}.lo'), node('in', f'{reg}.hi'))
        x, y = a.xmm.get(reg, default), b.xmm.get(reg, default)
        st.xmm[reg] = (pick(x[0], y[0]), pick(x[1], y[1]))
    for off in set(a.stack) | set(b.stack):
        size = (a.stack.get(off) or b.stack[off])[0]
        unset = node(f'frame{size}', k(off))
        st.stack[off] = (size, pick((a.stack.get(off) or (size, unset))[1], (b.stack.get(off) or (size, unset))[1]))
    st.memory = {key: pick(v, b.memory[key]) for key, v in a.memory.items() if key in b.memory}
    effects = any(ev[0] != 'if' for ev in da + db)
    st.epoch = max(a.epoch, b.epoch) + 1 if effects or a.epoch != b.epoch else a.epoch
    if a.flags is b.flags or a.flags is None or b.flags is None:
        st.flags = a.flags if a.flags is b.flags else None
    else:
        st.flags = node('select', ga, a.flags, b.flags)
    shared = {id(c) for c in history(b)}
    st.events = a.events
    while st.events is not None and id(st.events) not in shared:
        st.events = st.events[1]
    if effects:
        # The branches' stores and calls stay in the history, each under its guard.
        st.event('fork', ga, tuple(da), guard(db), tuple(db))
    st.visits = {i: max(a.visits.get(i, 0), b.visits.get(i, 0)) for i in set(a.visits) | set(b.visits)}
    st.known = {f: a.known[f] | b.known[f] for f in set(a.known) & set(b.known)}
    return st


def merge_all(states, headers):
    """Merges the states waiting at one instruction, the most recently forked pair first."""
    states = sorted(states, key=lambda s: tuple(event_digest(c[0]) for c in reversed(history(s))))
    while True:
        best = None
        for x in range(len(states)):
            for y in range(x + 1, len(states)):
                plan = mergeable(states[x], states[y], headers)
                if plan and (best is None or plan[0] > best[0]):
                    best = (plan[0], x, y, plan[1], plan[2])
        if best is None:
            return states
        _, x, y, da, db = best
        merged = merge(states[x], states[y], da, db)
        states = [s for n, s in enumerate(states) if n not in (x, y)] + [merged]
        states.sort(key=lambda s: tuple(event_digest(c[0]) for c in reversed(history(s))))


def stack_offset(addr):
    base, off = split(addr)
    if base is SP:
        return off - (1 << 64) if off >= 1 << 63 else off
    return None


class Machine:
    def __init__(self, elf, function, roles, returns, body, callee_aliases=None):
        self.elf = elf
        self.function = function
        self.roles = roles
        self.returns = returns
        self.body = body
        self.callee_aliases = callee_aliases or {}
        self.index = {ins.addr: i for i, ins in enumerate(body)}
        self.paths = []
        self.flow()

    def flow(self):
        """The control-flow graph: reachability and the natural loops (headers of each instruction)."""
        succ = []
        for i, ins in enumerate(self.body):
            m = ins.mnemonic
            if m == 'ret':
                succ.append([])
            elif m == 'jmp' or (m.startswith('j') and m != 'jmp'):
                t = TARGET.match(ins.operands[0]) if len(ins.operands) == 1 else None
                target = self.index.get(int(t.group(1), 16)) if t else None
                edges = [] if target is None else [target]
                succ.append(edges if m == 'jmp' else [i + 1] + edges)
            elif m == 'call':
                t = TARGET.match(ins.operands[0]) if len(ins.operands) == 1 else None
                name = symbol_name(t.group(2)) if t else ''
                succ.append([] if CALLEES.get(name, {}).get('noreturn') else [i + 1])
            else:
                succ.append([i + 1])
        n = len(self.body)
        succ = [[j for j in s if j < n] for s in succ]
        # Back edges of a depth-first search from the entry; each closes a natural loop.
        pred = [[] for _ in range(n)]
        for i, s in enumerate(succ):
            for j in s:
                pred[j].append(i)
        back, state, stack = [], [0] * n, [(0, iter(succ[0]))]
        state[0] = 1
        while stack:
            i, it = stack[-1]
            j = next(it, None)
            if j is None:
                state[i] = 2
                stack.pop()
            elif state[j] == 1:
                back.append((i, j))
            elif state[j] == 0:
                state[j] = 1
                stack.append((j, iter(succ[j])))
        self.headers = [set() for _ in range(n)]
        for latch, header in back:
            body, todo = {header}, [latch]
            while todo:
                j = todo.pop()
                if j not in body:
                    body.add(j)
                    todo.extend(pred[j])
            for j in body:
                self.headers[j].add(header)
        # within[j]: the instructions from which j is reachable in the same iteration of every loop
        # containing j (without passing one of their headers on the way).
        self.within = []
        for j in range(n):
            seen, todo = set(), list(pred[j])
            while todo:
                x = todo.pop()
                if x in seen or x == j:
                    continue
                seen.add(x)
                if x not in self.headers[j]:
                    todo.extend(pred[x])
            self.within.append(seen)

    def context(self, st, at, j):
        """The iteration of each loop containing j that a state about to run instruction at is in."""
        return tuple(st.visits.get(h, 0) + (h == at) for h in sorted(self.headers[j]))

    def next_key(self, queue):
        """The waiting instruction to run: the first in (visit, address) order that no other waiting
        state can still reach in the same loop iterations, so all paths reach a join before it runs."""
        keys = sorted(queue)
        for key in keys:
            j = key[1]
            mine = {self.context(st, j, j) for st in queue[key]}
            if not any(other[1] in self.within[j] and self.context(t, other[1], j) in mine
                       for other in keys if other != key for t in queue[other]):
                return key
        raise Fail(f'{self.function}: no waiting state can run first')

    # Operands ----------------------------------------------------------------------------------------

    def gpr_read(self, st, name):
        full, w = ALIAS[name]
        value = st.gpr.get(full) or node('in', full)
        if w == 32:
            return lo32(value)
        if w < 32:
            return value if value.op == 'k' and value.args[0] < 1 << w else node(f'lo{w}', value)
        return value

    def gpr_write(self, st, name, value):
        full, w = ALIAS[name]
        if w == 32:
            value = lo32(value)
        elif w < 32:
            raise Fail(f'partial register write {name}')
        st.gpr[full] = value

    def xmm_read(self, st, name):
        return st.xmm.get(name) or (node('in', f'{name}.lo'), node('in', f'{name}.hi'))

    def address(self, st, ins, text):
        m = MEMORY.match(text)
        if not m:
            raise Fail(f'operand {text}')
        segment, disp, base, index, scale = m.groups()
        disp = int(disp, 0) if disp else 0
        if segment:
            if base or index:
                raise Fail(f'segment addressing {text}')
            return ('seg', segment, disp)
        if base == '%rip':
            target = re.match(r'([0-9a-f]+)(?: <(.*)>)?$', ins.comment or '')
            if not target:
                raise Fail(f'{ins.text}: no RIP target')
            return ('abs', int(target.group(1), 16), target.group(2))
        addr = k(disp)
        if base:
            addr = iadd(self.gpr_read(st, base[1:]), addr)
        if index:
            v = self.gpr_read(st, index[1:])
            for _ in range(int(scale or 1).bit_length() - 1):
                v = iadd(v, v)
            addr = iadd(addr, v)
        return ('node', addr)

    def load(self, st, where, size):
        kind = where[0]
        if kind == 'seg':
            if where[1:] != ('fs', 0x28):
                raise Fail(f'segment load {where}')
            return node('canary')
        if kind == 'abs':
            addr, symbol = where[1], where[2]
            if self.elf.writable(addr):
                key = ('sym', symbol, size)
                if key in st.memory:
                    return st.memory[key]
                return node(f'ld{size}', node('sym', symbol_name(symbol)), k(st.epoch))
            return k(int.from_bytes(self.elf.read(addr, size), 'little'))
        addr = where[1]
        off = stack_offset(addr)
        if off is not None:
            slot = st.stack.get(off)
            if slot is None:
                return node(f'frame{size}', k(off))
            if slot[0] != size:
                raise Fail(f'stack slot {off:#x} stored with {slot[0]} bytes, loaded with {size}')
            return slot[1]
        key = (addr, size)
        if key in st.memory:
            return st.memory[key]
        return node(f'ld{size}', addr, k(st.epoch))

    def store(self, st, where, size, value):
        if where[0] == 'seg':
            raise Fail('segment store')
        if where[0] == 'abs':
            if not self.elf.writable(where[1]):
                raise Fail(f'store to read-only {where[1]:#x}')
            symbol = node('sym', symbol_name(where[2]))
            st.memory = {('sym', where[2], size): value}
            st.event('store', size, symbol, value)
            st.epoch += 1
            return
        addr = where[1]
        off = stack_offset(addr)
        if off is not None:
            for o in [o for o, (s, _) in st.stack.items() if o < off + size and off < o + s]:
                del st.stack[o]
            st.stack[off] = (size, value)
            return
        st.memory = {(addr, size): value}
        st.event('store', size, addr, value)
        st.epoch += 1

    def load_xmm(self, st, where, size):
        if size == 16:
            lo = self.load(st, where, 8)
            if where[0] == 'node':
                hi = self.load(st, ('node', iadd(where[1], k(8))), 8)
            elif where[0] == 'abs':
                hi = self.load(st, ('abs', where[1] + 8, where[2]), 8)
            else:
                raise Fail('16-byte segment load')
            return lo, hi
        return self.load(st, where, size), ZERO

    def store_xmm(self, st, where, size, lanes):
        if size == 16 and where[0] == 'node' and stack_offset(where[1]) is None:
            # One event for a whole vector store outside the frame.
            addr = where[1]
            st.memory = {(addr, 8): lanes[0], (iadd(addr, k(8)), 8): lanes[1]}
            st.event('store', 16, addr, lanes[0], lanes[1])
            st.epoch += 1
            return
        self.store(st, where, 8, lanes[0])
        if size == 16:
            if where[0] != 'node':
                raise Fail('16-byte store outside the frame')
            self.store(st, ('node', iadd(where[1], k(8))), 8, lanes[1])

    def operand(self, st, ins, text, size):
        """Integer operand value."""
        if text.startswith('$'):
            return k(int(text[1:], 0))
        if text.startswith('%') and text[1:] in ALIAS:
            return self.gpr_read(st, text[1:])
        return self.load(st, self.address(st, ins, text), size)

    def xmm_source(self, st, ins, text, size):
        if text.startswith('%xmm'):
            return self.xmm_read(st, text[1:])
        return self.load_xmm(st, self.address(st, ins, text), size)

    # Execution -------------------------------------------------------------------------------------

    def run(self):
        st = State()
        for reg, role in self.roles.items():
            if reg.startswith('xmm'):
                st.xmm[reg] = (node('arg', role), node('in', f'{reg}.hi'))
            else:
                st.gpr[reg] = node('arg', role)
        st.gpr['rsp'] = SP
        # States wait at their next instruction; the lowest address runs first, so in forward code
        # every path reaching a join arrives before the join executes and can be merged there.
        # A state about to run an instruction again waits until no state runs one for the first time,
        # so all paths of a loop iteration reach its latch (and merge there) before the next starts.
        queue = {}
        queue[(0, 0)] = [st]
        while queue:
            key = self.next_key(queue)
            i = key[1]
            if i >= len(self.body):
                raise Fail(f'{self.function}: runs off the end')
            for st in merge_all(queue.pop(key), self.headers[i]):
                count = st.visits.get(i, 0) + 1
                if count > VISITS:
                    st.event('bound')
                    self.finish(st)
                    continue
                st.visits[i] = count
                work = []
                nxt = self.step(st, self.body[i], i, work)
                if nxt is not None:
                    work.append((nxt, st))
                for j, s in work:
                    queue.setdefault((s.visits.get(j, 0), j), []).append(s)
            if len(self.paths) > MAX_PATHS:
                raise Fail(f'{self.function}: more than {MAX_PATHS} paths')
        return self.paths

    def finish(self, st):
        events = []
        e = st.events
        while e is not None:
            events.append(e[0])
            e = e[1]
        events.reverse()
        self.paths.append(events)

    def target(self, ins):
        m = TARGET.match(ins.operands[0]) if len(ins.operands) == 1 else None
        if not m:
            raise Fail(f'{ins.text}: indirect branch')
        addr = int(m.group(1), 16)
        return addr, m.group(2)

    def step(self, st, ins, i, work):
        m, ops = ins.mnemonic, ins.operands
        if m == '(bad)':
            raise Fail(f'{ins.addr:#x}: undecodable instruction')
        if ins.text == PREFIX_DATA16:
            nxt = self.body[i + 1] if i + 1 < len(self.body) else None
            if nxt is None or not (nxt.text.startswith(NOPS) or nxt.mnemonic in NOPS):
                raise Fail(f'{ins.addr:#x}: data16 prefix before a non-NOP instruction')
            return i + 1
        if ins.text.startswith(NOPS) or m in NOPS:
            return i + 1
        if m == 'ret':
            if self.returns == 'xmm0':
                st.event('ret', self.xmm_read(st, 'xmm0')[0])
            elif self.returns:
                st.event('ret', self.gpr_read(st, self.returns))
            else:
                st.event('ret')
            self.finish(st)
            return None
        if m == 'int3':
            st.event('trap')
            return i + 1
        if m == 'jmp':
            addr, _ = self.target(ins)
            if addr not in self.index:
                raise Fail(f'{ins.text}: jump out of the function')
            return self.index[addr]
        if m.startswith('j'):
            cc = condition(m[1:])
            addr, _ = self.target(ins)
            if addr not in self.index:
                raise Fail(f'{ins.text}: branch out of the function')
            if st.flags is None:
                raise Fail(f'{ins.text}: no flags')
            flags, negated = st.flags, CONDITIONS[cc]
            if st.certain(cc, flags):
                return self.index[addr]
            if st.certain(negated, flags):
                return i + 1
            taken = st.copy()
            if taken.assume(cc, flags):
                taken.event('if', cc, flags)
                work.append((self.index[addr], taken))
            if not st.assume(negated, flags):
                return None
            st.event('if', negated, flags)
            return i + 1
        if m == 'call':
            return self.call(st, ins, i)
        if self.sse(st, ins, m, ops):
            return i + 1
        self.integer(st, ins, m, ops)
        return i + 1

    def call(self, st, ins, i):
        _, name = self.target(ins)
        name = symbol_name(name)
        name = self.callee_aliases.get(name, name)
        spec = CALLEES.get(name)
        if spec is None:
            raise Fail(f'{self.function}: unknown callee {name}')
        args, outputs = [], []
        ints = iter(INT_ARGS)
        floats = iter(f'xmm{n}' for n in range(8))
        for kind in spec['args']:
            if kind == 'f':
                args.append(self.xmm_read(st, next(floats))[0])
                continue
            reg = next(ints)
            value = self.gpr_read(st, reg)
            if kind == 'i':
                args.append(value)
            elif kind == 'i32':
                args.append(lo32(value))
            elif kind in ('p8', 'io8'):
                args.append(self.load(st, ('node', value), 8))
            if kind in ('o8', 'o16', 'io8'):
                outputs.append((value, 16 if kind == 'o16' else 8))
        if spec.get('mem'):
            args.append(node('epoch', st.epoch))
        call = node('call', name, *args)
        st.event('call', call)
        st.epoch += 1
        st.memory = {}
        for reg in CALLER_SAVED:
            st.gpr[reg] = CLOBBERED
        for n in range(16):
            st.xmm[f'xmm{n}'] = (CLOBBERED, CLOBBERED)
        for n, (where, size) in enumerate(outputs):
            if stack_offset(where) is None:
                raise Fail(f'{name}: output outside the frame')
            if size == 16:
                self.store_xmm(st, ('node', where), 16, (node('out', call, k(n), ZERO), node('out', call, k(n), k(8))))
            else:
                self.store(st, ('node', where), 8, node('out', call, k(n), ZERO))
        if spec['ret'] == 'i':
            st.gpr['rax'] = node('ret', call)
        elif spec['ret'] == 'f':
            st.xmm['xmm0'] = (node('ret', call), CLOBBERED)
        if spec.get('noreturn'):
            self.finish(st)
            return None
        return i + 1

    FP = {'add': 'fadd', 'sub': 'fsub', 'mul': 'fmul', 'div': 'fdiv'}

    def sse(self, st, ins, m, ops):
        """Executes an SSE instruction; returns False for anything else."""
        dst = ops[-1] if ops else ''
        if m in ('movsd', 'movq') and len(ops) == 2 and ('%xmm' in ops[0] or '%xmm' in ops[1]):
            src = ops[0]
            if dst.startswith('%xmm') and src.startswith('%xmm'):
                lo = self.xmm_read(st, src[1:])[0]
                st.xmm[dst[1:]] = (lo, self.xmm_read(st, dst[1:])[1]) if m == 'movsd' else (lo, ZERO)
            elif dst.startswith('%xmm'):
                lo = self.operand(st, ins, src, 8) if src.startswith('%') else self.load(st, self.address(st, ins, src), 8)
                st.xmm[dst[1:]] = (lo, ZERO)
            elif dst.startswith('%'):
                self.gpr_write(st, dst[1:], self.xmm_read(st, src[1:])[0])
            else:
                self.store(st, self.address(st, ins, dst), 8, self.xmm_read(st, src[1:])[0])
            return True
        if m in ('movapd', 'movupd', 'movaps', 'movups', 'movdqa', 'movdqu'):
            if dst.startswith('%xmm'):
                st.xmm[dst[1:]] = self.xmm_source(st, ins, ops[0], 16)
            else:
                self.store_xmm(st, self.address(st, ins, dst), 16, self.xmm_read(st, ops[0][1:]))
            return True
        base = m[:-2]
        if base in self.FP and m[-2:] in ('sd', 'pd'):
            a = self.xmm_read(st, dst[1:])
            b = self.xmm_source(st, ins, ops[0], 8 if m.endswith('sd') else 16)
            op = self.FP[base]
            if m.endswith('sd'):
                st.xmm[dst[1:]] = (node(op, a[0], b[0]), a[1])
            else:
                st.xmm[dst[1:]] = (node(op, a[0], b[0]), node(op, a[1], b[1]))
            return True
        if m == 'sqrtsd':
            b = self.xmm_source(st, ins, ops[0], 8)
            st.xmm[dst[1:]] = (node('fsqrt', b[0]), self.xmm_read(st, dst[1:])[1])
            return True
        if m == 'unpcklpd':
            a = self.xmm_read(st, dst[1:])
            b = self.xmm_source(st, ins, ops[0], 16)
            st.xmm[dst[1:]] = (a[0], b[0])
            return True
        if m in ('pxor', 'xorpd', 'xorps', 'andpd', 'andps', 'andnpd', 'andnps', 'orpd', 'orps'):
            if m in ('pxor', 'xorpd', 'xorps') and ops[0] == dst:
                st.xmm[dst[1:]] = (ZERO, ZERO)
                return True
            op = {'p': 'bxor', 'x': 'bxor', 'a': 'band', 'o': 'bor'}[m[0]]
            if m.startswith('andn'):
                op = 'bandn'
            a = self.xmm_read(st, dst[1:])
            b = self.xmm_source(st, ins, ops[0], 16)
            st.xmm[dst[1:]] = (node(op, a[0], b[0]), node(op, a[1], b[1]))
            return True
        if m in ('comisd', 'ucomisd'):
            a = self.xmm_read(st, dst[1:])
            b = self.xmm_source(st, ins, ops[0], 8)
            st.flags = node(m, a[0], b[0])
            return True
        cmp = re.match(r'cmp(eq|lt|le|unord|neq|nlt|nle|ord)sd$', m)
        if cmp:
            a = self.xmm_read(st, dst[1:])
            b = self.xmm_source(st, ins, ops[0], 8)
            st.xmm[dst[1:]] = (node('fcmp' + cmp.group(1), a[0], b[0]), a[1])
            return True
        if m in ('cvttsd2si', 'cvtsd2si'):
            lo = self.xmm_source(st, ins, ops[0], 8)[0]
            bits = ALIAS[dst[1:]][1]
            self.gpr_write(st, dst[1:], node(f'{"cvtt" if m == "cvttsd2si" else "cvts"}{bits}', lo))
            return True
        if m in ('cvtsi2sd', 'cvtsi2sdl', 'cvtsi2sdq'):
            src = ops[0]
            bits = ALIAS[src[1:]][1] if src.startswith('%') else (64 if m.endswith('q') else 32)
            value = self.operand(st, ins, src, bits // 8)
            st.xmm[dst[1:]] = (node(f'cvt{bits}', value), self.xmm_read(st, dst[1:])[1])
            return True
        if m.endswith(('sd', 'pd', 'ps', 'ss')) or '%xmm' in ins.text:
            raise Fail(f'unsupported instruction {ins.text}')
        return False

    INTEGER = ('mov', 'movabs', 'add', 'sub', 'xor', 'and', 'or', 'cmp', 'test', 'shl', 'shr', 'sar', 'sal')
    SUFFIX = {'b': 1, 'w': 2, 'l': 4, 'q': 8}

    @classmethod
    def size_of(cls, ins, ops, m):
        for o in ops:
            if o.startswith('%') and o[1:] in ALIAS:
                return ALIAS[o[1:]][1] // 8
        if m not in cls.INTEGER and m[-1] in cls.SUFFIX:
            return cls.SUFFIX[m[-1]]
        raise Fail(f'operand size of {ins.text}')

    def integer(self, st, ins, m, ops):
        base = m
        if m not in self.INTEGER and m[-1] in self.SUFFIX and m[:-1] in self.INTEGER:
            base = m[:-1]
        if m == 'push':
            value = self.operand(st, ins, ops[0], 8)
            st.gpr['rsp'] = iadd(st.gpr['rsp'], k(-8))
            self.store(st, ('node', st.gpr['rsp']), 8, value)
            return
        if m == 'pop':
            value = self.load(st, ('node', st.gpr['rsp']), 8)
            st.gpr['rsp'] = iadd(st.gpr['rsp'], k(8))
            self.gpr_write(st, ops[0][1:], value)
            return
        if m == 'lea':
            where = self.address(st, ins, ops[0])
            if where[0] == 'abs':
                addr = where[1]
                value = (node('str', os_basename(self.elf.string(addr))) if not self.elf.writable(addr)
                         else node('addr', symbol_name(where[2])))
            elif where[0] == 'node':
                value = where[1]
            else:
                raise Fail(ins.text)
            self.gpr_write(st, ops[1][1:], value)
            return
        if base in ('mov', 'movabs'):
            size = self.size_of(ins, ops, m)
            value = self.operand(st, ins, ops[0], size)
            if ops[1].startswith('%'):
                self.gpr_write(st, ops[1][1:], value)
            else:
                self.store(st, self.address(st, ins, ops[1]), size, value)
            return
        if base in ('add', 'sub', 'xor', 'and', 'or', 'cmp', 'test'):
            size = self.size_of(ins, ops, m)
            bits = size * 8
            a = self.operand(st, ins, ops[1], size)
            b = self.operand(st, ins, ops[0], size)
            if base == 'cmp':
                st.flags = node(f'cmp{bits}', a, b)
                return
            if base == 'test':
                st.flags = node(f'test{bits}', *sorted([a, b], key=lambda n: n.digest)) if a is not b else node(f'test{bits}', a)
                return
            if base == 'add':
                result = iadd(a, b)
                st.flags = node(f'addflags{bits}', a, b)
            elif base == 'sub':
                result = isub(a, b)
                st.flags = node(f'cmp{bits}', a, b)
            elif base == 'xor' and ops[0] == ops[1]:
                result = ZERO
                st.flags = node('zero')
            else:
                result = node(f'i{base}', *sorted([a, b], key=lambda n: n.digest))
                st.flags = node(f'logic{bits}', result)
            if bits == 32 and result.op != 'k':
                result = node(f'{base}32', result) if not width32(result) else result
            elif bits == 32:
                result = k(result.args[0] & 0xffffffff)
            elif bits < 32:
                raise Fail(f'partial register arithmetic {ins.text}')
            if ops[1].startswith('%'):
                self.gpr_write(st, ops[1][1:], result)
            else:
                self.store(st, self.address(st, ins, ops[1]), size, result)
            return
        if base in ('shl', 'shr', 'sar', 'sal'):
            amount = int(ops[0][1:], 0) if len(ops) == 2 else 1
            reg = ops[-1][1:]
            bits = ALIAS[reg][1]
            v = self.gpr_read(st, reg)
            if v.op == 'k' and base in ('shl', 'sal', 'shr'):
                n = v.args[0]
                result = k(n << amount if base != 'shr' else n >> amount)
            else:
                result = node(f'{base}{bits}', v, k(amount))
            st.flags = node(f'shiftflags{bits}', result)
            self.gpr_write(st, reg, result)
            return
        if m.startswith('cmov'):
            cc = condition(m[4:])
            size = self.size_of(ins, ops, m)
            a = self.operand(st, ins, ops[0], size)
            b = self.gpr_read(st, ops[1][1:])
            self.gpr_write(st, ops[1][1:], node('select', cc, st.flags, a, b))
            return
        raise Fail(f'unsupported instruction {ins.text}')


def symbol_name(text):
    """A symbol without its PLT or version suffix (which objdump versions spell differently)."""
    if not text:
        raise Fail('RIP-relative operand without a symbol')
    return re.sub(r'@.*$', '', text)


def os_basename(text):
    return text.rsplit('/', 1)[-1] if '/' in text else text


# ---------------------------------------------------------------------------------------------------
# Record

def leaf(n):
    if n.op == 'k':
        return hex(n.args[0])
    if n.op in ('arg', 'in'):
        return f'{n.op}.{n.args[0]}'
    if n.op in ('sym', 'addr'):
        return f'&{n.args[0]}' if n.op == 'addr' else n.args[0]
    if n.op == 'str':
        return '"' + n.args[0].encode('unicode_escape').decode() + '"'
    if n.op == 'epoch':
        return f'@m{n.args[0]}'
    if n.op in ('sp', 'canary', 'clobbered', 'zero'):
        return n.op
    return None


class Printer:
    def __init__(self):
        self.ids = {}
        self.lines = []

    def ref(self, n):
        text = leaf(n)
        if text is not None:
            return text
        if n.op == '+':
            off = n.args[1].args[0]
            sign = '-' if off >= 1 << 63 else '+'
            return f'{self.ref(n.args[0])}{sign}{(-off) & MASK if sign == "-" else off:#x}'
        if re.fullmatch(r'ld\d+', n.op):
            return f'{n.op}({self.ref(n.args[0])}@m{n.args[1].args[0]})'
        if re.fullmatch(r'frame\d+', n.op):
            off = n.args[0].args[0]
            return f'{n.op}(sp{"-" if off >= 1 << 63 else "+"}{abs(off - (1 << 64) if off >= 1 << 63 else off):#x})'
        if n in self.ids:
            return self.ids[n]
        args = [a if isinstance(a, str) else self.ref(a) for a in n.args]
        if n.op == 'call':
            text = f'call {args[0]}(' + ', '.join(args[1:]) + ')'
        elif n.op == 'out':
            text = f'out({args[0]}, {args[1]}, {args[2]})'
        else:
            text = f'{n.op}(' + ', '.join(args) + ')'
        name = f'n{len(self.ids) + 1}'
        self.ids[n] = name
        self.lines.append(f'{name} = {text}')
        return name


def event_digest(ev):
    h = hashlib.sha1()
    for part in ev:
        if isinstance(part, Node):
            h.update(part.digest)
        elif isinstance(part, tuple):
            h.update(b'(')
            for inner in part:
                h.update(event_digest(inner))
            h.update(b')')
        else:
            h.update(repr(part).encode())
        h.update(b'|')
    return h.digest()


def render(function, paths):
    keyed = {}
    for events in paths:
        key = tuple(event_digest(e) for e in events)
        keyed.setdefault(key, events)
    ordered = [keyed[key] for key in sorted(keyed)]
    printer = Printer()
    blocks = []
    def emit(lines, events, indent):
        pad = '  ' * indent
        for ev in events:
            kind = ev[0]
            if kind == 'if':
                lines.append(f'{pad}if {ev[1]} {printer.ref(ev[2])}')
            elif kind == 'store':
                values = ', '.join(printer.ref(v) for v in ev[3:])
                lines.append(f'{pad}store{ev[1]} [{printer.ref(ev[2])}] = {values}')
            elif kind == 'call':
                lines.append(f'{pad}{printer.ref(ev[1])} called')
            elif kind == 'ret':
                lines.append(f'{pad}ret' + (f' {printer.ref(ev[1])}' if len(ev) > 1 else ''))
            elif kind == 'fork':
                for g, branch in ((ev[1], ev[2]), (ev[3], ev[4])):
                    lines.append(f'{pad}when {printer.ref(g)}:')
                    emit(lines, branch, indent + 1)
                lines.append(f'{pad}joined')
            else:
                lines.append(f'{pad}{kind}')

    for number, events in enumerate(ordered, 1):
        lines = [f'-- path {number}']
        emit(lines, events, 0)
        blocks.append(lines)
    out = [f'== {function}', f'paths {len(ordered)}']
    out.extend(printer.lines)
    for lines in blocks:
        out.extend(lines)
    return out


def allocation_aliases(binary, bodies):
    """Verify p006's unarmed forwarding path before interpreting it as operator new.

    The p006 harness arms failure only inside its scoped Clone probe, with native
    continuation checks protecting disarming. Bezier requests do not arm it. Bind
    the initial false BSS flag and every instruction on the unarmed path: only a
    byte comparison and conditional branch may precede the real allocator tail
    jump. In particular no argument register, FP register or memory is changed.
    Unknown wrappers and any changed forwarding path remain failures.
    """
    if not any(ins.mnemonic == 'call' and len(ins.operands) == 1
               and (target := TARGET.fullmatch(ins.operands[0]))
               and target.group(2) == '__wrap__Znwm'
               for body in bodies.values() for ins in body):
        return {}
    body = [ins for ins in disassemble(binary, '__wrap__Znwm')
            if not (ins.text.startswith(NOPS) or ins.mnemonic in NOPS)]
    if len(body) != 3:
        raise Fail('allocator wrapper: changed forwarding path')
    check, branch, forward = body
    flag = TARGET.fullmatch(check.comment or '')
    cold = TARGET.fullmatch(branch.operands[0]) if len(branch.operands) == 1 else None
    real = TARGET.fullmatch(forward.operands[0]) if len(forward.operands) == 1 else None
    if (check.mnemonic != 'cmpb' or len(check.operands) != 2
            or check.operands[0] not in ('$0', '$0x0')
            or not re.fullmatch(r'-?0x[0-9a-f]+\(%rip\)', check.operands[1])
            or flag is None or flag.group(2) != 'shape_basic_allocation::fail'
            or branch.mnemonic != 'jne' or cold is None or cold.group(2) != '__wrap__Znwm.cold'
            or forward.mnemonic != 'jmp' or real is None
            or real.group(2) not in ('operator new(unsigned long)', 'operator new(unsigned long)@plt')):
        raise Fail('allocator wrapper: unverified flag or real allocator forwarding')
    # BSS is initialized to zero by the loader. A different initial state or
    # storage section needs a new derivation rather than an implicit assumption.
    section = Elf(binary).section(int(flag.group(1), 16))
    if section[1] != 8 or not section[2] & 1:
        raise Fail('allocator wrapper: failure flag is not initially false BSS')
    return {'__wrap__Znwm': 'operator new(unsigned long)'}


def analyse(binary, shift=0, listings=None):
    elf = Elf(binary, shift)
    bodies = {function: parse_listing(listings[function], function) if listings
              else disassemble(binary, function) for function, _, _ in FUNCTIONS}
    aliases = allocation_aliases(binary, bodies)
    out = []
    for function, roles, returns in FUNCTIONS:
        out.extend(render(function, Machine(elf, function, roles, returns, bodies[function], aliases).run()))
    return '\n'.join(out) + '\n'


def compare(text, label):
    expected = RECORD.read_text(encoding='utf-8').replace('\r\n', '\n')
    if text == expected:
        return None
    diff = difflib.unified_diff(expected.splitlines(), text.splitlines(), 'recorded', label, lineterm='')
    return '\n'.join(list(diff)[:200])


# ---------------------------------------------------------------------------------------------------
# Self-test on mutated copies

def find(binary, function, pattern, occurrence=0):
    body = disassemble(binary, function)
    hits = [i for i, ins in enumerate(body) if re.fullmatch(pattern, ins.text)]
    if len(hits) <= occurrence:
        raise Fail(f'self-test: {pattern!r} not found in {function}')
    return body, hits[occurrence]


def file_offset(elf, addr):
    name, _, _, base, offset, _ = elf.section(addr)
    return offset + addr - base


def patch(data, elf, addr, expected, replacement):
    at = file_offset(elf, addr)
    if bytes(data[at:at + len(expected)]) != expected:
        raise Fail(f'self-test: unexpected bytes at {addr:#x}: {bytes(data[at:at + len(expected)]).hex()}')
    data[at:at + len(replacement)] = replacement


def mutate_p1_to_p2(binary, elf, data):
    """eval, four points: movupd 0x10(%rcx) (P1) becomes movupd 0x20(%rcx) (P2)."""
    body, i = find(binary, 'BEZIER_POLY::eval(double)', r'movupd 0x10\(%rcx\),%xmm\d')
    ins = body[i]
    reg = int(ins.operands[1][4:])
    patch(data, elf, ins.addr, bytes([0x66, 0x0f, 0x10, 0x41 | reg << 3, 0x10]),
          bytes([0x66, 0x0f, 0x10, 0x41 | reg << 3, 0x20]))


def mutate_allocator_branch(binary, elf, data):
    body, i = find(binary, '__wrap__Znwm', r'jne .*')
    patch(data, elf, body[i].addr, bytes.fromhex('0f85'), bytes.fromhex('0f84'))


def mutate_allocator_target(binary, elf, data):
    body, i = find(binary, '__wrap__Znwm', r'jmp .*')
    at = file_offset(elf, body[i].addr)
    if data[at] != 0xe9:
        raise Fail('self-test: allocator forwarding is not a direct near jump')
    offset = struct.unpack_from('<i', data, at + 1)[0]
    struct.pack_into('<i', data, at + 1, offset + 1)


def mutate_centre_order(binary, elf, data):
    """Ellipse: movupd (%rbx),%xmm6 ... addpd 0x100(%rsp),%xmm6 becomes
    movapd 0x100(%rsp),%xmm6 ... addpd (%rbx),%xmm6 (point + Center); the instructions between
    keep their bytes."""
    body, i = find(binary, ELLIPSE_D, r'movupd \(%rbx\),%xmm6')
    j = next(n for n in range(i + 1, len(body)) if body[n].mnemonic == 'addpd')
    if body[j].text != 'addpd 0x100(%rsp),%xmm6':
        raise Fail(f'self-test: unexpected {body[j].text}')
    start, end = body[i].addr, body[j + 1].addr
    at = file_offset(elf, start)
    old = bytes(data[at:at + end - start])
    load, add = bytes.fromhex('660f1033'), bytes.fromhex('660f58b42400010000')
    if not (old.startswith(load) and old.endswith(add)):
        raise Fail(f'self-test: unexpected bytes {old.hex()}')
    middle = old[len(load):-len(add)]
    data[at:at + len(old)] = bytes.fromhex('660f28b42400010000') + middle + bytes.fromhex('660f5833')


def mutate_data16_store(binary, elf, data):
    """eval: the cubic return `ret` and its padding (c3 0f 1f 44 00 00) become
    `data16 movsd %xmm1,(%rdi)` + `ret` (66 f2 0f 11 0f c3), a real SSE store that overwrites the
    returned x coordinate with the last cubic term."""
    body = disassemble(binary, 'BEZIER_POLY::eval(double)')
    for n, ins in enumerate(body[1:], 1):
        if ins.mnemonic != 'ret' or body[n - 1].text != 'movups %xmm0,(%rdi)':
            continue
        at = file_offset(elf, ins.addr)
        if bytes(data[at:at + 6]) == bytes.fromhex('c30f1f440000'):
            data[at:at + 6] = bytes.fromhex('66f20f110fc3')
            return
    raise Fail('self-test: no cubic eval return followed by a 5-byte NOP')


def check_prefix_parsing():
    """data16 is a prefix of the instruction it precedes, not a no-op."""
    store = Ins(0, 'data16 movsd %xmm1,(%rdi)')
    padding = Ins(0, 'data16 cs nopw 0x0(%rax,%rax,1)')
    bare = Ins(0, 'data16')
    ok = (store.mnemonic == 'movsd' and store.operands == ['%xmm1', '(%rdi)'] and store.data16
          and padding.text.startswith(NOPS) and bare.text == PREFIX_DATA16)
    return [('data16 parsed as a prefix (store executed, padding a NOP)', ok, True, None)]


def mutate_swap_registers(binary, elf, data):
    """thirdControlPointDeviation: exchange %xmm5 and %xmm6 in every instruction (both temporaries)."""
    body = disassemble(binary, 'BEZIER_POLY::thirdControlPointDeviation()')
    swap = {5: 6, 6: 5}
    for n, ins in enumerate(body[:-1]):
        if '%xmm5' not in ins.text and '%xmm6' not in ins.text:
            continue
        at = file_offset(elf, ins.addr)
        raw = bytes(data[at:body[n + 1].addr - ins.addr + at])
        if raw[0] not in (0x66, 0xf2, 0xf3) or raw[1] != 0x0f:
            raise Fail(f'self-test: cannot re-encode {ins.text} ({raw.hex()})')
        modrm = raw[3]
        reg, rm = modrm >> 3 & 7, modrm & 7
        reg = swap.get(reg, reg)
        if modrm >> 6 == 3:
            rm = swap.get(rm, rm)
        data[at + 3] = modrm & 0xc0 | reg << 3 | rm


def relocated_listings(binary, shift):
    """Every function's listing with every address moved by shift (layout)."""
    out = {}
    for function, _, _ in FUNCTIONS:
        listing = subprocess.run(['objdump', '-d', '-C', '--no-show-raw-insn', f'--disassemble={function}',
                                  str(binary)], check=True, capture_output=True, text=True).stdout
        moved = []
        for line in listing.splitlines():
            m = LINE.match(line)
            if not m:
                continue
            code, hash_, comment = m.group(2).partition('#')
            code = re.sub(r'\b([0-9a-f]{5,}) <', lambda g: f'{int(g.group(1), 16) + shift:x} <', code)
            comment = re.sub(r'^ ([0-9a-f]+)\b', lambda g: f' {int(g.group(1), 16) + shift:x}', comment)
            text = code + hash_ + comment
            moved.append(f'  {int(m.group(1), 16) + shift:x}:\t{text}')
        out[function] = '\n'.join(moved)
    return out


def self_test(binary):
    elf = Elf(binary)
    genuine = analyse(binary)
    if compare(genuine, str(binary)) is not None:
        raise SystemExit('self-test: the given binary does not match the record')
    results = check_prefix_parsing()
    mutations = [('P1 load made a P2 load in eval', mutate_p1_to_p2, False),
                                         ('Center + point made point + Center', mutate_centre_order, False),
                                         ('xmm5 and xmm6 exchanged in thirdControlPointDeviation',
                                          mutate_swap_registers, True),
                                         ('data16 movsd store inserted before the cubic eval return',
                                          mutate_data16_store, False)]
    if allocation_aliases(binary, {f: disassemble(binary, f) for f, _, _ in FUNCTIONS}):
        mutations += [('allocator arm branch inverted', mutate_allocator_branch, False),
                      ('allocator tail jump enters the real allocator at byte one',
                       mutate_allocator_target, False)]
    with tempfile.TemporaryDirectory() as tmp:
        for name, mutate, must_match in mutations:
            copy = Path(tmp) / 'kicad-oracle'
            shutil.copyfile(binary, copy)
            data = bytearray(copy.read_bytes())
            mutate(copy, elf, data)
            copy.write_bytes(data)
            if subprocess.run(['objdump', '-d', str(copy)], capture_output=True).returncode:
                raise SystemExit(f'self-test: {name}: objdump failed')
            try:
                diff = compare(analyse(copy), name)
            except Fail as error:
                diff = f'analysis failed: {error}'
            results.append((name, diff is None, must_match, diff))
    shift = 0x123000
    moved = analyse(binary, shift, relocated_listings(binary, shift))
    results.append((f'every address moved by {shift:#x}', compare(moved, 'moved') is None, True, None))
    failed = False
    for name, matched, must_match, diff in results:
        ok = matched == must_match
        failed |= not ok
        verdict = 'matches' if matched else 'rejected'
        print(f'{"ok" if ok else "FAIL"}: {name}: {verdict}')
        if not matched and diff:
            print('\n'.join('    ' + line for line in diff.splitlines()[:12]))
    if failed:
        raise SystemExit('self-test failed')
    print(f'self-test: {len(results)} mutations classified as expected')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('binary')
    parser.add_argument('--write', action='store_true', help='record the binary (reviewed derivation only)')
    parser.add_argument('--self-test', action='store_true', help='check the guard on mutated copies')
    args = parser.parse_args()
    try:
        if args.self_test:
            self_test(args.binary)
            return
        text = analyse(args.binary)
    except Fail as error:
        raise SystemExit(f'cannot analyse the bound sites: {error}; re-derive the order') from None
    if args.write:
        RECORD.write_bytes(text.encode())
        print(f'recorded {text.count(chr(10))} lines')
        return
    diff = compare(text, args.binary)
    if diff is not None:
        print(diff)
        raise SystemExit('the oracle computes the bound sites differently; re-derive the order')
    print(f'{len(FUNCTIONS)} bound functions match the recorded provenance')


if __name__ == '__main__':
    main()
