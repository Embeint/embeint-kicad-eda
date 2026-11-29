#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public corpus and refusal controls for libs.kiplatform.include.application.ui.p001.

Writes port/cases/<unit>.jsonl (requests only; every one is inside the defined domain of
libs/kiplatform/include/printing.h: any int is a PRINT_RESULT, since the scoped enumeration's
underlying type is int, and any int32 wchar_t string and byte string is a value) and
port/oracle/fixtures/kiplatform-printing-p001-controls.jsonl (malformed requests both adapters
must refuse, with the expected refusal). It never computes a reference reply. Inputs are
boundary values and a splitmix64 stream with a fixed seed; integers only, so the output is
byte-identical on every host. `--check` verifies the committed files.
"""
import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = "libs.kiplatform.include.application.ui.p001"
CASES = ROOT / "port/cases" / (UNIT + ".jsonl")
CONTROLS = ROOT / "port/oracle/fixtures/kiplatform-printing-p001-controls.jsonl"
EXPECTED = ROOT / "rust/kicad-kiplatform-printing-shim/expected-replies.json"
I32_MIN, I32_MAX = -(1 << 31), (1 << 31) - 1
U64_MAX = (1 << 64) - 1
MAX_UNITS, MAX_BYTES = 4096, 4096
SEED = 0x7072696E74696E67  # "printing"
# Python cannot serialize the JSON number -0 or a chosen float spelling; these tokens are
# replaced after encoding.
NEG0 = "\x00neg0"
RAW = "\x00raw:"

# Every named result, the values next to them and the int32 limits.
RESULTS = (I32_MIN, I32_MIN + 1, -(1 << 16), -2, -1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 255, 256,
           1 << 16, I32_MAX - 1, I32_MAX)
UNITS = (0, 1, -1, 0x41, 0x7F, 0x80, 0xFF, 0x100, 0xD800, 0xDBFF, 0xDC00, 0xDFFF, 0xFFFD,
         0xFFFF, 0x10000, 0x10FFFF, 0x110000, I32_MIN, I32_MAX)


class Stream:
    """splitmix64: stable across Python versions, unlike random.Random's helpers."""

    def __init__(self, seed):
        self.state = seed

    def word(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) % (1 << 64)
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) % (1 << 64)
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) % (1 << 64)
        return z ^ (z >> 31)

    def below(self, n):
        return self.word() % n

    def choice(self, items):
        return items[self.below(len(items))]

    def i32(self):
        return self.choice((self.choice(RESULTS), self.below(8), (self.word() >> 32) - (1 << 31)))

    def unit(self):
        return self.choice((self.choice(UNITS), self.below(0x80), self.below(0x110000),
                            (self.word() >> 32) - (1 << 31)))

    def units(self):
        return [self.unit() for _ in range(self.choice((0, 1, 2, 7, 64, self.below(300))))]

    def bytes(self):
        n = self.choice((0, 1, 2, 15, 16, 255, 256, self.below(1024)))
        return bytes(self.below(256) for _ in range(n)).hex()


def text(value):
    return [ord(c) for c in value]


class Corpus:
    def __init__(self):
        self.cases = []
        self.controls = []

    def case(self, name, payload):
        self.cases.append({"unit": UNIT, "case": f"{name}-{len(self.cases):05d}", "input": payload})

    def refuse(self, name, payload, message):
        self.controls.append({
            "request": {"unit": UNIT, "case": f"refuse-{name}-{len(self.controls):05d}",
                        "input": payload},
            "error": {"kind": "invalid_input", "message": message}})


def print_pdf(file, returned, current_page=None):
    payload = {"op": "print_pdf", "file": file, "returned": returned}
    if current_page is not None:
        payload["current_page"] = current_page
    return payload


def build():
    corpus = Corpus()
    case, refuse = corpus.case, corpus.refuse
    stream = Stream(SEED)

    case("constants", {"op": "constants"})

    # The genuine inline body: every named result, the default label on both sides and the
    # int32 limits, then a fixed-seed stream.
    for result in RESULTS:
        case("to-string", {"op": "to_string", "result": result})
    case("to-string", {"op": "to_string", "result": NEG0})
    for _ in range(24):
        case("to-string-random", {"op": "to_string", "result": stream.i32()})

    # The message id each result translates and the translation it returns.
    translations = ([], [0], text("Erfolg"), text("Abgebrochen"), [0x4E2D, 0x6587],
                    [0xD83D, 0xDE00], [0x1F600], [0x110000, -1, I32_MIN, I32_MAX], [0] * 5,
                    [0x41] * MAX_UNITS)
    for result in (0, 1, 2, 3, 4, 5, 6, 7, -1, I32_MIN, I32_MAX):
        for translation in translations[:4]:
            case("translated", {"op": "to_string_translated", "result": result,
                                "translation": translation})
    for translation in translations[4:]:
        case("translated-units", {"op": "to_string_translated", "result": 0,
                                  "translation": translation})
        case("translated-units", {"op": "to_string_translated", "result": 6,
                                  "translation": translation})
    case("translated", {"op": "to_string_translated", "result": NEG0, "translation": [NEG0]})
    for _ in range(32):
        case("translated-random", {"op": "to_string_translated", "result": stream.i32(),
                                   "translation": stream.units()})

    # PrintPDF through the header: the default aCurrentPage = 0 and explicit pages.
    files = ("", "612e706466", "2f746d702f6b696361642d7072696e742d4142432e706466", "00",
             "610062", "ff", "c3a92e706466", "".join(f"{i:02x}" for i in range(256)),
             "41" * MAX_BYTES)
    for file in files:
        case("print-pdf-default", print_pdf(file, 0))
        case("print-pdf-explicit", print_pdf(file, 0, 0))
        case("print-pdf-explicit", print_pdf(file, 0, 1))
    for page in (I32_MIN, -1, 0, 1, 2, 99, I32_MAX, NEG0):
        case("print-pdf-page", print_pdf("612e706466", 0, page))
    for returned in RESULTS + (NEG0,):
        case("print-pdf-returned", print_pdf("612e706466", returned))
        case("print-pdf-returned", print_pdf("612e706466", returned, 3))
    for _ in range(32):
        explicit = stream.below(2) == 1
        file, returned = stream.bytes(), stream.i32()
        case("print-pdf-random",
             print_pdf(file, returned, stream.i32() if explicit else None))

    # Refusal controls, in the adapters' validation order.
    refuse("op", {}, "expected string: op")
    for bad in (1, None, True, ["constants"], {"op": "constants"}):
        refuse("op", {"op": bad}, "expected string: op")
    for bad in ("", "Constants", "to-string", "print", "PrintPDF", "reset_print_to_file_path"):
        refuse("op", {"op": bad}, "unknown operation")
    refuse("op-order", {"op": "nope", "result": "x"}, "unknown operation")
    refuse("constants-keys", {"op": "constants", "result": 0}, "unexpected or missing field")

    bad_i32 = (I32_MAX + 1, I32_MIN - 1, U64_MAX, U64_MAX + 1, -(1 << 63) - 1, RAW + "0.0",
               RAW + "1.0", RAW + "1e3", RAW + "-0.0", "0", True, None, [0], {})
    refuse("to-string-keys", {"op": "to_string"}, "unexpected or missing field")
    refuse("to-string-keys", {"op": "to_string", "result": 0, "translation": []},
           "unexpected or missing field")
    for bad in bad_i32:
        refuse("to-string-result", {"op": "to_string", "result": bad},
               "integer out of range: result")

    good = {"op": "to_string_translated", "result": 0, "translation": [0x41]}
    refuse("translated-keys", {"op": "to_string_translated", "result": 0},
           "unexpected or missing field")
    refuse("translated-keys", {**good, "extra": 1}, "unexpected or missing field")
    for bad in bad_i32:
        refuse("translated-result", {**good, "result": bad}, "integer out of range: result")
    for bad in ("A", None, 65, {}):
        refuse("translated-array", {**good, "translation": bad}, "expected array: translation")
    refuse("translated-array", {**good, "translation": [0] * (MAX_UNITS + 1)},
           "too many entries: translation")
    for bad in bad_i32:
        refuse("translated-unit", {**good, "translation": [0x41, bad]},
               "integer out of range: translation")
    refuse("translated-order", {**good, "result": None, "translation": None},
           "integer out of range: result")

    good = print_pdf("00", 0)
    refuse("print-keys", {"op": "print_pdf", "file": "00"}, "unexpected or missing field")
    refuse("print-keys", {"op": "print_pdf", "returned": 0}, "unexpected or missing field")
    refuse("print-keys", {"op": "print_pdf", "current_page": 0, "returned": 0},
           "unexpected or missing field")
    refuse("print-keys", {**good, "extra": 1}, "unexpected or missing field")
    refuse("print-keys", {**good, "current_page": 0, "extra": 1}, "unexpected or missing field")
    for bad in (None, 0, "0", "0g", "0A", "AB", "00 ", " 00", "41" * (MAX_BYTES + 1)):
        refuse("print-file", {**good, "file": bad}, "invalid hex: file")
    for bad in bad_i32:
        refuse("print-page", {**good, "current_page": bad}, "integer out of range: current_page")
        refuse("print-returned", {**good, "returned": bad}, "integer out of range: returned")
    refuse("print-order", {**good, "file": "0", "current_page": None, "returned": None},
           "invalid hex: file")
    refuse("print-order", {**good, "current_page": None, "returned": None},
           "integer out of range: current_page")
    return corpus


def lines(records):
    def encode(record):
        line = json.dumps(record, separators=(",", ":"), ensure_ascii=False)
        line = line.replace(json.dumps(NEG0), "-0")
        return re.sub(r'"\\u0000raw:([^"]*)"', r"\1", line)
    return "".join(encode(record) + "\n" for record in records)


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
            path.write_bytes(content.encode("utf-8"))
    if stale:
        raise SystemExit("stale generated files: " + ", ".join(stale))


if __name__ == "__main__":
    main()
