// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/gal/gal_print.h` (unit `include.gal.application.pure.p001`): the printing context
//! and the GAL wrapper that prints.
//!
//! Both classes are abstract with empty virtual destructors: their pure virtual members are the
//! [`PrintContext`] and [`GalPrint`] traits, and dropping a boxed implementation runs its own
//! destructor, as `delete` through a base pointer does. `GAL_PRINT::Create` is defined in
//! `common/gal/cairo/cairo_print.cpp` (unit `common.gal.cairo.application.ui.p003`).

use alloc::boxed::Box;

use kicad_math::Vector2D;

use crate::gal_display_options::GalDisplayOptions;
use crate::headers::{unported, HeaderResult, CAIRO_PRINT_UNIT};

/// The identity of a host `GAL` (the value of a non-null `GAL*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GalId(pub u64);

/// The identity of a host `wxDC` (the value of a non-null `wxDC*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WxDcId(pub u64);

/// `KIGFX::PRINT_CONTEXT`.
pub trait PrintContext {
    /// `GetNativeDPI() const`.
    fn get_native_dpi(&self) -> f64;

    /// `HasNativeLandscapeRotation() const`.
    fn has_native_landscape_rotation(&self) -> bool;
}

/// `KIGFX::GAL_PRINT`: a wrapper around GAL providing what printing needs.
pub trait GalPrint {
    /// `GetGAL()`: the wrapped GAL, `None` for `nullptr`.
    fn get_gal(&mut self) -> Option<GalId>;

    /// `GetPrintCtx() const`: the printing context, `None` for `nullptr`.
    fn get_print_ctx(&self) -> Option<&dyn PrintContext>;

    /// `SetNativePaperSize( aSize, aRotateIfLandscape )`: the printing sheet size in inches,
    /// and whether the platform requires a 90 degree rotation to print in landscape.
    fn set_native_paper_size(&mut self, size: &Vector2D, rotate_if_landscape: bool);

    /// `SetSheetSize( aSize )`: the schematic sheet size in inches.
    fn set_sheet_size(&mut self, size: &Vector2D);
}

/// `GAL_PRINT::Create( aOptions, aDC )`, `None` standing for a null `aDC`.
///
/// # Errors
/// [`crate::HeaderError::Unported`]: defined in `common/gal/cairo/cairo_print.cpp`.
pub fn create_gal_print(
    _options: &mut GalDisplayOptions,
    _dc: Option<WxDcId>,
) -> HeaderResult<Box<dyn GalPrint>> {
    // UNPORTED(common.gal.cairo.application.ui.p003): KIGFX::GAL_PRINT::Create
    unported("KIGFX::GAL_PRINT::Create", CAIRO_PRINT_UNIT)
}
