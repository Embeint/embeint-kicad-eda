// SPDX-License-Identifier: GPL-3.0-or-later
//! Opaque placeholders for C++ types that appear only in the signatures of deferred plotter
//! members and that no accepted unit ports yet.
//!
//! Each placeholder has a private field and no constructor, so no value of it exists and the
//! methods taking one cannot be called until the owning unit ports the type and replaces the
//! placeholder (an intentional signature change). They carry no behaviour and fake no result:
//! they only let [`crate::plotter::Plotter`] and the format plotters declare their complete C++
//! interface now.

use core::marker::PhantomData;

macro_rules! placeholder {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug)]
        pub struct $name {
            _unported: PhantomData<()>,
        }
    };
}

placeholder!(
    /// `EDA_SHAPE` (`include/eda_shape.h`), taken by `PLOTTER::ThickArc( const EDA_SHAPE&, ... )`.
    EdaShape
);
placeholder!(
    /// `SHAPE_POLY_SET` (`libs/kimath/include/geometry/shape_poly_set.h`).
    ShapePolySet
);
placeholder!(
    /// `wxImage`, taken by `PLOTTER::PlotImage`.
    WxImage
);
placeholder!(
    /// `TEXT_ATTRIBUTES` (`include/font/text_attributes.h`), taken by `PLOTTER::PlotText`.
    TextAttributes
);
placeholder!(
    /// `KIFONT::METRICS` (`include/font/font.h`), taken by `PLOTTER::Text` and `PlotText`.
    Metrics
);
placeholder!(
    /// `TITLE_BLOCK` (`include/title_block.h`), taken by `PlotDrawingSheet`.
    TitleBlock
);
placeholder!(
    /// `GBR_METADATA` (`include/gbr_metadata.h`), taken by the Gerber region helpers.
    GbrMetadata
);
placeholder!(
    /// `GBR_NETLIST_METADATA` (`include/gbr_netlist_metadata.h`), taken by
    /// `GERBER_PLOTTER::formatNetAttribute`.
    GbrNetlistMetadata
);
placeholder!(
    /// `APERTURE` (`include/plotters/gbr_plotter_apertures.h`, unit
    /// `include.plotters.application.pure.p001`), the element of `GERBER_PLOTTER::m_apertures`.
    Aperture
);
placeholder!(
    /// `APER_MACRO_FREEPOLY` (`include/plotters/gbr_plotter_aperture_macros.h`, unit
    /// `include.plotters.application.pure.p001`), the element of
    /// `APER_MACRO_FREEPOLY_LIST::m_AMList`.
    AperMacroFreepoly
);

/// `APERTURE::APERTURE_TYPE` (`include/plotters/gbr_plotter_apertures.h`), an unscoped
/// enumeration, as its value; the enumerator names are left to unit
/// `include.plotters.application.pure.p001`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApertureType(pub i32);

/// `APER_MACRO_FREEPOLY_LIST` (`include/plotters/gbr_plotter_aperture_macros.h`): its only
/// member, `std::vector<APER_MACRO_FREEPOLY> m_AMList`, so a Gerber plotter can hold the empty
/// list its implicit default constructor builds. Its members belong to unit
/// `include.plotters.application.pure.p001`.
#[derive(Debug, Default)]
pub struct AperMacroFreepolyList {
    /// `m_AMList`.
    pub am_list: alloc::vec::Vec<AperMacroFreepoly>,
}
