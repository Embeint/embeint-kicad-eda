// SPDX-License-Identifier: GPL-3.0-or-later
//! The executable name constants of `common/executable_names.cpp`.
//!
//! The source defines six `const wxString` globals, each from a `wxS()` wide literal, and
//! chooses the literals with `#ifdef __WINDOWS__` (wxWidgets defines `__WINDOWS__` for
//! the MSW port). The port names the configuration explicitly ([`ExecutableConfig`]);
//! a host picks the one its build target corresponds to. Every literal is ASCII, so the
//! `wchar_t` units are the same on the 32-bit (Linux) and 16-bit (Windows) `wchar_t`
//! builds.

use alloc::vec::Vec;
use kicad_map_helpers::{WChar, WxError, WxString};

/// The preprocessor configuration of `executable_names.cpp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExecutableConfig {
    /// `__WINDOWS__` defined: every name ends in `.exe`.
    Windows,
    /// `__WINDOWS__` not defined (every other build, the Linux reference included).
    Other,
}

/// One of the six constants, in the source's declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Executable {
    /// `CVPCB_EXE`.
    Cvpcb,
    /// `PCBNEW_EXE`.
    Pcbnew,
    /// `EESCHEMA_EXE`.
    Eeschema,
    /// `GERBVIEW_EXE`.
    Gerbview,
    /// `PCB_CALCULATOR_EXE`.
    PcbCalculator,
    /// `PL_EDITOR_EXE`.
    PlEditor,
}

impl Executable {
    /// The six constants in declaration (and static initialisation) order.
    pub const ALL: [Self; 6] = [
        Self::Cvpcb,
        Self::Pcbnew,
        Self::Eeschema,
        Self::Gerbview,
        Self::PcbCalculator,
        Self::PlEditor,
    ];

    /// The C++ identifier of the constant.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Cvpcb => "CVPCB_EXE",
            Self::Pcbnew => "PCBNEW_EXE",
            Self::Eeschema => "EESCHEMA_EXE",
            Self::Gerbview => "GERBVIEW_EXE",
            Self::PcbCalculator => "PCB_CALCULATOR_EXE",
            Self::PlEditor => "PL_EDITOR_EXE",
        }
    }

    /// The `wxS()` literal the constant is constructed from in `config`.
    #[must_use]
    pub const fn literal(self, config: ExecutableConfig) -> &'static str {
        match (config, self) {
            (ExecutableConfig::Windows, Self::Cvpcb) => "cvpcb.exe",
            (ExecutableConfig::Windows, Self::Pcbnew) => "pcbnew.exe",
            (ExecutableConfig::Windows, Self::Eeschema) => "eeschema.exe",
            (ExecutableConfig::Windows, Self::Gerbview) => "gerbview.exe",
            (ExecutableConfig::Windows, Self::PcbCalculator) => "pcb_calculator.exe",
            (ExecutableConfig::Windows, Self::PlEditor) => "pl_editor.exe",
            (ExecutableConfig::Other, Self::Cvpcb) => "cvpcb",
            (ExecutableConfig::Other, Self::Pcbnew) => "pcbnew",
            (ExecutableConfig::Other, Self::Eeschema) => "eeschema",
            (ExecutableConfig::Other, Self::Gerbview) => "gerbview",
            (ExecutableConfig::Other, Self::PcbCalculator) => "pcb_calculator",
            (ExecutableConfig::Other, Self::PlEditor) => "pl_editor",
        }
    }

    /// `const wxString NAME( wxS( "..." ) )`: the constant's value, built from the wide
    /// literal's units. A refused allocation is the reference's `std::bad_alloc`.
    pub fn wx_string(self, config: ExecutableConfig) -> Result<WxString, WxError> {
        let literal = self.literal(config).as_bytes();
        let mut units = Vec::new();
        units
            .try_reserve_exact(literal.len())
            .map_err(|_| WxError::Alloc {
                requested: literal.len(),
            })?;
        // Every literal is ASCII: one wide unit per byte.
        units.extend(literal.iter().map(|byte| WChar::from(*byte)));
        WxString::from_units(&units)
    }
}

/// The six globals of one configuration, constructed in declaration order as static
/// initialisation does.
#[derive(Debug, PartialEq, Eq)]
pub struct ExecutableNames {
    /// `CVPCB_EXE`.
    pub cvpcb: WxString,
    /// `PCBNEW_EXE`.
    pub pcbnew: WxString,
    /// `EESCHEMA_EXE`.
    pub eeschema: WxString,
    /// `GERBVIEW_EXE`.
    pub gerbview: WxString,
    /// `PCB_CALCULATOR_EXE`.
    pub pcb_calculator: WxString,
    /// `PL_EDITOR_EXE`.
    pub pl_editor: WxString,
}

impl ExecutableNames {
    /// The globals of `config`, in declaration order.
    pub fn new(config: ExecutableConfig) -> Result<Self, WxError> {
        Ok(Self {
            cvpcb: Executable::Cvpcb.wx_string(config)?,
            pcbnew: Executable::Pcbnew.wx_string(config)?,
            eeschema: Executable::Eeschema.wx_string(config)?,
            gerbview: Executable::Gerbview.wx_string(config)?,
            pcb_calculator: Executable::PcbCalculator.wx_string(config)?,
            pl_editor: Executable::PlEditor.wx_string(config)?,
        })
    }

    /// The value of one constant.
    #[must_use]
    pub const fn get(&self, executable: Executable) -> &WxString {
        match executable {
            Executable::Cvpcb => &self.cvpcb,
            Executable::Pcbnew => &self.pcbnew,
            Executable::Eeschema => &self.eeschema,
            Executable::Gerbview => &self.gerbview,
            Executable::PcbCalculator => &self.pcb_calculator,
            Executable::PlEditor => &self.pl_editor,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_are_the_literals() -> Result<(), WxError> {
        for config in [ExecutableConfig::Windows, ExecutableConfig::Other] {
            let names = ExecutableNames::new(config)?;
            for exe in Executable::ALL {
                let expected: Vec<WChar> = exe.literal(config).bytes().map(WChar::from).collect();
                assert_eq!(names.get(exe).units(), expected.as_slice());
            }
        }
        assert_eq!(
            Executable::PcbCalculator.literal(ExecutableConfig::Windows),
            "pcb_calculator.exe"
        );
        Ok(())
    }
}
