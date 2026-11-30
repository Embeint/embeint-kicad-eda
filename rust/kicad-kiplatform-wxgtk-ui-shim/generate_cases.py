#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public corpus and refusal controls for
libs.kiplatform.port.wxgtk.application.ui.p001 (libs/kiplatform/port/wxgtk/ui.cpp,
touchpad.cpp and webview.cpp).

Writes port/cases/<unit>.jsonl and port/oracle/fixtures/kiplatform-wxgtk-ui-p001-controls.jsonl.
A case is a host script (the wx objects, the replies of every toolkit call per function, whether
wxLogTrace is enabled) and steps: KIPLATFORM calls, emissions of the signal handlers KiCad
connected, size events, idle runs and overlay deletions. Each template supplies exactly the
replies its path through the pinned source consumes; every corpus case is inside the defined
domain. The controls are malformed or undefined requests both adapters must refuse, with the
expected message. Nothing here computes a reference reply. Values come from boundary lists and a
splitmix64 stream with fixed seeds; only integer arithmetic is used, so the bytes are identical on
every host. `--check` verifies the committed files.
"""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = "libs.kiplatform.port.wxgtk.application.ui.p001"
CASES = ROOT / "port/cases" / (UNIT + ".jsonl")
CONTROLS = ROOT / "port/oracle/fixtures/kiplatform-wxgtk-ui-p001-controls.jsonl"
EXPECTED = ROOT / "rust/kicad-kiplatform-wxgtk-ui-shim/expected-replies.json"
I32_MIN, I32_MAX, U32_MAX, U64_MAX = -(1 << 31), (1 << 31) - 1, (1 << 32) - 1, (1 << 64) - 1

# Doubles as the hex of their bits.
DOUBLES = ("0000000000000000", "8000000000000000", "3ff0000000000000", "3fe0000000000000",
           "3fefffffffffffff", "7ff0000000000000", "fff0000000000000", "7ff8000000000000",
           "fff8000000000001", "0000000000000001", "3fd5555555555555", "bff0000000000000",
           "4059000000000000")
INTS = (0, 1, -1, 2, 7, 100, 1000, 59940, 60000, 144000, I32_MAX, I32_MIN, I32_MAX - 1,
        I32_MIN + 1)
GDK_KEYS = (0xff0d, 0xff8d, 0xff1b, 0x61, 0, U32_MAX)
STATES = (0, 1, 4, 8, 1 << 28, 1 | 4 | 8 | (1 << 28), U32_MAX, 2)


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

    def flag(self):
        return self.below(2) == 1

    def i32(self):
        if self.below(3) == 0:
            return self.choice(INTS)
        return (self.word() % (1 << 32)) - (1 << 31)

    def small(self):
        return (self.word() % 4001) - 2000

    def u32(self):
        return self.choice((0, 1, 2, U32_MAX, self.word() >> 32))

    def byte(self):
        return self.choice((0, 1, 127, 128, 254, 255, self.below(256)))

    def double(self):
        if self.below(3) == 0:
            return self.choice(DOUBLES)
        return f"{self.word():016x}"

    def colour(self):
        return [self.byte(), self.byte(), self.byte(), self.byte()]


class Case:
    """One request under construction."""

    def __init__(self, name):
        self.name = name
        self.objects = {}
        self.replies = {}
        self.trace = False
        self.steps = []
        self.next_handle = 1
        self.next_object = 100001

    def h(self):
        handle = self.next_handle
        self.next_handle += 1
        return handle

    def obj(self, widget=None, parent=None, children=(), top_level=False, im_context=None):
        identity = self.next_object
        self.next_object += 1
        self.objects[str(identity)] = {"widget": widget, "parent": parent,
                                       "children": list(children), "top_level": top_level,
                                       "im_context": im_context}
        return identity

    def new_object_id(self):
        identity = self.next_object
        self.next_object += 1
        return identity

    def r(self, function, *values):
        self.replies.setdefault(function, []).extend(values)

    def step(self, call, **args):
        self.steps.append({"call": call, "args": args})

    def input(self):
        return {"op": "run", "host": {"objects": self.objects, "replies": self.replies,
                                      "trace": self.trace}, "steps": self.steps}


class Corpus:
    def __init__(self):
        self.cases = []
        self.controls = []

    def add(self, case):
        self.cases.append({"unit": UNIT, "case": f"{case.name}-{len(self.cases):04d}",
                           "input": case.input()})

    def refuse(self, name, request_input, message):
        case = f"refuse-{name}-{len(self.controls):05d}"
        self.controls.append({"request": {"unit": UNIT, "case": case, "input": request_input},
                              "error": {"kind": "invalid_input", "message": message}})


def isa(case, result):
    case.r("g_type_check_instance_is_a", result)


# ---- Simple bodies -----------------------------------------------------------------------------

def trivial(corpus):
    for name in ("IsNativeTouchpadGestureAvailable",):
        case = Case("trivial")
        case.step(name)
        corpus.add(case)
    for window in (False, True):
        for callback in (False, True):
            case = Case("touchpad")
            w = case.obj(case.h()) if window else None
            case.step("CreateTouchpadGestureHandler", window=w, callback=callback)
            corpus.add(case)
    for name in ("SaveCookies", "LoadCookies"):
        for window, units in ((False, []), (True, [47, 116, 109, 112]), (True, [0x110000, -1, 0])):
            case = Case("cookies")
            w = case.obj() if window else None
            case.step(name, webview=w, file=units)
            corpus.add(case)
    for name in ("ReparentModal", "FixupCancelButtonCmdKeyCollision", "SetFloatLevel",
                 "ReleaseChildWindow"):
        for window in (False, True):
            case = Case("empty")
            case.step(name, window=case.obj(case.h()) if window else None)
            corpus.add(case)
    for parent in (False, True):
        case = Case("empty")
        case.step("ReparentWindow", window=case.obj(), parent=case.obj() if parent else None)
        corpus.add(case)
    for enable in (False, True):
        case = Case("empty")
        case.step("ImmControl", window=None, enable=enable)
        corpus.add(case)
    for cursor in range(29):
        case = Case("cursor")
        case.step("IsStockCursorOk", cursor=cursor)
        corpus.add(case)


def colours(corpus, stream):
    # Brightness near 0.5 and random colours.
    fixed = [[0, 0, 0, 255], [255, 255, 255, 255], [127, 127, 127, 0], [128, 128, 128, 255],
             [127, 128, 128, 255], [128, 127, 127, 255], [255, 0, 0, 0], [0, 255, 0, 0],
             [0, 0, 255, 0], [143, 128, 128, 255], [100, 150, 120, 1]]
    for colour in fixed + [stream.colour() for _ in range(24)]:
        case = Case("dark-theme")
        case.r("wxSystemSettings::GetColour", colour)
        case.step("IsDarkTheme")
        corpus.add(case)
    for _ in range(4):
        case = Case("dialog-bg")
        case.r("wxSystemSettings::GetColour", stream.colour())
        case.step("GetDialogBGColour")
        corpus.add(case)


def info_bar(corpus, stream):
    for index in range(16):
        case = Case("info-bar")
        path, context = case.h(), case.h()
        case.r("gtk_widget_path_new", path)
        case.r("gtk_style_context_new", context)
        transparent = index % 2 == 0
        count = 4 if transparent else 2
        for i in range(count):
            case.r("gtk_style_context_get", {"handle": case.h(),
                                              "rgba": [stream.double() for _ in range(4)]})
            colour = stream.colour()
            if i == 0:
                colour[3] = 0 if transparent else 1 + stream.below(255)
            case.r("wxColour::wxColour(GdkRGBA)", colour)
        case.step("GetInfoBarColours", fg=stream.colour(), bg=stream.colour())
        corpus.add(case)


# ---- Windows -----------------------------------------------------------------------------------

def force_focus(corpus, stream):
    for depth in range(1, 5):
        for found in (False, True):
            for widget in (None, "window", "other"):
                case = Case("force-focus")
                parent = None
                chain = []
                for level in range(depth):
                    top = found and level == 0
                    w = case.h() if widget or level else None
                    if level == 0 and widget is None:
                        w = None
                    chain.append(case.obj(w, parent, (), top))
                    parent = chain[-1]
                # Reparent: the first object is the root, the last is the focused window.
                window = chain[-1]
                if found and widget is not None:
                    isa(case, widget == "window")
                case.step("ForceFocus", window=window)
                corpus.add(case)


def window_active(corpus, stream):
    for kind in ("null", "nowidget", "active", "inactive"):
        case = Case("window-active")
        if kind == "null":
            case.step("IsWindowActive", window=None)
        elif kind == "nowidget":
            case.step("IsWindowActive", window=case.obj())
        else:
            case.r("gtk_window_is_active", kind == "active")
            case.step("IsWindowActive", window=case.obj(case.h()))
        corpus.add(case)
    for kind in ("null", "nowidget", "notwindow", "window"):
        case = Case("stabilize")
        if kind == "null":
            case.step("StabilizeWindowPosition", window=None)
        elif kind == "nowidget":
            case.step("StabilizeWindowPosition", window=case.obj())
        else:
            isa(case, kind == "window")
            case.step("StabilizeWindowPosition", window=case.obj(case.h()))
        corpus.add(case)


def restorable(corpus, stream):
    def plain(case, shown, widget, is_window=None, gravity=None, gdk=None):
        case.r("wxWindow::IsShown", shown)
        if shown and widget:
            isa(case, is_window)
            if is_window:
                case.r("gtk_window_get_gravity", gravity)
                if gravity == 10:
                    case.r("gtk_widget_get_window", gdk)

    for shown, widget, is_window, gravity in ((False, True, None, None), (True, False, None, None),
                                               (True, True, False, None), (True, True, True, 1),
                                               (True, True, True, 9), (True, True, True, 10)):
        case = Case("restorable")
        plain(case, shown, widget, is_window, gravity, None)
        case.r("wxWindow::GetPosition", [stream.i32(), stream.i32()])
        case.step("GetRestorablePosition", window=case.obj(case.h() if widget else None))
        corpus.add(case)
    for index in range(20):
        case = Case("restorable")
        plain(case, True, True, True, 10, case.h())
        origin = [stream.small(), stream.small()]
        frame = [stream.small(), stream.small(), stream.small(), stream.small()]
        case.r("gdk_window_get_origin", origin)
        case.r("gdk_window_get_frame_extents", frame)
        display = (-1, 0, 1, 3, -2, I32_MIN)[index % 6]
        case.r("wxDisplay::GetFromWindow", display)
        if display != -1:
            case.r("wxDisplay::GetClientArea",
                   [stream.small(), stream.small(), stream.small(), stream.small()])
        case.step("GetRestorablePosition", window=case.obj(case.h()))
        corpus.add(case)


def class_hint_replies(case, stream, kind):
    """setWindowClassHint's replies for one path."""
    if kind == "nodata":
        case.r("g_object_get_data", None)
        return
    if kind == "empty":
        case.r("g_object_get_data", {"handle": case.h(), "bytes": ""})
        return
    case.r("g_object_get_data", {"handle": case.h(), "bytes": "6b69636164"})
    if kind == "nowindow":
        case.r("gtk_widget_get_window", None)
        return
    case.r("gtk_widget_get_window", case.h())
    x11 = kind in ("x11", "x11-nohint", "both")
    isa(case, x11)
    if x11:
        if kind == "x11-nohint":
            case.r("XAllocClassHint", None)
        else:
            case.r("XAllocClassHint", case.h())
            case.r("gdk_x11_window_get_xid", stream.u32())
            case.r("gdk_window_get_display", case.h())
            case.r("gdk_x11_display_get_xdisplay", case.h())
    wayland = kind in ("wayland", "wayland-old", "both")
    isa(case, wayland)
    if wayland:
        case.r("gtk_check_version", kind != "wayland-old")


def wm_class(corpus, stream):
    case = Case("wm-class")
    case.step("SetWMClass", window=None, **{"class": [107]})
    corpus.add(case)
    case = Case("wm-class")
    case.step("SetWMClass", window=case.obj(case.h()), **{"class": []})
    corpus.add(case)
    case = Case("wm-class")
    case.step("SetWMClass", window=case.obj(), **{"class": [107]})
    corpus.add(case)
    texts = ([107, 105, 99, 97, 100], [0x6b, 0, 0x63], [0xe9, 0x4e2d, 0x1f600, 0xd800],
             [0x110000, 0x41], [-1], [0x7fffffff], [0x41, 0x10ffff])
    kinds = ("nodata", "empty", "nowindow", "x11", "x11-nohint", "wayland", "wayland-old", "both",
             "neither")
    for index, text in enumerate(texts):
        for realized in (False, True):
            case = Case("wm-class")
            widget = case.h()
            case.r("g_strdup", case.h())
            case.r("g_signal_handlers_disconnect_matched", stream.below(3))
            realize_id, map_id = 1000 + index, 2000 + index
            case.r("g_signal_connect_data", realize_id, map_id)
            case.r("gtk_widget_get_realized", realized)
            if realized:
                class_hint_replies(case, stream, kinds[index % len(kinds)])
            case.step("SetWMClass", window=case.obj(widget), **{"class": text})
            # GTK emits the handlers later: map, then realize.
            for handler, kind in ((map_id, kinds[(index + 3) % len(kinds)]),
                                  (realize_id, kinds[(index + 5) % len(kinds)])):
                class_hint_replies(case, stream, kind)
                case.step("emit", handler_id=handler, event=None)
            corpus.add(case)


def choice_boxes(corpus, stream):
    for kind in ("noatk", "notaccessible", "nowidget", "notmenu", "menu0", "menu1", "menu3"):
        case = Case("large-choice")
        if kind == "noatk":
            case.r("gtk_combo_box_get_popup_accessible", None)
        else:
            case.r("gtk_combo_box_get_popup_accessible", case.h())
            isa(case, kind != "notaccessible")
            if kind != "notaccessible":
                if kind == "nowidget":
                    case.r("gtk_accessible_get_widget", None)
                else:
                    case.r("gtk_accessible_get_widget", case.h())
                    isa(case, kind != "notmenu")
                    if kind.startswith("menu"):
                        children = [case.h() for _ in range(int(kind[4:]))]
                        case.r("gtk_container_foreach", children)
                        for child in children:
                            case.r("gtk_bin_get_child", stream.choice((None, case.h())))
                            case.r("gtk_cell_layout_get_area", stream.choice((None, case.h())))
                            case.r("g_signal_handlers_block_matched", stream.below(4))
        case.step("LargeChoiceBoxHack", choice=case.obj(case.h()))
        corpus.add(case)
    for kind in ("nocells", "nodata", "cell"):
        case = Case("ellipsize")
        if kind == "nocells":
            case.r("gtk_cell_layout_get_cells", None)
        else:
            case.r("gtk_cell_layout_get_cells",
                   {"handle": case.h(), "data": None if kind == "nodata" else case.h()})
        case.step("EllipsizeChoiceBox", choice=case.obj(stream.choice((None, case.h()))))
        corpus.add(case)


def scale(corpus, stream):
    for name in ("GetPixelScaleFactor", "GetContentScaleFactor"):
        case = Case("scale")
        case.step(name, window=case.obj())
        corpus.add(case)
        case = Case("scale")
        case.r("gtk_check_version", False)
        case.step(name, window=case.obj(case.h()))
        corpus.add(case)
        for value in (1, 2, 3, 0, -1, I32_MAX, I32_MIN, stream.i32()):
            case = Case("scale")
            case.r("gtk_check_version", True)
            case.r("gtk_widget_get_scale_factor", value)
            case.step(name, window=case.obj(case.h()))
            corpus.add(case)
    case = Case("refresh")
    case.step("GetDisplayRefreshRate", window=case.obj())
    corpus.add(case)
    case = Case("refresh")
    case.r("gtk_widget_get_window", None)
    case.step("GetDisplayRefreshRate", window=case.obj(case.h()))
    corpus.add(case)
    for rate in (None, 0, 59940, 60000, 144000, 1, -1, I32_MAX, I32_MIN, stream.i32(), stream.i32()):
        case = Case("refresh")
        case.r("gtk_widget_get_window", case.h())
        case.r("gdk_window_get_display", stream.choice((None, case.h())))
        case.r("gdk_display_get_monitor_at_window", None if rate is None else case.h())
        if rate is not None:
            case.r("gdk_monitor_get_refresh_rate", rate)
        case.step("GetDisplayRefreshRate", window=case.obj(case.h()))
        corpus.add(case)
    for _ in range(10):
        case = Case("unobscured")
        case.r("wxWindow::GetSize", [stream.small(), stream.small()], [stream.small(), stream.small()])
        case.r("wxSystemSettings::GetMetric", stream.small(), stream.small())
        case.step("GetUnobscuredSize", window=case.obj(case.h()))
        corpus.add(case)
    for overlay in (False, True):
        case = Case("overlay-scrolling")
        case.step("SetOverlayScrolling", window=case.obj(stream.choice((None, case.h()))),
                  overlay=overlay)
        corpus.add(case)
    for value in (None, 0, 1, -1, 2, I32_MIN):
        case = Case("menu-icons")
        case.r("gtk_settings_get_default", stream.choice((None, case.h())))
        case.r("g_object_get", value)
        case.step("AllowIconsInMenus")
        corpus.add(case)
    for kind in ("null", "x11", "other"):
        case = Case("key-state")
        case.r("gdk_display_get_default", None if kind == "null" else case.h())
        if kind != "null":
            isa(case, kind == "x11")
        case.step("SupportsKeyState")
        corpus.add(case)


def choice_popup(corpus, stream):
    for kind in ("nopopup", "notmenu", "otherattach", "nullcontrol-notmenu"):
        case = Case("choice-popup")
        widget = case.h()
        control = None if kind == "nullcontrol-notmenu" else case.obj(widget)
        if kind == "nopopup":
            case.r("gtk_grab_get_current", None)
        else:
            case.r("gtk_grab_get_current", case.h())
            isa(case, kind == "otherattach")
            if kind == "otherattach":
                case.r("gtk_menu_get_attach_widget", stream.choice((None, widget + 100)))
        case.step("PrepareChoicePopup", control=control)
        corpus.add(case)
    events = [(8, 0xff0d, 1), (8, 0xff8d, 1), (8, 0xff0d, 0), (8, 0xff1b, 1), (9, 0xff0d, 1),
              (8, 0xff8d, U32_MAX), (-1, 0xff0d, 1), (47, 0xff8d, 1 | 4)]
    for index, (etype, keyval, state) in enumerate(events):
        case = Case("choice-popup")
        widget = case.h()
        popup = case.h()
        case.r("gtk_grab_get_current", popup)
        isa(case, True)
        case.r("gtk_menu_get_attach_widget", widget)
        case.r("g_signal_handlers_disconnect_matched", 0, 1)
        event_id, hide_id = 70 + index, 90 + index
        case.r("g_signal_connect_data", event_id, hide_id)
        case.step("PrepareChoicePopup", control=case.obj(widget))
        if etype == 8 and keyval in (0xff0d, 0xff8d) and state & 1:
            selected = stream.choice((None, case.h()))
            case.r("gtk_menu_shell_get_selected_item", selected)
        case.step("emit", handler_id=event_id,
                  event={"handle": case.h(), "type": etype, "keyval": keyval, "state": state})
        case.r("g_signal_handlers_disconnect_matched", 1, 1)
        case.step("emit", handler_id=hide_id, event=None)
        corpus.add(case)


def dismissal(corpus, stream):
    case = Case("dismissal")
    case.r("gtk_get_current_event", None)
    case.step("GetNativePopupDismissalEvent")
    corpus.add(case)
    for keyval in (None,) + GDK_KEYS:
        for state in STATES[:4] if keyval is None else STATES:
            case = Case("dismissal")
            case.r("gtk_get_current_event", {"handle": case.h(), "type": 8, "keyval": 0,
                                             "state": state})
            case.r("gdk_event_get_keyval", keyval)
            case.step("GetNativePopupDismissalEvent")
            corpus.add(case)


def small_windows(corpus, stream):
    for kind in ("null", "noim", "im"):
        case = Case("ime")
        if kind == "null":
            case.step("ImeNotifyCancelComposition", window=None)
        else:
            case.step("ImeNotifyCancelComposition",
                      window=case.obj(case.h(), None, (), False, case.h() if kind == "im" else None))
        corpus.add(case)
    for kind in ("nowidget", "other", "chooser"):
        case = Case("network-fs")
        if kind != "nowidget":
            isa(case, kind == "chooser")
        case.step("AllowNetworkFileSystems", dialog=case.obj(None if kind == "nowidget" else case.h()))
        corpus.add(case)
    for fixed in (1, 100, I32_MAX, 0, -1, I32_MIN):
        case = Case("column-width")
        case.r("gtk_tree_view_column_get_fixed_width", fixed)
        if fixed <= 0:
            case.r("wxDataViewColumn::GetWidth", stream.i32())
        case.step("GetColumnWidth", column=case.obj(stream.choice((None, case.h()))))
        corpus.add(case)
    for kind in ("null", "notree", "notview", "nomodel", "nocolumn", "full"):
        case = Case("pending-scroll")
        if kind == "null":
            case.step("CancelPendingScroll", window=None)
            corpus.add(case)
            continue
        if kind != "notree":
            isa(case, kind != "notview")
            if kind not in ("notview",):
                case.r("gtk_tree_view_get_model", None if kind == "nomodel" else case.h())
                if kind not in ("nomodel",):
                    case.r("gtk_tree_view_get_column", None if kind == "nocolumn" else case.h())
        case.step("CancelPendingScroll", window=case.obj(None if kind == "notree" else case.h()))
        corpus.add(case)


# ---- Wayland and pointer warping ---------------------------------------------------------------

class Wayland:
    """The handles of one Wayland session within a case."""

    def __init__(self, case):
        self.case = case
        self.display = case.h()
        self.wl_display = case.h()
        self.registry = case.h()
        self.compositor = case.h()
        self.constraints = case.h()

    def initialize(self, globals_):
        """initialize_wayland's replies when not yet initialized."""
        case = self.case
        case.r("wl_display_get_registry", self.registry)
        case.r("wl_registry_add_listener", 0)
        events = []
        for name, interface in globals_:
            if interface is None:
                events.append({"proxy": self.registry, "event": "global_remove", "name": name})
                continue
            events.append({"proxy": self.registry, "event": "global", "name": name,
                           "interface": interface.encode().hex(), "version": 1 + name % 5})
            if interface == "wl_compositor":
                case.r("wl_registry_bind", self.compositor)
            elif interface == "zwp_pointer_constraints_v1":
                case.r("wl_registry_bind", self.constraints)
        case.r("wl_display_roundtrip", {"result": 0, "events": events})


FULL_GLOBALS = ((1, "wl_compositor"), (2, "wl_shm"), (7, "zwp_pointer_constraints_v1"),
                (9, None))


def warp_wayland(case, wl, stream, window, x, y, state, outcome="locked", hint=(3, 4)):
    """WarpPointer's replies on Wayland. `state` tracks ui.cpp's statics as the generator sees
    them; returns whether the warp succeeded."""
    case.r("wxGetEnv", True)
    case.r("gtk_widget_get_display", wl.display)
    case.r("gdk_display_get_default_seat", case.h())
    case.r("gdk_seat_get_pointer", case.h())
    isa(case, True)
    case.r("wxGetMousePosition", [stream.small(), stream.small()])
    case.r("wxWindow::GTKGetDrawingWindow", case.h())
    case.r("gdk_wayland_display_get_wl_display", wl.wl_display)
    case.r("gdk_wayland_window_get_wl_surface", case.h())
    case.r("gdk_wayland_device_get_wl_pointer", case.h())
    if state["after_paint"]:
        case.step("WarpPointer", window=window, x=x, y=y)
        return False
    if not state["initialized"]:
        wl.initialize(FULL_GLOBALS)
        state["initialized"] = True
    if state["locked"] is not None:
        case.r("wl_proxy_get_version", 1)
        case.r("wl_display_roundtrip", {"result": 0, "events": []})
        state["locked"] = None
    case.r("gdk_window_get_frame_clock", state.setdefault("clock", case.h()))
    connect = state.pop("connect_id", 500)
    case.r("g_signal_connect_data", connect)
    state["after_paint"] = connect % (1 << 32) != 0
    state["after_paint_connection"] = connect
    if state["region"] is not None and state["confined"] is not None:
        case.r("wl_proxy_get_version", 1)
        case.r("wl_display_roundtrip", {"result": 0, "events": []})
        state["confined"] = None
    locked = case.h()
    case.r("wl_proxy_get_version", 1)
    case.r("wl_proxy_marshal_flags", locked)
    case.r("wl_proxy_add_listener", 0)
    state["locked"] = locked
    case.r("gtk_widget_get_toplevel", case.h())
    case.r("gtk_widget_translate_coordinates", list(hint))
    case.r("wl_proxy_get_version", 1)
    case.r("wl_proxy_marshal_flags", None)
    events = {"locked": [{"proxy": locked, "event": "locked"}],
              "unlocked": [{"proxy": locked, "event": "unlocked"}],
              "none": []}[outcome]
    case.r("wl_display_roundtrip", {"result": 0, "events": events})
    if outcome == "locked":
        case.r("wxWindow::ClientToScreen", [stream.small(), stream.small()])
    case.step("WarpPointer", window=window, x=x, y=y)
    return outcome == "locked"


def after_paint(case, wl, stream, state):
    """Emits the after-paint handler of the last warp."""
    if state["locked"] is not None:
        case.r("wl_proxy_get_version", 1)
        state["locked"] = None
        state["after_paint"] = False
        if state["region"] is not None:
            for function in ("gtk_widget_get_display", "gdk_display_get_default_seat",
                             "gdk_seat_get_pointer", "gtk_widget_get_window",
                             "gdk_wayland_display_get_wl_display",
                             "gdk_wayland_window_get_wl_surface",
                             "gdk_wayland_device_get_wl_pointer"):
                case.r(function, case.h())
            confined = case.h()
            case.r("wl_proxy_get_version", 1)
            case.r("wl_proxy_marshal_flags", confined)
            case.r("wl_proxy_add_listener", 0)
            case.r("wl_display_roundtrip",
                   {"result": 0, "events": [{"proxy": confined, "event": "confined"}]})
            state["confined"] = confined
    case.step("emit", handler_id=state["after_paint_connection"], event=None)


def drag_prepare(case, wl, stream, window, state, compositor=True, event=None):
    """InfiniteDragPrepareWindow's replies on Wayland."""
    case.r("gtk_widget_get_display", wl.display)
    isa(case, True)
    if state["confined"] is not None:
        case.r("wl_proxy_get_version", 1)
        state["confined"] = None
    state["region"] = None
    case.r("gdk_display_get_default_seat", case.h())
    case.r("gdk_seat_get_pointer", case.h())
    case.r("wxWindow::GTKGetDrawingWindow", case.h())
    case.r("gdk_wayland_display_get_wl_display", wl.wl_display)
    case.r("gdk_wayland_window_get_wl_surface", case.h())
    case.r("gdk_wayland_device_get_wl_pointer", case.h())
    if not state["initialized"]:
        wl.initialize(FULL_GLOBALS if compositor else ((7, "zwp_pointer_constraints_v1"),))
        state["initialized"] = True
    case.r("gdk_window_get_toplevel", case.h())
    case.r("gdk_window_get_geometry", [stream.small(), stream.small(), stream.small(),
                                        stream.small()])
    region = case.h()
    case.r("wl_compositor_create_region", region)
    state["region"] = region
    if state["locked"] is None:
        confined = case.h()
        case.r("wl_proxy_get_version", 1)
        case.r("wl_proxy_marshal_flags", confined)
        case.r("wl_proxy_add_listener", 0)
        case.r("wl_display_roundtrip",
               {"result": 0, "events": [{"proxy": confined, "event": event or stream.choice(
                   ("confined", "unconfined"))}]})
        state["confined"] = confined
    case.step("InfiniteDragPrepareWindow", window=window)


def drag_release(case, state):
    if state["confined"] is not None:
        case.r("wl_proxy_get_version", 1)
        state["confined"] = None
    state["region"] = None
    case.step("InfiniteDragReleaseWindow")


def fresh_state():
    return {"initialized": False, "locked": None, "confined": None, "region": None,
            "after_paint": False}


def wayland(corpus, stream):
    for trace in (False, True):
        # A warp, the mouse position it fakes, the after-paint, then the mouse moving.
        case = Case("warp")
        case.trace = trace
        wl = Wayland(case)
        window = case.obj(case.h())
        state = fresh_state()
        warp_wayland(case, wl, stream, window, 10, 20, state)
        case.r("wxGetMousePosition", case.replies["wxGetMousePosition"][0])
        case.step("GetMousePosition")
        after_paint(case, wl, stream, state)
        # A second after-paint finds no locked pointer.
        after_paint(case, wl, stream, state)
        case.r("wxGetMousePosition", [stream.small(), stream.small()])
        case.step("GetMousePosition")
        case.r("wxGetMousePosition", [0, 0])
        case.step("GetMousePosition")
        corpus.add(case)

        # Not locked (no event, or unlocked), then a warp while after-paint is pending.
        for outcome in ("none", "unlocked"):
            case = Case("warp")
            case.trace = trace
            wl = Wayland(case)
            window = case.obj(case.h())
            state = fresh_state()
            warp_wayland(case, wl, stream, window, -5, 7, state, outcome)
            warp_wayland(case, wl, stream, window, 1, 1, state)
            corpus.add(case)

        # A handler id of 0 (mod 2^32) leaves the locked pointer to the next warp, which destroys it.
        for connect in (0, 1 << 32):
            case = Case("warp")
            case.trace = trace
            wl = Wayland(case)
            window = case.obj(case.h())
            state = fresh_state()
            state["connect_id"] = connect
            warp_wayland(case, wl, stream, window, 2, 3, state)
            warp_wayland(case, wl, stream, window, 4, 5, state)
            corpus.add(case)

        # Confinement, a warp that suspends it, the after-paint that restores it, the release.
        case = Case("drag")
        case.trace = trace
        wl = Wayland(case)
        window = case.obj(case.h())
        state = fresh_state()
        drag_prepare(case, wl, stream, window, state, event="unconfined")
        warp_wayland(case, wl, stream, window, 100, -100, state)
        after_paint(case, wl, stream, state)
        drag_prepare(case, wl, stream, window, state, event="confined")
        drag_release(case, state)
        drag_release(case, state)
        corpus.add(case)

        # Confinement requested while the warp lock is pending.
        case = Case("drag")
        case.trace = trace
        wl = Wayland(case)
        window = case.obj(case.h())
        state = fresh_state()
        warp_wayland(case, wl, stream, window, 0, 0, state)
        drag_prepare(case, wl, stream, window, state)
        after_paint(case, wl, stream, state)
        drag_release(case, state)
        corpus.add(case)

    # Hint arithmetic at the edges of the defined domain.
    for x, y, hint in ((I32_MAX // 256 - 3, 0, (3, 0)), (I32_MIN // 256, 0, (0, 0)),
                       (0, -(1 << 23), (0, 0)), (8388607, 0, (0, -8388608))):
        case = Case("warp")
        wl = Wayland(case)
        window = case.obj(case.h())
        warp_wayland(case, wl, stream, window, x, y, fresh_state(), "locked", hint)
        corpus.add(case)

    # Not Wayland: X11 (XWayland or not) and neither.
    for env in (False, True):
        case = Case("drag")
        case.r("gtk_widget_get_display", case.h())
        isa(case, False)
        case.r("wxGetEnv", env)
        case.step("InfiniteDragPrepareWindow", window=case.obj(case.h()))
        corpus.add(case)
    for trace in (False, True):
        case = Case("drag")
        case.trace = trace
        case.step("InfiniteDragReleaseWindow")
        corpus.add(case)

    # WarpPointer without WAYLAND_DISPLAY, on X11, and on neither.
    case = Case("warp")
    case.r("wxGetEnv", False)
    case.step("WarpPointer", window=case.obj(case.h()), x=stream.i32(), y=stream.i32())
    corpus.add(case)
    for kind in ("nowindow", "cursor", "nocursor", "noblank"):
        case = Case("warp-x11")
        case.r("wxGetEnv", True)
        case.r("gtk_widget_get_display", case.h())
        case.r("gdk_display_get_default_seat", case.h())
        case.r("gdk_seat_get_pointer", case.h())
        isa(case, False)
        isa(case, True)
        if kind == "nowindow":
            case.r("gdk_device_get_window_at_position", None)
        else:
            case.r("gdk_device_get_window_at_position", case.h())
            case.r("gdk_cursor_new_for_display", None if kind == "noblank" else case.h())
            case.r("gdk_window_get_cursor", None if kind == "nocursor" else case.h())
        case.step("WarpPointer", window=case.obj(case.h()), x=stream.i32(), y=stream.i32())
        corpus.add(case)
    case = Case("warp")
    case.r("wxGetEnv", True)
    for function in ("gtk_widget_get_display", "gdk_display_get_default_seat", "gdk_seat_get_pointer"):
        case.r(function, stream.choice((None, case.h())))
    if case.replies["gtk_widget_get_display"][0] is not None:
        isa(case, False)
        isa(case, False)
    case.step("WarpPointer", window=case.obj(case.h()), x=1, y=2)
    corpus.add(case)

    # GetMousePosition on its own: at the initial s_warped_from (0, 0) it is faked as (0, 0).
    for trace in (False, True):
        for point in ([0, 0], [1, 0], [stream.i32(), stream.i32()]):
            case = Case("mouse")
            case.trace = trace
            case.r("wxGetMousePosition", point)
            case.step("GetMousePosition")
            corpus.add(case)


# ---- Native handles and external rendering -----------------------------------------------------

def native_handles(corpus, stream):
    for trace in (False, True):
        for want in (False, True):
            for kind in ("null", "nowidget", "nowindow", "notnative", "hidden", "map-x11",
                         "x11", "x11-zero", "wayland", "neither"):
                case = Case("native-handles")
                case.trace = trace
                if kind == "null":
                    case.step("GetNativeWindowHandles", window=None, display_type=want)
                    corpus.add(case)
                    continue
                widget = None if kind == "nowidget" else case.h()
                if widget is not None:
                    case.r("gtk_widget_get_window", None if kind == "nowindow" else case.h())
                if kind not in ("nowidget", "nowindow"):
                    case.r("gdk_window_ensure_native", kind != "notnative")
                if kind not in ("nowidget", "nowindow", "notnative"):
                    viewable = kind not in ("hidden", "map-x11")
                    case.r("gdk_window_is_viewable", viewable)
                    if not viewable:
                        case.r("gtk_widget_get_visible", kind == "map-x11")
                        if kind == "map-x11" and trace:
                            case.r("gdk_window_is_viewable", stream.flag(), stream.flag())
                            case.r("gtk_widget_get_mapped", stream.flag())
                    if kind != "hidden":
                        case.r("gtk_widget_get_display", case.h())
                        x11 = kind in ("map-x11", "x11", "x11-zero")
                        isa(case, x11)
                        if x11:
                            xid = 0 if kind == "x11-zero" else stream.u32() | 1
                            case.r("gdk_x11_window_get_xid", xid)
                            case.r("gdk_x11_display_get_xdisplay", stream.choice((None, case.h())))
                            if trace:
                                case.r("gdk_x11_window_get_xid", xid)
                        else:
                            isa(case, kind == "wayland")
                            if kind == "wayland":
                                case.r("gdk_wayland_window_get_wl_surface",
                                       stream.choice((None, case.h())))
                                case.r("gdk_wayland_display_get_wl_display", case.h())
                case.step("GetNativeWindowHandles", window=case.obj(widget), display_type=want)
                corpus.add(case)


def keep_above_replies(case, stream, kind, parent_widget):
    """KeepAboveExternalRendering's replies for a child whose parent has a widget."""
    if kind in ("nowidget",):
        return
    case.r("gtk_widget_get_display", case.h())
    isa(case, kind != "notx11")
    if kind == "notx11":
        return
    case.r("gtk_widget_get_double_buffered", kind == "buffered")
    if kind == "buffered":
        return
    if kind == "nowindow":
        case.r("gtk_widget_get_window", None)
        return
    window = case.h()
    case.r("gtk_widget_get_window", window)
    case.r("gtk_widget_get_window", window if kind == "same" else case.h())
    if kind != "same":
        case.r("gdk_window_ensure_native", kind == "native")


KEEP_KINDS = ("nowidget", "notx11", "buffered", "nowindow", "same", "native", "failed")


def external(corpus, stream):
    for trace in (False, True):
        for kind in KEEP_KINDS:
            case = Case("keep-above")
            case.trace = trace
            parent = case.obj(case.h())
            child = case.obj(None if kind == "nowidget" else case.h(), parent)
            keep_above_replies(case, stream, kind, True)
            case.step("KeepAboveExternalRendering", window=child)
            corpus.add(case)
        case = Case("keep-above")
        case.step("KeepAboveExternalRendering", window=None)
        corpus.add(case)
        case = Case("keep-above")
        case.step("KeepAboveExternalRendering", window=case.obj(case.h()))
        corpus.add(case)
        case = Case("keep-above")
        parent = case.obj(None)
        case.step("KeepAboveExternalRendering", window=case.obj(case.h(), parent))
        corpus.add(case)

        for kind in ("null", "nowidget", "unrealized", "nowindow", "x11", "other", "nodisplay"):
            case = Case("external")
            case.trace = trace
            if kind == "null":
                case.step("PrepareForExternalRendering", window=None)
                corpus.add(case)
                continue
            widget = None if kind == "nowidget" else case.h()
            children = []
            if widget is not None:
                case.r("gtk_widget_get_realized", kind != "unrealized")
                if kind != "unrealized":
                    case.r("gtk_widget_get_window", None if kind == "nowindow" else case.h())
                    if kind != "nowindow":
                        if kind == "nodisplay":
                            case.r("gdk_display_get_default", None)
                        else:
                            case.r("gdk_display_get_default", case.h())
                            isa(case, kind == "x11")
                            if kind == "x11":
                                case.r("gdk_display_get_default", case.h())
                                case.r("gdk_x11_display_get_xdisplay", case.h())
                                case.r("gdk_x11_window_get_xid", stream.u32())
            window = case.obj(widget, None, ())
            if widget is not None:
                for child_kind in (KEEP_KINDS[stream.below(len(KEEP_KINDS))],
                                   KEEP_KINDS[stream.below(len(KEEP_KINDS))]):
                    child = case.obj(None if child_kind == "nowidget" else case.h(), window)
                    keep_above_replies(case, stream, child_kind, True)
                    children.append(child)
                case.objects[str(window)]["children"] = children
            case.step("PrepareForExternalRendering", window=window)
            corpus.add(case)


def rebind(corpus, stream):
    for kind in ("nowidget", "notx11", "found", "connect"):
        case = Case("rebind")
        window = case.obj(case.h())
        if kind == "nowidget":
            case.r("wxWindow::GetConnectWidget", None)
        else:
            case.r("wxWindow::GetConnectWidget", case.h())
            case.r("gtk_widget_get_display", case.h())
            isa(case, kind != "notx11")
            if kind != "notx11":
                case.r("g_signal_lookup", stream.u32())
                case.r("g_signal_handler_find", stream.choice((1, 2, U64_MAX)) if kind == "found" else 0)
                if kind == "connect":
                    case.r("g_signal_connect_data", 33)
        case.step("RebindOnRealize", window=window)
        if kind == "connect":
            case.step("emit", handler_id=33, event=None)
            case.step("emit", handler_id=33, event=None)
        corpus.add(case)


def cookies(corpus, stream):
    case = Case("delete-cookies")
    case.step("DeleteCookies", webview=None)
    corpus.add(case)
    case = Case("delete-cookies")
    case.r("wxWebView::GetNativeBackend", None)
    case.step("DeleteCookies", webview=case.obj())
    corpus.add(case)
    for trace in (False, True):
        for found in ((False, True, True), (True, False, True), (True, True, False),
                      (False, False, False)):
            case = Case("delete-cookies")
            case.trace = trace
            case.r("wxWebView::GetNativeBackend", case.h())
            case.r("dlsym", *found)
            case.step("DeleteCookies", webview=case.obj())
            corpus.add(case)
    for kind in ("nocontext", "nomanager", "clear"):
        case = Case("delete-cookies")
        case.r("wxWebView::GetNativeBackend", case.h())
        case.r("dlsym", True, True, True)
        case.r("webkit_web_view_get_context", None if kind == "nocontext" else case.h())
        if kind != "nocontext":
            case.r("webkit_web_context_get_website_data_manager",
                   None if kind == "nomanager" else case.h())
        case.step("DeleteCookies", webview=case.obj())
        corpus.add(case)


def overlay(corpus, stream):
    case = Case("overlay")
    case.r("gdk_display_get_default", None)
    case.step("CreateCanvasOverlay", canvas=None)
    corpus.add(case)
    for canvas in (False, True):
        case = Case("overlay")
        case.r("gdk_display_get_default", case.h())
        isa(case, False)
        case.step("CreateCanvasOverlay", canvas=case.obj(case.h()) if canvas else None)
        corpus.add(case)
    for variant in range(6):
        case = Case("overlay")
        canvas = case.obj(case.h())
        popup = case.new_object_id()
        case.r("gdk_display_get_default", case.h())
        isa(case, True)
        case.r("wxPopupWindow::wxPopupWindow", {"id": popup,
                                                "widget": None if variant == 5 else case.h()})
        map_id = 40 + variant
        case.r("g_signal_connect_data", map_id)
        case.step("CreateCanvasOverlay", canvas=canvas)
        # Raise, then the idle queue remaps (shown or not).
        case.step("Raise", window=popup)
        shown = variant % 2 == 0
        case.r("wxWindow::IsShown", shown)
        if shown:
            case.r("wxPopupWindow::Show", stream.flag())
            mapped = variant < 3
            case.r("gtk_widget_get_mapped", mapped)
            if mapped:
                case.r("wxWindow::ClientToScreen", [stream.small(), stream.small()])
            case.r("wxPopupWindow::Show", stream.flag())
        case.step("idle")
        # A size event on the canvas follows it.
        mapped = variant != 1
        case.r("gtk_widget_get_mapped", mapped)
        if mapped:
            case.r("wxWindow::ClientToScreen", [stream.small(), stream.small()])
        case.step("size_event", window=canvas)
        # The canvas maps: the overlay raises itself again.
        case.step("emit", handler_id=map_id, event=None)
        # Show and hide directly.
        case.r("gtk_widget_get_mapped", False)
        case.r("wxPopupWindow::Show", True, False)
        case.step("Show", window=popup, show=True)
        case.step("Show", window=popup, show=False)
        if variant < 4:
            case.r("g_signal_handlers_disconnect_matched", stream.below(3))
            case.step("delete", window=popup)
            # The queued remap of the deleted overlay is dropped.
            case.step("idle")
        corpus.add(case)


def controls(corpus):
    base = Case("x")
    good = base.input()
    good["steps"] = [{"call": "IsNativeTouchpadGestureAvailable", "args": {}}]

    def variant(**changes):
        value = json.loads(json.dumps(good))
        for key, item in changes.items():
            value[key] = item
        return value

    corpus.refuse("input", {}, "unexpected or missing field: input")
    corpus.refuse("input", {**good, "extra": 1}, "unexpected or missing field: input")
    corpus.refuse("op", variant(op="other"), "unknown op")
    corpus.refuse("host", variant(host={"objects": {}, "replies": {}}), "unexpected or missing field: host")
    corpus.refuse("steps", variant(steps=[]), "invalid steps")
    corpus.refuse("steps", variant(steps={}), "invalid steps")
    corpus.refuse("steps", variant(steps=[good["steps"][0]] * 33), "invalid steps")
    corpus.refuse("trace", variant(host={"objects": {}, "replies": {}, "trace": 1}), "invalid trace")
    obj = {"widget": None, "parent": None, "children": [], "top_level": False, "im_context": None}
    for key in ("099999", "200000", "x", "1000000", ""):
        corpus.refuse("objects", variant(host={"objects": {key: obj}, "replies": {}, "trace": False}),
                      "invalid objects")
    corpus.refuse("objects", variant(host={"objects": [], "replies": {}, "trace": False}), "invalid objects")
    corpus.refuse("object", variant(host={"objects": {"100001": {"widget": None}}, "replies": {},
                                          "trace": False}), "unexpected or missing field: object")
    corpus.refuse("object", variant(host={"objects": {"100001": {**obj, "widget": 0}}, "replies": {},
                                          "trace": False}), "invalid object")
    corpus.refuse("object", variant(host={"objects": {"100001": {**obj, "widget": 100000}},
                                          "replies": {}, "trace": False}), "invalid object")
    corpus.refuse("object", variant(host={"objects": {"100001": {**obj, "parent": 100002}},
                                          "replies": {}, "trace": False}), "unknown object: object")
    corpus.refuse("object", variant(host={"objects": {"100001": {**obj, "children": [None]}},
                                          "replies": {}, "trace": False}), "undefined: null object")
    corpus.refuse("object", variant(host={"objects": {"100001": {**obj, "top_level": 0}},
                                          "replies": {}, "trace": False}), "invalid object")
    corpus.refuse("replies", variant(host={"objects": {}, "replies": {"x": 1}, "trace": False}),
                  "invalid replies")
    corpus.refuse("replies", variant(host={"objects": {}, "replies": {"x": [0] * 65}, "trace": False}),
                  "invalid replies")
    corpus.refuse("unused", variant(host={"objects": {}, "replies": {"zzz": [1]}, "trace": False}),
                  "unused reply: zzz")
    corpus.refuse("step", variant(steps=[{"call": "IsDarkTheme"}]), "unexpected or missing field: step")
    corpus.refuse("step", variant(steps=[{"call": 1, "args": {}}]), "unexpected or missing field: step")
    corpus.refuse("call", variant(steps=[{"call": "Nope", "args": {}}]), "unknown call")
    corpus.refuse("args", variant(steps=[{"call": "IsDarkTheme", "args": {"x": 1}}]),
                  "unexpected or missing field: args")
    corpus.refuse("missing", variant(steps=[{"call": "IsDarkTheme", "args": {}}]),
                  "missing reply: wxSystemSettings::GetColour")
    corpus.refuse("reply", variant(host={"objects": {}, "replies": {"wxSystemSettings::GetColour": [[1, 2, 3]]},
                                         "trace": False},
                                   steps=[{"call": "IsDarkTheme", "args": {}}]), "invalid reply")
    corpus.refuse("reply", variant(host={"objects": {}, "replies": {"gdk_display_get_default": [0]},
                                         "trace": False},
                                   steps=[{"call": "SupportsKeyState", "args": {}}]),
                  "invalid reply: gdk_display_get_default")
    # Arguments.
    corpus.refuse("window", variant(steps=[{"call": "ForceFocus", "args": {"window": None}}]),
                  "undefined: null aWindow")
    corpus.refuse("window", variant(steps=[{"call": "ForceFocus", "args": {"window": 100001}}]),
                  "unknown object: aWindow")
    corpus.refuse("window", variant(steps=[{"call": "ForceFocus", "args": {"window": 5}}]),
                  "invalid aWindow")
    corpus.refuse("cursor", variant(steps=[{"call": "IsStockCursorOk", "args": {"cursor": 29}}]),
                  "invalid cursor")
    corpus.refuse("cursor", variant(steps=[{"call": "IsStockCursorOk", "args": {"cursor": -1}}]),
                  "invalid cursor")
    corpus.refuse("class", variant(steps=[{"call": "SetWMClass", "args": {"window": None, "class": [0.5]}}]),
                  "invalid class")
    corpus.refuse("class", variant(steps=[{"call": "SetWMClass", "args": {"window": None, "class": [1] * 257}}]),
                  "invalid class")
    corpus.refuse("colour", variant(steps=[{"call": "GetInfoBarColours", "args": {"fg": [256, 0, 0, 0],
                                                                                 "bg": [0, 0, 0, 0]}}]),
                  "invalid fg")
    corpus.refuse("emit", variant(steps=[{"call": "emit", "args": {"handler_id": 5, "event": None}}]),
                  "unknown handler_id")
    corpus.refuse("emit", variant(steps=[{"call": "emit", "args": {"handler_id": -5, "event": None}}]),
                  "invalid handler_id")

    def scripted(objects, replies, steps):
        return {"op": "run", "host": {"objects": objects, "replies": replies, "trace": False},
                "steps": steps}

    window = {"100001": {**obj, "widget": 5}}
    # Undefined continuations: the reference would read through a null pointer or overflow.
    corpus.refuse("undefined", scripted({}, {"gtk_grab_get_current": [3], "g_type_check_instance_is_a": [True]},
                                        [{"call": "PrepareChoicePopup", "args": {"control": None}}]),
                  "undefined: null aControl")
    corpus.refuse("undefined", scripted({}, {"gdk_display_get_default": [3], "g_type_check_instance_is_a": [True]},
                                        [{"call": "CreateCanvasOverlay", "args": {"canvas": None}}]),
                  "undefined: null aCanvas")
    # GCC 13 evaluates the height first: the first GetSize() and metric are the y operands.
    corpus.refuse("undefined", scripted(window, {"wxWindow::GetSize": [[0, I32_MIN], [0, 0]],
                                                 "wxSystemSettings::GetMetric": [1, 0]},
                                        [{"call": "GetUnobscuredSize", "args": {"window": 100001}}]),
                  "undefined: signed overflow in GetUnobscuredSize")
    corpus.refuse("undefined", scripted(window, {"wxWindow::GetSize": [[0, 0], [I32_MAX, 0]],
                                                 "wxSystemSettings::GetMetric": [0, -1]},
                                        [{"call": "GetUnobscuredSize", "args": {"window": 100001}}]),
                  "undefined: signed overflow in GetUnobscuredSize")
    restore = {"wxWindow::IsShown": [True], "g_type_check_instance_is_a": [True],
               "gtk_window_get_gravity": [10], "gtk_widget_get_window": [6],
               "gdk_window_get_origin": [[I32_MAX, 0]], "gdk_window_get_frame_extents": [[0, 0, 1, 1]],
               "wxDisplay::GetFromWindow": [0], "wxDisplay::GetClientArea": [[1, 0, 1, 1]]}
    corpus.refuse("undefined", scripted(window, restore,
                                        [{"call": "GetRestorablePosition", "args": {"window": 100001}}]),
                  "undefined: signed overflow in GetRestorablePosition")
    restore2 = {**restore, "gdk_window_get_origin": [[0, 0]],
                "gdk_window_get_frame_extents": [[I32_MIN, 0, 1, 1]], "wxDisplay::GetClientArea": [[1, 0, 1, 1]]}
    corpus.refuse("undefined", scripted(window, restore2,
                                        [{"call": "GetRestorablePosition", "args": {"window": 100001}}]),
                  "undefined: signed overflow in GetRestorablePosition")
    info = {"gtk_widget_path_new": [1], "gtk_style_context_new": [2], "gtk_style_context_get": [None]}
    corpus.refuse("undefined", scripted({}, info, [{"call": "GetInfoBarColours",
                                                    "args": {"fg": [0, 0, 0, 0], "bg": [0, 0, 0, 0]}}]),
                  "undefined: gtk_style_context_get stored a null GdkRGBA")
    hint = {"g_object_get_data": [{"handle": 9, "bytes": "6b"}], "gtk_widget_get_window": [6],
            "g_type_check_instance_is_a": [True], "XAllocClassHint": [7],
            "gdk_x11_window_get_xid": [1], "gdk_window_get_display": [8],
            "gdk_x11_display_get_xdisplay": [None]}
    wm = {**hint, "g_strdup": [11], "g_signal_handlers_disconnect_matched": [0],
          "g_signal_connect_data": [1, 2], "gtk_widget_get_realized": [True]}
    corpus.refuse("undefined", scripted(window, wm, [{"call": "SetWMClass",
                                                      "args": {"window": 100001, "class": [107]}}]),
                  "undefined: XSetClassHint on a null Display")
    case = Case("x")
    wl = Wayland(case)
    win = case.obj(case.h())
    warp_wayland(case, wl, Stream(1), win, I32_MAX, 0, fresh_state(), "locked", (1, 0))
    corpus.refuse("undefined", case.input(), "undefined: signed overflow in the cursor position hint")
    case = Case("x")
    wl = Wayland(case)
    win = case.obj(case.h())
    warp_wayland(case, wl, Stream(1), win, I32_MAX // 256 + 1, 0, fresh_state(), "locked", (0, 0))
    corpus.refuse("undefined", case.input(), "undefined: signed overflow in the cursor position hint")
    case = Case("x")
    wl = Wayland(case)
    win = case.obj(case.h())
    warp_wayland(case, wl, Stream(1), win, 0, 0, fresh_state())
    case.replies["gtk_widget_translate_coordinates"] = [False]
    corpus.refuse("undefined", case.input(),
                  "undefined: gtk_widget_translate_coordinates left the coordinates indeterminate")
    # libwayland-client dereferences the proxy: a null compositor (no wl_compositor global).
    case = Case("x")
    wl = Wayland(case)
    win = case.obj(case.h())
    drag_prepare(case, wl, Stream(2), win, fresh_state(), compositor=False)
    corpus.refuse("undefined", case.input(), "undefined: wl_compositor_create_region on a null proxy")
    # The registry announces no zwp_pointer_constraints_v1: confine_pointer's wrapper reads the
    # version of a null proxy.
    case = Case("x")
    wl = Wayland(case)
    win = case.obj(case.h())
    case.r("gtk_widget_get_display", wl.display)
    isa(case, True)
    for function in ("gdk_display_get_default_seat", "gdk_seat_get_pointer",
                     "wxWindow::GTKGetDrawingWindow", "gdk_wayland_window_get_wl_surface",
                     "gdk_wayland_device_get_wl_pointer"):
        case.r(function, case.h())
    case.r("gdk_wayland_display_get_wl_display", wl.wl_display)
    wl.initialize(((1, "wl_compositor"), (2, "zwp_pointer_constraints_v1x"), (3, "")))
    case.r("gdk_window_get_toplevel", case.h())
    case.r("gdk_window_get_geometry", [0, 0, 640, 480])
    case.r("wl_compositor_create_region", case.h())
    case.step("InfiniteDragPrepareWindow", window=win)
    corpus.refuse("undefined", case.input(), "undefined: wl_proxy_get_version on a null proxy")


def build():
    corpus = Corpus()
    stream = Stream(0x5747_4B55_4950_3031)
    trivial(corpus)
    colours(corpus, stream)
    info_bar(corpus, stream)
    force_focus(corpus, stream)
    window_active(corpus, stream)
    restorable(corpus, stream)
    wm_class(corpus, stream)
    choice_boxes(corpus, stream)
    scale(corpus, stream)
    choice_popup(corpus, stream)
    dismissal(corpus, stream)
    small_windows(corpus, stream)
    wayland(corpus, stream)
    native_handles(corpus, stream)
    external(corpus, stream)
    rebind(corpus, stream)
    cookies(corpus, stream)
    overlay(corpus, stream)
    controls(corpus)
    return corpus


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
