#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check, or rewrite, the pull-request path filters of the unit live workflows.

Each `.github/workflows/rust-*-live.yml` runs on a pull request only when the
request changes one of that unit's own inputs. The rule (port/AGENTS.md, "Live
workflow triggers") derives the inputs from the job itself:

* Rust: the workspace closure (cargo metadata) of every package the job names
  with -p or runs from rust/target, kicad-difftest included; every dependency
  kind of a named package, normal and build dependencies of the rest. Plus
  rust/Cargo.toml, rust/Cargo.lock and rust/vendor/**. Cargo metadata does not
  see source-level inputs, so the sources of those crates are followed too:
  #[path = "..."] modules and include_str!/include_bytes!/include! literals,
  from every target of a named package (tests, examples and benches included,
  as --all-targets builds them) and from src/ and build.rs of the rest.
* Scripts: every tracked file the job names (a script it runs, a file it
  reads), and what those scripts read or run in turn: Python imports from the
  script's directory, literal repository paths, and file names next to the
  script. The shared oracle harness scripts are not followed: they read every
  adapter, and each adapter's files are that unit's input.
* Oracle: for a job that runs port/oracle/build.sh, the shared files every
  adapter is built, registered, tested and driven through (HARNESS, including
  CMakeLists.txt and registry.cpp). And the unit's own overlay files: those
  that name one of the job's units, those the job, its crates or its scripts
  refer to by path, their local includes, and reference/ sources that include
  one of those headers.
* Every corpus: a job running a script that replays every unit's corpus (it
  names the case directory and globs *.jsonl, as a cross-unit isolation replay
  does) reads port/cases/**, and when it builds the shared oracle, every
  adapter compiled into it: port/oracle/**. Both are derived, and entries they
  cover are dropped.
* Records: both .gitattributes files, and for every unit the job names its
  case, golden, golden evidence and unit record. And the workflow itself.

Extra filter entries are kept (an input the derivation cannot see, such as the
manifest a tool the job runs reads) when they match a tracked file and are not
already covered; each carries a comment with the reason. An extra must not be
a glob over port/oracle/ (name the files the job reads). Every apt-get
update/install in a rust-*.yml workflow must retry downloads (Acquire::Retries).

  check_live_triggers.py                  check every live workflow (exit 1 on drift)
  check_live_triggers.py --write          rewrite the filters to the derived paths
  check_live_triggers.py --print FILE     print one workflow's derived paths
  check_live_triggers.py --triggered BASE [--at REV]
                                          list the live workflows a diff BASE...HEAD
                                          triggers (with the filters at REV)
"""
import argparse
import functools
import io
import json
from pathlib import Path, PurePosixPath
import posixpath
import re
import subprocess
import sys
import tokenize

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ".github/workflows"
LIVE_GLOB = "rust-*-live.yml"
ORACLE = "port/oracle/"

# Shared harness: a change here changes how every adapter is built, registered, tested
# or driven. CMakeLists.txt (flags, optional-dependency branches, wrapper lists) and
# registry.cpp (shared input validators) also feed checks only the live jobs run, such
# as compiled object bindings and wrapper lists, so they are in every oracle job's filter.
HARNESS = tuple(ORACLE + name for name in (
    ".gitattributes", "CMakeLists.txt", "audit.py", "build.sh", "main.cpp", "pin.py",
    "prepare.py", "protocol.cpp", "protocol.h", "registry.cpp", "registry.h",
    "test_dispatch.cpp", "test_guards.py", "test_iec60664_guards.py", "test_protocol.py",
    "verify_archive.py"))
# Descriptions of every unit, neither built nor run: not a unit's input.
NOT_UNIT_INPUTS = tuple(ORACLE + name for name in ("README.md", "validation.md", ".gitignore"))
RECORDS = (".gitattributes", "port/.gitattributes")
CARGO = ("rust/Cargo.toml", "rust/Cargo.lock", "rust/vendor/**")
APT = re.compile(r"\bapt-get\b(?P<args>[^\n]*?)\b(?P<verb>update|install)\b")
INCLUDE = re.compile(r'^\s*#\s*include\s+"([^"]+)"', re.M)
PACKAGE = re.compile(r"(?:\s-p|--package)[ =]+([A-Za-z0-9_-]+)")
BINARY = re.compile(r"rust/target/(?:[\w-]+/)?(?:debug|release)/([A-Za-z0-9_-]+)\b(?!/)")
ORACLE_FILE = re.compile(r"\bport/oracle/[\w./-]*[\w]")
TEXT_SUFFIXES = {".py", ".rs", ".mjs", ".js", ".toml", ".md", ".sh", ".json", ".jsonl", ".txt"}
# Rust source-level inputs that cargo metadata does not report.
RUST_PATH = re.compile(r'#\[\s*path\s*=\s*"([^"]+)"\s*\]')
RUST_INCLUDE = re.compile(r'\binclude(?:_str|_bytes)?!\s*\(\s*"([^"]+)"\s*\)')
# Scripts a job or a script runs: what they read is followed from these.
SCRIPT_SUFFIXES = {".py", ".sh", ".bash", ".mjs", ".js"}
# A path-like token: a file name with an extension, or directories and a name. A
# shell variable ($x/...) is resolved separately; a URL or option is not a path.
PATH_TOKEN = re.compile(r"(?<![\w$./:-])(?:\.{1,2}/)*[\w.-]+(?:/[\w.-]+)*(?:\.[A-Za-z0-9]+|/[\w.-]+)(?![\w/(-])")
# A path assembled in Python from literals: ROOT / "port" / "pins.toml".
PY_JOIN = re.compile(r"""["']([\w.-]+(?:/[\w.-]+)*)["']((?:\s*/\s*["'][\w.-]+(?:/[\w.-]+)*["'])+)""")
PY_PART = re.compile(r"""["']([\w./-]+)["']""")
PY_IMPORT = re.compile(r"^[ \t]*(?:from[ \t]+([\w.]+)[ \t]+import\b|import[ \t]+([\w.]+(?:[ \t]*,[ \t]*[\w.]+)*))",
                       re.M)
# unittest discovery: the job runs every matching test module in the directory.
DISCOVER = re.compile(r"unittest\s+discover\b[^\n]*?-s\s+(\S+)[^\n]*?(?:-p\s+|--pattern[ =]+)['\"]?([^'\"\s]+)")
# A job path with a shell variable in it, such as rust/$shim/compare_controls.py.
VARIABLE_PATH = re.compile(r"(?:port|rust)/[\w./${}-]*\$[\w./${}-]*")
# Files a tool the job runs reads implicitly, from the working directory.
TOOL_INPUTS = ((re.compile(r"\bwest\s+update\b"), ("west.yml",)),)
# A script that replays every unit's corpus (a cross-unit isolation replay): it names the
# case directory and globs *.jsonl. Matched on script_code, whose tokens are space-joined.
CASES_DIRECTORY = re.compile(r"""["'](?:port/)?cases/?["']""")
CORPUS_GLOB = re.compile(r"""\.\s*r?glob\s*\(\s*["']\*\.jsonl["']\s*\)""")
# What such a job reads: every corpus, and for a job that builds the shared oracle, every
# adapter compiled into it (each other unit's replies come from its own adapter).
ALL_CORPORA = "port/cases/**"
ALL_OVERLAY = ORACLE + "**"


@functools.lru_cache(maxsize=None)
def glob_regex(pattern):
    """GitHub Actions path filter semantics: * stays within a directory, ** crosses them."""
    out, i = [], 0
    while i < len(pattern):
        if pattern.startswith("**/", i):
            out.append("(?:.*/)?")
            i += 3
        elif pattern.startswith("**", i):
            out.append(".*")
            i += 2
        elif pattern[i] == "*":
            out.append("[^/]*")
            i += 1
        elif pattern[i] == "?":
            out.append("[^/]")
            i += 1
        else:
            out.append(re.escape(pattern[i]))
            i += 1
    return re.compile("".join(out) + r"\Z")


def matches(pattern, path):
    return glob_regex(pattern).match(path) is not None


def git(root, *args):
    return subprocess.check_output(["git", *args], cwd=root, text=True, encoding="utf-8")


def tracked_files(root):
    # Filters only name port, Rust, workflow, west manifest and attribute files; skip
    # the KiCad tree itself.
    return set(git(root, "ls-files", "-z", "--", "port", "rust", ".github",
                   ".gitattributes", "west.yml").split("\0")) - {""}


@functools.lru_cache(maxsize=None)
def read_text(root, rel):
    try:
        return (root / rel).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError):
        return ""


def cargo_packages(root):
    """Workspace packages: name -> (repo-relative directory, dependency list)."""
    output = subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline",
         "--manifest-path", str(root / "rust/Cargo.toml")], cwd=root, text=True, encoding="utf-8")
    packages = {}
    for package in json.loads(output)["packages"]:
        directory = Path(package["manifest_path"]).resolve().parent
        packages[package["name"]] = (relative(root, directory), package["dependencies"])
    return packages


@functools.lru_cache(maxsize=None)
def findall(regex, root, path):
    """regex.findall over one tracked file, cached: every workflow scans the same files."""
    return tuple(regex.findall(read_text(root, path)))


def relative(root, path):
    try:
        return PurePosixPath(Path(path).resolve().relative_to(root.resolve())).as_posix()
    except ValueError:
        return None


def normalise(path):
    return posixpath.normpath(PurePosixPath(path).as_posix())


def rust_closure(root, packages, roots):
    """Crate directories the named packages build from, those of the named packages
    themselves, and any problem found."""
    directories, named_directories, errors, seen = set(), set(), [], set()
    pending = [(name, True) for name in sorted(roots)]
    by_directory = {directory: name for name, (directory, _) in packages.items()}
    while pending:
        name, named = pending.pop()
        if (name, named) in seen:
            continue
        seen.add((name, named))
        directory, dependencies = packages[name]
        directories.add(directory)
        if named:
            named_directories.add(directory)
        for dependency in dependencies:
            if dependency.get("path") is None:
                continue  # A registry crate: rust/Cargo.lock, or rust/vendor/** when patched.
            if not named and dependency.get("kind") == "dev":
                continue
            target = relative(root, dependency["path"])
            if target is None:
                errors.append(f"{name}: path dependency outside the repository: {dependency['path']}")
            elif target.startswith("rust/vendor/"):
                continue
            elif target in by_directory:
                pending.append((by_directory[target], False))
            else:
                directories.add(target)
    return directories, named_directories, errors


def rust_sources(files, directory, named):
    """The .rs files a crate compiles from: every target of a named package (the job
    builds or tests it, with --all-targets its examples and benches too), and src/ and
    build.rs of a dependency."""
    prefix = directory + "/"
    for path in files:
        if path.startswith(prefix) and path.endswith(".rs"):
            rest = path[len(prefix):]
            if named or rest.startswith("src/") or rest == "build.rs":
                yield path


@functools.lru_cache(maxsize=None)
def rust_file_includes(root, path):
    """(kind, literal) of every #[path] and include*! literal in one Rust file."""
    text = read_text(root, path)
    return tuple((kind, name) for kind, regex in (("#[path]", RUST_PATH), ("include", RUST_INCLUDE))
                 for name in regex.findall(text))


def rust_source_inputs(root, files, directories, named_directories):
    """Files the crates' sources pull in by #[path] or include_str!/include_bytes!/include!
    literals (cargo metadata does not report them), and the ones that do not resolve."""
    pending = sorted({path for directory in directories
                      for path in rust_sources(files, directory, directory in named_directories)})
    seen, found, errors = set(pending), set(), []
    while pending:
        path = pending.pop()
        source = PurePosixPath(path)
        for kind, name in rust_file_includes(root, path):
            # A #[path] module is relative to the declaring file's directory; inside an
            # inline module of a non-mod.rs file it is relative to <dir>/<stem>.
            candidates = [normalise(source.parent / name)]
            if kind == "#[path]" and source.name not in ("lib.rs", "main.rs", "mod.rs"):
                candidates.append(normalise(source.parent / source.stem / name))
            target = next((candidate for candidate in candidates if candidate in files), None)
            if target is None:
                errors.append(f"{path}: {kind} \"{name}\" is not a tracked file")
                continue
            found.add(target)
            if target.endswith(".rs") and target not in seen:
                seen.add(target)
                pending.append(target)
    return found, errors


def script_code(path, text):
    """A script without its comments, and for Python without its docstrings and other
    triple-quoted text (descriptions, not file reads)."""
    if not path.endswith(".py"):
        return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))
    kept = []
    try:
        for token in tokenize.generate_tokens(io.StringIO(text).readline):
            if token.type == tokenize.COMMENT:
                continue
            if token.type == tokenize.STRING and re.match(r"[A-Za-z]*('''|\"\"\")", token.string):
                continue
            kept.append(token.string)
    except (tokenize.TokenError, SyntaxError):
        return text
    return " ".join(kept)


@functools.lru_cache(maxsize=None)
def script_tokens(root, path):
    """The path-like tokens of one script (see script_references)."""
    text = read_text(root, path)
    code = script_code(path, text)
    tokens = set(PATH_TOKEN.findall(code))
    if path.endswith(".py"):
        for first, rest in PY_JOIN.findall(code):
            tokens.add("/".join([first] + PY_PART.findall(rest)))
        for module, modules in PY_IMPORT.findall(text):
            for name in [module] if module else modules.split(","):
                tokens.add(name.strip().replace(".", "/") + ".py")
    return frozenset(tokens)


def script_references(root, files, path):
    """Tracked files a script names: modules it imports from its own directory, literal
    repository paths, paths it joins from literals, and file names next to it."""
    tokens = script_tokens(root, path)
    found = set()
    parent = PurePosixPath(path).parent
    for token in tokens:
        # A name with a directory may be repository-relative; a bare or ./ name is the script's.
        bases = [parent] + ([PurePosixPath(".")] if "/" in token and not token.startswith(".") else [])
        for base in bases:
            candidate = normalise(base / token)
            if candidate in files and candidate != path:
                found.add(candidate)
    return found


def job_references(job, files, directories):
    """Tracked files a job names: run, read or discovered as tests (from the repository
    root, or from rust/ after `cd rust`), crate files behind a shell variable, and the
    files a tool it runs reads implicitly (TOOL_INPUTS)."""
    found = {path for regex, paths in TOOL_INPUTS if regex.search(job) for path in paths
             if path in files}
    for token in PATH_TOKEN.findall(job):
        for base in ("", "rust/"):
            candidate = normalise(base + token)
            if candidate in files:
                found.add(candidate)
    for directory, pattern in DISCOVER.findall(job):
        regex = glob_regex(normalise(directory) + "/**/" + pattern)
        found |= {path for path in files if regex.match(path)}
    for token in VARIABLE_PATH.findall(job):
        regex = glob_regex(re.sub(r"\$\{?\w+\}?", "*", token))
        found |= {path for path in files if regex.match(path)
                  and any(path.startswith(directory + "/") for directory in directories)}
    return found


def follow_scripts(root, files, start):
    """start, and everything the scripts in it read or run in turn. The shared oracle
    harness is not followed: it reads every adapter, and each adapter's files are that
    unit's own input (the rust-port gate is the cross-unit check)."""
    found, pending = set(start), sorted(start)
    while pending:
        path = pending.pop()
        if PurePosixPath(path).suffix not in SCRIPT_SUFFIXES or path in HARNESS:
            continue
        for target in script_references(root, files, path) - found:
            found.add(target)
            pending.append(target)
    return found


def replays_every_corpus(root, path):
    """Whether a script replays every unit's corpus: a Python script that names the case
    directory and globs *.jsonl (test_*_isolation.py). A script that globs another
    directory as well only widens its job's filter."""
    if not path.endswith(".py"):
        return False
    code = script_code(path, read_text(root, path))
    return bool(CASES_DIRECTORY.search(code) and CORPUS_GLOB.search(code))


@functools.lru_cache(maxsize=None)
def unit_pattern(unit):
    return re.compile(r"(?<![\w.-])" + re.escape(unit) + r"(?![\w-])")


def mentions_unit(text, units):
    # The substring test rules out almost every file before the slower bounded search.
    return any(unit in text and unit_pattern(unit).search(text) for unit in units)


def oracle_inputs(root, files, units, references):
    """The unit's own overlay files (outside HARNESS and NOT_UNIT_INPUTS)."""
    overlay = sorted(path for path in files if path.startswith(ORACLE))
    excluded = set(HARNESS) | set(NOT_UNIT_INPUTS)
    texts = {path: read_text(root, path) for path in overlay if path not in excluded}
    chosen = {path for path, text in texts.items() if mentions_unit(text, units)}
    # A file the job, its crates or its scripts name is an input even when shared (a
    # native harness that copies protocol.cpp).
    chosen |= {path for path in references if path in files and path not in NOT_UNIT_INPUTS}
    changed = True
    while changed:
        changed = False
        for path in sorted(chosen):
            for name in findall(INCLUDE, root, path) if path in texts else ():
                parent = PurePosixPath(path).parent
                for base in (parent, PurePosixPath(ORACLE), PurePosixPath(ORACLE + "reference"),
                             PurePosixPath(ORACLE + "shims")):
                    candidate = (base / name).as_posix()
                    if candidate in texts and candidate not in chosen:
                        chosen.add(candidate)
                        changed = True
                    if candidate in texts or candidate in excluded:
                        break
        headers = {PurePosixPath(path).name for path in chosen
                   if path.endswith((".h", ".inc")) and path.count("/") > 2}
        for path, text in texts.items():
            if path.startswith(ORACLE + "reference/") and path not in chosen and any(
                    PurePosixPath(name).name in headers for name in findall(INCLUDE, root, path)):
                chosen.add(path)
                changed = True
    return chosen


def job_text(text):
    match = re.search(r"^jobs:\s*$", text, re.M)
    return text[match.end():] if match else ""


def reusable_jobs(root, workflow_rel, text, stack=()):
    """Follow same-commit local reusable workflows, rejecting missing/cyclic calls."""
    if workflow_rel in stack:
        raise ValueError("cyclic reusable workflow: " + workflow_rel)
    job = job_text(text)
    children = []
    for child in re.findall(r"^    uses: \./(\S+)\s*$", job, re.M):
        if (not re.fullmatch(r"\.github/workflows/[\w-]+\.yml", child)
                or not (root / child).is_file()):
            raise ValueError("invalid or missing reusable workflow: " + child)
        children.append(child)
        nested, paths = reusable_jobs(root, child, (root / child).read_text(encoding="utf-8"),
                                      (*stack, workflow_rel))
        job += "\n" + nested
        children.extend(paths)
    # The bounded shared entrypoint expands later consumers from the same catalog.
    # Their source specs remain actual generator inputs after they stop being `uses` calls.
    if 'port/tools/generate_shared_consumers.py --check' in job:
        catalog = json.loads((root / 'port/tools/shared_oracle_jobs.json').read_text())
        for entry in catalog.values():
            child = entry['workflow']
            if (not re.fullmatch(r"\.github/workflows/[\w-]+\.yml", child)
                    or not (root / child).is_file()):
                raise ValueError('invalid or missing generated consumer: ' + child)
            children.append(child)
    return job, children


def derive(root, workflow_rel, text, files, packages, all_units):
    """The derived filter for one workflow: ordered paths and problems found."""
    try:
        job, child_workflows = reusable_jobs(root, workflow_rel, text)
    except ValueError as error:
        return [], [str(error)]
    errors = []
    units = sorted(unit for unit in all_units if mentions_unit(job, (unit,)))
    if not units:
        errors.append("names no unit (port/units/<id>.toml) in its job")
    roots = {"kicad-difftest"}
    for name in PACKAGE.findall(job):
        if name not in packages:
            errors.append(f"names an unknown package: {name}")
        else:
            roots.add(name)
    roots |= {name for name in BINARY.findall(job) if name in packages}
    directories, named_directories, closure_errors = rust_closure(root, packages, roots)
    errors += closure_errors
    crate_patterns = sorted(directory + "/**" for directory in directories)
    included, include_errors = rust_source_inputs(root, files, directories, named_directories)
    errors += include_errors
    inputs = follow_scripts(root, files, job_references(job, files, directories) | included)
    covered = crate_patterns + list(CARGO)
    other = sorted(path for path in inputs if not path.startswith(ORACLE)
                   and not any(matches(pattern, path) for pattern in covered))
    references = set(ORACLE_FILE.findall(job)) | {path for path in inputs if path.startswith(ORACLE)}
    for name in sorted(roots):
        directory = packages[name][0]
        if name == "kicad-difftest":
            continue
        for path in sorted(files):
            if path.startswith(directory + "/") and PurePosixPath(path).suffix in TEXT_SUFFIXES:
                references |= set(findall(ORACLE_FILE, root, path))
    # Only a job that builds the shared oracle depends on its whole harness.
    builds_oracle = ORACLE + "build.sh" in job
    harness = list(HARNESS) if builds_oracle else []
    own = oracle_inputs(root, files, units, references) - set(harness)
    # A job that replays every unit's corpus reads every case file and, through the oracle
    # it builds, every adapter: no per-unit list can name them, so they are derived as globs.
    replay = []
    if any(replays_every_corpus(root, path) for path in sorted(inputs)):
        replay = [ALL_CORPORA] + ([ALL_OVERLAY] if builds_oracle else [])

    def uncovered(paths):
        return [path for path in paths if not any(matches(pattern, path) for pattern in replay)]

    records = list(RECORDS)
    for unit in units:
        records += [f"port/cases/{unit}.jsonl", f"port/goldens/{unit}.jsonl",
                    f"port/goldens/evidence/{unit}*", f"port/units/{unit}.toml"]
    records += [workflow_rel] + sorted(set(child_workflows))
    other = [path for path in other if not any(matches(pattern, path) for pattern in records)]
    paths = (crate_patterns + list(CARGO) + uncovered(other) + replay + uncovered(harness)
             + uncovered(sorted(own)) + uncovered(records))
    return paths, errors


def filter_block(lines):
    """(start, end, items) of the pull_request paths list: lines[start:end] are its entries.

    items are (entry, [preceding comment lines]) in order.
    """
    start = None
    for index, line in enumerate(lines):
        if re.match(r"^  pull_request:\s*$", line):
            start = index
            break
    if start is None:
        return None
    for index in range(start + 1, len(lines)):
        line = lines[index]
        if line.strip() and not line.startswith("    "):
            return None
        if re.match(r"^    paths:\s*$", line):
            begin = end = index + 1
            items, comments = [], []
            while end < len(lines) and (lines[end].startswith("      ") or not lines[end].strip()):
                stripped = lines[end].strip()
                if stripped.startswith("#"):
                    comments.append(lines[end].rstrip("\n"))
                elif stripped.startswith("- "):
                    items.append((stripped[2:].strip().strip("\"'"), comments))
                    comments = []
                elif stripped:
                    return None
                end += 1
            while end > begin and not lines[end - 1].strip():
                end -= 1
            return begin, end, items
    return None


def apt_errors(text):
    return [f"apt-get {match['verb']} without Acquire::Retries"
            for match in APT.finditer(text) if "Acquire::Retries" not in match["args"]]


def analyse(root, workflow, files, packages, all_units, text=None):
    """Problems, derived paths and kept extras for one workflow file."""
    rel = f"{WORKFLOWS}/{workflow.name}"
    text = workflow.read_text(encoding="utf-8") if text is None else text
    errors = apt_errors(text)
    block = filter_block(text.splitlines(keepends=True))
    if block is None:
        return errors + ["no pull_request paths filter"], [], []
    items = block[2]
    derived, derive_errors = derive(root, rel, text, files, packages, all_units)
    errors += derive_errors
    current = [entry for entry, _ in items]
    for path in derived:
        if path not in current:
            errors.append(f"missing derived path: {path}")
    extras = []
    for entry, comments in items:
        if entry in derived:
            continue
        if entry.startswith("!"):
            errors.append(f"negated path not supported: {entry}")
            continue
        hits = [path for path in files if matches(entry, path)]
        if entry.startswith(ORACLE) and any(char in entry for char in "*?["):
            errors.append(f"{entry} is a glob over the oracle overlay: name the files the job reads")
        elif not hits:
            errors.append(f"extra path matches no tracked file: {entry}")
        elif all(any(matches(path_, hit) for path_ in derived) for hit in hits):
            errors.append(f"extra path is already covered by the derived paths: {entry}")
        else:
            extras.append((entry, comments))
    return errors, derived, extras


GENERATED = ("      # Derived by port/tools/check_live_triggers.py (port/AGENTS.md, \"Live workflow\n"
             "      # triggers\"): the unit's Rust closure and source includes, the scripts the\n"
             "      # job runs and what they read, the oracle harness and adapter, and records.\n")
OLD_GENERATED = ("      # Derived by port/tools/check_live_triggers.py (port/AGENTS.md, \"Live workflow\n"
                 "      # triggers\"): the unit's Rust closure, oracle adapter, harness and records.\n")
EXTRA = "      # Further inputs of this job the derivation cannot see.\n"


def rewrite(text, derived, extras):
    lines = text.splitlines(keepends=True)
    begin, end, _ = filter_block(lines)
    block = [GENERATED] + [f"      - {path}\n" for path in derived]
    if extras:
        block.append(EXTRA)
        for entry, comments in extras:
            block += [comment + "\n" for comment in comments
                      if comment.strip() not in (GENERATED + OLD_GENERATED + EXTRA)]
            block.append(f"      - {entry}\n")
    return "".join(lines[:begin] + block + lines[end:])


def context(root):
    files = tracked_files(root)
    units = {PurePosixPath(path).stem for path in files
             if path.startswith("port/units/") and path.endswith(".toml")}
    return files, cargo_packages(root), units


def live_workflows(root, names=None):
    if names:
        return [Path(name) if Path(name).is_absolute() else root / name for name in names]
    return sorted((root / WORKFLOWS).glob(LIVE_GLOB))


def check(root, names=None, write=False):
    files, packages, units = context(root)
    failures = 0
    for workflow in live_workflows(root, names):
        errors, derived, extras = analyse(root, workflow, files, packages, units)
        if write and derived:
            text = workflow.read_text(encoding="utf-8")
            updated = rewrite(text, derived, extras)
            updated = re.sub(r"(apt-get)(\s+)(update|install)\b",
                             r"\1 -o Acquire::Retries=5\2\3", updated) if apt_errors(updated) else updated
            if updated != text:
                workflow.write_bytes(updated.encode("utf-8"))
            errors, derived, extras = analyse(root, workflow, files, packages, units)
        for error in errors:
            print(f"{workflow.name}: {error}")
        failures += bool(errors)
    for workflow in sorted((root / WORKFLOWS).glob("rust-*.yml")):
        if workflow.match(LIVE_GLOB) or (names and workflow not in live_workflows(root, names)):
            continue
        for error in apt_errors(workflow.read_text(encoding="utf-8")):
            print(f"{workflow.name}: {error}")
            failures += 1
    if failures:
        print(f"{failures} workflow(s) drift from the live trigger rule (port/AGENTS.md)")
        return 1
    print(f"{len(live_workflows(root, names))} live workflow filters follow the trigger rule")
    return 0


def triggered(root, base, revision):
    changed = [line for line in git(root, "diff", "--name-only", f"{base}...HEAD").splitlines() if line]
    if revision:
        names = [line for line in git(root, "ls-tree", "--name-only", revision, WORKFLOWS + "/").splitlines()
                 if matches(WORKFLOWS + "/" + LIVE_GLOB, line)]
        texts = {PurePosixPath(name).name: git(root, "show", f"{revision}:{name}") for name in names}
    else:
        texts = {path.name: path.read_text(encoding="utf-8") for path in live_workflows(root)}
    hits = []
    for name, text in sorted(texts.items()):
        block = filter_block(text.splitlines(keepends=True))
        patterns = [entry for entry, _ in block[2]] if block else []
        if any(matches(pattern, path) for pattern in patterns for path in changed):
            hits.append(name)
    print("\n".join(hits))
    print(f"{len(hits)} of {len(texts)} live workflows triggered by {len(changed)} changed files")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--write", action="store_true", help="rewrite the filters to the derived paths")
    parser.add_argument("--print", dest="show", metavar="WORKFLOW", help="print one workflow's derived paths")
    parser.add_argument("--triggered", metavar="BASE", help="list workflows a diff BASE...HEAD triggers")
    parser.add_argument("--at", metavar="REV", help="with --triggered: read the workflows at REV")
    parser.add_argument("workflows", nargs="*", help="workflow files (default: every live workflow)")
    args = parser.parse_args()
    root = args.root.resolve()
    if args.triggered:
        return triggered(root, args.triggered, args.at)
    if args.show:
        files, packages, units = context(root)
        workflow = live_workflows(root, [args.show])[0]
        errors, derived, extras = analyse(root, workflow, files, packages, units)
        print("\n".join(derived + [entry for entry, _ in extras]))
        for error in errors:
            print(f"{workflow.name}: {error}", file=sys.stderr)
        return 0
    return check(root, args.workflows, args.write)


if __name__ == "__main__":
    sys.exit(main())
