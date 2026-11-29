#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public corpus and refusal controls for
libs.kiplatform.port.wxgtk.application.pure.p001.

Writes port/cases/<unit>.jsonl (requests only; every one is inside the reference's defined
domain: the wrappers are total over handles and integers once the libwayland-client calls are
the adapters' scripted host) and port/oracle/fixtures/kiplatform-wxgtk-p001-controls.jsonl
(malformed requests both adapters must refuse, with the expected refusal). It never computes a
reference reply. Inputs are boundary values and a splitmix64 stream with a fixed seed. Only
integer arithmetic is used, so the bytes are identical on every host. `--check` verifies the
committed files.
"""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = "libs.kiplatform.port.wxgtk.application.pure.p001"
CASES = ROOT / "port/cases" / (UNIT + ".jsonl")
CONTROLS = ROOT / "port/oracle/fixtures/kiplatform-wxgtk-p001-controls.jsonl"
EXPECTED = ROOT / "rust/kicad-kiplatform-wxgtk-shim/expected-replies.json"
U32_MAX, I32_MIN, I32_MAX = (1 << 32) - 1, -(1 << 31), (1 << 31) - 1
OBJECTS = 8
# Python cannot serialize the JSON number -0; this token is replaced after encoding.
NEG0 = "\x00neg0"

PROXY_ONLY = ("get_user_data", "get_version", "destroy")
INTERFACES = ("zwp_pointer_constraints_v1", "zwp_locked_pointer_v1", "zwp_confined_pointer_v1")
SLOTS = {"zwp_locked_pointer_v1": ("locked", "unlocked"),
         "zwp_confined_pointer_v1": ("confined", "unconfined")}
HANDLES = (None,) + tuple(range(OBJECTS))
CALLBACKS = (None, "a", "b")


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

    def handle(self):
        return self.choice(HANDLES)

    def u32(self):
        return self.choice((0, 1, 2, 3, U32_MAX, self.word() >> 32))

    def i32(self):
        return self.choice((I32_MIN, -1, 0, 1, 256, I32_MAX, (self.word() >> 32) - (1 << 31)))


def host(version=1, user_data=None, returns=None, listener_result=0):
    return {"version": version, "user_data": user_data, "returns": returns,
            "listener_result": listener_result}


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


def op(interface, name, **fields):
    return {"op": f"{interface}_{name}", **fields}


def wrappers():
    """Every wrapper operation as (op name, field names after op)."""
    result = []
    for interface in INTERFACES:
        if interface != "zwp_pointer_constraints_v1":
            result.append((f"{interface}_add_listener", ("proxy", "listener", "data")))
        result.append((f"{interface}_set_user_data", ("proxy", "user_data")))
        for name in PROXY_ONLY:
            result.append((f"{interface}_{name}", ("proxy",)))
        if interface == "zwp_pointer_constraints_v1":
            for name in ("lock_pointer", "confine_pointer"):
                result.append((f"{interface}_{name}",
                               ("proxy", "surface", "pointer", "region", "lifetime")))
        if interface == "zwp_locked_pointer_v1":
            result.append((f"{interface}_set_cursor_position_hint",
                           ("proxy", "surface_x", "surface_y")))
        if interface != "zwp_pointer_constraints_v1":
            result.append((f"{interface}_set_region", ("proxy", "region")))
    return result


def random_request(stream, name, fields):
    payload = {"op": name}
    for field in fields:
        if field == "lifetime":
            payload[field] = stream.u32()
        elif field in ("surface_x", "surface_y"):
            payload[field] = stream.i32()
        elif field == "listener":
            slots = SLOTS[name.removesuffix("_add_listener")]
            payload[field] = {slot: stream.choice(CALLBACKS) for slot in slots}
        else:
            payload[field] = stream.handle()
    payload["host"] = host(stream.u32(), stream.handle(), stream.handle(), stream.i32())
    return payload


def build():
    corpus = Corpus()
    case = corpus.case
    for _ in range(2):
        case("tables", {"op": "tables"})
        case("constants", {"op": "constants"})

    for interface in INTERFACES:
        # Accessors: every proxy handle, then the scripted host's values at their bounds.
        for proxy in HANDLES:
            case(f"{interface}-get-version", op(interface, "get_version", proxy=proxy,
                                                host=host(version=proxy if proxy else 0)))
            case(f"{interface}-get-user-data", op(interface, "get_user_data", proxy=proxy,
                                                  host=host(user_data=proxy)))
            case(f"{interface}-set-user-data", op(interface, "set_user_data", proxy=proxy,
                                                  user_data=None if proxy is None else 7 - proxy,
                                                  host=host()))
            case(f"{interface}-destroy", op(interface, "destroy", proxy=proxy,
                                            host=host(version=proxy if proxy else 1)))
        for version in (0, 1, 2, 3, 0x7FFFFFFF, 0x80000000, U32_MAX - 1, U32_MAX, NEG0):
            case(f"{interface}-get-version-bounds", op(interface, "get_version", proxy=1,
                                                       host=host(version=version)))
            case(f"{interface}-destroy-version", op(interface, "destroy", proxy=2,
                                                    host=host(version=version)))
        for user_data in HANDLES:
            case(f"{interface}-get-user-data-host", op(interface, "get_user_data", proxy=0,
                                                       host=host(user_data=user_data)))
            case(f"{interface}-set-user-data-self", op(interface, "set_user_data", proxy=user_data,
                                                       user_data=user_data, host=host()))
        # Results the wrapper does not consult are ignored: destroy discards marshal's return,
        # accessors ignore every other script value.
        for returns in HANDLES:
            case(f"{interface}-destroy-returns", op(interface, "destroy", proxy=3,
                                                    host=host(version=5, returns=returns)))
        case(f"{interface}-accessor-unused-script",
             op(interface, "get_version", proxy=4,
                host=host(version=9, user_data=6, returns=5, listener_result=I32_MIN)))

    # Constraint requests: every object position, lifetimes at their bounds, the created proxy.
    for name in ("lock_pointer", "confine_pointer"):
        interface = "zwp_pointer_constraints_v1"
        for lifetime in (0, 1, 2, 3, 0x80000000, U32_MAX, NEG0):
            case(f"{name}-lifetime", op(interface, name, proxy=0, surface=1, pointer=2, region=3,
                                        lifetime=lifetime, host=host(version=1, returns=4)))
        for region in HANDLES:
            case(f"{name}-region", op(interface, name, proxy=0, surface=1, pointer=2,
                                      region=region, lifetime=1, host=host(returns=region)))
        for surface, pointer in ((None, None), (None, 2), (1, None), (5, 5), (0, 0), (7, 6)):
            case(f"{name}-objects", op(interface, name, proxy=0, surface=surface, pointer=pointer,
                                       region=None, lifetime=2, host=host(version=2, returns=7)))
        for proxy in HANDLES:
            case(f"{name}-proxy", op(interface, name, proxy=proxy, surface=proxy, pointer=proxy,
                                     region=proxy, lifetime=1, host=host(version=3, returns=proxy)))
        for version in (0, 2, U32_MAX):
            for returns in (None, 0):
                case(f"{name}-version", op(interface, name, proxy=6, surface=5, pointer=4,
                                           region=None, lifetime=2,
                                           host=host(version=version, returns=returns)))

    # Cursor position hints: wl_fixed_t passes through unchanged.
    edges = (I32_MIN, I32_MIN + 1, -256, -1, 0, 1, 255, 256, I32_MAX - 1, I32_MAX, NEG0)
    for x in edges:
        for y in (I32_MIN, 0, 256, I32_MAX):
            case("hint", op("zwp_locked_pointer_v1", "set_cursor_position_hint", proxy=1,
                            surface_x=x, surface_y=y, host=host(version=1, returns=2)))
    for proxy in HANDLES:
        case("hint-proxy", op("zwp_locked_pointer_v1", "set_cursor_position_hint", proxy=proxy,
                              surface_x=-1, surface_y=1, host=host(version=4)))

    # Region requests.
    for interface in ("zwp_locked_pointer_v1", "zwp_confined_pointer_v1"):
        for region in HANDLES:
            case(f"{interface}-set-region", op(interface, "set_region", proxy=0, region=region,
                                               host=host(version=1, returns=region)))
        for proxy in HANDLES:
            case(f"{interface}-set-region-proxy", op(interface, "set_region", proxy=proxy,
                                                     region=proxy, host=host(version=U32_MAX)))

    # Listeners: every slot pair, data and the library's result.
    for interface, slots in SLOTS.items():
        for first in CALLBACKS:
            for second in CALLBACKS:
                case(f"{interface}-listener", op(interface, "add_listener", proxy=2,
                                                 listener={slots[0]: first, slots[1]: second},
                                                 data=3, host=host(listener_result=0)))
        for result in (I32_MIN, -1, 0, 1, I32_MAX, NEG0):
            case(f"{interface}-listener-result", op(interface, "add_listener", proxy=0,
                                                    listener={slots[0]: "a", slots[1]: "b"},
                                                    data=None, host=host(listener_result=result)))
        for data in HANDLES:
            case(f"{interface}-listener-data", op(interface, "add_listener", proxy=data,
                                                  listener={slots[0]: "b", slots[1]: None},
                                                  data=data, host=host(listener_result=-1)))

    # Fixed-seed requests over every wrapper.
    stream = Stream(0x57594C414E443031)
    names = wrappers()
    for _ in range(240):
        name, fields = stream.choice(names)
        case("seeded", random_request(stream, name, fields))

    # A null listener pointer: both wrappers forward it to wl_proxy_add_listener unread, so it
    # is a defined input, distinct from a listener whose slots are null (covered above).
    for interface in SLOTS:
        for data in HANDLES:
            case(f"{interface}-null-listener", op(interface, "add_listener", proxy=data,
                                                  listener=None, data=data,
                                                  host=host(listener_result=1)))
        for result in (I32_MIN, -1, 0, 1, I32_MAX, NEG0):
            case(f"{interface}-null-listener-result",
                 op(interface, "add_listener", proxy=0, listener=None, data=None,
                    host=host(listener_result=result)))

    build_controls(corpus)
    return corpus


def build_controls(corpus):
    refuse = corpus.refuse
    lock = {"op": "zwp_pointer_constraints_v1_lock_pointer", "proxy": 0, "surface": 1, "pointer": 2,
            "region": None, "lifetime": 1, "host": host()}
    hint = {"op": "zwp_locked_pointer_v1_set_cursor_position_hint", "proxy": 0, "surface_x": 1,
            "surface_y": 2, "host": host()}
    listen = {"op": "zwp_locked_pointer_v1_add_listener", "proxy": 0,
              "listener": {"locked": "a", "unlocked": None}, "data": 1, "host": host()}
    confine_listen = {"op": "zwp_confined_pointer_v1_add_listener", "proxy": 0,
                      "listener": {"confined": None, "unconfined": "b"}, "data": None,
                      "host": host()}
    user = {"op": "zwp_confined_pointer_v1_set_user_data", "proxy": 0, "user_data": 1,
            "host": host()}

    # The operation.
    refuse("op", {}, "expected string: op")
    refuse("op", {"op": 1}, "expected string: op")
    refuse("op", {"op": None}, "expected string: op")
    refuse("op", {"op": ["tables"]}, "expected string: op")
    for bad in ("", "Tables", "tables ", "wl_proxy_get_version", "zwp_pointer_constraints_v1",
                "zwp_pointer_constraints_v1_set_region", "zwp_pointer_constraints_v1_add_listener",
                "zwp_confined_pointer_v1_set_cursor_position_hint",
                "zwp_locked_pointer_v1_lock_pointer", "ZWP_LOCKED_POINTER_V1_DESTROY"):
        refuse("op", {"op": bad}, "unknown operation")
    # The unknown operation is reported before its keys.
    refuse("op", {"op": "zwp_locked_pointer_v1_confine", "proxy": 0}, "unknown operation")

    # Exact keys.
    refuse("keys", {"op": "tables", "proxy": 0}, "unexpected or missing field")
    refuse("keys", {"op": "constants", "host": host()}, "unexpected or missing field")
    for name, fields in wrappers():
        request = {"op": name, **{f: 0 for f in fields}, "host": host()}
        for field in fields + ("host",):
            missing = dict(request)
            del missing[field]
            refuse("keys", missing, "unexpected or missing field")
        refuse("keys", {**request, "extra": None}, "unexpected or missing field")
    refuse("keys", {**lock, "Lifetime": 1}, "unexpected or missing field")

    # Handles.
    bad_handles = (OBJECTS, -1, 1 << 63, (1 << 64) - 1, 1.0, 0.5, "0", True, [], {})
    for bad in bad_handles:
        refuse("proxy", {**lock, "proxy": bad}, "expected handle: proxy")
    for field in ("surface", "pointer", "region"):
        for bad in (OBJECTS, -1, "1", False):
            refuse(field, {**lock, field: bad}, f"expected handle: {field}")
    for bad in (OBJECTS, 255, -2, "null"):
        refuse("user-data", {**user, "user_data": bad}, "expected handle: user_data")
        refuse("data", {**listen, "data": bad}, "expected handle: data")

    # Integers.
    for bad in (-1, U32_MAX + 1, 1 << 64, 1.0, 1.5, "1", None, True, 1e2):
        refuse("lifetime", {**lock, "lifetime": bad}, "integer out of range: lifetime")
    for field in ("surface_x", "surface_y"):
        for bad in (I32_MAX + 1, I32_MIN - 1, U32_MAX, 0.5, -0.0, "0", None, [0]):
            refuse(field, {**hint, field: bad}, f"integer out of range: {field}")

    # Listeners.
    for bad in ([], "a", {"locked": "a"}, {"locked": "a", "unlocked": None, "x": None},
                {"confined": "a", "unconfined": None}, {"Locked": "a", "unlocked": None}):
        refuse("listener", {**listen, "listener": bad}, "unexpected or missing field: listener")
    refuse("listener", {**confine_listen, "listener": {"locked": None, "unlocked": None}},
           "unexpected or missing field: listener")
    for bad in ("c", "A", "", " a", 0, 1, True, ["a"], {"a": None}):
        refuse("callback", {**listen, "listener": {"locked": bad, "unlocked": None}},
               "expected callback: listener.locked")
        refuse("callback", {**listen, "listener": {"locked": None, "unlocked": bad}},
               "expected callback: listener.unlocked")
    refuse("callback", {**confine_listen, "listener": {"confined": "B", "unconfined": "b"}},
           "expected callback: listener.confined")
    refuse("callback", {**confine_listen, "listener": {"confined": "a", "unconfined": 2}},
           "expected callback: listener.unconfined")

    # The host script.
    for bad in (None, [], 1, {}, {**host(), "extra": 0},
                {k: v for k, v in host().items() if k != "returns"}):
        refuse("host", {**lock, "host": bad}, "unexpected or missing field: host")
    for bad in (-1, U32_MAX + 1, 1.0, "1", None):
        refuse("host-version", {**lock, "host": {**host(), "version": bad}},
               "integer out of range: host.version")
    for field in ("user_data", "returns"):
        for bad in (OBJECTS, -1, "0", 0.0):
            refuse(f"host-{field}", {**lock, "host": {**host(), field: bad}},
                   f"expected handle: host.{field}")
    for bad in (I32_MAX + 1, I32_MIN - 1, 0.5, "0", None):
        refuse("host-listener-result", {**listen, "host": {**host(), "listener_result": bad}},
               "integer out of range: host.listener_result")

    # Decoding order: proxy, the operation's fields in order, then the host script and its
    # fields in order. The first bad field is the one reported.
    bad_host = {**host(), "version": -1, "listener_result": "x"}
    refuse("order", {**lock, "proxy": -1, "surface": -1, "host": bad_host}, "expected handle: proxy")
    refuse("order", {**lock, "surface": -1, "pointer": -1, "host": bad_host},
           "expected handle: surface")
    refuse("order", {**lock, "pointer": -1, "region": -1}, "expected handle: pointer")
    refuse("order", {**lock, "region": -1, "lifetime": -1}, "expected handle: region")
    refuse("order", {**lock, "lifetime": -1, "host": None}, "integer out of range: lifetime")
    refuse("order", {**hint, "surface_x": 0.5, "surface_y": 0.5}, "integer out of range: surface_x")
    refuse("order", {**hint, "surface_y": 0.5, "host": None}, "integer out of range: surface_y")
    refuse("order", {**listen, "listener": [], "data": -1}, "unexpected or missing field: listener")
    # A null listener is decoded, then the data handle after it.
    refuse("order", {**listen, "listener": None, "data": -1}, "expected handle: data")
    refuse("order", {**confine_listen, "listener": None, "data": -1}, "expected handle: data")
    refuse("order", {**listen, "listener": {"locked": 1, "unlocked": 1}},
           "expected callback: listener.locked")
    refuse("order", {**listen, "data": -1, "host": None}, "expected handle: data")
    refuse("order", {**user, "user_data": -1, "host": None}, "expected handle: user_data")
    refuse("order", {**lock, "host": {**host(), "version": -1, "user_data": -1}},
           "integer out of range: host.version")
    refuse("order", {**lock, "host": {**host(), "user_data": -1, "returns": -1}},
           "expected handle: host.user_data")
    refuse("order", {**lock, "host": {**host(), "returns": -1, "listener_result": "x"}},
           "expected handle: host.returns")


def lines(records):
    token = json.dumps(NEG0)
    return "".join(json.dumps(r, separators=(",", ":"), ensure_ascii=False).replace(token, "-0")
                   + "\n" for r in records)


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
    for path, text in outputs().items():
        if args.check:
            if not path.exists() or path.read_bytes() != text.encode("utf-8"):
                stale.append(str(path.relative_to(ROOT)))
        else:
            path.write_bytes(text.encode("utf-8"))
    if stale:
        raise SystemExit("stale generated files: " + ", ".join(stale))


if __name__ == "__main__":
    main()
