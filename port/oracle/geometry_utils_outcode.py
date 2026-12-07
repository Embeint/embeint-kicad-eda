#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Expose the unchanged pinned inline clipOutCode body to its adapter.

geometry_utils.cpp defines this inline function without declaring it in a public
header. Copy exactly its byte interval into a build header inside a private
namespace; no hand-maintained C++ replacement or numerical oracle is supplied.
"""
import argparse
from pathlib import Path


def extract(source: bytes) -> bytes:
    start = source.index(b"inline int clipOutCode(")
    end = source.index(b"\n\nbool ClipLine(", start)
    fragment = source[start:end]
    if fragment.count(b"inline int clipOutCode(") != 1 or not fragment.rstrip().endswith(b"}"):
        raise ValueError("unexpected pinned outcode interval")
    return fragment


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.write_bytes(extract(args.source.read_bytes()))


if __name__ == "__main__":
    main()
