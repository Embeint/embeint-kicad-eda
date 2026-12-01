// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/newstroke_font.h`: the stroke font glyph table.
//!
//! The header declares two `extern KICOMMON_API` objects. Both are defined in
//! `common/newstroke_font.cpp`, automatically converted font data split over the units
//! `common.application.pure.p002` to `common.application.pure.p034`. Generated data is never
//! hand-ported here: the table belongs to the unit where its definition begins
//! ([`COMMON_PURE_P002`], line 150) and the size to the unit holding its definition
//! ([`COMMON_PURE_P034`], line 65735).

use crate::{unported, Result, COMMON_PURE_P002, COMMON_PURE_P034};

/// `extern KICOMMON_API const char* const newstroke_font[]`: the strokes of each glyph.
pub fn newstroke_font() -> Result<&'static [&'static [u8]]> {
    // UNPORTED(common.application.pure.p002): newstroke_font
    unported("newstroke_font", COMMON_PURE_P002)
}

/// `extern KICOMMON_API const int newstroke_font_bufsize`: the number of entries of
/// `newstroke_font`.
pub fn newstroke_font_bufsize() -> Result<i32> {
    // UNPORTED(common.application.pure.p034): newstroke_font_bufsize
    unported("newstroke_font_bufsize", COMMON_PURE_P034)
}
