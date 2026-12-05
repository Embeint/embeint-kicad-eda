#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""include.tool.application.ui.p005: compile genuine, unrenamed header expressions.

Ill-formed expressions are compile diagnostics, distinct from runtime UB controls.
No constructor or backend is substituted or linked. Positive function definitions
instantiate their inline bodies; negatives must fail to compile individually.
"""
import argparse
import hashlib
import json
from pathlib import Path
import shlex
import subprocess
import tempfile

PRELUDE = '''#include <wx/window.h>
#include <tool/tool_manager.h>
#include <tool/tools_holder.h>
#include <commit.h>
#include <type_traits>
class DERIVED_COMMIT : public COMMIT {};
void probe(TOOL_MANAGER& manager, const TOOL_ACTION& action, const std::string& name,
           COMMIT* commit, DERIVED_COMMIT* derived, int value) {
'''
POSITIVE = [
    'manager.RunAction(name);', 'manager.RunAction(action);',
    'manager.PostAction(name);', 'manager.PostAction(action);',
    'manager.RunAction(name,value);', 'manager.RunAction(action,value);',
    'manager.RunAction<const int&>(name,value);',
    'manager.PostAction(name,value);', 'manager.PostAction(action,value);',
    'manager.RunSynchronousAction(action,commit);',
    'manager.RunSynchronousAction(action,commit,value);',
    'manager.RunSynchronousAction(action,commit,derived);',
    'manager.PostAPIAction(action,commit);',
    'manager.RunAction(name,commit);', 'manager.RunAction(name,derived);',
    'manager.RunAction(name,nullptr);', 'manager.PostAction(name,commit);',
    'manager.RunAction<const int&>(action,value);',
    'manager.PostAction<const int&>(name,value);',
    'manager.PostAction<const int&>(action,value);',
    'manager.RunSynchronousAction<const int&>(action,commit,value);',
    'static_assert(std::is_same_v<decltype(manager.PostAction(action)),void>);',
    'static_assert(std::is_same_v<decltype(manager.PostAction(name)),bool>);',
    'static_assert(std::is_same_v<decltype(manager.PostAction(action,value)),bool>);',
    'static_assert(!std::is_copy_constructible_v<SCOPED_TOOL_PUSHER>);',
    'static_assert(!std::is_move_constructible_v<SCOPED_TOOL_PUSHER>);',
]
NEGATIVE = [
    'static_cast<bool (TOOL_MANAGER::*)(const std::string&, const int&)>(&TOOL_MANAGER::RunAction<const int&>);',
    'manager.RunAction<COMMIT*&>(name,commit);',
    'manager.RunAction(action,commit);', 'manager.RunAction(action,derived);',
    'manager.RunAction(action,nullptr);',
    'manager.PostAction(action,commit);', 'manager.PostAction(action,derived);',
    'manager.PostAction(action,nullptr);',
    'manager.RunAction<COMMIT>(name,*commit);',
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', type=Path, required=True)
    parser.add_argument('--build', type=Path, required=True)
    parser.add_argument('--report', type=Path)
    args = parser.parse_args()
    database = json.loads((args.build / 'compile_commands.json').read_text())
    command = next(c for c in database if c['file'].endswith('/shims/tool_framework_p005.cpp'))
    tokens = command.get('arguments') or shlex.split(command['command'])
    # Preserve the common genuine-header compile profile, remove the foreign fixture
    # include path, output and source file. Never reuse its renaming (all are in its TU).
    flags, skip = [], False
    for token in tokens[1:]:
        if skip:
            skip = False
            continue
        if token in ['-o', '-c']:
            skip = token == '-o'
            continue
        if token == command['file'] or 'tool_framework_include' in token:
            continue
        flags.append(token)
    results = []
    with tempfile.TemporaryDirectory(prefix='tool-header-instantiations-') as temp:
        path = Path(temp) / 'probe.cpp'
        for category, expressions, success in [('positive', POSITIVE, True), ('ill-formed', NEGATIVE, False)]:
            for expression in expressions:
                source = PRELUDE + expression + '\n}\n'
                path.write_text(source)
                proc = subprocess.run([tokens[0], *flags, '-fsyntax-only', str(path)],
                                      cwd=command['directory'], text=True, capture_output=True)
                if (proc.returncode == 0) != success:
                    raise SystemExit(f'{category}: {expression}\n{proc.stderr}')
                if not success and ('error:' not in proc.stderr or 'probe.cpp' not in proc.stderr):
                    raise SystemExit('negative compile did not diagnose the requested expression')
                results.append(dict(category=category, expression=expression,
                                    source_sha256=hashlib.sha256(source.encode()).hexdigest(),
                                    returncode=proc.returncode, diagnostics=proc.stderr))
        # Full-call selection differs from named-candidate viability. Preserve
        # unrenamed native assembly proving construction plus the action overload.
        source = PRELUDE + 'manager.RunAction<const int&>(name,value);\n}\n'
        path.write_text(source)
        assembly_path = Path(temp) / 'fallback.s'
        subprocess.run([tokens[0], *flags, '-O0', '-S', str(path), '-o', str(assembly_path)],
                       cwd=command['directory'], text=True, capture_output=True, check=True)
        assembly = assembly_path.read_text()
        calls = [line.strip() for line in assembly.splitlines() if 'call' in line]
        selected = [line for line in calls if '_ZN11TOOL_ACTIONC' in line
                    or '_ZN12TOOL_MANAGER11doRunActionERK11TOOL_ACTION' in line]
        if not any('_ZN11TOOL_ACTIONC' in line for line in selected) or not any(
                '_ZN12TOOL_MANAGER11doRunActionERK11TOOL_ACTION' in line for line in selected):
            raise SystemExit('full-call assembly does not prove action-constructor/action-overload selection')
    result = dict(compiler=subprocess.check_output([tokens[0], '--version'], text=True),
                  header_sha256=hashlib.sha256((args.source / 'include/tool/tool_manager.h').read_bytes()).hexdigest(),
                  flags=flags, positive=len(POSITIVE), ill_formed=len(NEGATIVE), results=results,
                  fallback_selected_calls=selected, fallback_assembly_sha256=hashlib.sha256(assembly.encode()).hexdigest(),
                  fallback_assembly=assembly)
    if args.report:
        args.report.write_text(json.dumps(result, indent=2) + '\n')
    print(f'{len(POSITIVE)} genuine-header instantiations and {len(NEGATIVE)} compile-time refusals')


if __name__ == '__main__':
    main()
