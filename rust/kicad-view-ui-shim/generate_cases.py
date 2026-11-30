#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Generate the public corpus and the refusal controls of include.view.application.ui.p001.

The corpus exercises every inline body of the pinned include/view/view.h and view_controls.h on
the state a genuine VIEW() leaves plus protected-member assignments, with fixed-seed programs.
Every value is exact (integers, IEEE bit patterns as hex); the output is byte-identical on every
host. Public cases never reach an undefined evaluation (the generator applies the adapters'
guards); controls are requests both adapters refuse.

Usage: generate_cases.py [--check]
"""
import argparse
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.view.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/view-ui-controls.jsonl'
MAX_LAYERS = 2048
INT_MIN, INT_MAX = -2**31, 2**31 - 1
INT64_MIN, INT64_MAX = -2**63, 2**63 - 1


class Rng:
    """xorshift64*: a fixed, documented generator, independent of Python's random module."""

    def __init__(self, seed):
        self.state = seed & (2**64 - 1) or 1

    def bits(self, n):
        x = self.state
        x ^= (x >> 12)
        x ^= (x << 25) & (2**64 - 1)
        x ^= (x >> 27)
        self.state = x
        return ((x * 0x2545F4914F6CDD1D) & (2**64 - 1)) >> (64 - n)

    def below(self, n):
        # Rejection sampling keeps the distribution exact.
        width = max(1, (n - 1).bit_length())
        while True:
            v = self.bits(width)
            if v < n:
                return v

    def choice(self, seq):
        return seq[self.below(len(seq))]

    def coin(self):
        return self.bits(1) == 1


def h64(x):
    return format(struct.unpack('<Q', struct.pack('<d', x))[0], '016x')


def hbits(b):
    return format(b, '016x')


def h32bits(b):
    return format(b, '08x')


SPECIAL64 = [
    '0000000000000000', '8000000000000000', '3ff0000000000000', 'bff0000000000000',
    '3fe0000000000000', '4010000000000000', '0000000000000001', '800fffffffffffff',
    '7fefffffffffffff', 'ffefffffffffffff', '7ff0000000000000', 'fff0000000000000',
    '7ff8000000000000', 'fff8000000000000', '7ff4000000000001', 'fff0000000000abc',
    '3fc999999999999a', '40e86a0000000000', 'c1d0000000000000', '41dfffffffc00000',
]
SPECIAL32 = [
    '00000000', '80000000', '3f800000', 'bf800000', '3ca3d70a', '3e19999a', '40a00000',
    '00000001', '7f7fffff', '7f800000', 'ff800000', '7fc00000', 'ffc00000', '7fa00001',
]
PRESENT = [0, 1, 2, 3, 4, 7, 128, 287, 1000, 2046, 2047]
ABSENT = [-1, -2, 2048, 2049, 4096, INT_MIN, INT_MAX]
TARGETS = [0, 1, 2, 3, 4, 5, 6, 7]


def d64(rng):
    if rng.below(3) == 0:
        return hbits(rng.bits(64))
    return rng.choice(SPECIAL64)


def d32(rng):
    if rng.below(3) == 0:
        return h32bits(rng.bits(32))
    return rng.choice(SPECIAL32)


def vec(rng):
    return [d64(rng), d64(rng)]


def layer_key(rng, absent_share=4):
    if rng.below(absent_share) == 0:
        return rng.choice(ABSENT)
    return rng.choice(PRESENT)


def wide_int(rng, lo, hi):
    return lo + rng.below(hi - lo + 1)


def box_i(rng):
    """[x, y, w, h] whose GetRight()/GetBottom() int64_t sums are defined."""
    def coord():
        return rng.choice([0, 1, -1, 1000, -1000, INT_MIN, INT_MAX, wide_int(rng, INT_MIN, INT_MAX)])

    def size(c):
        s = rng.choice([0, 1, -1, 5000, -5000, 2**31, -2**31 - 7, 2**32 + 3,
                        wide_int(rng, -2**40, 2**40), INT64_MAX - INT_MAX, INT64_MIN - INT_MIN])
        # Keep c + s inside int64_t.
        return max(INT64_MIN - c, min(INT64_MAX - c, s))

    x, y = coord(), coord()
    return [x, y, size(x), size(y)]


def layer_spec(rng, key):
    spec = {'key': key}
    for name in ('visible', 'display_only', 'diff_layer', 'has_negatives'):
        if rng.coin():
            spec[name] = rng.coin()
    if rng.below(3) == 0:
        spec['rendering_order'] = rng.choice([0, 1, -1, 5, 2047, INT_MIN, INT_MAX,
                                              wide_int(rng, INT_MIN, INT_MAX)])
    if rng.below(4) == 0:
        spec['id'] = rng.choice([key, 0, -3, INT_MAX, wide_int(rng, INT_MIN, INT_MAX)])
    if rng.coin():
        spec['target'] = rng.choice(TARGETS)
    return spec


def random_state(rng, allow_gal=True, allow_probe=True):
    state = {}
    if rng.coin():
        state['dirty_targets'] = [rng.coin() for _ in range(4)]
    if rng.coin():
        state['target_edited'] = [rng.coin() for _ in range(4)]
    if rng.coin():
        state['camera_dirty_only'] = rng.coin()
    if rng.below(3) == 0:
        state['scale'] = d64(rng)
    if rng.below(4) == 0:
        state['scale_read'] = rng.coin()
    if rng.below(3) == 0:
        state['center'] = vec(rng)
    if rng.below(4) == 0:
        state['boundary'] = {'pos': vec(rng), 'size': vec(rng)}
    if rng.below(4) == 0:
        state['min_scale'] = d64(rng)
    if rng.below(4) == 0:
        state['max_scale'] = d64(rng)
    if rng.below(3) == 0:
        state['mirror_x'] = rng.coin()
    if rng.below(3) == 0:
        state['mirror_y'] = rng.coin()
    if rng.below(3) == 0:
        state['painter'] = rng.choice([None, 0, 1, 4095])
    if allow_gal and rng.below(4) == 0:
        state['gal'] = rng.choice([None, 0, 2, 4095])
    for name in ('use_draw_priority', 'reverse_draw_order', 'has_pending_item_updates',
                 'layer_caches_stale', 'scene_layers_stale', 'enable_order_modifier'):
        if rng.below(4) == 0:
            state[name] = rng.coin()
    if rng.below(4) == 0:
        state['next_draw_priority'] = rng.choice([0, -1, INT_MAX, wide_int(rng, INT_MIN, INT_MAX)])
    if allow_probe and rng.below(5) == 0:
        state['lod_probe_layer'] = rng.choice([-1, 0, 5, 2047, INT_MIN])
    if rng.below(3) == 0:
        count = rng.below(8)
        state['layer_visibility_cache'] = sorted({rng.choice(PRESENT) for _ in range(count)})
    if rng.coin():
        keys = sorted({rng.choice(PRESENT) for _ in range(1 + rng.below(5))})
        state['layers'] = [layer_spec(rng, k) for k in keys]
    return state


class Model:
    """Just enough of the view's state to keep public programs inside the defined domain."""

    def __init__(self, state):
        self.gal = state.get('gal') is not None
        self.probe = state.get('lod_probe_layer', -1)
        self.layers = {}
        for spec in state.get('layers', []):
            l = self.layers.setdefault(spec['key'], {'visible': True, 'diff_layer': False,
                                                     'has_negatives': False, 'target': 0})
            for name in ('visible', 'diff_layer', 'has_negatives', 'target'):
                if name in spec:
                    l[name] = spec[name]

    def layer(self, key):
        if not 0 <= key < MAX_LAYERS:
            return None
        return self.layers.setdefault(key, {'visible': True, 'diff_layer': False,
                                            'has_negatives': False, 'target': 0})


def random_step(rng, model):
    """One defined step, or None when the drawn step would be undefined for this state."""
    kind = rng.below(34)
    if kind == 0:
        return {'op': 'get_gal'}
    if kind == 1:
        return {'op': 'set_painter', 'painter': rng.choice([None, 0, 3, 4095])}
    if kind == 2:
        return {'op': 'get_painter'}
    if kind == 3:
        return {'op': rng.choice(['is_mirrored_x', 'is_mirrored_y'])}
    if kind == 4:
        return {'op': 'get_scale'}
    if kind == 5:
        return {'op': 'set_boundary_d', 'box': {'pos': vec(rng), 'size': vec(rng)}}
    if kind == 6:
        return {'op': 'set_boundary_i', 'box': box_i(rng)}
    if kind == 7:
        return {'op': 'get_boundary'}
    if kind == 8:
        return {'op': 'set_scale_limits', 'maximum': d64(rng), 'minimum': d64(rng)}
    if kind == 9:
        return {'op': 'get_center'}
    if kind in (10, 11, 12, 13):
        name = ['set_layer_visible', 'set_layer_diff', 'set_layer_has_negatives',
                'set_layer_display_only'][kind - 10]
        key = layer_key(rng)
        step = {'op': name, 'layer': key}
        value = True
        if rng.below(4) != 0:
            value = rng.coin()
            step['value'] = value
        l = model.layer(key)
        if l is not None:
            field = {'set_layer_visible': 'visible', 'set_layer_diff': 'diff_layer',
                     'set_layer_has_negatives': 'has_negatives'}.get(name)
            if field and l[field] != value:
                reaches_gal = name != 'set_layer_diff' or l['target'] == 0
                if model.gal and reaches_gal:
                    return None
                l[field] = value
        return step
    if kind == 14:
        key = layer_key(rng)
        target = rng.choice(TARGETS)
        l = model.layer(key)
        if l is not None and l['target'] != target:
            if model.gal:
                return None
            l['target'] = target
        return {'op': 'set_layer_target', 'layer': key, 'target': target}
    if kind in (15, 16):
        name = 'is_layer_visible' if kind == 15 else 'is_layer_visible_cached'
        key = layer_key(rng) if name == 'is_layer_visible' else rng.choice(PRESENT)
        if model.probe >= MAX_LAYERS and 0 <= key < MAX_LAYERS:
            return None
        return {'op': name, 'layer': key}
    if kind == 17:
        return {'op': 'is_dirty'}
    if kind in (18, 19, 20):
        name = ['is_target_dirty', 'mark_target_dirty', 'mark_target_clean'][kind - 18]
        return {'op': name, 'target': rng.choice(TARGETS + [8, 100, INT_MAX])}
    if kind == 21:
        if model.gal:
            return None
        return {'op': 'mark_geometry_dirty'}
    if kind == 22:
        return {'op': 'is_cached', 'layer': layer_key(rng)}
    if kind == 23:
        return {'op': 'mark_dirty'}
    if kind == 24:
        return {'op': 'mark_viewport_dirty'}
    if kind == 25:
        return {'op': 'mark_clean'}
    if kind == 26:
        return {'op': 'is_camera_dirty_only'}
    if kind == 27:
        return {'op': 'has_pending_item_updates'}
    if kind == 28:
        return {'op': 'is_using_draw_priority'}
    if kind == 29:
        return {'op': rng.choice(['use_draw_priority', 'reverse_draw_order']), 'flag': rng.coin()}
    if kind in (30, 31):
        name = 'compare_rendering_order' if kind == 30 else 'layer_less'
        return {'op': name, 'i': rng.choice(PRESENT), 'j': rng.choice(PRESENT)}
    if kind == 32:
        return {'op': 'item_view_get_lod', 'layer': layer_key(rng, 2)}
    return {'op': 'item_view_draw', 'layer': layer_key(rng, 2)}


def report_for(state, steps):
    keys = {0, 287, 2047, 2048, -1}
    for spec in state.get('layers', []):
        keys.add(spec['key'])
    for step in steps:
        for name in ('layer', 'i', 'j'):
            if name in step:
                keys.add(step[name])
    return sorted(keys)


def view_case(state, steps):
    return {'op': 'view', 'state': state, 'steps': steps, 'report': report_for(state, steps)}


def default_settings():
    return {
        'show_cursor': False, 'forced_position': ['0000000000000000'] * 2,
        'force_cursor_position': False, 'cursor_captured': False, 'snapping_enabled': True,
        'grab_mouse': False, 'focus_follow_sch_pcb': False, 'auto_pan_enabled': False,
        'auto_pan_setting_enabled': False, 'auto_pan_margin': '3ca3d70a',
        'auto_pan_speed': '3e19999a', 'auto_pan_acceleration': '40a00000', 'warp_cursor': False,
        'horizontal_pan': False, 'zoom_acceleration': False, 'zoom_speed': 5,
        'zoom_speed_auto': True, 'scroll_modifier_zoom': 0, 'scroll_modifier_pan_h': 308,
        'scroll_modifier_pan_v': 306, 'motion_pan_modifier': 0, 'drag_left': 'NONE',
        'drag_middle': 'PAN', 'drag_right': 'PAN', 'last_keyboard_cursor_position_valid': False,
        'last_keyboard_cursor_command': 0,
        'last_keyboard_cursor_position': ['0000000000000000'] * 2,
        'scroll_reverse_zoom': False, 'scroll_reverse_pan_h': False,
    }


DRAGS = ['DRAG_ANY', 'DRAG_SELECTED', 'SELECT', 'ZOOM', 'PAN', 'NONE']


def random_settings(rng):
    s = default_settings()
    for name, value in list(s.items()):
        if rng.coin():
            continue
        if isinstance(value, bool):
            s[name] = rng.coin()
        elif name in ('auto_pan_margin', 'auto_pan_speed', 'auto_pan_acceleration'):
            s[name] = d32(rng)
        elif name in ('forced_position', 'last_keyboard_cursor_position'):
            s[name] = vec(rng)
        elif name.startswith('drag_'):
            s[name] = rng.choice(DRAGS)
        elif name == 'last_keyboard_cursor_command':
            s[name] = rng.choice([0, 1, -1, INT64_MIN, INT64_MAX, wide_int(rng, INT64_MIN, INT64_MAX)])
        else:
            s[name] = rng.choice([0, 1, -1, 306, 308, INT_MIN, INT_MAX, wide_int(rng, INT_MIN, INT_MAX)])
    return s


def controls_step(rng):
    kind = rng.below(12)
    if kind < 5:
        name = ['set_grab_mouse', 'set_auto_pan', 'enable_auto_pan', 'capture_cursor',
                'enable_cursor_warping'][kind]
        return {'op': name, 'enabled': rng.coin()}
    if kind < 8:
        name = ['set_auto_pan_speed', 'set_auto_pan_acceleration', 'set_auto_pan_margin'][kind - 5]
        return {'op': name, 'value': d32(rng)}
    if kind == 8:
        step = {'op': 'force_cursor_position', 'enabled': rng.coin()}
        if rng.coin():
            step['position'] = vec(rng)
        return step
    return {'op': ['get_cursor_position', 'is_cursor_warping_enabled', 'get_settings'][kind - 9]}


def controls_case(rng, settings, view, steps):
    return {'op': 'controls', 'view': view, 'settings': settings, 'steps': steps}


def public_cases():
    cases = []

    def add(name, value):
        cases.append((name, value))

    add('constants-00000', {'op': 'constants'})
    add('construct-00000', {'op': 'construct', 'report': [0, 287, 2047, 2048, -1]})
    add('vc-settings-00000', {'op': 'vc_settings'})

    # The genuine VIEW() state, read through every accessor.
    add('view-baseline-00000', view_case({}, [
        {'op': 'get_gal'}, {'op': 'get_painter'}, {'op': 'is_mirrored_x'},
        {'op': 'is_mirrored_y'}, {'op': 'get_boundary'}, {'op': 'get_center'},
        {'op': 'is_dirty'}, {'op': 'is_camera_dirty_only'}, {'op': 'has_pending_item_updates'},
        {'op': 'is_using_draw_priority'}, {'op': 'get_scale'},
    ] + [{'op': 'is_target_dirty', 'target': t} for t in TARGETS]
      + [{'op': 'is_cached', 'layer': k} for k in PRESENT + ABSENT]
      + [{'op': 'is_layer_visible', 'layer': k} for k in PRESENT + ABSENT]
      + [{'op': 'is_layer_visible_cached', 'layer': k} for k in PRESENT]))

    # Stand-in pointers.
    for i, (gal, painter) in enumerate([(None, None), (0, 0), (5, None), (None, 4095), (4095, 17)]):
        state = {}
        if gal is not None:
            state['gal'] = gal
        if painter is not None:
            state['painter'] = painter
        add(f'view-pointers-{i:05d}', view_case(state, [
            {'op': 'get_gal'}, {'op': 'get_painter'}, {'op': 'set_painter', 'painter': None},
            {'op': 'get_painter'}, {'op': 'set_painter', 'painter': 9}, {'op': 'get_painter'}]))

    # Scale, centre, boundary and scale limits over the special doubles.
    for i, a in enumerate(SPECIAL64):
        b = SPECIAL64[(i * 7 + 3) % len(SPECIAL64)]
        add(f'view-scale-{i:05d}', view_case({'scale': a, 'center': [a, b]}, [
            {'op': 'get_scale'}, {'op': 'get_center'},
            {'op': 'set_scale_limits', 'maximum': a, 'minimum': b},
            {'op': 'set_scale_limits', 'maximum': b, 'minimum': a},
            {'op': 'set_boundary_d', 'box': {'pos': [a, b], 'size': [b, a]}},
            {'op': 'get_boundary'}]))
    rng = Rng(0x56494557)  # "VIEW"
    for i in range(48):
        add(f'view-boundary-i-{i:05d}', view_case({}, [
            {'op': 'set_boundary_i', 'box': box_i(rng)}, {'op': 'get_boundary'},
            {'op': 'set_boundary_i', 'box': box_i(rng)}, {'op': 'get_boundary'}]))

    # Layer setters: absent layers, unchanged values and the changes that compare (a diff on a
    # non-cached layer, display-only) or defer (layerStateChanged, MarkStaticDirty).
    i = 0
    for key in PRESENT + ABSENT:
        present = 0 <= key < MAX_LAYERS
        for target in ((0, 1, 4, 7) if present else (None,)):
            state = {}
            if present:
                state['layers'] = [{'key': key, 'target': target}]
            for name in ('set_layer_visible', 'set_layer_diff', 'set_layer_has_negatives',
                         'set_layer_display_only'):
                for value in (None, False, True):
                    step = {'op': name, 'layer': key}
                    if value is not None:
                        step['value'] = value
                    add(f'view-layer-setter-{i:05d}', view_case(dict(state), [
                        step, {'op': 'is_dirty'}, {'op': 'is_cached', 'layer': key}]))
                    i += 1
            for new in TARGETS:
                add(f'view-layer-setter-{i:05d}', view_case(dict(state), [
                    {'op': 'set_layer_target', 'layer': key, 'target': new},
                    {'op': 'is_cached', 'layer': key}]))
                i += 1

    # Visibility reads with and without a level-of-detail probe.
    i = 0
    for probe in (-1, INT_MIN, 0, 5, 2047, 2048, INT_MAX):
        for key in PRESENT + ABSENT:
            steps = [{'op': 'is_layer_visible', 'layer': key}]
            if probe >= MAX_LAYERS and 0 <= key < MAX_LAYERS:
                continue
            if 0 <= key < MAX_LAYERS:
                steps.append({'op': 'is_layer_visible_cached', 'layer': key})
            state = {'lod_probe_layer': probe, 'layer_visibility_cache': [1, 287, key % MAX_LAYERS],
                     'layers': [{'key': 3, 'visible': False}]}
            add(f'view-visibility-{i:05d}', view_case(state, steps))
            i += 1

    # Dirty-target bookkeeping over every flag combination.
    i = 0
    for mask in range(16):
        for camera in (False, True):
            flags = [bool(mask >> t & 1) for t in range(4)]
            state = {'dirty_targets': flags, 'target_edited': flags[::-1], 'camera_dirty_only': camera}
            programs = [
                [{'op': 'is_dirty'}, {'op': 'is_camera_dirty_only'}, {'op': 'mark_viewport_dirty'},
                 {'op': 'is_camera_dirty_only'}],
                [{'op': 'mark_clean'}, {'op': 'mark_viewport_dirty'}, {'op': 'is_camera_dirty_only'},
                 {'op': 'mark_dirty'}, {'op': 'is_camera_dirty_only'}],
                [{'op': 'mark_target_clean', 'target': mask % 8},
                 {'op': 'mark_target_dirty', 'target': (mask + 3) % 8},
                 {'op': 'is_target_dirty', 'target': mask % 5}, {'op': 'is_dirty'}],
                [{'op': 'mark_geometry_dirty'}],
            ]
            for steps in programs:
                add(f'view-dirty-{i:05d}', view_case(dict(state), steps))
                i += 1

    # Rendering order and the layer comparison.
    i = 0
    for a in (0, 1, -1, INT_MIN, INT_MAX):
        for b in (0, 1, -1, INT_MIN, INT_MAX):
            state = {'layers': [{'key': 2, 'rendering_order': a, 'id': b},
                                {'key': 5, 'rendering_order': b, 'id': a}]}
            add(f'view-order-{i:05d}', view_case(state, [
                {'op': 'compare_rendering_order', 'i': 2, 'j': 5},
                {'op': 'compare_rendering_order', 'i': 5, 'j': 2},
                {'op': 'compare_rendering_order', 'i': 2, 'j': 2},
                {'op': 'layer_less', 'i': 2, 'j': 5}, {'op': 'layer_less', 'i': 5, 'j': 2},
                {'op': 'layer_less', 'i': 5, 'j': 5}]))
            i += 1

    # The VIEW_ITEM default bodies with a non-null VIEW (the continuation the placeholder VIEW
    # of include.view.application.thin.replacement.p001 could not reach).
    add('view-item-defaults-00000', view_case({}, [
        {'op': 'item_view_get_lod', 'layer': k} for k in PRESENT + ABSENT] + [
        {'op': 'item_view_draw', 'layer': k} for k in PRESENT + ABSENT]))

    # Draw priority flags.
    for i, (u, r) in enumerate([(False, False), (False, True), (True, False), (True, True)]):
        add(f'view-priority-{i:05d}', view_case({'use_draw_priority': u}, [
            {'op': 'is_using_draw_priority'}, {'op': 'use_draw_priority', 'flag': r},
            {'op': 'is_using_draw_priority'}, {'op': 'reverse_draw_order', 'flag': u},
            {'op': 'has_pending_item_updates'}]))

    # Fixed-seed programs over random states.
    rng = Rng(0x7072676d)  # "prgm"
    for i in range(300):
        state = random_state(rng)
        model = Model(state)
        steps = []
        while len(steps) < 1 + rng.below(12):
            step = random_step(rng, model)
            if step is not None:
                steps.append(step)
        add(f'view-program-{i:05d}', view_case(state, steps))

    # VIEW_CONTROLS: the default-constructed settings (deferred in Rust), and every setting
    # assigned.
    rng = Rng(0x63746c73)  # "ctls"
    for i, view in enumerate((False, True)):
        add(f'controls-default-{i:05d}', controls_case(rng, None, view, [
            {'op': 'get_settings'}, {'op': 'get_cursor_position'}]))
    add('controls-assigned-00000', controls_case(rng, default_settings(), True, [
        {'op': 'get_settings'}, {'op': 'get_cursor_position'}, {'op': 'is_cursor_warping_enabled'},
        {'op': 'force_cursor_position', 'enabled': True}, {'op': 'load_settings'},
        {'op': 'get_settings'}]))
    for i in range(120):
        steps = [controls_step(rng) for _ in range(1 + rng.below(10))]
        if rng.below(4) == 0:
            steps.append({'op': 'destroy'})
        add(f'controls-program-{i + 1:05d}', controls_case(rng, random_settings(rng), rng.coin(), steps))
    return cases


def control_entries():
    """Requests both adapters refuse; rust_unported names the deferral Rust reaches first."""
    out = []

    def add(name, value, message, rust_unported=None):
        entry = {'request': {'unit': UNIT, 'case': name, 'input': value},
                 'error': {'kind': 'invalid_input', 'message': message}}
        if rust_unported:
            entry['rust_unported'] = rust_unported
        out.append(entry)

    undefined = 'undefined view operation'
    for i, t in enumerate((-1, -2, INT_MIN)):
        for j, name in enumerate(('is_target_dirty', 'mark_target_dirty', 'mark_target_clean')):
            add(f'control-negative-target-{i * 3 + j:05d}',
                view_case({}, [{'op': name, 'target': t}]), undefined)
    for i, key in enumerate((-1, 2048, 4096, INT_MIN, INT_MAX)):
        add(f'control-cache-range-{i:05d}',
            view_case({}, [{'op': 'is_layer_visible_cached', 'layer': key}]), undefined)
    for i, t in enumerate((-1, 8, INT_MAX, INT_MIN)):
        add(f'control-target-value-{i:05d}',
            view_case({}, [{'op': 'set_layer_target', 'layer': 3, 'target': t}]), undefined)
        add(f'control-state-target-{i:05d}',
            view_case({'layers': [{'key': 3, 'target': t}]}, []), undefined)
    for i, b in enumerate(([1, 0, INT64_MAX, 0], [0, -1, 0, INT64_MIN], [INT_MAX, 0, INT64_MAX, 0],
                           [0, INT_MIN, 0, INT64_MIN])):
        add(f'control-boundary-overflow-{i:05d}',
            view_case({}, [{'op': 'set_boundary_i', 'box': b}]), undefined)
    gal_steps = [
        {'op': 'mark_geometry_dirty'},
        {'op': 'set_layer_visible', 'layer': 3, 'value': False},
        {'op': 'set_layer_visible', 'layer': 3},
        {'op': 'set_layer_has_negatives', 'layer': 3},
        {'op': 'set_layer_diff', 'layer': 3},
        {'op': 'set_layer_target', 'layer': 3, 'target': 1},
    ]
    for i, step in enumerate(gal_steps):
        state = {'gal': 1}
        if step['op'] == 'set_layer_visible' and 'value' not in step:
            state['layers'] = [{'key': 3, 'visible': False}]
        add(f'control-gal-dereference-{i:05d}', view_case(state, [step]), undefined)
    for i, (probe, key) in enumerate(((2048, 0), (2048, 2047), (INT_MAX, 5))):
        add(f'control-lod-probe-{i:05d}',
            view_case({'lod_probe_layer': probe}, [{'op': 'is_layer_visible', 'layer': key}]),
            undefined)

    malformed = [
        ({'op': 'nope'}, 'unknown operation'),
        ({'op': 'constants', 'x': 1}, 'unexpected or missing field'),
        ({'op': 'construct'}, 'unexpected or missing field'),
        ({'op': 'construct', 'report': [1.5]}, 'integer out of range'),
        ({'op': 'view', 'state': {}, 'steps': []}, 'unexpected or missing field'),
        ({'op': 'view', 'state': [], 'steps': [], 'report': []}, 'expected object'),
        ({'op': 'view', 'state': {'bogus': 1}, 'steps': [], 'report': []}, 'unexpected or missing field'),
        ({'op': 'view', 'state': {'dirty_targets': [True]}, 'steps': [], 'report': []}, 'expected four flags'),
        ({'op': 'view', 'state': {'scale': '3ff'}, 'steps': [], 'report': []}, 'invalid hex'),
        ({'op': 'view', 'state': {'scale': 1}, 'steps': [], 'report': []}, 'expected hex'),
        ({'op': 'view', 'state': {'center': ['0000000000000000']}, 'steps': [], 'report': []}, 'expected vector'),
        ({'op': 'view', 'state': {'boundary': {'pos': ['0000000000000000'] * 2}}, 'steps': [], 'report': []},
         'unexpected or missing field'),
        ({'op': 'view', 'state': {'painter': 4096}, 'steps': [], 'report': []}, 'invalid pointer'),
        ({'op': 'view', 'state': {'gal': -1}, 'steps': [], 'report': []}, 'invalid pointer'),
        ({'op': 'view', 'state': {'mirror_x': 1}, 'steps': [], 'report': []}, 'expected bool'),
        ({'op': 'view', 'state': {'next_draw_priority': 2**31}, 'steps': [], 'report': []}, 'integer out of range'),
        ({'op': 'view', 'state': {'layer_visibility_cache': [2048]}, 'steps': [], 'report': []}, 'invalid layer'),
        ({'op': 'view', 'state': {'layers': [{'key': 2048}]}, 'steps': [], 'report': []}, 'invalid layer'),
        ({'op': 'view', 'state': {'layers': [{'visible': True}]}, 'steps': [], 'report': []},
         'unexpected or missing field'),
        ({'op': 'view', 'state': {'layers': [{'key': 1, 'x': 0}]}, 'steps': [], 'report': []},
         'unexpected or missing field'),
        ({'op': 'view', 'state': {}, 'steps': [1], 'report': []}, 'expected object'),
        ({'op': 'view', 'state': {}, 'steps': [{}], 'report': []}, 'expected op string'),
        ({'op': 'view', 'state': {}, 'steps': [{'op': 'warp'}], 'report': []}, 'unknown operation'),
        ({'op': 'view', 'state': {}, 'steps': [{'op': 'get_gal', 'x': 1}], 'report': []},
         'unexpected or missing field'),
        ({'op': 'view', 'state': {}, 'steps': [{'op': 'set_layer_visible'}], 'report': []},
         'unexpected or missing field'),
        ({'op': 'view', 'state': {}, 'steps': [{'op': 'set_layer_visible', 'layer': 1, 'value': 0}],
          'report': []}, 'expected bool'),
        ({'op': 'view', 'state': {}, 'steps': [{'op': 'set_boundary_i', 'box': [0, 0, 0]}], 'report': []},
         'expected box'),
        ({'op': 'view', 'state': {}, 'steps': [{'op': 'compare_rendering_order', 'i': 1, 'j': 2048}],
          'report': []}, 'invalid layer'),
        ({'op': 'view', 'state': {}, 'steps': [{'op': 'is_cached', 'layer': 2**31}], 'report': []},
         'integer out of range'),
        ({'op': 'view', 'state': {}, 'steps': [], 'report': [None]}, 'integer out of range'),
        ({'op': 'controls', 'view': 1, 'settings': None, 'steps': []}, 'expected bool'),
        ({'op': 'controls', 'view': False, 'settings': {}, 'steps': []}, 'unexpected or missing field'),
        ({'op': 'controls', 'view': False, 'settings': dict(default_settings(), drag_left='DRAG'),
          'steps': []}, 'expected drag action'),
        ({'op': 'controls', 'view': False, 'settings': dict(default_settings(), auto_pan_speed='0'),
          'steps': []}, 'invalid hex'),
        ({'op': 'controls', 'view': False, 'settings': default_settings(),
          'steps': [{'op': 'destroy'}, {'op': 'get_settings'}]}, 'controls destroyed'),
        ({'op': 'controls', 'view': False, 'settings': default_settings(),
          'steps': [{'op': 'pin'}]}, 'unknown operation'),
        ({'op': 'controls', 'view': False, 'settings': default_settings(),
          'steps': [{'op': 'force_cursor_position'}]}, 'unexpected or missing field'),
    ]
    for i, (value, message) in enumerate(malformed):
        add(f'control-malformed-{i:05d}', value, message)

    # Refused after a call Rust defers: the steps of default-constructed controls, and a step
    # that follows a deferred layer change.
    p002 = {'unit': 'common.view.application.ui.p002', 'upstream': 'KIGFX::VC_SETTINGS::Reset'}
    p001 = {'unit': 'common.view.application.ui.p001', 'upstream': 'KIGFX::VIEW::layerStateChanged'}
    add('control-after-deferral-00000',
        {'op': 'controls', 'view': True, 'settings': None, 'steps': [{'op': 'pin'}]},
        'unknown operation', p002)
    add('control-after-deferral-00001',
        {'op': 'controls', 'view': False, 'settings': None, 'steps': [{'op': 'destroy'}, {'op': 'destroy'}]},
        'controls destroyed', p002)
    add('control-after-deferral-00002',
        view_case({}, [{'op': 'set_layer_visible', 'layer': 3, 'value': False},
                       {'op': 'is_target_dirty', 'target': -1}]), undefined, p001)
    return out


def render():
    lines = []
    names = set()
    for name, value in public_cases():
        assert name not in names, name
        names.add(name)
        lines.append(json.dumps({'unit': UNIT, 'case': name, 'input': value},
                                separators=(',', ':')))
    controls = []
    for entry in control_entries():
        assert entry['request']['case'] not in names
        names.add(entry['request']['case'])
        controls.append(json.dumps(entry, separators=(',', ':')))
    return '\n'.join(lines) + '\n', '\n'.join(controls) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, controls = render()
    for path, text in ((CASES, cases), (CONTROLS, controls)):
        data = text.encode('utf-8')
        if args.check:
            if not path.exists() or path.read_bytes() != data:
                raise SystemExit(f'{path.relative_to(ROOT)} is not the generated output')
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
    print(f'{cases.count(chr(10))} cases, {controls.count(chr(10))} controls'
          + (' match' if args.check else ' written'))


if __name__ == '__main__':
    main()
