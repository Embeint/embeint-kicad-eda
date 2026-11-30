#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Check, or rewrite, the pull-request path filters of the unit live workflows.

Each `.github/workflows/rust-*-live.yml` runs on a pull request only when the
request changes one of that unit's own inputs. The rule (port/AGENTS.md, "Live
workflow triggers") derives the inputs from the job itself:

* Rust: the workspace closure (cargo metadata) of every package the job names
  with -p or runs from rust/target, kicad-difftest included; every dependency
  kind of a named package, normal and build dependencies of the rest. Plus
  rust/Cargo.toml, rust/Cargo.lock and rust/vendor/**, and any other rust/ file
  the job names.
* Oracle: the shared harness every adapter is built and driven through
  (HARNESS), and the unit's own overlay files: those that name one of the job's
  units, those the job or its named crates refer to by path, their local
  includes, and reference/ sources that include one of those headers.
  CMakeLists.txt and registry.cpp gain an entry for every new adapter; they are
  not a unit's input. The rust-port gate builds the same oracle and compares
  every unit's corpus, so it is the cross-unit check for them.
* Records: both .gitattributes files, and for every unit the job names its
  case, golden, golden evidence and unit record. And the workflow itself.

Extra filter entries are kept (an input the derivation cannot see, such as a
generator another unit's script imports) when they match a tracked file and
are not already covered. A filter must not match CMakeLists.txt or
registry.cpp. Every apt-get update/install in a rust-*.yml workflow must retry
downloads (Acquire::Retries).

  check_live_triggers.py                  check every live workflow (exit 1 on drift)
  check_live_triggers.py --write          rewrite the filters to the derived paths
  check_live_triggers.py --print FILE     print one workflow's derived paths
  check_live_triggers.py --triggered BASE [--at REV]
                                          list the live workflows a diff BASE...HEAD
                                          triggers (with the filters at REV)
"""
import argparse
import functools
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ".github/workflows"
LIVE_GLOB = "rust-*-live.yml"
ORACLE = "port/oracle/"

# Shared harness: a change here changes how every adapter is built or driven.
HARNESS = tuple(ORACLE + name for name in (
    "audit.py", "build.sh", "main.cpp", "pin.py", "prepare.py", "protocol.cpp",
    "protocol.h", "registry.h", "verify_archive.py"))
# Appended to by every new adapter: compared by the rust-port gate, never a unit's input.
SHARED_REGISTRATION = (ORACLE + "CMakeLists.txt", ORACLE + "registry.cpp")
# Descriptions of every unit, and tests of the harness itself that only build.sh's
# ctest (in every live job and the gate) runs: not a unit's input.
NOT_UNIT_INPUTS = SHARED_REGISTRATION + tuple(ORACLE + name for name in (
    "README.md", "validation.md", "test_protocol.py", "test_guards.py", "test_dispatch.cpp"))
RECORDS = (".gitattributes", "port/.gitattributes")
CARGO = ("rust/Cargo.toml", "rust/Cargo.lock", "rust/vendor/**")
APT = re.compile(r"\bapt-get\b(?P<args>[^\n]*?)\b(?P<verb>update|install)\b")
INCLUDE = re.compile(r'^\s*#\s*include\s+"([^"]+)"', re.M)
PACKAGE = re.compile(r"(?:\s-p|--package)[ =]+([A-Za-z0-9_-]+)")
BINARY = re.compile(r"rust/target/(?:[\w-]+/)?(?:debug|release)/([A-Za-z0-9_-]+)\b(?!/)")
RUST_FILE = re.compile(r"\brust/[A-Za-z0-9_][\w./-]*[\w]")
ORACLE_FILE = re.compile(r"\bport/oracle/[\w./-]*[\w]")
TEXT_SUFFIXES = {".py", ".rs", ".mjs", ".js", ".toml", ".md", ".sh", ".json", ".jsonl", ".txt"}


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
    # Filters only name port, Rust, workflow and attribute files; skip the KiCad tree itself.
    return set(git(root, "ls-files", "-z", "--", "port", "rust", ".github",
                   ".gitattributes").split("\0")) - {""}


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


def relative(root, path):
    try:
        return PurePosixPath(Path(path).resolve().relative_to(root.resolve())).as_posix()
    except ValueError:
        return None


def rust_closure(root, packages, roots):
    """Crate directories the named packages build from, and any problem found."""
    directories, errors, seen = set(), [], set()
    pending = [(name, True) for name in sorted(roots)]
    by_directory = {directory: name for name, (directory, _) in packages.items()}
    while pending:
        name, named = pending.pop()
        if (name, named) in seen:
            continue
        seen.add((name, named))
        directory, dependencies = packages[name]
        directories.add(directory)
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
    return directories, errors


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
    # A file the job or its crates name is an input even when shared (a native harness
    # that copies protocol.cpp), except the registration files the gate covers.
    chosen |= {path for path in references if path in files and path not in SHARED_REGISTRATION}
    changed = True
    while changed:
        changed = False
        for path in sorted(chosen):
            for name in INCLUDE.findall(texts.get(path, "")):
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
                    PurePosixPath(name).name in headers for name in INCLUDE.findall(text)):
                chosen.add(path)
                changed = True
    return chosen


def job_text(text):
    match = re.search(r"^jobs:\s*$", text, re.M)
    return text[match.end():] if match else ""


def derive(root, workflow_rel, text, files, packages, all_units):
    """The derived filter for one workflow: ordered paths and problems found."""
    job = job_text(text)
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
    directories, closure_errors = rust_closure(root, packages, roots)
    errors += closure_errors
    crate_patterns = sorted(directory + "/**" for directory in directories)
    other_rust = sorted({path for path in RUST_FILE.findall(job)
                         if path in files and not any(matches(p, path) for p in crate_patterns)
                         and not any(matches(p, path) for p in CARGO)})
    references = set(ORACLE_FILE.findall(job))
    for name in sorted(roots):
        directory = packages[name][0]
        if name == "kicad-difftest":
            continue
        for path in sorted(files):
            if path.startswith(directory + "/") and PurePosixPath(path).suffix in TEXT_SUFFIXES:
                references |= set(ORACLE_FILE.findall(read_text(root, path)))
    # Only a job that builds the shared oracle depends on its whole harness.
    harness = list(HARNESS) if ORACLE + "build.sh" in job else []
    own = oracle_inputs(root, files, units, references) - set(harness)
    paths = crate_patterns + list(CARGO) + other_rust + harness + sorted(own) + list(RECORDS)
    for unit in units:
        paths += [f"port/cases/{unit}.jsonl", f"port/goldens/{unit}.jsonl",
                  f"port/goldens/evidence/{unit}*", f"port/units/{unit}.toml"]
    paths.append(workflow_rel)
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
        bad = [path for path in SHARED_REGISTRATION if matches(entry, path)]
        if bad:
            errors.append(f"{entry} matches shared registration {', '.join(bad)} (the gate covers it)")
        elif not hits:
            errors.append(f"extra path matches no tracked file: {entry}")
        elif all(any(matches(path_, hit) for path_ in derived) for hit in hits):
            errors.append(f"extra path is already covered by the derived paths: {entry}")
        else:
            extras.append((entry, comments))
    return errors, derived, extras


GENERATED = ("      # Derived by port/tools/check_live_triggers.py (port/AGENTS.md, \"Live workflow\n"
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
                      if comment.strip() not in (GENERATED + EXTRA)]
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
