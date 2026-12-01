// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/gal_display_options_common.h`: `GAL_DISPLAY_OPTIONS_IMPL`, the application
//! `GAL_DISPLAY_OPTIONS` that reads and writes the GAL settings. The header has no inline
//! body: the constructor and every member function are defined in
//! `common/gal_display_options_common.cpp` ([`GAL_DISPLAY_OPTIONS_COMMON_UNIT`]).

use kicad_gal::gal_display_options::GalDisplayOptions;

use crate::{unported, Result, GAL_DISPLAY_OPTIONS_COMMON_UNIT};

/// `GAL_DISPLAY_OPTIONS_IMPL : public KIGFX::GAL_DISPLAY_OPTIONS`. `D` is the host's
/// `DPI_SCALING_COMMON` (`include/dpi_scaling_common.h`), `C` its `COMMON_SETTINGS`, `W` its
/// `WINDOW_SETTINGS` and `X` its `wxWindow`.
#[derive(Debug)]
pub struct GalDisplayOptionsImpl<D> {
    /// The `KIGFX::GAL_DISPLAY_OPTIONS` base.
    pub base: GalDisplayOptions,
    /// `m_dpi`.
    pub m_dpi: D,
}

impl<D> GalDisplayOptionsImpl<D> {
    /// `GAL_DISPLAY_OPTIONS_IMPL()`.
    pub fn new() -> Result<Self> {
        // UNPORTED(common.application.ui.p020): GAL_DISPLAY_OPTIONS_IMPL::GAL_DISPLAY_OPTIONS_IMPL
        unported(
            "GAL_DISPLAY_OPTIONS_IMPL::GAL_DISPLAY_OPTIONS_IMPL",
            GAL_DISPLAY_OPTIONS_COMMON_UNIT,
        )
    }

    /// `void ReadWindowSettings( WINDOW_SETTINGS& aCfg )`.
    pub fn read_window_settings<W: ?Sized>(&mut self, _cfg: &mut W) -> Result<()> {
        // UNPORTED(common.application.ui.p020): GAL_DISPLAY_OPTIONS_IMPL::ReadWindowSettings
        unported(
            "GAL_DISPLAY_OPTIONS_IMPL::ReadWindowSettings",
            GAL_DISPLAY_OPTIONS_COMMON_UNIT,
        )
    }

    /// `void ReadCommonConfig( COMMON_SETTINGS& aCommonSettings, wxWindow* aWindow )`.
    pub fn read_common_config<C: ?Sized, X: ?Sized>(
        &mut self,
        _common_settings: &mut C,
        _window: Option<&mut X>,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p020): GAL_DISPLAY_OPTIONS_IMPL::ReadCommonConfig
        unported(
            "GAL_DISPLAY_OPTIONS_IMPL::ReadCommonConfig",
            GAL_DISPLAY_OPTIONS_COMMON_UNIT,
        )
    }

    /// `void ReadConfig( COMMON_SETTINGS& aCommonConfig, WINDOW_SETTINGS& aWindowConfig,
    /// wxWindow* aWindow )`.
    pub fn read_config<C: ?Sized, W: ?Sized, X: ?Sized>(
        &mut self,
        _common_config: &mut C,
        _window_config: &mut W,
        _window: Option<&mut X>,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p020): GAL_DISPLAY_OPTIONS_IMPL::ReadConfig
        unported(
            "GAL_DISPLAY_OPTIONS_IMPL::ReadConfig",
            GAL_DISPLAY_OPTIONS_COMMON_UNIT,
        )
    }

    /// `void WriteConfig( WINDOW_SETTINGS& aCfg )`.
    pub fn write_config<W: ?Sized>(&mut self, _cfg: &mut W) -> Result<()> {
        // UNPORTED(common.application.ui.p020): GAL_DISPLAY_OPTIONS_IMPL::WriteConfig
        unported(
            "GAL_DISPLAY_OPTIONS_IMPL::WriteConfig",
            GAL_DISPLAY_OPTIONS_COMMON_UNIT,
        )
    }

    /// `void UpdateScaleFactor()`.
    pub fn update_scale_factor(&mut self) -> Result<()> {
        // UNPORTED(common.application.ui.p020): GAL_DISPLAY_OPTIONS_IMPL::UpdateScaleFactor
        unported(
            "GAL_DISPLAY_OPTIONS_IMPL::UpdateScaleFactor",
            GAL_DISPLAY_OPTIONS_COMMON_UNIT,
        )
    }
}
