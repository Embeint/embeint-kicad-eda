#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public corpus and refusal controls for
libs.kiplatform.include.kiplatform.application.thin.replacement.p001.

Writes port/cases/<unit>.jsonl (requests only; every one is inside the defined domain of
libs/kiplatform/include/kiplatform/policy.h: GetPolicyEnum<T> is instantiated only with types
static_cast defines for every std::uint32_t, and any int32 wchar_t key is a value) and
port/oracle/fixtures/kiplatform-policy-header-p001-controls.jsonl (malformed requests both
adapters must refuse, with the expected refusal). It never computes a reference reply. Inputs
are boundary values and a splitmix64 stream with a fixed seed; integers only, so the output is
byte-identical on every host. `--check` verifies the committed files.
"""
import argparse
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[2]
UNIT = "libs.kiplatform.include.kiplatform.application.thin.replacement.p001"
CASES = ROOT / "port/cases" / (UNIT + ".jsonl")
CONTROLS = ROOT / "port/oracle/fixtures/kiplatform-policy-header-p001-controls.jsonl"
EXPECTED = ROOT / "rust/kicad-kiplatform-policy-header-shim/expected-replies.json"
I32_MIN, I32_MAX, U32_MAX = -(1 << 31), (1 << 31) - 1, (1 << 32) - 1
U64_MAX = (1 << 64) - 1
MAX_UNITS = 4096
SEED = 0x706F6C6963794844  # "policyHD"
# Python cannot serialize the JSON number -0 or a chosen float spelling; these tokens are
# replaced after encoding.
NEG0 = "\x00neg0"
RAW = "\x00raw:"

TYPES = ("uint32_t", "int32_t", "uint16_t", "int16_t", "uint8_t", "int8_t", "uint64_t",
         "int64_t", "bool", "POLICY_CURL_SSL_REVOKE", "INT8_ENUM")
# Every truncation and sign boundary of the 8-, 16- and 32-bit targets.
STORED = (None, 0, 1, 2, 3, 0x7F, 0x80, 0xFF, 0x100, 0x7FFF, 0x8000, 0xFFFF, 0x10000,
          0x7FFFFFFF, 0x80000000, 0xFFFFFF7F, 0xFFFFFFFE, U32_MAX)
UNITS = (0, 1, -1, 0x41, 0x7F, 0x80, 0xFF, 0x100, 0xD800, 0xDBFF, 0xDC00, 0xDFFF, 0xFFFD,
         0xFFFF, 0x10000, 0x10FFFF, 0x110000, I32_MIN, I32_MAX)


def text(value):
    return [ord(c) for c in value]


# include/policy_keys.h: POLICY_KEY_DATACOLLECTION, POLICY_KEY_PCM and
# POLICY_KEY_REQUESTS_CURL_REVOKE (the key KiCad passes to GetPolicyEnum<T>).
KEYS = (text("curl\\SslRevoke"), text("DataCollection"), text("PluginAndContentManager"), [],
        [0], text("a\x00b"), [0xD800], [0xDFFF, 0xD800], [0x110000, -1], [I32_MIN, I32_MAX],
        [0x4E2D, 0x1F600], [0x41] * MAX_UNITS)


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

    def stored(self):
        return self.choice((self.choice(STORED), None, self.word() >> 32, self.below(512)))

    def unit(self):
        return self.choice((self.choice(UNITS), self.below(0x80), self.below(0x110000),
                            (self.word() >> 32) - (1 << 31)))

    def units(self):
        return [self.unit() for _ in range(self.choice((0, 1, 2, 7, 64, self.below(300))))]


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


def genuine(type_name, key):
    return {"op": "get_policy_enum", "type": type_name, "key": key}


def probe(type_name, key, stored):
    return {"op": "get_policy_enum_probe", "type": type_name, "key": key, "stored": stored}


def build():
    corpus = Corpus()
    case, refuse = corpus.case, corpus.refuse
    stream = Stream(SEED)

    case("constants", {"op": "constants"})

    # The genuine template over the genuine Unix GetPolicyEnumUInt, for every type and key.
    for type_name in TYPES:
        for key in KEYS:
            case("genuine", genuine(type_name, key))
    case("genuine", genuine("POLICY_CURL_SSL_REVOKE", [NEG0]))
    for _ in range(16):
        case("genuine-random", genuine(stream.choice(TYPES), stream.units()))

    # The probe: a stored value cast to each type at every truncation and sign boundary, and
    # no stored value.
    for type_name in TYPES:
        for stored in STORED:
            case("probe", probe(type_name, KEYS[0], stored))
    for key in KEYS[1:]:
        case("probe-key", probe("POLICY_CURL_SSL_REVOKE", key, 1))
        case("probe-key", probe("int8_t", key, None))
    case("probe", probe("bool", KEYS[0], NEG0))
    for _ in range(48):
        case("probe-random", probe(stream.choice(TYPES), stream.units(), stream.stored()))

    # Refusal controls, in the adapters' validation order.
    refuse("op", {}, "expected string: op")
    for bad in (1, None, True, ["constants"], {"op": "constants"}):
        refuse("op", {"op": bad}, "expected string: op")
    for bad in ("", "Constants", "GetPolicyEnum", "get_policy_bool", "get_policy_enum_uint"):
        refuse("op", {"op": bad}, "unknown operation")
    refuse("op-order", {"op": "nope", "type": 1}, "unknown operation")
    refuse("constants-keys", {"op": "constants", "type": "bool"}, "unexpected or missing field")

    bad_i32 = (I32_MAX + 1, I32_MIN - 1, U64_MAX, U64_MAX + 1, RAW + "0.0", RAW + "1e3",
               RAW + "-0.0", "0", True, None, [0], {})
    for make, fields in ((lambda: genuine("uint32_t", [0x61]), ("op", "type", "key")),
                         (lambda: probe("uint32_t", [0x61], 1), ("op", "type", "key", "stored"))):
        good = make()
        name = good["op"].replace("_", "-")
        refuse(f"{name}-keys", {**good, "extra": 1}, "unexpected or missing field")
        for field in fields[1:]:
            missing = dict(good)
            del missing[field]
            refuse(f"{name}-keys", missing, "unexpected or missing field")
        for bad in (1, None, True, ["bool"]):
            refuse(f"{name}-type", {**good, "type": bad}, "expected string: type")
        for bad in ("", "uint128_t", "UINT32_T", "uint32", "std::uint32_t", "bool ",
                    "POLICY_CURL_SSL_REVOKE::NONE", "PBOOL", "float", "double", "char"):
            refuse(f"{name}-type", {**good, "type": bad}, "unknown type")
        for bad in ("a", None, 97, {}):
            refuse(f"{name}-key", {**good, "key": bad}, "expected array: key")
        refuse(f"{name}-key", {**good, "key": [0] * (MAX_UNITS + 1)}, "too many entries: key")
        for bad in bad_i32:
            refuse(f"{name}-key", {**good, "key": [0x61, bad]}, "integer out of range: key")
        refuse(f"{name}-order", {**good, "type": "x", "key": None}, "unknown type")
    good = probe("uint32_t", [0x61], 1)
    for bad in (-1, U32_MAX + 1, U64_MAX, U64_MAX + 1, RAW + "0.0", RAW + "1.0", RAW + "1e3",
                RAW + "-0.0", "1", True, False, [1], {}):
        refuse("probe-stored", {**good, "stored": bad}, "integer out of range: stored")
    refuse("probe-order", {**good, "key": [0.5], "stored": -1}, "integer out of range: key")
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
