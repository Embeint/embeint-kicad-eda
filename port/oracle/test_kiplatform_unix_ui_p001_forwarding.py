#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Static forwarding guard for the --wrap fakes of libs.kiplatform.os.unix.application.ui.p001.

For every symbol in CMakeLists.txt's KIPLATFORM_UNIX_UI_WRAPPED list, the adapter
(shims/kiplatform_unix_ui_p001.cpp) must define the wrapper with a path that reaches the real
function when no case is armed (a __real_ call, libsecret's va_list body for a variadic
function, or the syscall trampoline's jump), and test_kiplatform_unix_ui_p001_unarmed.cpp must
call the function. The adapter must not contain an aborting unarmed branch, and no variadic
wrapper may read an argument with va_arg before it knows the caller passed one: syscall is
forwarded by an assembly trampoline, open/open64 read the mode only for the flags glibc's
open() reads it for.
"""
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
CMAKE = HERE / "CMakeLists.txt"
ADAPTER = HERE / "shims/kiplatform_unix_ui_p001.cpp"
UNARMED = HERE / "test_kiplatform_unix_ui_p001_unarmed.cpp"

# The wx C++ functions are wrapped by their mangled names; the test calls them by name.
DEMANGLED = {
    "_Z8wxGetEnvRK8wxStringPS_": "wxGetEnv",
    "_Z8wxSetEnvRK8wxStringS1_": "wxSetEnv",
    "_Z17wxGetActiveWindowv": "wxGetActiveWindow",
    "_Z19wxGetTopLevelParentP12wxWindowBase": "wxGetTopLevelParent",
    "_ZN10wxFileName10FileExistsERK8wxString": "FileExists",
    "_Z12wxRemoveFileRK8wxString": "wxRemoveFile",
}
VARIADIC_LIBSECRET = {
    "secret_password_store_sync": "secret_password_storev_sync",
    "secret_password_store": "secret_password_storev",
    "secret_password_lookup_sync": "secret_password_lookupv_sync",
    "secret_password_lookup": "secret_password_lookupv",
    "secret_password_clear_sync": "secret_password_clearv_sync",
    "secret_attributes_build": "forwardedAttributes",
}


def wrapped():
    text = CMAKE.read_text(encoding="utf-8")
    block = re.search(r"set\( KIPLATFORM_UNIX_UI_WRAPPED(.*?)\)", text, re.S)
    if not block:
        raise AssertionError("KIPLATFORM_UNIX_UI_WRAPPED not found")
    return block.group(1).split()


def body(source, symbol):
    """The text of __wrap_<symbol>'s definition, up to its closing brace at column 0."""
    match = re.search(r"^[^\n;]*\b__wrap_" + re.escape(symbol) + r"\(([^)]*)\)\n\{\n(.*?)^\}\n",
                      source, re.S | re.M)
    return match.group(2) if match else None


def main():
    source = ADAPTER.read_text(encoding="utf-8")
    test = UNARMED.read_text(encoding="utf-8")
    problems = []
    if re.search(r"\bunarmed\(", source):
        problems.append("adapter still has an aborting unarmed() branch")
    if re.search(r"__wrap_syscall\s*\(\s*long\s+\w+\s*,\s*\.\.\.", source):
        problems.append("__wrap_syscall is a C++ variadic function")
    if "jmp __real_syscall@PLT" not in source or "je kiplatformUnixUiGettid" not in source:
        problems.append("syscall trampoline missing")
    symbols = wrapped()
    for symbol in symbols:
        name = DEMANGLED.get(symbol, symbol)
        if not re.search(r"\b" + re.escape(name) + r"\s*\(", test):
            problems.append(f"{symbol}: not called by the unarmed test")
        if symbol == "syscall":
            continue
        text = body(source, symbol)
        if text is None:
            problems.append(f"{symbol}: no __wrap_ definition")
            continue
        forward = VARIADIC_LIBSECRET.get(symbol, "__real_" + symbol)
        if forward not in text:
            problems.append(f"{symbol}: no forwarding call to {forward}")
        if "va_arg" in text and symbol not in ("open", "open64"):
            problems.append(f"{symbol}: reads va_arg itself")
        if symbol in ("open", "open64"):
            guard = text.index("openNeedsMode") if "openNeedsMode" in text else -1
            if guard < 0 or text.index("va_arg") < guard:
                problems.append(f"{symbol}: reads the mode before checking the flags")
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        raise SystemExit(1)
    print(f"{len(symbols)} wrapped symbols: each forwards unarmed and is called by the test")


if __name__ == "__main__":
    main()
