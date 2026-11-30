// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests of the header bodies on fixture plotters (the constructors are deferred, so each
//! fixture builds the members directly).

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use kicad_common::layer_ids::PcbLayerId;
use kicad_gal::Color4D;
use kicad_map_helpers::wx_string::WxString;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::vector::{Vector2D, Vector2I};

use kicad_math::shape_poly_set::ShapePolySet;

use crate::deferred::AperMacroFreepolyList;
use crate::dxf::{DxfPlotter, DXF_COLOR_NAMES};
use crate::gerber::GerberPlotter;
use crate::page_info::{PageInfo, PageSizeType, WxPaperSize};
use crate::plotter::*;
use crate::png::PngPlotter;
use crate::{PlotError, PlotResult, DXF_PLOTTER_CPP_UNIT, PLOTTER_CPP_UNIT};

fn text(s: &str) -> WxString {
    let units: Vec<i32> = s.bytes().map(i32::from).collect();
    WxString::from_units(&units).unwrap_or_default()
}

fn state() -> PlotterState {
    PlotterState {
        plot_scale: 1.0,
        ius_per_decimil: 2.54,
        iu_per_device_unit: 1.0,
        plot_offset: Vector2I::new(3, -4),
        plot_mirror: false,
        mirror_is_horizontal: true,
        yaxis_reversed: false,
        output_file: None,
        color_mode: false,
        negative_mode: false,
        current_pen_width: -1,
        pen_state: b'Z' as i8,
        pen_lastpos: Vector2I::new(0, 0),
        creator: WxString::new(),
        filename: WxString::new(),
        title: WxString::new(),
        author: WxString::new(),
        subject: WxString::new(),
        page_info: PageInfo {
            page_type: PageSizeType::A3,
            size: Vector2D::new(16535.0, 11693.0),
            portrait: false,
            paper_id: WxPaperSize::NONE,
            description: WxString::new(),
        },
        paper_size: Vector2I::new(0, 0),
        header_extra_lines: Vec::new(),
        render_settings: None,
        project: None,
        layers_to_export: Vec::new(),
        layer: PcbLayerId(-1),
        plotted_footprints: BTreeSet::new(),
    }
}

/// A plotter overriding only the pure virtual functions; `PenTo` records its calls.
struct Recording {
    base: PlotterState,
    pen: Vec<(Vector2I, i8)>,
}

fn never<T>() -> PlotResult<T> {
    Err(PlotError::Undefined {
        upstream: "test fixture",
    })
}

impl Plotter for Recording {
    fn plotter(&self) -> &PlotterState {
        &self.base
    }
    fn plotter_mut(&mut self) -> &mut PlotterState {
        &mut self.base
    }
    fn get_plotter_type(&self) -> PlotFormat {
        PlotFormat::UNDEFINED
    }
    fn start_plot(&mut self, _: &WxString) -> PlotResult<bool> {
        never()
    }
    fn end_plot(&mut self) -> PlotResult<bool> {
        never()
    }
    fn set_current_line_width(&mut self, _: i32, _: PlotData<'_>) -> PlotResult<()> {
        never()
    }
    fn set_color(&mut self, _: &Color4D) -> PlotResult<()> {
        never()
    }
    fn set_dash(&mut self, _: i32, _: LineStyle) -> PlotResult<()> {
        never()
    }
    fn set_viewport(&mut self, _: Vector2I, _: f64, _: f64, _: bool) -> PlotResult<()> {
        never()
    }
    fn rect(&mut self, _: Vector2I, _: Vector2I, _: FillT, _: i32, _: i32) -> PlotResult<()> {
        never()
    }
    fn circle(&mut self, _: Vector2I, _: i32, _: FillT, _: i32) -> PlotResult<()> {
        never()
    }
    fn pen_to(&mut self, pos: Vector2I, plume: i8) -> PlotResult<()> {
        self.pen.push((pos, plume));
        Ok(())
    }
    fn plot_poly(&mut self, _: &[Vector2I], _: FillT, _: i32, _: PlotData<'_>) -> PlotResult<()> {
        never()
    }
    fn flash_pad_circle(&mut self, _: Vector2I, _: i32, _: PlotData<'_>) -> PlotResult<()> {
        never()
    }
    fn flash_pad_oval(
        &mut self,
        _: Vector2I,
        _: Vector2I,
        _: &EdaAngle,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        never()
    }
    fn flash_pad_rect(
        &mut self,
        _: Vector2I,
        _: Vector2I,
        _: &EdaAngle,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        never()
    }
    fn flash_pad_round_rect(
        &mut self,
        _: Vector2I,
        _: Vector2I,
        _: i32,
        _: &EdaAngle,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        never()
    }
    fn flash_pad_custom(
        &mut self,
        _: Vector2I,
        _: Vector2I,
        _: &EdaAngle,
        _: Option<&mut ShapePolySet>,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        never()
    }
    fn flash_pad_trapez(
        &mut self,
        _: Vector2I,
        _: &[Vector2I; 4],
        _: &EdaAngle,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        never()
    }
    fn flash_regular_polygon(
        &mut self,
        _: Vector2I,
        _: i32,
        _: i32,
        _: &EdaAngle,
        _: PlotData<'_>,
    ) -> PlotResult<()> {
        never()
    }
}

#[test]
fn pen_helpers_call_pen_to_in_order() {
    let mut p = Recording {
        base: state(),
        pen: Vec::new(),
    };
    let plotter: &mut dyn Plotter = &mut p;
    assert!(plotter.move_to(Vector2I::new(1, 2)).is_ok());
    assert!(plotter.line_to(Vector2I::new(3, 4)).is_ok());
    assert!(plotter.finish_to(Vector2I::new(5, 6)).is_ok());
    assert!(plotter.pen_finish().is_ok());
    let plumes: Vec<i8> = p.pen.iter().map(|c| c.1).collect();
    assert_eq!(
        plumes,
        vec![b'U' as i8, b'D' as i8, b'D' as i8, b'Z' as i8, b'Z' as i8]
    );
    let last = p.pen.last().map(|c| (c.0.x, c.0.y));
    assert_eq!(last, Some((0, 0)));
}

#[test]
fn base_members_and_defaults() {
    let mut p = Recording {
        base: state(),
        pen: Vec::new(),
    };
    assert!(p.set_negative(true).is_ok());
    assert!(p.set_color_mode(true).is_ok());
    assert!(p.get_color_mode() && p.base.negative_mode);
    assert_eq!(p.get_current_line_width(), -1);
    assert!(p.add_line_to_header(&text("a")).is_ok());
    assert!(p.add_line_to_header(&text("a")).is_ok());
    assert_eq!(p.base.header_extra_lines.len(), 2);
    p.clear_header_lines_list();
    assert!(p.base.header_extra_lines.is_empty());
    p.mark_footprint_plotted(Some(FootprintHandle(2)));
    p.mark_footprint_plotted(None);
    assert!(p.was_footprint_plotted(None) && !p.was_footprint_plotted(Some(FootprintHandle(1))));
    p.clear_plotted_footprints();
    assert!(!p.was_footprint_plotted(None));
    assert_eq!(p.get_plotter_arc_low_def(), Ok(20));
    assert_eq!(p.get_plotter_arc_high_def(), Ok(5));
    p.base.ius_per_decimil = f64::NAN;
    assert!(matches!(
        p.get_plotter_arc_low_def(),
        Err(PlotError::Undefined { .. })
    ));
    p.base.ius_per_decimil = 268_435_455.9;
    assert_eq!(p.get_plotter_arc_low_def(), Ok(2_147_483_647));
    p.base.ius_per_decimil = 268_435_456.0;
    assert!(p.get_plotter_arc_low_def().is_err());
    assert_eq!(
        p.open_file(&text("x")),
        Err(PlotError::Unported {
            upstream: "PLOTTER::OpenFile",
            unit: PLOTTER_CPP_UNIT
        })
    );
}

#[test]
fn plot_params_defaults() {
    let params = DefaultPlotParams;
    let mut calls = Vec::new();
    let mut record = |a: &WxAssert| -> PlotResult<()> {
        calls.push(*a);
        Ok(())
    };
    assert_eq!(
        params.get_dxf_plot_mode(&mut record),
        Ok(DxfOutlineMode::Filled)
    );
    assert_eq!(calls, vec![ASSERT_GET_DXF_PLOT_MODE]);
    assert!(params.get_dxf_plot_mode(&mut deferred_assert).is_err());
    assert_eq!(params.get_text_mode(), PlotTextMode::DEFAULT);
}

#[test]
fn dxf_bodies() {
    assert_eq!(DXF_COLOR_NAMES.len(), 250);
    assert!(DxfPlotter::new().is_err());
    let mut dxf = DxfPlotter {
        base: state(),
        text_as_lines: true,
        current_color: Color4D::new(),
        current_line_type: LineStyle::SOLID,
        plot_units: crate::plotter::DxfUnits::MM,
        unit_scaling_factor: 0.00254,
        measurement_directive: 1,
        ins_units: 4,
        handle: 0,
        model_space_handle: Vec::new(),
        dxf_layouts: Vec::new(),
        named_object_dict_handle: Vec::new(),
        layout_dict_handle: Vec::new(),
        plot_style_name_dict_handle: Vec::new(),
        plot_style_normal_handle: Vec::new(),
    };
    let plotter: &mut dyn Plotter = &mut dxf;
    assert!(plotter.set_text_mode(PlotTextMode::NATIVE).is_ok());
    assert!(plotter.set_current_line_width(55, None).is_ok());
    assert_eq!(plotter.get_current_line_width(), 0);
    assert_eq!(plotter.get_plotter_type(), PlotFormat::DXF);
    assert_eq!(
        plotter.move_to(Vector2I::new(0, 0)),
        Err(PlotError::Unported {
            upstream: "DXF_PLOTTER::PenTo",
            unit: DXF_PLOTTER_CPP_UNIT
        })
    );
    assert!(!dxf.text_as_lines);
    assert!(dxf.set_text_mode(PlotTextMode::DEFAULT).is_ok());
    assert!(!dxf.text_as_lines);
    assert!(dxf.set_text_mode(PlotTextMode(-7)).is_ok());
    assert!(dxf.text_as_lines);
    assert_eq!(dxf.get_ins_units(), 4);
}

#[test]
fn gerber_and_png_bodies() {
    assert!(GerberPlotter::new().is_err() && PngPlotter::new().is_err());
    let mut gerber = GerberPlotter {
        base: state(),
        object_attributes_dictionary: Vec::new(),
        aperture_attribute: 0,
        work_file: None,
        final_file: None,
        work_filename: WxString::new(),
        apertures: Vec::new(),
        current_aperture_idx: -1,
        has_aperture_round_rect: false,
        has_aperture_rot_oval: false,
        has_aperture_rot_rect: false,
        has_aperture_outline_4p: false,
        has_aperture_chamfered_rect: false,
        gerber_unit_inch: false,
        gerber_unit_fmt: 6,
        gerber_disable_apert_macros: false,
        use_x2_format: true,
        use_net_attributes: true,
        am_freepoly_list: AperMacroFreepolyList::default(),
    };
    gerber.use_x2_format(false);
    gerber.disable_apert_macros(true);
    assert!(
        gerber.set_dash(1, LineStyle::DASH).is_ok() && gerber.set_color(&Color4D::new()).is_ok()
    );
    assert!(!gerber.use_x2_format && gerber.gerber_disable_apert_macros);
    let mut png = PngPlotter {
        base: state(),
        surface: None,
        context: None,
        dpi: 300,
        width: 0,
        height: 0,
        antialias: false,
        background_color: Color4D::new(),
        current_color: Color4D::new(),
    };
    png.set_pixel_size(10, -20);
    png.set_y_axis_reversed(true);
    assert_eq!((png.get_pixel_width(), png.get_pixel_height()), (10, -20));
    assert!(png.base.yaxis_reversed && png.get_plotter_type() == PlotFormat::PNG);
}
