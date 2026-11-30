// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2018 CERN
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
// Author: Maciej Suminski <maciej.suminski@cern.ch>
//! `include/printout.h`: [`PrintoutSettings`] (`struct PRINTOUT_SETTINGS`), the parameters used
//! to print a drawing.
//!
//! `Save` and `Load` are `common/printout.cpp` ([`PRINTOUT_CPP_UNIT`]) and return
//! [`Error::Unported`]. The `APP_SETTINGS_BASE*` they take and the `COLOR_SETTINGS*` member are
//! host objects, which this module sees only as identity handles.

use crate::page_info::PageInfo;
use crate::{Error, Result, PRINTOUT_CPP_UNIT};

/// A non-null `COLOR_SETTINGS*` (`None` is `nullptr`). The settings object is a host object;
/// the struct only stores the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ColorSettingsHandle(pub u64);

/// An `APP_SETTINGS_BASE*` passed to `Save` or `Load`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AppSettingsHandle(pub u64);

/// `struct PRINTOUT_SETTINGS`. The `const PAGE_INFO& m_pageInfo` member is a borrow of the page
/// the settings were made for.
#[derive(Debug)]
pub struct PrintoutSettings<'a> {
    /// `m_scale`: printing scale.
    pub scale: f64,
    /// `m_titleBlock`: print the frame and title block.
    pub title_block: bool,
    /// `m_blackWhite`: print in black and white rather than colour.
    pub black_white: bool,
    /// `m_pageCount`: the number of pages to print.
    pub page_count: i32,
    /// `m_background`: print the background colour.
    pub background: bool,
    /// `m_pageInfo`.
    pub page_info: &'a PageInfo,
    /// `m_colorSettings`: the colour settings used for printing.
    pub color_settings: Option<ColorSettingsHandle>,
}

impl<'a> PrintoutSettings<'a> {
    /// `PRINTOUT_SETTINGS( const PAGE_INFO& aPageInfo )`: `m_pageInfo( aPageInfo )`, then
    /// `m_scale = 1.0`, `m_titleBlock = false`, `m_blackWhite = true`, `m_pageCount = 0`,
    /// `m_background = false` and `m_colorSettings = nullptr` in that order.
    pub fn new(page_info: &'a PageInfo) -> Self {
        Self {
            scale: 1.0,
            title_block: false,
            black_white: true,
            page_count: 0,
            background: false,
            page_info,
            color_settings: None,
        }
    }

    /// `virtual void Save( APP_SETTINGS_BASE* aConfig )`. A subclass's override belongs to the
    /// subclass's unit.
    pub fn save(&self, _config: Option<AppSettingsHandle>) -> Result<()> {
        // UNPORTED(common.application.ui.p030): PRINTOUT_SETTINGS::Save
        Err(Error::Unported {
            upstream: "PRINTOUT_SETTINGS::Save",
            unit: PRINTOUT_CPP_UNIT,
        })
    }

    /// `virtual void Load( APP_SETTINGS_BASE* aConfig )`.
    pub fn load(&mut self, _config: Option<AppSettingsHandle>) -> Result<()> {
        // UNPORTED(common.application.ui.p030): PRINTOUT_SETTINGS::Load
        Err(Error::Unported {
            upstream: "PRINTOUT_SETTINGS::Load",
            unit: PRINTOUT_CPP_UNIT,
        })
    }

    /// `bool PrintBorderAndTitleBlock() const`: `m_titleBlock`.
    pub fn print_border_and_title_block(&self) -> bool {
        self.title_block
    }
}

// `virtual ~PRINTOUT_SETTINGS()` has an empty body: dropping the struct releases nothing it
// owns (the page and the colour settings are borrowed or host objects).
