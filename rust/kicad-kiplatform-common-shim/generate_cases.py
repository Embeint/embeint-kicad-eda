#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed public corpus and refusal controls for libs.kiplatform.os.common.application.ui.p001.

Writes port/cases/<unit>.jsonl (requests only: an operation, its arguments and the host script
the scripted host and the C++ oracle's fakes answer from) and
port/oracle/fixtures/kiplatform-os-common-ui-p001-controls.jsonl (requests both adapters must
refuse, with the expected refusal). The 42 controls are of three kinds: 29 malformed requests
and host scripts, 7 host replies no real call can give, and 6 harness limits, inputs a real
system can produce that the shared unix host bounds (4 request sizes, the 4096-byte host
payload bound MAX_BYTES and the 256-reply script queue MAX_REPLIES). A harness limit says
nothing about the reference and is not undefined-input coverage. The case and control names
are unchanged by that classification. It never computes a reference reply; expected-replies.json only counts the cases and controls.
No floating-point value and no randomness is involved, so the output is the same bytes on every
host. `--check` verifies the committed files.
"""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = "libs.kiplatform.os.common.application.ui.p001"
CASES = ROOT / "port/cases" / (UNIT + ".jsonl")
CONTROLS = ROOT / "port/oracle/fixtures/kiplatform-os-common-ui-p001-controls.jsonl"
EXPECTED = ROOT / "rust/kicad-kiplatform-common-shim/expected-replies.json"
I32_MIN, I32_MAX = -(1 << 31), (1 << 31) - 1
S_IFREG, S_IFLNK, S_IFDIR = 0o100000, 0o120000, 0o040000
EEXIST, EINVAL, EWOULDBLOCK, ENOTSUP = 17, 22, 11, 95
ENOENT, EACCES, EXDEV, ENOSPC, EIO, EROFS = 2, 13, 18, 28, 5, 30


def U(text):
    """The wchar_t units of a Python string (code points)."""
    return [ord(c) for c in text]


def H(data):
    """Lower-case hex of bytes (or of a str's UTF-8)."""
    if isinstance(data, str):
        data = data.encode("utf-8")
    return data.hex()


def stat(result=0, mode=S_IFREG | 0o644, mtime=1700000000, size=10):
    return {"result": result, "mode": mode, "mtime": mtime, "size": size}


def read(data):
    """A read() reply storing the bytes `data` (a str's UTF-8)."""
    raw = data.encode("utf-8") if isinstance(data, str) else data
    return {"result": len(raw), "bytes": raw.hex()}


class Corpus:
    def __init__(self):
        self.cases = []
        self.controls = []
        self.ids = set()

    def add(self, name, op, args, host=None):
        case = f"{name}-{len(self.cases):04d}"
        assert case not in self.ids
        self.ids.add(case)
        self.cases.append({"unit": UNIT, "case": case,
                           "input": {"op": op, "args": args, "host": host or {}}})

    def refuse(self, name, input_, message):
        case = f"refuse-{name}-{len(self.controls):05d}"
        self.controls.append({"request": {"unit": UNIT, "case": case, "input": input_},
                              "error": {"kind": "invalid_input", "message": message}})


def script(replies=None, errno=None, **keys):
    host = dict(keys)
    if replies:
        host["replies"] = replies
    if errno:
        host["errno"] = errno
    return host


# Paths whose conversions and printing differ: ASCII, non-ASCII, an embedded NUL (the C string
# a call receives and a %s prints end there), a lone surrogate, a unit above U+10FFFF, a
# relative name and the empty string.
PATHS = (U("/home/u/board.kicad_pcb"), U("/tmp/café/é.kicad_sch"), U("/tmp/a\0b/c"),
         [0x2F, 0x61, 0xD800], [0x2F, 0x110000], U("rel.txt"), U(""))


def sibling(c):
    c.add("sibling", "make_sibling_temp_path", {"targets": [U("/tmp/a.kicad_pcb")]},
          script({"getpid": [1234]}))
    c.add("sibling", "make_sibling_temp_path",
          {"targets": [U("/a"), U("/a"), U("/b")]}, script({"getpid": [7, 7, 8]}))
    for pid in (0, 1, I32_MAX, -1, I32_MIN, -12345):
        c.add("sibling", "make_sibling_temp_path", {"targets": [U("x")]},
              script({"getpid": [pid]}))
    c.add("sibling", "make_sibling_temp_path", {"targets": list(PATHS)},
          script({"getpid": [4242] * len(PATHS)}))
    c.add("sibling", "make_sibling_temp_path",
          {"targets": [U("/t") for _ in range(8)]}, script({"getpid": list(range(1, 9))}))
    c.add("sibling", "make_sibling_temp_path", {"targets": [U("y" * 1000)]},
          script({"getpid": [99]}))


def temp_file(c):
    base = {"wxFileName::FileExists": [False], "getpid": [100]}

    def add(replies, args=None, errno=None, **keys):
        full = {"target": U("/home/u/p.kicad_pcb"), "mode": U("wb"), "temp_out": U("old"),
                "error": U("keep")}
        full.update(args or {})
        c.add("temp", "open_unique_sibling_temp_file", full, script(replies, errno, **keys))

    # Success on the first try, for a new and an existing target (0666 or 0600).
    for exists in (False, True):
        add({"wxFileName::FileExists": [exists], "getpid": [100], "open": [5], "fdopen": [True]})
    add(dict(base, open=[0], fdopen=[True]), {"temp_out": None, "error": None})
    add(dict(base, open=[3], fdopen=[True]), {"mode": U("w+b")})
    # A taken name is retried with the next counter.
    add({"wxFileName::FileExists": [False], "getpid": [100, 100, 100], "open": [-1, -1, 4],
         "fdopen": [True]}, errno={"open": [EEXIST, EEXIST]})
    # The 32-attempt budget.
    for error in (U("keep"), None):
        add({"wxFileName::FileExists": [True], "getpid": [100] * 32, "open": [-1] * 32},
            {"error": error}, errno={"open": [EEXIST] * 32})
    # Another failure of open ends the search.
    for errnum, message, error in ((EACCES, "Permission denied", U("")),
                                   (ENOSPC, "No space left on device", U("keep")),
                                   (EACCES, "Permission denied", None)):
        replies = dict(base, open=[-1])
        if error is not None:
            replies["strerror"] = [H(message)]
        add(replies, {"error": error}, errno={"open": [errnum]})
    add({"wxFileName::FileExists": [False], "getpid": [100, 100], "open": [-1, -1],
         "strerror": [H("No space left on device")]}, errno={"open": [EEXIST, ENOSPC]})
    # errno left zero by an unscripted failure: not EEXIST, and strerror( 0 ).
    add(dict(base, open=[-1], strerror=[H("Success")]))
    # A message that is not UTF-8 converts to an empty string.
    add(dict(base, open=[-1], strerror=["ff"]), errno={"open": [EACCES]})
    # fdopen fails: the descriptor is closed and the file unlinked.
    for close, unlink, error in ((0, 0, U("keep")), (-1, -1, U("")), (0, 0, None)):
        replies = dict(base, open=[7], fdopen=[False], close=[close], unlink=[unlink])
        if error is not None:
            replies["strerror"] = [H("Invalid argument")]
        add(replies, {"error": error}, errno={"fdopen": [EINVAL]})
    # Conversions: the target and mode through each converter, embedded NULs and code points
    # outside each.
    for target in PATHS:
        add(dict(base, open=[-1], strerror=[H("Permission denied")]), {"target": target},
            errno={"open": [EACCES]})
        add(dict(base, open=[9], fdopen=[True]), {"target": target})
    for mode in (U("wb"), U("wé"), U(""), U("w\0x")):
        for libc in ("ascii", "latin1", "fail"):
            add(dict(base, open=[9], fdopen=[True]), {"mode": mode}, libc=libc)
    for filename in ("ascii", "latin1", "fail"):
        add(dict(base, open=[-1], strerror=[H("Permission denied")]),
            {"target": U("/tmp/café")}, errno={"open": [EACCES]}, filename=filename)


def resolve(c):
    def add(path, replies, **keys):
        c.add("resolve", "resolve_symlink_target", {"path": path}, script(replies, **keys))

    for path in PATHS:
        add(path, {"lstat": [stat(result=-1)]})
        add(path, {"lstat": [stat(mode=S_IFLNK | 0o777)], "realpath": [H("/real/target")]})
    add(U("/a"), {"lstat": [stat(mode=S_IFREG | 0o777)]})
    add(U("/a"), {"lstat": [stat(mode=S_IFDIR | 0o755)]})
    add(U("/a"), {"lstat": [stat(mode=0o160000)]})
    add(U("/a"), {"lstat": [stat(result=1, mode=S_IFLNK)]})
    add(U("/a"), {"lstat": [stat(mode=S_IFLNK)], "realpath": [None]})
    add(U("/a"), {"lstat": [stat(mode=S_IFLNK)], "realpath": [H("/données/é")]})
    add(U("/a"), {"lstat": [stat(mode=S_IFLNK)], "realpath": ["c3"]})
    add(U("/a"), {"lstat": [stat(mode=S_IFLNK)], "realpath": [""]})
    add(U("/a"), {"lstat": [stat(mode=S_IFLNK)], "realpath": [H("/" + "r" * 4094)]})
    for filename in ("ascii", "fail"):
        add(U("/tmp/café"), {"lstat": [stat(mode=S_IFLNK)], "realpath": [H("/x")]},
            filename=filename)


def flush(c):
    def add(dir_, replies, errno=None, **keys):
        c.add("flush", "flush_directory", {"dir": dir_}, script(replies, errno, **keys))

    for errnum in (EINVAL, ENOTSUP, ENOENT, EACCES):
        add(U("/home/u"), {"open": [-1]}, {"open": [errnum]})
    add(U("/home/u"), {"open": [-1]})
    for fsync, errnum, close in ((0, None, 0), (0, EINVAL, -1), (-1, EINVAL, 0),
                                 (-1, EIO, 0), (-1, None, 0), (1, EIO, 0)):
        add(U("/home/u"), {"open": [4], "fsync": [fsync], "close": [close]},
            {"fsync": [errnum]} if errnum is not None else None)
    add(U("."), {"open": [0], "fsync": [0], "close": [0]})
    for path in PATHS:
        add(path, {"open": [3], "fsync": [0], "close": [0]})
    add(U("/tmp/café"), {"open": [-1]}, {"open": [ENOENT]}, filename="fail")


def rename(c):
    def add(src, dst, replies, error=U("keep"), errno=None, **keys):
        c.add("rename", "atomic_rename", {"src": src, "dst": dst, "error": error},
              script(replies, errno, **keys))

    add(U("/t/a.tmp"), U("/t/a"), {"rename": [0]})
    add(U("/t/a.tmp"), U("/t/a"), {"rename": [0]}, error=None)
    add(U("/t/a.tmp"), U("/t/a"), {"rename": [-1], "strerror": [H("Invalid cross-device link")]},
        errno={"rename": [EXDEV]})
    add(U("/t/a.tmp"), U("/t/a"), {"rename": [-1]}, error=None, errno={"rename": [EXDEV]})
    add(U("/t/a.tmp"), U("/t/a"), {"rename": [-1], "strerror": ["fe41"]}, error=U(""),
        errno={"rename": [EACCES]})
    add(U("/t/a.tmp"), U("/t/a"), {"rename": [1], "strerror": [H("Input/output error")]},
        errno={"rename": [EIO]})
    for src, dst in zip(PATHS, reversed(PATHS)):
        add(src, dst, {"rename": [0]})
    for filename in ("latin1", "fail"):
        add(U("/tmp/é"), U("/tmp/€"), {"rename": [-1], "strerror": [H("Permission denied")]},
            errno={"rename": [EACCES]}, filename=filename)


def commit_replies(exists=False, rename=0, open_dir=3, fsync=0, dup=(0, 0)):
    """CommitTempFile's calls: FileExists, then (for an existing target) DuplicatePermissions'
    stat and chmod, the rename, then FlushDirectory's open, fsync and close."""
    replies = {"wxFileName::FileExists": [exists], "rename": [rename]}
    if exists:
        stat_result, chmod = dup
        replies["stat"] = [stat(result=stat_result, mode=S_IFREG | 0o640)]
        if stat_result == 0:
            replies["chmod"] = [chmod]
    if rename != 0:
        # AtomicRename always gets CommitTempFile's renameError, so strerror is always called.
        replies["strerror"] = [H("Permission denied")]
    if rename == 0:
        replies["open"] = [open_dir]
        if open_dir >= 0:
            replies["fsync"] = [fsync]
            replies["close"] = [0]
    return replies


def commit(c):
    def add(temp, target, replies, error=U("keep"), errno=None, **keys):
        c.add("commit", "commit_temp_file", {"temp": temp, "target": target, "error": error},
              script(replies, errno, **keys))

    temp, target = U("/home/u/p.kicad_pcb.kicad-save-1-0"), U("/home/u/p.kicad_pcb")
    for exists in (False, True):
        for error in (U("keep"), None):
            add(temp, target, commit_replies(exists=exists), error)
    # DuplicatePermissions fails (stat or chmod): traced when the mask is enabled.
    for trace in (False, True):
        for dup in ((-1, 0), (0, -1)):
            add(temp, target, commit_replies(exists=True, dup=dup), atomic_save_trace=trace)
    add(U("/t/a\0b.tmp"), U("/t/é\0x"), commit_replies(exists=True, dup=(-1, 0)),
        atomic_save_trace=True)
    add([0x2F, 0xD800], [0x110000], commit_replies(exists=True, dup=(0, -1)),
        atomic_save_trace=True)
    # The rename fails: reported, with the target's attributes reapplied first.
    for exists in (False, True):
        add(temp, target, commit_replies(exists=exists, rename=-1), errno={"rename": [EACCES]})
    add(temp, target, commit_replies(rename=-1), None, errno={"rename": [EACCES]})
    # The directory flush fails after the rename, or is excused.
    for errnum in (ENOENT, EINVAL, ENOTSUP):
        add(temp, target, commit_replies(open_dir=-1), errno={"open": [errnum]})
        add(temp, target, commit_replies(open_dir=-1), None, errno={"open": [errnum]})
    add(temp, target, commit_replies(fsync=-1), errno={"fsync": [EIO]})
    add(temp, target, commit_replies(fsync=-1), errno={"fsync": [EINVAL]})
    # The directory GetPath() gives: bare names flush ".", the root "/", repeated separators
    # collapse, a NUL in the directory part ends the C string open() receives.
    for path in (U("p.kicad_pcb"), U("/p"), U("//p"), U("a//b/c.txt"), U("/a/b/"), U("./x"),
                 U("dir/"), U("/a\0b/c"), U("/é/€/f"), U("")):
        add(U("t"), path, commit_replies())
        add(U("t"), path, commit_replies(open_dir=-1), errno={"open": [ENOENT]})
    add(temp, U("/tmp/café/x"), commit_replies(), filename="fail")


def write_replies(data_len, fwrite=None, fflush=0, fileno=5, fsync=0, fclose=0, commit=None,
                  link=None):
    """AtomicWriteFile's calls up to the commit, then the commit's (appended per function)."""
    replies = {"lstat": [stat(mode=S_IFLNK) if link else stat()]}
    if link:
        replies["realpath"] = [H(link)]
    replies.update({"wxFileName::FileExists": [False], "getpid": [42], "open": [6],
                    "fdopen": [True]})
    if data_len:
        replies["fwrite"] = [data_len if fwrite is None else fwrite]
    if fwrite is None or fwrite == data_len or not data_len:
        replies["fflush"] = [fflush]
        if fflush == 0:
            replies["fileno"] = [fileno]
            if fileno >= 0:
                replies["fsync"] = [fsync]
    replies["fclose"] = [fclose]
    if commit is not None:
        for key, value in commit.items():
            replies[key] = replies.get(key, []) + value
    return replies


def atomic_write(c):
    def add(data, replies, error=U("keep"), target=U("/home/u/p.kicad_pcb"), errno=None,
            **keys):
        c.add("write", "atomic_write_file", {"target": target, "data": data, "error": error},
              script(replies, errno, **keys))

    ok_commit = {"wxFileName::FileExists": [False], "rename": [0], "open": [3], "fsync": [0],
                 "close": [0]}
    for data in ("", H("x"), H("(kicad_pcb (version 20241229))\n"), H(bytes(range(256)) * 4)):
        size = len(data) // 2
        for error in (U("keep"), None):
            add(data, write_replies(size, commit=ok_commit), error)
    # A symlinked target is written through to its referent.
    add(H("ab"), write_replies(2, commit=ok_commit, link="/real/p.kicad_pcb"))
    # A short write, a failed flush and a failed close each remove the temp file.
    for error in (U("keep"), None):
        add(H("abcd"), dict(write_replies(4, fwrite=3), wxRemoveFile=[True]), error)
        add(H("abcd"), dict(write_replies(4, fflush=-1), wxRemoveFile=[False]), error)
        add(H("abcd"), dict(write_replies(4, fileno=-1), wxRemoveFile=[True]), error)
        add(H("abcd"), dict(write_replies(4, fsync=-1), wxRemoveFile=[True]), error)
    for error in (U("keep"), U(""), None):
        replies = dict(write_replies(4, fclose=-1), wxRemoveFile=[True])
        if error is not None:
            replies["strerror"] = [H("No space left on device")]
        add(H("abcd"), replies, error, errno={"fclose": [ENOSPC]})
    add(H("abcd"), dict(write_replies(4, fwrite=0), wxRemoveFile=[True]))
    # The commit fails, before or after its rename: the temp file is removed with logging off.
    renamed_fails = {"wxFileName::FileExists": [False], "rename": [-1],
                     "strerror": [H("Permission denied")], "wxRemoveFile": [True]}
    add(H("ab"), write_replies(2, commit=renamed_fails), errno={"rename": [EACCES]})
    flush_fails = {"wxFileName::FileExists": [False], "rename": [0], "open": [-1],
                   "wxRemoveFile": [False]}
    add(H("ab"), write_replies(2, commit=flush_fails), errno={"open": [ENOENT]})
    add(H("ab"), write_replies(2, commit=flush_fails), None, errno={"open": [ENOENT]})
    # The temp file cannot be created.
    add(H("ab"), {"lstat": [stat()], "wxFileName::FileExists": [True], "getpid": [42],
                  "open": [-1], "strerror": [H("Read-only file system")]},
        errno={"open": [EROFS]})
    add(H("ab"), {"lstat": [stat()], "wxFileName::FileExists": [True], "getpid": [42],
                  "open": [-1]}, None, errno={"open": [EROFS]})
    # An existing target: permissions copied (or not, traced) before the rename.
    existing = {"wxFileName::FileExists": [True], "stat": [stat(mode=S_IFREG | 0o600)],
                "chmod": [0], "rename": [0], "open": [3], "fsync": [0], "close": [0]}
    replies = write_replies(1, commit=existing)
    replies["wxFileName::FileExists"] = [True, True]
    add(H("z"), replies)
    replies = write_replies(1, commit=dict(existing, chmod=[-1]))
    replies["wxFileName::FileExists"] = [True, True]
    add(H("z"), replies, atomic_save_trace=True)
    # Targets through the converters.
    for target in PATHS:
        add(H("q"), write_replies(1, commit=ok_commit), target=target)
    add(H("q"), write_replies(1, commit=ok_commit), target=U("/tmp/café"), filename="fail",
        libc="fail")


def mapped(c):
    base = {"open": [3], "fstat": [stat(size=7)], "close": [0], "mmap": [None]}

    def add(replies, name=U("/tmp/a.pcb"), **keys):
        c.add("mapped", "mapped_file", {"name": name}, script(dict(base, **replies), **keys))

    whole = {"fopen": [True], "fseek": [0, 0], "ftell": [2], "fread": [H("hi")], "fclose": [0]}
    add(whole)
    add(dict(whole, ftell=[0], fread=[""]))
    add(dict(whole, fseek=[-1, -1]))
    add(dict(whole, fclose=[-1]))
    add(dict(whole, ftell=[4096], fread=[H(bytes(range(256)) * 16)]))
    add(dict(whole, ftell=[3], fread=[H("ab")]))
    add(dict(whole, ftell=[3], fread=[""]))
    add({"fopen": [True], "fseek": [0], "ftell": [-1], "fclose": [0]})
    add({"fopen": [True], "fseek": [0], "ftell": [-9223372036854775808], "fclose": [-1]})
    add({"fopen": [False]})
    for name in PATHS:
        for libc in ("ascii", "fail"):
            add({"fopen": [False]}, name, libc=libc)
            add(dict(whole, ftell=[3], fread=[H("ab")]), name, libc=libc)
    for filename in ("ascii", "latin1", "fail"):
        add(whole, U("/tmp/café"), filename=filename)
    # The mapping itself (os/unix/io.cpp), for comparison: no fallback buffer.
    c.add("mapped", "mapped_file", {"name": U("/m")},
          script({"open": [3], "fstat": [stat(size=2)], "close": [0], "mmap": [H("mm")],
                  "madvise": [0], "munmap": [0]}))


def lock(c):
    def add(steps, replies=None, errno=None, **keys):
        c.add("lock", "file_lock", {"steps": steps}, script(replies, errno, **keys))

    p = U("/home/u/.lck")

    def new(i=0):
        return {"do": "new", "lock": i}

    def acquire(i=0, path=p):
        return {"do": "acquire", "lock": i, "path": path}

    def inspect(i=0, path=p):
        return {"do": "inspect", "lock": i, "path": path}

    def step(action, i=0, **extra):
        return dict({"do": action, "lock": i}, **extra)

    def move(action, i, source):
        return {"do": action, "lock": i, "from": source}

    # Acquire: created, then the lifecycle of a held lock.
    add([new(), acquire(), step("is_open"), step("read_all", contents=H("old")),
         step("rewrite", data=H("user@host 1234\n")), step("release"), step("is_open")],
        {"open": [5], "flock": [0], "lseek": [0, 0], "read": [read("abcd"), read("")],
         "ftruncate": [0], "write": [15], "close": [0]})
    # Acquire an existing file: held, busy or unsupported by its filesystem.
    for flock, errnum in ((0, None), (-1, EWOULDBLOCK), (-1, ENOTSUP), (-1, None)):
        add([new(), acquire()], {"open": [-1, 6], "flock": [flock], "close": [0]},
            {"flock": [errnum]} if errnum is not None else None)
    # Not writable: opened read-only to report the owner, or not at all.
    for read_only, close in ((7, [0]), (-1, []), (-2, [])):
        add([new(), acquire(), step("is_open")],
            {"open": [-1, -1, read_only], "close": close})
    add([new(), acquire(), step("release"), step("is_open")], {"open": [-1, -1, -5]})
    # A second Acquire releases the first descriptor.
    add([new(), acquire(), acquire(path=U("/other"))],
        {"open": [5, 8], "flock": [0, -1], "close": [0, 0]}, {"flock": [0, EWOULDBLOCK]})
    # OpenForInspect: free, held elsewhere, an error, or no file.
    for flock, errnum in (([0, 0], None), ([-1], EWOULDBLOCK), ([-1], EIO), ([0, -1], None)):
        add([new(), inspect(), step("is_open")], {"open": [4], "flock": flock, "close": [0]},
            {"flock": [errnum]} if errnum is not None else None)
    add([new(), inspect()], {"open": [-1]})
    add([new(), acquire(), inspect()],
        {"open": [5, 9], "flock": [0, -1], "close": [0, 0]}, {"flock": [0, EWOULDBLOCK]})
    # ReadAll: closed, a failed rewind, several chunks, an error part-way.
    add([new(), step("read_all", contents=H("keep"))])
    add([new(), acquire(), step("read_all", contents=H("keep"))],
        {"open": [5], "flock": [0], "lseek": [-1], "close": [0]})
    add([new(), acquire(), step("read_all", contents="")],
        {"open": [5], "flock": [0], "lseek": [0],
         "read": [read(b"a" * 4096), read(b"b" * 4096), read("tail"), read("")],
         "close": [0]})
    add([new(), acquire(), step("read_all", contents=H("x"))],
        {"open": [5], "flock": [0], "lseek": [0],
         "read": [read("part"), {"result": -1, "bytes": ""}], "close": [0]})
    add([new(), acquire(), step("read_all", contents=H("x"))],
        {"open": [5], "flock": [0], "lseek": [4096], "read": [read("")], "close": [0]})
    # Rewrite: closed, a failed truncate or rewind, short writes, a write that stores nothing.
    add([new(), step("rewrite", data=H("x"))])
    add([new(), acquire(), step("rewrite", data=H("x"))],
        {"open": [5], "flock": [0], "ftruncate": [-1], "close": [0]})
    add([new(), acquire(), step("rewrite", data=H("x"))],
        {"open": [5], "flock": [0], "ftruncate": [0], "lseek": [-1], "close": [0]})
    add([new(), acquire(), step("rewrite", data=H("abcdef"))],
        {"open": [5], "flock": [0], "ftruncate": [0], "lseek": [0], "write": [2, 3, 1],
         "close": [0]})
    for bad in (0, -1):
        add([new(), acquire(), step("rewrite", data=H("abc"))],
            {"open": [5], "flock": [0], "ftruncate": [0], "lseek": [0], "write": [1, bad],
             "close": [0]})
    add([new(), acquire(), step("rewrite", data="")],
        {"open": [5], "flock": [0], "ftruncate": [0], "lseek": [0], "close": [0]})
    add([new(), acquire(), step("rewrite", data=H(b"z" * 4096))],
        {"open": [5], "flock": [0], "ftruncate": [0], "lseek": [0], "write": [4096],
         "close": [0]})
    # Moves: construction and assignment take the descriptor and state and leave the source
    # closed; a self-move changes nothing; destruction releases what is still open.
    add([new(0), acquire(0), move("move_new", 1, 0), step("is_open", 0), step("is_open", 1),
         step("destroy", 0), step("release", 1)],
        {"open": [5], "flock": [0], "close": [0]})
    add([new(0), acquire(0), new(1), acquire(1, U("/b")), move("move_assign", 0, 1),
         step("move_assign_self", 0), step("move_assign_self", 1)],
        {"open": [5, 6], "flock": [0, -1], "close": [0, 0]}, {"flock": [0, EWOULDBLOCK]})
    add([new(0), new(1), new(2), acquire(0), acquire(1, U("/b")), acquire(2, U("/c"))],
        {"open": [5, 6, 7], "flock": [0, 0, 0], "close": [0, 0, 0]})
    add([new(0), acquire(0), move("move_new", 2, 0), move("move_new", 1, 2),
         move("move_assign", 0, 1)],
        {"open": [5], "flock": [0], "close": [0]})
    add([new(0), step("move_assign_self", 0), step("destroy", 0), new(0), step("is_open", 0)])
    # Paths through the converters.
    for path in PATHS:
        add([new(), acquire(path=path)], {"open": [-1, -1, -1]})
    add([new(), acquire(path=U("/tmp/café")), inspect(path=U("/tmp/é"))],
        {"open": [-1, -1, -1, -1]}, filename="fail")


def controls(c):
    def bad(name, op, args, host, message):
        c.refuse(name, {"op": op, "args": args, "host": host}, message)

    # Malformed requests, except the four request-size limits marked below.
    lock_args = {"steps": [{"do": "new", "lock": 0}]}
    c.refuse("input", {"op": "file_lock", "args": lock_args}, "unexpected or missing field: input")
    c.refuse("input", {"op": 7, "args": {}, "host": {}}, "expected string: op")
    bad("op", "SeqFOpen", {}, {}, "unknown operation")
    bad("args", "make_sibling_temp_path", {"targets": []}, {}, "expected 1 to 8 targets")
    # Harness limit: at most 8 targets per request.
    bad("args", "make_sibling_temp_path", {"targets": [U("a")] * 9}, {},
        "expected 1 to 8 targets")
    bad("args", "make_sibling_temp_path", {"targets": [[I32_MAX + 1]]}, {},
        "integer out of range: targets")
    bad("args", "make_sibling_temp_path", {"target": [U("a")]}, {},
        "unexpected or missing field: args")
    bad("args", "open_unique_sibling_temp_file",
        {"target": [], "mode": "wb", "temp_out": None, "error": None}, {},
        "expected unit array: mode")
    bad("args", "atomic_write_file", {"target": [], "data": "0", "error": None}, {},
        "bad hex: data")
    # Harness limit: request data is at most MAX_BYTES (4096) bytes.
    bad("args", "atomic_write_file", {"target": [], "data": "00" * 4097, "error": None}, {},
        "bad hex: data")
    bad("args", "atomic_rename", {"src": [], "dst": [], "error": True}, {},
        "expected unit array: error")
    # Harness limit: a string argument is at most 1024 units.
    bad("args", "flush_directory", {"dir": [0] * 1025}, {}, "expected unit array: dir")
    # Step scripts.
    bad("steps", "file_lock", {"steps": []}, {}, "expected 1 to 32 steps")
    # Harness limit: at most 32 steps per request.
    bad("steps", "file_lock", {"steps": [{"do": "new", "lock": 0}] * 33}, {},
        "expected 1 to 32 steps")
    bad("steps", "file_lock", {"steps": [{"do": "lock", "lock": 0}]}, {}, "unknown step: lock")
    bad("steps", "file_lock", {"steps": [7]}, {}, "missing field: do")
    bad("steps", "file_lock", {"steps": [{"do": "new", "lock": 3}]}, {},
        "integer out of range: lock")
    bad("steps", "file_lock", {"steps": [{"do": "new", "lock": 0, "path": []}]}, {},
        "unexpected or missing field: step")
    bad("steps", "file_lock", {"steps": [{"do": "is_open", "lock": 1}]}, {}, "lock slot empty")
    bad("steps", "file_lock", {"steps": [{"do": "new", "lock": 0}, {"do": "new", "lock": 0}]},
        {}, "lock slot in use")
    bad("steps", "file_lock",
        {"steps": [{"do": "new", "lock": 0}, {"do": "move_assign", "lock": 0, "from": 0}]}, {},
        "bad move source")
    bad("steps", "file_lock",
        {"steps": [{"do": "new", "lock": 0}, {"do": "move_new", "lock": 1, "from": 2}]}, {},
        "bad move source")
    bad("steps", "file_lock",
        {"steps": [{"do": "new", "lock": 0}, {"do": "destroy", "lock": 0},
                   {"do": "release", "lock": 0}]}, {}, "lock slot empty")
    # Malformed host scripts (and the malformed read reply below).
    one = {"targets": [U("a")]}
    bad("host", "make_sibling_temp_path", one, [], "expected host object")
    bad("host", "make_sibling_temp_path", one, {"errno": []}, "expected errno object")
    bad("host", "make_sibling_temp_path", one, {"errno": {"close": [1]}},
        "unknown errno function: close")
    bad("host", "make_sibling_temp_path", one, {"errno": {"open": 1}},
        "expected errno array: open")
    bad("host", "make_sibling_temp_path", one, {"errno": {"open": [I32_MAX + 1]}},
        "integer out of range: errno")
    bad("host", "make_sibling_temp_path", one, {"atomic_save_trace": 1},
        "expected boolean: atomic_save_trace")
    bad("host", "make_sibling_temp_path", one, {"replies": {"getppid": []}},
        "unknown reply function: getppid")
    bad("host", "make_sibling_temp_path", one, {}, "missing reply: getpid")
    bad("host", "make_sibling_temp_path", one, {"replies": {"getpid": [I32_MAX + 1]}},
        "integer out of range: reply getpid")
    # Host replies: seven no real call can give (realpath beyond PATH_MAX with its NUL, a NUL
    # inside strerror's C string, fread/fwrite/read/write counts above the requested count, a
    # read count that disagrees with its bytes), one malformed reply, and two harness limits.
    bad("reply", "resolve_symlink_target", {"path": U("/a")},
        {"replies": {"lstat": [stat(mode=S_IFLNK)], "realpath": [H("/" + "r" * 4095)]}},
        "bad reply realpath")
    bad("reply", "open_unique_sibling_temp_file",
        {"target": U("/a"), "mode": U("wb"), "temp_out": None, "error": U("")},
        {"replies": {"wxFileName::FileExists": [False], "getpid": [1], "open": [-1],
                     "strerror": ["410042"]}, "errno": {"open": [EACCES]}},
        "NUL in C string: reply strerror")
    # Harness limit, not an impossible reply: a real stream can report ftell 4097 and the pinned
    # readIntoBuffer reads such a file. The shared unix host bounds host payloads (ftell, the
    # fread bytes) by MAX_BYTES = 4096, so the readIntoBuffer fallback is compared up to 4096
    # bytes and refused above. FILE_LOCK's ReadAll is compared beyond it (8196 bytes in chunks).
    bad("reply", "mapped_file", {"name": U("/a")},
        {"replies": {"open": [3], "fstat": [stat(size=2)], "close": [0], "mmap": [None],
                     "fopen": [True], "fseek": [0], "ftell": [4097]}},
        "integer out of range: reply ftell")
    bad("reply", "mapped_file", {"name": U("/a")},
        {"replies": {"open": [3], "fstat": [stat(size=2)], "close": [0], "mmap": [None],
                     "fopen": [True], "fseek": [0, 0], "ftell": [1], "fread": [H("ab")]}},
        "bad reply fread")
    write = {"lstat": [stat()], "wxFileName::FileExists": [False], "getpid": [1], "open": [3],
             "fdopen": [True]}
    bad("reply", "atomic_write_file", {"target": U("/a"), "data": H("ab"), "error": None},
        {"replies": dict(write, fwrite=[3])}, "integer out of range: reply fwrite")
    locked = {"open": [5], "flock": [0], "lseek": [0]}
    reading = {"steps": [{"do": "new", "lock": 0}, {"do": "acquire", "lock": 0, "path": []},
                         {"do": "read_all", "lock": 0, "contents": ""}]}
    bad("reply", "file_lock", reading,
        {"replies": dict(locked, read=[{"result": 2, "bytes": H("a")}])}, "bad reply read")
    bad("reply", "file_lock", reading,
        {"replies": dict(locked, read=[{"result": 4097, "bytes": ""}])},
        "integer out of range: reply read")
    bad("reply", "file_lock", reading, {"replies": dict(locked, read=[{"result": 1}])},
        "unexpected or missing field: reply read")
    bad("reply", "file_lock",
        {"steps": [{"do": "new", "lock": 0}, {"do": "acquire", "lock": 0, "path": []},
                   {"do": "rewrite", "lock": 0, "data": H("ab")}]},
        {"replies": dict(locked, ftruncate=[0], write=[3])}, "integer out of range: reply write")
    # Harness limit (script exhaustion), not a reference refusal: ReadAll reads until the file
    # ends, and a script of MAX_REPLIES = 256 one-byte reads that never ends it runs out of
    # replies. A real file of that length is read successfully.
    bad("reply", "file_lock", reading, {"replies": dict(locked, read=[read("x")] * 256)},
        "missing reply: read")


def build():
    c = Corpus()
    sibling(c)
    temp_file(c)
    resolve(c)
    flush(c)
    rename(c)
    commit(c)
    atomic_write(c)
    mapped(c)
    lock(c)
    controls(c)
    return c


def lines(records):
    return "".join(json.dumps(r, separators=(",", ":"), ensure_ascii=False) + "\n" for r in records)


def outputs():
    corpus = build()
    expected = {"cases": len(corpus.cases), "compared": len(corpus.cases), "deferred": 0,
                "controls": len(corpus.controls)}
    return {CASES: lines(corpus.cases), CONTROLS: lines(corpus.controls),
            EXPECTED: json.dumps(expected, indent=2) + "\n"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    stale = []
    for path, content in outputs().items():
        if args.check:
            if not path.exists() or path.read_bytes() != content.encode("utf-8"):
                stale.append(str(path.relative_to(ROOT)))
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content.encode("utf-8"))
    if stale:
        raise SystemExit("stale generated files: " + ", ".join(stale))


if __name__ == "__main__":
    main()
