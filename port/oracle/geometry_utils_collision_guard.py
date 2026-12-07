#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Instrument the pinned chain-pair traversal for preflight, never for replies.

Keep native spatial-index candidate ordering and short circuiting. Only straight
SEG::Collide call sites gain a checked preflight callback. Arc-free fixtures and
null output pointers are required by the includer's explicit guard contract.
"""
import argparse
from pathlib import Path
import re


def extract(source: bytes) -> bytes:
    start = source.index(b'static inline bool Collide( const SHAPE_LINE_CHAIN_BASE& aA, const SHAPE_LINE_CHAIN_BASE& aB,')
    end = source.index(b'static inline bool Collide( const SHAPE_RECT& aA, const SHAPE_LINE_CHAIN_BASE& aB,', start)
    fragment = source[start:end]
    pattern = rb'(a_segs\[i\]|a_seg|aASeg|index\.Segment\( aIndex \))\.Collide\( '
    fragment, count = re.subn(pattern, rb'guardPair( \1, ', fragment)
    # All six pair-call sites, including the output-producing branch, must
    # remain accounted for if the pinned traversal ever changes.
    if count != 6:
        raise ValueError(f'unexpected straight-pair call-site count: {count}')
    return fragment


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source',type=Path)
    parser.add_argument('output',type=Path)
    args = parser.parse_args()
    args.output.write_bytes(extract(args.source.read_bytes()))


if __name__ == '__main__':
    main()
