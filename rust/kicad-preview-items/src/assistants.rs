// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! The interactive drawing assistants: `ARC_ASSISTANT` (`arc_assistant.h`),
//! `BEZIER_ASSISTANT` (`bezier_assistant.h`), `ELLIPSE_ASSISTANT` (`ellipse_assistant.h`) and
//! `TWO_POINT_ASSISTANT` with `GEOM_SHAPE` (`two_point_assistant.h`).
//!
//! Each keeps a `const` reference to its geometry manager (`M`, the
//! `include.preview_items.application.pure.p001` port) and, except the bezier assistant, to an
//! `EDA_IU_SCALE` (`S`, `include.application.pure.p002`). Their constructors, `ViewBBox` and
//! `ViewDraw` are out of line: arc, bezier and ellipse in `common.preview_items.application.ui.p001`,
//! two-point in `common.preview_items.application.ui.p002`. The inline bodies are `GetClass`,
//! `ViewGetLayers` and `SetUnits`.

use kicad_math::Box2I;
use kicad_view::view_item::{ViewItem, ViewItemBase};
use kicad_view::{View, ViewError, WxString};

use crate::coports::{EdaUnits, LAYER_GP_OVERLAY, LAYER_SELECT_OVERLAY};
use crate::{
    class_name, unported, PreviewResult, PREVIEW_SOURCES_P001_UNIT, PREVIEW_SOURCES_P002_UNIT,
};

/// `enum class GEOM_SHAPE` (`two_point_assistant.h`; "required until EDA_SHAPE_TYPE_T is moved
/// into commons or a better approach is found"). Scoped, so its underlying type is `int` and it
/// holds every `int`, named or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GeomShape(pub i32);

impl GeomShape {
    pub const SEGMENT: Self = Self(0);
    pub const RECT: Self = Self(1);
    pub const ARC: Self = Self(2);
    pub const CIRCLE: Self = Self(3);
    pub const POLYGON: Self = Self(4);
    pub const CURVE: Self = Self(5);

    /// Every enumerator with its name, in declaration order.
    pub const ENUMERATORS: [(&'static str, Self); 6] = [
        ("SEGMENT", Self::SEGMENT),
        ("RECT", Self::RECT),
        ("ARC", Self::ARC),
        ("CIRCLE", Self::CIRCLE),
        ("POLYGON", Self::POLYGON),
        ("CURVE", Self::CURVE),
    ];

    /// The enumerator this value equals, if any.
    pub fn name(self) -> Option<&'static str> {
        Self::ENUMERATORS
            .iter()
            .find(|(_, v)| *v == self)
            .map(|(n, _)| *n)
    }
}

/// The assistants' `ViewGetLayers() const`:
/// `{ LAYER_SELECT_OVERLAY /* Assistant graphics */, LAYER_GP_OVERLAY /* Drop shadows */ }`.
pub fn assistant_layers() -> PreviewResult<Vec<i32>> {
    let mut layers = Vec::new();
    layers
        .try_reserve_exact(2)
        .map_err(|_| ViewError::ResourceLimit {
            operation: "ViewGetLayers",
        })?;
    layers.push(LAYER_SELECT_OVERLAY);
    layers.push(LAYER_GP_OVERLAY);
    Ok(layers)
}

macro_rules! assistant_view_item {
    ($ty:ident, $class:literal, $unit:expr, $bbox:literal, $draw:literal) => {
        impl<M: ?Sized, S: ?Sized> ViewItem for $ty<'_, M, S> {
            fn view_item(&self) -> &ViewItemBase {
                &self.view_item
            }

            fn view_item_mut(&mut self) -> &mut ViewItemBase {
                &mut self.view_item
            }

            /// `GetClass() const`.
            fn get_class(&self) -> Result<WxString, ViewError> {
                class_name($class)
            }

            fn view_bbox(&self) -> Result<Box2I, ViewError> {
                unported($bbox, $unit)
            }

            /// `ViewDraw( int aLayer, KIGFX::VIEW* aView ) const override final`: out of line.
            fn view_draw(&self, layer: i32, view: Option<&View>) -> Result<(), ViewError> {
                let _ = (layer, view);
                unported($draw, $unit)
            }

            fn view_get_layers(&self) -> Result<Vec<i32>, ViewError> {
                assistant_layers()
            }
        }
    };
}

/// `KIGFX::PREVIEW::ARC_ASSISTANT`: an assistant drawn when interactively drawing an arc.
#[derive(Debug)]
pub struct ArcAssistant<'a, M: ?Sized, S: ?Sized> {
    view_item: ViewItemBase,
    /// `m_constructMan`.
    construct_man: &'a M,
    /// `m_iuScale`.
    iu_scale: &'a S,
    /// `m_units`.
    units: EdaUnits,
    /// `m_drawArc`: draw the arc segment (or just the radius lines). May be false if the
    /// assistant is secondary to an in-progress drawing of a real arc object.
    draw_arc: bool,
}

impl<'a, M: ?Sized, S: ?Sized> ArcAssistant<'a, M, S> {
    /// `ARC_ASSISTANT( const ARC_GEOM_MANAGER&, const EDA_IU_SCALE&, EDA_UNITS )`: out of line.
    pub fn new(manager: &'a M, iu_scale: &'a S, units: EdaUnits) -> PreviewResult<Self> {
        let _ = (manager, iu_scale, units);
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::ARC_ASSISTANT::ARC_ASSISTANT
        unported(
            "KIGFX::PREVIEW::ARC_ASSISTANT::ARC_ASSISTANT",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(
        view_item: ViewItemBase,
        construct_man: &'a M,
        iu_scale: &'a S,
        units: EdaUnits,
        draw_arc: bool,
    ) -> Self {
        Self {
            view_item,
            construct_man,
            iu_scale,
            units,
            draw_arc,
        }
    }

    /// `SetUnits( EDA_UNITS aUnits )`.
    pub fn set_units(&mut self, units: EdaUnits) {
        self.units = units;
    }

    /// `m_units` (private).
    pub fn units(&self) -> EdaUnits {
        self.units
    }

    /// `m_drawArc` (private).
    pub fn draw_arc(&self) -> bool {
        self.draw_arc
    }

    /// `m_constructMan` and `m_iuScale` (private).
    pub fn references(&self) -> (&'a M, &'a S) {
        (self.construct_man, self.iu_scale)
    }
}

// UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::ARC_ASSISTANT::ViewBBox
// UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::ARC_ASSISTANT::ViewDraw
assistant_view_item!(
    ArcAssistant,
    "ARC_ASSISTANT",
    PREVIEW_SOURCES_P001_UNIT,
    "KIGFX::PREVIEW::ARC_ASSISTANT::ViewBBox",
    "KIGFX::PREVIEW::ARC_ASSISTANT::ViewDraw"
);

/// `KIGFX::PREVIEW::BEZIER_ASSISTANT`: an assistant drawn when interactively drawing a bezier.
/// It keeps no `EDA_IU_SCALE` (the constructor takes one); `S` is unused and defaults to `()`.
#[derive(Debug)]
pub struct BezierAssistant<'a, M: ?Sized, S: ?Sized = ()> {
    view_item: ViewItemBase,
    /// `m_constructMan`.
    construct_man: &'a M,
    /// `m_units`.
    units: EdaUnits,
    _scale: core::marker::PhantomData<&'a S>,
}

impl<'a, M: ?Sized, S: ?Sized> BezierAssistant<'a, M, S> {
    /// `BEZIER_ASSISTANT( const BEZIER_GEOM_MANAGER&, const EDA_IU_SCALE&, EDA_UNITS )`: out of
    /// line.
    pub fn new(manager: &'a M, iu_scale: &'a S, units: EdaUnits) -> PreviewResult<Self> {
        let _ = (manager, iu_scale, units);
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::BEZIER_ASSISTANT::BEZIER_ASSISTANT
        unported(
            "KIGFX::PREVIEW::BEZIER_ASSISTANT::BEZIER_ASSISTANT",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(view_item: ViewItemBase, construct_man: &'a M, units: EdaUnits) -> Self {
        Self {
            view_item,
            construct_man,
            units,
            _scale: core::marker::PhantomData,
        }
    }

    /// `SetUnits( EDA_UNITS aUnits )`.
    pub fn set_units(&mut self, units: EdaUnits) {
        self.units = units;
    }

    /// `m_units` (private).
    pub fn units(&self) -> EdaUnits {
        self.units
    }

    /// `m_constructMan` (private).
    pub fn construct_man(&self) -> &'a M {
        self.construct_man
    }
}

// UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::BEZIER_ASSISTANT::ViewBBox
// UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::BEZIER_ASSISTANT::ViewDraw
assistant_view_item!(
    BezierAssistant,
    "BEZIER_ASSISTANT",
    PREVIEW_SOURCES_P001_UNIT,
    "KIGFX::PREVIEW::BEZIER_ASSISTANT::ViewBBox",
    "KIGFX::PREVIEW::BEZIER_ASSISTANT::ViewDraw"
);

/// `KIGFX::PREVIEW::ELLIPSE_ASSISTANT`: the visual overlay shown while interactively drawing an
/// elliptical arc.
#[derive(Debug)]
pub struct EllipseAssistant<'a, M: ?Sized, S: ?Sized> {
    view_item: ViewItemBase,
    /// `m_constructMan`.
    construct_man: &'a M,
    /// `m_iuScale`.
    iu_scale: &'a S,
    /// `m_units`.
    units: EdaUnits,
    /// `m_drawArc`.
    draw_arc: bool,
}

impl<'a, M: ?Sized, S: ?Sized> EllipseAssistant<'a, M, S> {
    /// `ELLIPSE_ASSISTANT( const ELLIPSE_GEOM_MANAGER&, const EDA_IU_SCALE&, EDA_UNITS )`: out
    /// of line.
    pub fn new(manager: &'a M, iu_scale: &'a S, units: EdaUnits) -> PreviewResult<Self> {
        let _ = (manager, iu_scale, units);
        // UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::ELLIPSE_ASSISTANT::ELLIPSE_ASSISTANT
        unported(
            "KIGFX::PREVIEW::ELLIPSE_ASSISTANT::ELLIPSE_ASSISTANT",
            PREVIEW_SOURCES_P001_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(
        view_item: ViewItemBase,
        construct_man: &'a M,
        iu_scale: &'a S,
        units: EdaUnits,
        draw_arc: bool,
    ) -> Self {
        Self {
            view_item,
            construct_man,
            iu_scale,
            units,
            draw_arc,
        }
    }

    /// `SetUnits( EDA_UNITS aUnits )`.
    pub fn set_units(&mut self, units: EdaUnits) {
        self.units = units;
    }

    /// `m_units` (private).
    pub fn units(&self) -> EdaUnits {
        self.units
    }

    /// `m_drawArc` (private).
    pub fn draw_arc(&self) -> bool {
        self.draw_arc
    }

    /// `m_constructMan` and `m_iuScale` (private).
    pub fn references(&self) -> (&'a M, &'a S) {
        (self.construct_man, self.iu_scale)
    }
}

// UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::ELLIPSE_ASSISTANT::ViewBBox
// UNPORTED(common.preview_items.application.ui.p001): KIGFX::PREVIEW::ELLIPSE_ASSISTANT::ViewDraw
assistant_view_item!(
    EllipseAssistant,
    "ELLIPSE_ASSISTANT",
    PREVIEW_SOURCES_P001_UNIT,
    "KIGFX::PREVIEW::ELLIPSE_ASSISTANT::ViewBBox",
    "KIGFX::PREVIEW::ELLIPSE_ASSISTANT::ViewDraw"
);

/// `KIGFX::PREVIEW::TWO_POINT_ASSISTANT`: an assistant drawn when interactively drawing a line
/// or circle.
#[derive(Debug)]
pub struct TwoPointAssistant<'a, M: ?Sized, S: ?Sized> {
    view_item: ViewItemBase,
    /// `m_constructMan`.
    construct_man: &'a M,
    /// `m_units`.
    units: EdaUnits,
    /// `m_shape`.
    shape: GeomShape,
    /// `m_iuScale`.
    iu_scale: &'a S,
}

impl<'a, M: ?Sized, S: ?Sized> TwoPointAssistant<'a, M, S> {
    /// `TWO_POINT_ASSISTANT( const TWO_POINT_GEOMETRY_MANAGER&, const EDA_IU_SCALE&,
    /// EDA_UNITS, GEOM_SHAPE )`: out of line.
    pub fn new(
        manager: &'a M,
        iu_scale: &'a S,
        units: EdaUnits,
        shape: GeomShape,
    ) -> PreviewResult<Self> {
        let _ = (manager, iu_scale, units, shape);
        // UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::TWO_POINT_ASSISTANT::TWO_POINT_ASSISTANT
        unported(
            "KIGFX::PREVIEW::TWO_POINT_ASSISTANT::TWO_POINT_ASSISTANT",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(
        view_item: ViewItemBase,
        construct_man: &'a M,
        units: EdaUnits,
        shape: GeomShape,
        iu_scale: &'a S,
    ) -> Self {
        Self {
            view_item,
            construct_man,
            units,
            shape,
            iu_scale,
        }
    }

    /// `SetUnits( EDA_UNITS aUnits )`.
    pub fn set_units(&mut self, units: EdaUnits) {
        self.units = units;
    }

    /// `m_units` (private).
    pub fn units(&self) -> EdaUnits {
        self.units
    }

    /// `m_shape` (private).
    pub fn shape(&self) -> GeomShape {
        self.shape
    }

    /// `m_constructMan` and `m_iuScale` (private).
    pub fn references(&self) -> (&'a M, &'a S) {
        (self.construct_man, self.iu_scale)
    }
}

// UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::TWO_POINT_ASSISTANT::ViewBBox
// UNPORTED(common.preview_items.application.ui.p002): KIGFX::PREVIEW::TWO_POINT_ASSISTANT::ViewDraw
assistant_view_item!(
    TwoPointAssistant,
    "TWO_POINT_ASSISTANT",
    PREVIEW_SOURCES_P002_UNIT,
    "KIGFX::PREVIEW::TWO_POINT_ASSISTANT::ViewBBox",
    "KIGFX::PREVIEW::TWO_POINT_ASSISTANT::ViewDraw"
);
