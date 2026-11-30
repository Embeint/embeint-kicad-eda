#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Fixed-seed public cases and controls for the plotter header unit.

Writes port/cases/<unit>.jsonl (requests whose pinned evaluation is defined) and
port/oracle/fixtures/include-plotters-controls.jsonl (requests both programs must refuse, with
the refusal). No result is written anywhere.

Generation and classification are separate: requests() and requests_extra() build every request
from the seed alone, and classify() then sends a request to the controls only when its
evaluation is undefined, it is malformed, or it reaches a limit of the harness, and to the public
cases otherwise. The only undefined header bodies are a member call through a null pointer, and
GetPlotterArcLowDef / GetPlotterArcHighDef when m_IUsPerDecimil * 8 (or * 2), truncated toward
zero, is no int. No header body changes m_IUsPerDecimil, so the fixture's value decides. The
product of a binary64 by 8 or 2 is exact (or an infinity), and Python's float is binary64, so the
test is exact on every host. Doubles are only stored, copied and returned otherwise, so their bits
come from integers. The output is byte-identical on every host.

A call is a member of the fixture's static type or malformed ("call not a member"). On the base
fixture, PLOTTER's pure virtual functions have no KiCad body ("call not available", a harness
limit). A call reaching a format plotter's out-of-line override (DEFERRED) is defined: it is a
public case, which the oracle runs up to that boundary and Rust defers there (check_deferrals.py).

--check verifies the committed files equal the generator output.
"""
import argparse
import json
from pathlib import Path
import random
import struct

ROOT = Path(__file__).resolve().parents[2]
UNIT = 'include.plotters.application.ui.p001'
CASES = ROOT / 'port/cases' / f'{UNIT}.jsonl'
CONTROLS = ROOT / 'port/oracle/fixtures/include-plotters-controls.jsonl'
INT_MIN, INT_MAX = -2**31, 2**31 - 1
U32_MAX, U64_MAX = 2**32 - 1, 2**64 - 1
MAX_UNITS, MAX_LIST, MAX_BYTES, MAX_CALLS, HANDLES = 4096, 64, 256, 64, 4
BOX_LIMIT = 2**20
SEED = 20261130
UNDEFINED = {'kind': 'invalid_input', 'message': 'undefined plotter operation'}
# The calls reaching each format plotter's out-of-line override: (owning unit, member). A
# program ends at the first; see check_deferrals.py.
PEN_TO = ('move_to', 'line_to', 'finish_to', 'pen_finish')
DEFERRED = {
    'dxf': {**{c: 'DXF_PLOTTER::PenTo' for c in PEN_TO},
            'set_dash': 'DXF_PLOTTER::SetDash', 'set_color': 'DXF_PLOTTER::SetColor'},
    'gerber': {**{c: 'GERBER_PLOTTER::PenTo' for c in PEN_TO},
               'set_current_line_width': 'GERBER_PLOTTER::SetCurrentLineWidth',
               'set_layer_polarity': 'GERBER_PLOTTER::SetLayerPolarity',
               'set_gerber_coordinates_format': 'GERBER_PLOTTER::SetGerberCoordinatesFormat',
               'start_block': 'GERBER_PLOTTER::StartBlock',
               'end_block': 'GERBER_PLOTTER::EndBlock'},
    'png': {**{c: 'PNG_PLOTTER::PenTo' for c in PEN_TO},
            'set_current_line_width': 'PNG_PLOTTER::SetCurrentLineWidth',
            'set_dash': 'PNG_PLOTTER::SetDash', 'set_color': 'PNG_PLOTTER::SetColor'},
}
DEFERRED_OWNER = {'dxf': 'common.plotters.application.ui.p001',
                  'gerber': 'common.plotters.application.ui.p003',
                  'png': 'common.plotters.application.ui.p005'}


def invalid(message):
    return {'kind': 'invalid_input', 'message': message}


def bits(value):
    return struct.pack('>d', value).hex()


def from_bits(h):
    return struct.unpack('>d', bytes.fromhex(h))[0]


def text(s):
    return [ord(c) for c in s]


SPECIAL_DOUBLES = [
    bits(0.0), bits(-0.0), bits(1.0), bits(-1.0), bits(2.54), bits(25.4), bits(254.0),
    bits(0.1), bits(1e-300), '0000000000000001', '8000000000000001', '7fefffffffffffff',
    bits(268435455.875), bits(268435455.999), bits(-268435456.0), bits(-268435456.125),
    bits(268435456.0), bits(1073741823.5), bits(1073741824.0), bits(-1073741824.0),
    bits(-1073741824.5), bits(2147483647.0), '7ff0000000000000', 'fff0000000000000',
    '7ff8000000000000', 'fff8000000000000', '7ff0000000000001', '7ff4000000000123',
    'fffc00000000beef', bits(1e10), bits(-1e10), bits(3.5), bits(-0.875), bits(10000.0),
]

TEXTS = [
    [], [0], [0x41], text('KiCad'), text('Eeschema'), text('Pcbnew 10.0'), [0x41, 0, 0x42],
    [-1], [INT_MIN], [INT_MAX], [0xD800, 0xDFFF], [0x10FFFF, 0x110000], [0xE9, 0x4E2D, 0x1F600],
    [0x20] * 9, text('%TF.FileFunction,Copper,L1,Top*%'),
]

BYTES = ['', '00', '41', 'ff', '3130', 'deadbeef', 'aa' * 17, '00ff7f80', 'ab' * MAX_BYTES]

LAYERS = [0, 1, 2, 31, 32, 37, 44, 64, 127, 128, -1, -2, INT_MIN, INT_MAX, 7, 40]

PAGE_TYPES = list(range(16)) + [-1, 16, INT_MIN, INT_MAX]


class Gen:
    """The fixed-seed request builder."""

    def __init__(self, seed):
        self.r = random.Random(seed)

    def choice(self, items):
        return items[self.r.randrange(len(items))]

    def double(self):
        if self.r.randrange(3) == 0:
            return format(self.r.getrandbits(64), '016x')
        return self.choice(SPECIAL_DOUBLES)

    def finite_scale(self):
        """A plot-like m_IUsPerDecimil, sometimes extreme (classification decides)."""
        if self.r.randrange(4) == 0:
            return self.double()
        return self.choice([bits(1.0), bits(2.54), bits(254.0), bits(0.1), bits(10.0),
                            bits(1000.0), bits(-3.25), bits(0.0)])

    def int32(self):
        k = self.r.randrange(4)
        if k == 0:
            return self.choice([0, 1, -1, INT_MIN, INT_MAX, INT_MIN + 1, INT_MAX - 1, 2, -2])
        if k == 1:
            return self.r.randrange(-1000, 1000)
        return self.r.randrange(INT_MIN, INT_MAX + 1)

    def point(self):
        return [self.int32(), self.int32()]

    def handle(self):
        return self.choice([None, 0, 1, 2, 3])

    def text(self):
        if self.r.randrange(5) == 0:
            return [self.r.randrange(INT_MIN, INT_MAX + 1) for _ in range(self.r.randrange(6))]
        return self.choice(TEXTS)

    def bytes(self):
        if self.r.randrange(4) == 0:
            return ''.join(format(self.r.randrange(256), '02x')
                           for _ in range(self.r.randrange(12)))
        return self.choice(BYTES)

    def color(self):
        return {'r': self.double(), 'g': self.double(), 'b': self.double(), 'a': self.double(),
                'text': self.r.randrange(2) == 0}

    def page(self):
        sizes = [(bits(16535.0), bits(11693.0)), (bits(11693.0), bits(16535.0)),
                 (bits(11000.0), bits(8500.0)), (bits(8500.0), bits(8500.0)),
                 ('7ff8000000000000', bits(1.0)), (bits(1.0), '7ff8000000000000'),
                 (bits(-0.0), bits(0.0)), ('fff0000000000000', '7ff0000000000000')]
        size = list(self.choice(sizes)) if self.r.randrange(3) else [self.double(), self.double()]
        return {'type': self.choice(PAGE_TYPES), 'size': size,
                'paper_id': self.choice([0, 1, 5, 8, 9, 11, 66, 118, 119, 127, 100]),
                'description': self.text()}

    def box(self):
        def coordinate():
            return self.choice([0, 1, -1, BOX_LIMIT, -BOX_LIMIT, self.r.randrange(-1000, 1000)])
        pos = [coordinate(), coordinate()]
        # Keep pos + size an int (BOX2's checked cast) and the size within the decoded bound.
        size = [self.r.randrange(-1000, 1000), self.r.randrange(-1000, 1000)]
        return {'pos': pos, 'size': size}

    def layers(self):
        return [[self.choice(LAYERS), self.text()] for _ in range(self.r.randrange(5))]

    def base(self):
        return {
            'plot_scale': self.double(),
            'ius_per_decimil': self.finite_scale(),
            'iu_per_device_unit': self.double(),
            'plot_offset': self.point(),
            'plot_mirror': self.r.randrange(2) == 0,
            'mirror_is_horizontal': self.r.randrange(2) == 0,
            'yaxis_reversed': self.r.randrange(2) == 0,
            'color_mode': self.r.randrange(2) == 0,
            'negative_mode': self.r.randrange(2) == 0,
            'current_pen_width': self.choice([-1, -2, 0, 1, 150000, INT_MIN, INT_MAX]),
            'pen_state': self.choice([ord('Z'), ord('U'), ord('D'), 0, -128, 127, -1]),
            'pen_lastpos': self.point(),
            'creator': self.text(),
            'filename': self.text(),
            'title': self.text(),
            'author': self.text(),
            'subject': self.text(),
            'page': self.page(),
            'paper_size': self.point(),
            'header_extra_lines': [self.text() for _ in range(self.r.randrange(4))],
            'render_settings': self.handle(),
            'project': self.handle(),
            'layers_to_export': self.layers(),
            'layer': self.choice(LAYERS),
            'plotted_footprints': [self.handle() for _ in range(self.r.randrange(5))],
            'output_file': None,
        }

    def dxf(self):
        return {
            'text_as_lines': self.r.randrange(2) == 0,
            'current_color': self.color(),
            'current_line_type': self.choice([-1, 0, 1, 2, 3, 4, 5, INT_MIN, INT_MAX]),
            'plot_units': self.choice([0, 1, 2, -1, INT_MAX]),
            'unit_scaling_factor': self.choice([bits(0.0001), bits(0.00254), self.double()]),
            'measurement_directive': self.choice([0, 1, 2, U32_MAX]),
            'ins_units': self.choice([1, 4, 0, U32_MAX]),
            'handle': self.choice([0, 1, 0x7F, 2**63, U64_MAX, self.r.getrandbits(64)]),
            'model_space_handle': self.bytes(),
            'dxf_layouts': [{'name': self.bytes(), 'block_name': self.bytes(),
                             'block_record_handle': self.bytes(), 'layout_handle': self.bytes(),
                             'is_paper_space': self.r.randrange(2) == 0}
                            for _ in range(self.r.randrange(4))],
            'named_object_dict_handle': self.bytes(),
            'layout_dict_handle': self.bytes(),
            'plot_style_name_dict_handle': self.bytes(),
            'plot_style_normal_handle': self.bytes(),
        }

    def gerber(self):
        b = lambda: self.r.randrange(2) == 0
        return {
            'object_attributes_dictionary': self.bytes(),
            'aperture_attribute': self.int32(),
            'work_filename': self.text(),
            'current_aperture_idx': self.choice([-1, 0, 5, INT_MAX, INT_MIN]),
            'has_aperture_round_rect': b(),
            'has_aperture_rot_oval': b(),
            'has_aperture_rot_rect': b(),
            'has_aperture_outline_4p': b(),
            'has_aperture_chamfered_rect': b(),
            'gerber_unit_inch': b(),
            'gerber_unit_fmt': self.choice([5, 6, 7, 0, -1, INT_MAX]),
            'gerber_disable_apert_macros': b(),
            'use_x2_format': b(),
            'use_net_attributes': b(),
        }

    def png(self):
        return {'dpi': self.choice([300, 72, 2400, 0, -1, INT_MAX, INT_MIN]),
                'width': self.int32(), 'height': self.int32(),
                'antialias': self.r.randrange(2) == 0,
                'background_color': self.color(), 'current_color': self.color()}

    def call(self, name):
        r = self.r
        if name in ('set_negative', 'set_color_mode', 'set_plot_mirrored', 'set_layer_polarity',
                    'use_x2_format', 'use_x2_net_attributes', 'disable_apert_macros',
                    'set_antialias', 'set_y_axis_reversed'):
            return {'call': name, 'value': r.randrange(2) == 0}
        if name in ('set_creator', 'set_title', 'set_author', 'set_subject', 'add_line_to_header'):
            return {'call': name, 'text': self.text()}
        if name in ('set_render_settings', 'mark_footprint_plotted', 'was_footprint_plotted'):
            return {'call': name, 'handle': self.handle()}
        if name in ('start_block', 'end_block'):
            return {'call': name, 'data': self.handle()}
        if name == 'set_page_settings':
            return {'call': name, 'page': self.page()}
        if name == 'set_layers_to_export':
            return {'call': name, 'layers': self.layers()}
        if name == 'set_layer':
            return {'call': name, 'layer': self.choice(LAYERS)}
        if name == 'set_text_mode':
            return {'call': name, 'mode': self.choice([0, 1, 2, 3, 4, -1, INT_MIN, INT_MAX])}
        if name == 'set_resolution':
            return {'call': name, 'dpi': self.choice([72, 300, 2400, 0, -5, INT_MAX])}
        if name == 'set_svg_coordinates_format':
            return {'call': name, 'precision': self.choice([0, 3, 6, U32_MAX])}
        if name in ('move_to', 'line_to', 'finish_to'):
            return {'call': name, 'pos': self.point()}
        if name == 'hyperlink_box':
            return {'call': name, 'box': self.box(), 'url': self.text()}
        if name == 'hyperlink_menu':
            return {'call': name, 'box': self.box(),
                    'urls': [self.text() for _ in range(r.randrange(4))]}
        if name == 'bookmark':
            c = {'call': name, 'box': self.box(), 'name': self.text()}
            if r.randrange(2):
                c['group'] = self.text()
            return c
        if name == 'set_plot_bbox':
            return {'call': name, 'box': self.box()}
        if name == 'set_gerber_coordinates_format':
            c = {'call': name, 'resolution': self.choice([5, 6, 7, 0, -1, INT_MAX])}
            if r.randrange(2):
                c['inches'] = r.randrange(2) == 0
            return c
        if name == 'set_current_line_width':
            c = {'call': name, 'width': self.int32()}
            if r.randrange(2):
                c['data'] = self.handle()
            return c
        if name == 'set_dash':
            return {'call': name, 'width': self.int32(),
                    'style': self.choice([-1, 0, 1, 2, 3, 4, 9, INT_MIN])}
        if name in ('set_color', 'set_background_color'):
            return {'call': name, 'color': self.color()}
        if name == 'set_pixel_size':
            return {'call': name, 'width': self.int32(), 'height': self.int32()}
        return {'call': name}


COMMON = ['set_negative', 'set_color_mode', 'get_color_mode', 'set_render_settings',
          'render_settings', 'set_page_settings', 'page_settings', 'set_plot_mirrored',
          'get_plot_mirrored', 'get_current_line_width', 'set_creator', 'set_title',
          'set_author', 'set_subject', 'add_line_to_header', 'clear_header_lines_list',
          'set_layers_to_export', 'get_layer', 'set_layer', 'mark_footprint_plotted',
          'was_footprint_plotted', 'clear_plotted_footprints', 'get_ius_per_decimil',
          'get_plotter_arc_low_def', 'get_plotter_arc_high_def', 'hyperlink_box',
          'hyperlink_menu', 'bookmark', 'set_text_mode', 'set_svg_coordinates_format',
          'set_plot_bbox', 'get_plot_offset_user_units', 'get_plot_scale', 'get_plotter_type']
PEN = ['move_to', 'line_to', 'finish_to', 'pen_finish']
BASE_DEFAULTS = ['set_layer_polarity', 'set_gerber_coordinates_format', 'start_block',
                 'end_block']
PURE_VIRTUAL = ['get_plotter_type', 'set_current_line_width', 'set_dash', 'set_color']
OWN_MEMBERS = {
    'base': [],
    'dxf': ['get_units', 'get_unit_scaling', 'get_measurement_directive', 'get_ins_units'],
    'gerber': ['use_x2_format', 'use_x2_net_attributes', 'disable_apert_macros'],
    'png': ['set_resolution', 'get_resolution', 'set_pixel_size', 'get_pixel_width',
            'get_pixel_height', 'set_background_color', 'get_background_color', 'set_antialias',
            'get_antialias', 'set_y_axis_reversed', 'get_y_axis_reversed'],
}
# The calls the random programs draw from: the members of each kind whose header body runs to
# completion on the fixture.
KIND_CALLS = {
    'base': [c for c in COMMON if c != 'get_plotter_type'] + PEN + BASE_DEFAULTS,
    'dxf': COMMON + BASE_DEFAULTS + ['set_current_line_width', 'get_units', 'get_unit_scaling',
                                     'get_measurement_directive', 'get_ins_units'],
    'gerber': COMMON + ['set_dash', 'set_color', 'use_x2_format', 'use_x2_net_attributes',
                        'disable_apert_macros'],
    'png': COMMON + BASE_DEFAULTS + ['set_resolution', 'get_resolution', 'set_pixel_size',
                                     'get_pixel_width', 'get_pixel_height',
                                     'set_background_color', 'get_background_color',
                                     'set_antialias', 'get_antialias', 'set_y_axis_reversed',
                                     'get_y_axis_reversed'],
}


def state(g, kind):
    s = {'base': g.base()}
    if kind != 'base':
        s[kind] = getattr(g, kind)()
    return s


def plotter(kind, st, calls):
    return {'op': 'plotter', 'kind': kind, 'state': st, 'calls': calls}


def requests():
    """Every request, from the seed alone, in corpus order: (case id, input)."""
    g = Gen(SEED)
    out = [('constants', {'op': 'constants'})]
    for n, calls in enumerate([[], ['get_text_mode'], ['get_dxf_plot_mode'],
                               ['get_text_mode', 'get_dxf_plot_mode'],
                               ['get_dxf_plot_mode', 'get_dxf_plot_mode', 'get_text_mode']]):
        out.append((f'plot-params-{n}', {'op': 'plot_params', 'calls': calls}))
    out.append(('dxf-construct', {'op': 'dxf_construct'}))
    # Every available call of every kind, once, on its own fixture.
    for kind, names in KIND_CALLS.items():
        for name in names:
            out.append((f'{kind}-single-{name}', plotter(kind, state(g, kind), [g.call(name)])))
    # Random programs.
    for kind, count in (('base', 160), ('dxf', 110), ('gerber', 90), ('png', 90)):
        names = KIND_CALLS[kind]
        for n in range(count):
            calls = [g.call(g.choice(names)) for _ in range(g.r.randrange(1, 13))]
            out.append((f'{kind}-program-{n}', plotter(kind, state(g, kind), calls)))
    # The arc definitions across m_IUsPerDecimil, every special value, on each kind.
    for kind in KIND_CALLS:
        for n, scale in enumerate(SPECIAL_DOUBLES):
            st = state(g, kind)
            st['base']['ius_per_decimil'] = scale
            for name in ('get_plotter_arc_low_def', 'get_plotter_arc_high_def'):
                out.append((f'{kind}-arc-{name[19:]}-{n}', plotter(kind, st, [{'call': name}])))
    # DXF text modes over every named and some unnamed values, from both initial states.
    for n, mode in enumerate([0, 1, 2, 3, 4, -1, INT_MIN, INT_MAX]):
        for start in (False, True):
            st = state(g, 'dxf')
            st['dxf']['text_as_lines'] = start
            out.append((f'dxf-text-mode-{n}-{int(start)}',
                        plotter('dxf', st, [{'call': 'set_text_mode', 'mode': mode}])))
    # Pen helpers in sequence (base), with extreme coordinates.
    for n in range(12):
        calls = [{'call': g.choice(PEN)} if False else g.call(g.choice(PEN)) for _ in range(6)]
        out.append((f'base-pen-{n}', plotter('base', state(g, 'base'), calls)))
    # Footprint set: marks, repeats, null, queries, clears.
    for n in range(10):
        calls = []
        for _ in range(10):
            calls.append({'call': g.choice(['mark_footprint_plotted', 'was_footprint_plotted',
                                            'was_footprint_plotted']), 'handle': g.handle()})
            if g.r.randrange(6) == 0:
                calls.append({'call': 'clear_plotted_footprints'})
        out.append((f'base-footprints-{n}', plotter('base', state(g, 'base'), calls)))
    return out


def arc_defined(scale_hex, factor):
    product = from_bits(scale_hex) * factor
    return -2147483649.0 < product < 2147483648.0


def member(kind, name):
    """Whether name is a member of kind's static type (PLOTTER for the base fixture)."""
    return name in COMMON + PEN + BASE_DEFAULTS + PURE_VIRTUAL + OWN_MEMBERS[kind]


def call_refusal(kind, name):
    """The refusal of a call the harness cannot run on a fixture of kind, or None."""
    if not member(kind, name):
        return invalid(f'call not a member: {name}')
    if kind == 'base' and name in PURE_VIRTUAL:
        return invalid(f'call not available: {name}')
    return None


def deferral(inp):
    """(index, owning unit, member) of the call a defined plotter program defers at, or None."""
    if inp['op'] != 'plotter':
        return None
    for n, c in enumerate(inp['calls']):
        callee = DEFERRED.get(inp['kind'], {}).get(c['call'])
        if callee is not None:
            return n, DEFERRED_OWNER[inp['kind']], callee
    return None


def classify(inp):
    """None for a defined request, else the refusal both programs return.

    Every call is checked before any runs; then the calls run in order, so an undefined arc
    definition refuses the request unless the program has already ended at a deferral."""
    if inp['op'] == 'plotter':
        for c in inp['calls']:
            refusal = call_refusal(inp['kind'], c['call'])
            if refusal is not None:
                return refusal
        scale = inp['state']['base']['ius_per_decimil']
        for c in inp['calls']:
            if c['call'] in DEFERRED.get(inp['kind'], {}):
                return None
            factor = {'get_plotter_arc_low_def': 8.0, 'get_plotter_arc_high_def': 2.0}.get(c['call'])
            if factor is not None and not arc_defined(scale, factor):
                return UNDEFINED
    if inp['op'] == 'null_plotter':
        if not member(inp['kind'], inp['call']['call']):
            return invalid(f"call not a member: {inp['call']['call']}")
        return UNDEFINED
    return None


def envelope(case, inp):
    return {'unit': UNIT, 'case': case, 'input': inp}


def requests_extra():
    """The second seed's requests: (case id, input, refusal), the refusal None for a request
    classify() finds defined (a public case: the calls reaching an out-of-line override), else
    the refusal of a malformed request, a harness limit or an undefined call."""
    g = Gen(SEED + 1)
    out = []

    def add(case, inp, error):
        out.append((case, inp, error))

    def derived(case, inp):
        add(case, inp, classify(inp))

    good_base = state(g, 'base')
    good_dxf = state(g, 'dxf')
    for kind, names in KIND_CALLS.items():
        for name in names:
            derived(f'control-null-{kind}-{name}', {'op': 'null_plotter', 'kind': kind,
                                                     'call': g.call(name)})
    # Calls outside KIND_CALLS: deferred at an out-of-line override (public cases, ids kept),
    # the base fixture's pure virtual functions (harness limit) and non-members (malformed).
    for kind, name in (('dxf', 'move_to'), ('dxf', 'pen_finish'), ('gerber', 'start_block'),
                       ('gerber', 'set_layer_polarity'), ('gerber', 'set_current_line_width'),
                       ('png', 'set_dash'), ('png', 'set_color'), ('png', 'line_to'),
                       ('base', 'get_plotter_type'), ('base', 'set_dash'),
                       ('base', 'get_units'), ('gerber', 'get_units')):
        derived(f'control-unavailable-{kind}-{name}',
                plotter(kind, state(g, kind), [g.call(name)]))
        derived(f'control-null-unavailable-{kind}-{name}',
                {'op': 'null_plotter', 'kind': kind, 'call': g.call(name)})
    add('control-op-missing', {}, invalid('expected string: op'))
    add('control-op-type', {'op': 3}, invalid('expected string: op'))
    add('control-op-unknown', {'op': 'start_plot'}, invalid('unknown operation'))
    add('control-constants-extra', {'op': 'constants', 'x': 1},
        invalid('unexpected or missing field'))
    add('control-construct-extra', {'op': 'dxf_construct', 'kind': 'dxf'},
        invalid('unexpected or missing field'))
    add('control-params-type', {'op': 'plot_params', 'calls': {}}, invalid('expected calls'))
    add('control-params-many', {'op': 'plot_params', 'calls': ['get_text_mode'] * 65},
        invalid('expected calls'))
    add('control-params-unknown', {'op': 'plot_params', 'calls': ['GetTextMode']},
        invalid('unknown call'))
    add('control-params-not-string', {'op': 'plot_params', 'calls': [1]}, invalid('unknown call'))
    add('control-plotter-extra', {**plotter('base', good_base, []), 'x': 1},
        invalid('unexpected or missing field'))
    add('control-kind-unknown', plotter('svg', good_base, []), invalid('unknown kind'))
    add('control-kind-type', plotter(1, good_base, []), invalid('expected string: kind'))
    add('control-state-type', plotter('base', [], []), invalid('expected object'))
    add('control-state-missing-extra', plotter('dxf', good_base, []),
        invalid('unexpected or missing field'))
    add('control-state-extra', plotter('base', good_dxf, []),
        invalid('unexpected or missing field'))

    def base_with(**changes):
        b = json.loads(json.dumps(good_base['base']))
        b.update(changes)
        return {'base': b}

    def base_without(field):
        b = json.loads(json.dumps(good_base['base']))
        del b[field]
        return {'base': b}

    add('control-base-missing', plotter('base', base_without('layer'), []),
        invalid('unexpected or missing field'))
    add('control-base-hex-upper', plotter('base', base_with(plot_scale='3FF0000000000000'), []),
        invalid('invalid hex: plot_scale'))
    add('control-base-hex-short', plotter('base', base_with(ius_per_decimil='3ff'), []),
        invalid('invalid hex: ius_per_decimil'))
    add('control-base-hex-type', plotter('base', base_with(iu_per_device_unit=1.0), []),
        invalid('invalid hex: iu_per_device_unit'))
    add('control-base-point', plotter('base', base_with(plot_offset=[1]), []),
        invalid('expected point: plot_offset'))
    add('control-base-point-range', plotter('base', base_with(pen_lastpos=[0, INT_MAX + 1]), []),
        invalid('integer out of range: pen_lastpos'))
    add('control-base-bool', plotter('base', base_with(plot_mirror=0), []),
        invalid('expected bool: plot_mirror'))
    add('control-base-pen-state', plotter('base', base_with(pen_state=128), []),
        invalid('integer out of range: pen_state'))
    add('control-base-pen-width', plotter('base', base_with(current_pen_width=1.5), []),
        invalid('integer out of range: current_pen_width'))
    add('control-base-units', plotter('base', base_with(creator=[INT_MIN - 1]), []),
        invalid('integer out of range: creator'))
    add('control-base-units-type', plotter('base', base_with(title='KiCad'), []),
        invalid('expected units: title'))
    add('control-base-units-long', plotter('base', base_with(subject=[65] * (MAX_UNITS + 1)), []),
        invalid('expected units: subject'))
    add('control-base-lines', plotter('base', base_with(header_extra_lines=[[]] * 65), []),
        invalid('expected list: header_extra_lines'))
    for n, value in enumerate([HANDLES, -1, 1.0, '0', False, 2**63]):
        add(f'control-base-handle-{n}', plotter('base', base_with(render_settings=value), []),
            invalid('expected handle: render_settings'))
        add(f'control-call-handle-{n}',
            plotter('base', good_base, [{'call': 'mark_footprint_plotted', 'handle': value}]),
            invalid('expected handle: handle'))
    add('control-base-layer-shape', plotter('base', base_with(layers_to_export=[[1]]), []),
        invalid('expected layer: layers_to_export'))
    add('control-base-footprints', plotter('base', base_with(plotted_footprints=[7]), []),
        invalid('expected handle: plotted_footprints'))
    add('control-base-output-file', plotter('base', base_with(output_file=0), []),
        invalid('expected null: output_file'))
    page = good_base['base']['page']
    add('control-page-paper-high', plotter('base', base_with(page={**page, 'paper_id': 128}), []),
        invalid('integer out of range: paper_id'))
    add('control-page-paper-low', plotter('base', base_with(page={**page, 'paper_id': -1}), []),
        invalid('integer out of range: paper_id'))
    add('control-page-size', plotter('base', base_with(page={**page, 'size': [bits(1.0)]}), []),
        invalid('expected size'))
    add('control-page-type', plotter('base', base_with(page={**page, 'type': INT_MAX + 1}), []),
        invalid('integer out of range: type'))
    add('control-page-extra', plotter('base', base_with(page={**page, 'portrait': True}), []),
        invalid('unexpected or missing field'))
    dxf = good_dxf['dxf']
    add('control-dxf-u32', plotter('dxf', {**good_dxf, 'dxf': {**dxf, 'ins_units': U32_MAX + 1}},
                                   []), invalid('integer out of range: ins_units'))
    add('control-dxf-u64-negative', plotter('dxf', {**good_dxf, 'dxf': {**dxf, 'handle': -1}}, []),
        invalid('integer out of range: handle'))
    add('control-dxf-u64-float', plotter('dxf', {**good_dxf, 'dxf': {**dxf, 'handle': 1.0}}, []),
        invalid('integer out of range: handle'))
    add('control-dxf-bytes-odd', plotter('dxf', {**good_dxf, 'dxf': {**dxf,
                                                                    'model_space_handle': 'abc'}},
                                         []), invalid('invalid hex: model_space_handle'))
    add('control-dxf-bytes-upper', plotter('dxf', {**good_dxf, 'dxf': {**dxf,
                                                                      'layout_dict_handle': 'AB'}},
                                           []), invalid('invalid hex: layout_dict_handle'))
    add('control-dxf-layout', plotter('dxf', {**good_dxf, 'dxf': {**dxf, 'dxf_layouts': [{}]}}, []),
        invalid('unexpected or missing field'))
    add('control-dxf-color', plotter('dxf', {**good_dxf, 'dxf': {**dxf, 'current_color': {
        'r': bits(0.0), 'g': bits(0.0), 'b': bits(0.0), 'a': bits(1.0), 'text': 1}}}, []),
        invalid('expected bool: text'))
    add('control-calls-type', plotter('base', good_base, {}), invalid('expected calls'))
    add('control-calls-many', plotter('base', good_base, [{'call': 'get_layer'}] * 65),
        invalid('expected calls'))
    add('control-call-not-object', plotter('base', good_base, [['get_layer']]),
        invalid('expected object'))
    add('control-call-missing', plotter('base', good_base, [{}]), invalid('expected string: call'))
    add('control-call-unknown', plotter('base', good_base, [{'call': 'StartPlot'}]),
        invalid('unknown call'))
    add('control-call-deferred', plotter('base', good_base, [{'call': 'open_file'}]),
        invalid('unknown call'))
    add('control-call-extra', plotter('base', good_base, [{'call': 'get_layer', 'x': 0}]),
        invalid('unexpected or missing field'))
    add('control-call-optional-extra',
        plotter('base', good_base, [{'call': 'set_gerber_coordinates_format', 'resolution': 6,
                                     'inches': True, 'x': 1}]),
        invalid('unexpected or missing field'))
    add('control-call-box', plotter('base', good_base, [{'call': 'set_plot_bbox',
                                                         'box': {'pos': [0, 0],
                                                                 'size': [BOX_LIMIT + 1, 0]}}]),
        invalid('integer out of range: box'))
    add('control-call-box-shape', plotter('base', good_base, [{'call': 'set_plot_bbox',
                                                               'box': {'pos': [0], 'size': [0, 0]}}]),
        invalid('expected box'))
    add('control-call-precision', plotter('base', good_base, [{'call': 'set_svg_coordinates_format',
                                                               'precision': -1}]),
        invalid('integer out of range: precision'))
    add('control-call-urls', plotter('base', good_base, [{'call': 'hyperlink_menu',
                                                          'box': {'pos': [0, 0], 'size': [1, 1]},
                                                          'urls': [[]] * 65}]),
        invalid('expected list: urls'))
    # A malformed later call refuses the whole request before any call runs.
    add('control-late-malformed', plotter('base', good_base, [{'call': 'set_layer', 'layer': 1},
                                                              {'call': 'x'}]),
        invalid('unknown call'))
    # A defined call before a deferred one: the program ends at the deferral (a public case).
    derived('control-late-unavailable', plotter('gerber', state(g, 'gerber'),
                                                [{'call': 'get_layer'}, {'call': 'start_block',
                                                                         'data': None}]))
    # An undefined arc definition after defined calls refuses the whole request too.
    st = state(g, 'png')
    st['base']['ius_per_decimil'] = bits(2.0**40)
    add('control-arc-after-calls', plotter('png', st, [{'call': 'set_antialias', 'value': True},
                                                       {'call': 'get_plotter_arc_high_def'}]),
        UNDEFINED)
    return out


def cases_and_controls():
    cases, controls = [], []
    for case, inp in requests():
        refusal = classify(inp)
        if refusal is None:
            cases.append(envelope(case, inp))
        else:
            controls.append({'request': envelope('control-' + case, inp), 'error': refusal})
    for case, inp, error in requests_extra():
        if error is None:
            cases.append(envelope(case, inp))
        else:
            controls.append({'request': envelope(case, inp), 'error': error})
    return cases, controls


def lines(records):
    return ''.join(json.dumps(r) + '\n' for r in records)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    cases, controls = cases_and_controls()
    names = [c['case'] for c in cases] + [c['request']['case'] for c in controls]
    assert len(set(names)) == len(names), 'duplicate case id'
    outputs = {CASES: lines(cases), CONTROLS: lines(controls)}
    for path, content in outputs.items():
        if args.check:
            if path.read_bytes() != content.encode('utf-8'):
                raise SystemExit(f'{path} differs from generate_cases.py output')
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content.encode('utf-8'))
    print(f'{len(cases)} cases and {len(controls)} controls',
          'checked' if args.check else 'written')


if __name__ == '__main__':
    main()
