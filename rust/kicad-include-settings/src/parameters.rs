// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2020 Jon Evans <jon@craftyjon.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Minimum co-port of `PARAM_BASE` from `include/settings/parameters.h` (unit
//! [`PARAMETERS_H_UNIT`]): the layout and the inline constructor `COLOR_MAP_PARAM` derives from
//! and calls. The rest of the header (`GetJsonPath`, `ClearUnknownKeys`, `SetClearUnknownKeys`,
//! the `PARAM` templates and their subclasses) belongs to that unit; this co-port is recorded in
//! its record's notes.

use crate::{std_string, Result, StdString};

#[cfg(doc)]
use crate::PARAMETERS_H_UNIT;

/// `class PARAM_BASE`'s members. Its virtual functions are pure except the defaulted destructor;
/// each subclass ports its overrides.
#[derive(Debug, PartialEq, Eq)]
pub struct ParamBase {
    /// `m_path`: address of the param in the json files.
    pub path: StdString,
    /// `m_readOnly`: indicates the param pointer should never be overwritten.
    pub read_only: bool,
    /// `m_clearUnknownKeys`: keys should be cleared from source rather than merged.
    pub clear_unknown_keys: bool,
}

impl ParamBase {
    /// `PARAM_BASE( std::string aJsonPath, bool aReadOnly )`: `m_path( std::move( aJsonPath ) )`,
    /// `m_readOnly( aReadOnly )`, `m_clearUnknownKeys( false )`. The by-value parameter is a copy
    /// of the caller's string.
    pub fn new(json_path: &[u8], read_only: bool) -> Result<Self> {
        Ok(Self {
            path: std_string(json_path)?,
            read_only,
            clear_unknown_keys: false,
        })
    }
}
