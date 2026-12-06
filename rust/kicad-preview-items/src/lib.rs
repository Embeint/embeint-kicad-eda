// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]

//! Portable port of KiCad's `include/preview_items` headers at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7, unit `include.preview_items.application.ui.p001`:
//! `anchor_debug.h`, `angle_item.h`, `arc_assistant.h`, `bezier_assistant.h`,
//! `construction_geom.h`, `ellipse_assistant.h`, `mirror_axis_item.h`,
//! `multistep_geom_manager.h`, `ruler_item.h`, `selection_area.h`, `simple_overlay_item.h`,
//! `snap_indicator.h` and `two_point_assistant.h`.
//!
//! - [`multistep_geom_manager`]: `KIGFX::PREVIEW::MULTISTEP_GEOM_MANAGER`, every member inline,
//!   as the [`multistep_geom_manager::MultistepGeomManager`] trait (the virtual members) and its
//!   sealed extension (the non-virtual ones);
//! - the preview items, each an `EDA_ITEM` subclass implementing [`kicad_view::view_item::ViewItem`]:
//!   [`simple_overlay_item`], [`selection_area`], [`mirror_axis_item`], [`angle_item`],
//!   [`assistants`] (arc, bezier, ellipse and two-point assistants and `GEOM_SHAPE`),
//!   [`ruler_item`], [`construction_geom`], [`snap_indicator`] and [`anchor_debug`].
//!
//! # Shape of the items
//!
//! Every constructor of an item except `MIRROR_AXIS_ITEM`'s is out of line, in
//! `common/preview_items/*.cpp` (units `common.preview_items.application.ui.p001` and `p002`),
//! and every item's base `EDA_ITEM` is constructed in `common/eda_item.cpp`
//! (`common.application.ui.p013`). Those constructors return [`ViewError::Unported`]. Each item
//! also has `from_members`, a fixture standing in for the deferred constructor that takes every
//! member; it is not a constructor port. The `EDA_ITEM` members no header body of this unit
//! reads (flags, parent, UUID) are not modelled: `EDA_ITEM` itself is
//! `include.application.ui.p005`. The `VIEW_ITEM` members are the accepted
//! [`kicad_view::view_item::ViewItemBase`].
//!
//! A `const T&` member the C++ item keeps (a geometry manager, `EDA_IU_SCALE`) is a borrowed
//! `&'a T` over a type parameter; the ports of those types (`include.preview_items.application.pure.p001`
//! and `include.application.pure.p002`) supply them. `std::weak_ptr<EDIT_POINTS>` is
//! [`std::rc::Weak`].
//!
//! # Comparison
//!
//! Only `MULTISTEP_GEOM_MANAGER` and the constants are compared with the C++ oracle: no
//! `EDA_ITEM` can be constructed in the shared oracle (see
//! `port/findings/preview-items-header-port.md`). The item bodies here are checked by unit
//! tests only.

pub mod anchor_debug;
pub mod angle_item;
pub mod arc_geom_manager;
pub mod assistants;
pub mod bezier_geom_manager;
pub mod construction_geom;
pub mod ellipse_geom_manager;
pub mod mirror_axis_item;
pub mod multistep_geom_manager;
pub mod polygon_geom_manager;
pub mod ruler_item;
pub mod selection_area;
pub mod simple_overlay_item;
pub mod snap_indicator;
pub mod two_point_geom_manager;

/// The unit record's `rust_module`: every module of the unit.
pub mod include_preview_items {
    pub use crate::{
        anchor_debug, angle_item, arc_geom_manager, assistants, bezier_geom_manager,
        construction_geom, coports, ellipse_geom_manager, mirror_axis_item, multistep_geom_manager,
        polygon_geom_manager, ruler_item, selection_area, simple_overlay_item, snap_indicator,
        two_point_geom_manager,
    };
}

pub use kicad_view::ViewError;
use kicad_view::WxString;

/// This unit's identifier in the port records.
pub const UNIT: &str = "include.preview_items.application.ui.p001";
pub const PURE_UNIT: &str = "include.preview_items.application.pure.p001";

/// The unit owning `common/preview_items/anchor_debug.cpp`, `angle_item.cpp`,
/// `arc_assistant.cpp`, `bezier_assistant.cpp`, `construction_geom.cpp` and
/// `ellipse_assistant.cpp`.
pub const PREVIEW_SOURCES_P001_UNIT: &str = "common.preview_items.application.ui.p001";

/// The unit owning `common/preview_items/ruler_item.cpp`, `selection_area.cpp`,
/// `simple_overlay_item.cpp`, `snap_indicator.cpp` and `two_point_assistant.cpp`.
pub const PREVIEW_SOURCES_P002_UNIT: &str = "common.preview_items.application.ui.p002";

/// The unit owning `common/eda_item.cpp` (the `EDA_ITEM` constructors).
pub const EDA_ITEM_SOURCE_UNIT: &str = "common.application.ui.p013";

/// The unit owning `common/origin_viewitem.cpp` (`SNAP_INDICATOR`'s base `ORIGIN_VIEWITEM`).
pub const ORIGIN_VIEWITEM_SOURCE_UNIT: &str = "common.application.ui.p029";

/// The result of a preview item body.
pub type PreviewResult<T> = Result<T, ViewError>;

/// A deferral to `unit`.
pub(crate) fn unported<T>(upstream: &'static str, unit: &'static str) -> PreviewResult<T> {
    Err(ViewError::Unported { upstream, unit })
}

/// A class-name literal as the `wxString` `GetClass` returns. `wxT( "..." )` is a wide literal
/// and a narrow `"..."` converts through the C locale; every name here is ASCII, so both give
/// one unit per character.
pub(crate) fn class_name(text: &'static str) -> PreviewResult<WxString> {
    let mut units = Vec::new();
    units
        .try_reserve_exact(text.len())
        .map_err(|_| ViewError::ResourceLimit {
            operation: "GetClass name",
        })?;
    units.extend(text.chars().map(|c| c as kicad_map_helpers::WChar));
    WxString::from_units(&units).map_err(|_| ViewError::ResourceLimit {
        operation: "GetClass name",
    })
}

/// Minimum co-ports of the constants and enumerations these headers name, owned by other units.
pub mod coports {
    /// Minimum type co-port of `include/tool/arc_draw_mode.h`, owned by
    /// `include.tool.application.ui.p001`. Scoped enum: all underlying int values are valid.
    /// IncrementArcDrawMode belongs to its owner and is not implemented here.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct ArcDrawMode(pub i32);

    impl ArcDrawMode {
        pub const CENTER_START_END: Self = Self(0);
        pub const START_END_MID: Self = Self(1);
        pub const START_END_CENTER: Self = Self(2);
        pub const TANGENT: Self = Self(3);
        pub const START_DIR_END: Self = Self(4);
    }
    /// `GAL_LAYER_ID::LAYER_SELECT_OVERLAY` (`include/layer_ids.h`, unit
    /// `include.application.ui.p009`): `GAL_LAYER_ID_START + 26`.
    pub const LAYER_SELECT_OVERLAY: i32 = 287;

    /// `GAL_LAYER_ID::LAYER_GP_OVERLAY` (`include/layer_ids.h`, unit
    /// `include.application.ui.p009`): `GAL_LAYER_ID_START + 25`.
    pub const LAYER_GP_OVERLAY: i32 = 286;

    /// `POINT_TYPE::PT_NONE` (`libs/kimath/include/geometry/point_types.h`, unit
    /// `libs.kimath.include.geometry.application.pure.p002`).
    pub use kicad_math::point_types::PT_NONE;

    /// `enum class EDA_UNITS` (`include/eda_units.h`, unit `include.application.pure.p002`).
    /// A scoped enumeration's underlying type is `int`, so it holds every `int`, named or not.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct EdaUnits(pub i32);

    impl EdaUnits {
        pub const INCH: Self = Self(0);
        pub const MM: Self = Self(1);
        pub const UNSCALED: Self = Self(2);
        pub const DEGREES: Self = Self(3);
        pub const PERCENT: Self = Self(4);
        pub const MILS: Self = Self(5);
        pub const UM: Self = Self(6);
        pub const CM: Self = Self(7);
        pub const FS: Self = Self(8);
        pub const PS: Self = Self(9);
        pub const PS_PER_INCH: Self = Self(10);
        pub const PS_PER_CM: Self = Self(11);
        pub const PS_PER_MM: Self = Self(12);
    }

    /// `enum class SELECTION_MODE` (`include/tool/selection_tool.h`, unit
    /// `include.tool.application.ui.p003`); a scoped enumeration, so every `int`.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct SelectionMode(pub i32);

    impl SelectionMode {
        pub const INSIDE_RECTANGLE: Self = Self(0);
        pub const TOUCHING_RECTANGLE: Self = Self(1);
        pub const INSIDE_LASSO: Self = Self(2);
        pub const TOUCHING_LASSO: Self = Self(3);
    }
}

/// The GAL calls a header body of this unit makes (`include/gal/graphics_abstraction_layer.h`,
/// unit `include.gal.application.ui.p002`), supplied by the host that owns the `GAL` the view
/// names. `GAL::SetLineWidth` and `GAL::DrawLine` are virtual.
pub trait PreviewGal {
    /// `SetLineWidth( float aLineWidth )`.
    fn set_line_width(&mut self, width: f32) -> PreviewResult<()>;
    /// `DrawLine( const VECTOR2D& aStartPoint, const VECTOR2D& aEndPoint )`.
    fn draw_line(
        &mut self,
        start: kicad_math::Vector2D,
        end: kicad_math::Vector2D,
    ) -> PreviewResult<()>;
}

#[cfg(test)]
mod pure_tests;
#[cfg(test)]
mod tests;
