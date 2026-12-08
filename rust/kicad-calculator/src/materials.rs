// SPDX-License-Identifier: GPL-3.0-or-later
//! Calculator material catalogs and `findMatch`, with actual wx numeric calls supplied by a host.
extern crate alloc;
use alloc::vec::Vec;
use kicad_map_helpers::WxString;
pub const UNIT: &str = "pcb_calculator.application.thin.replacement.p001";
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Undefined(&'static str),
    Alloc,
    Unported {
        unit: &'static str,
        upstream: &'static str,
    },
}
pub type Result<T> = core::result::Result<T, Error>;
fn text(s: &str) -> Result<WxString> {
    let mut units = Vec::new();
    units.try_reserve(s.len()).map_err(|_| Error::Alloc)?;
    units.extend(s.chars().map(|c| c as i32));
    WxString::from_units(&units).map_err(|_| Error::Alloc)
}
fn replaced(s: &WxString, from: i32, to: i32) -> Result<WxString> {
    let mut units = Vec::new();
    units.try_reserve(s.len()).map_err(|_| Error::Alloc)?;
    units.extend(s.units().iter().map(|&c| if c == from { to } else { c }));
    WxString::from_units(&units).map_err(|_| Error::Alloc)
}
fn before_space(s: &WxString) -> Result<WxString> {
    let n = s.units().iter().position(|&c| c == 32).unwrap_or(s.len());
    WxString::from_units(s.units().get(..n).ok_or(Error::Alloc)?).map_err(|_| Error::Alloc)
}
/// The output of wxString::ToDouble is absent when no characters were consumed or
/// errno is ERANGE. A false success status can still assign a valid numeric prefix;
/// findMatch ignores that status, so the host returns the output rather than status.
pub trait MatchHost {
    fn decimal_separator(&mut self) -> Result<u8>;
    fn to_double(&mut self, text: &WxString) -> Result<Option<f64>>;
}
/// Preserve both passes, the empty sentinel, case-sensitive whole-string equality,
/// locale conversion order and caller-visible index mutation. No failed conversion
/// becomes zero: reject an indeterminate value only at its reached comparison.
pub fn find_match(
    list: &[WxString],
    value: &WxString,
    index: &mut i32,
    host: &mut dyn MatchHost,
) -> Result<bool> {
    *index = 0;
    let mut cvalue = replaced(value, 44, 46)?;
    for value in list {
        if value.is_empty() {
            break;
        }
        if replaced(&before_space(value)?, 44, 46)? == cvalue {
            return Ok(true);
        }
        *index = index
            .checked_add(1)
            .ok_or(Error::Undefined("match index overflow"))?;
    }
    let decimal = host.decimal_separator()?;
    if decimal == b',' {
        cvalue = replaced(&cvalue, 46, 44)?;
    }
    let current = host.to_double(&cvalue)?;
    *index = 0;
    for value in list {
        if value.is_empty() {
            break;
        }
        let mut token = before_space(value)?;
        if decimal == b',' {
            token = replaced(&token, 46, 44)?;
        }
        let converted = host.to_double(&token)?;
        let current = current.ok_or(Error::Undefined("indeterminate match value"))?;
        let converted = converted.ok_or(Error::Undefined("indeterminate list value"))?;
        if current == converted {
            return Ok(true);
        }
        *index = index
            .checked_add(1)
            .ok_or(Error::Undefined("match index overflow"))?;
    }
    Ok(false)
}

/// `StandardRelativeDielectricConstantList()`: preserve literal spelling, tabs, and source order.
pub fn standard_relative_dielectric_constant_list() -> Result<Vec<WxString>> {
    let values: &[&str] = &[
        "4.5 \tFR4",
        "3.67 \tIsola FR408",
        "4.04 \tIsola 370HR",
        "3.55 \tRogers RO4003C",
        "3.66 \tRogers R4350B",
        "9.8 \talumina (Al2O3)",
        "3.78 \tfused quartz",
        "3.38 \tRO4003",
        "2.2 \tRT/duroid 5880",
        "10.2 \tRT/duroid 6010LM",
        "2.1 \tteflon (PTFE)",
        "4.0 \tPVC",
        "2.3 \tPE",
        "6.6 \tberyllia (BeO)",
        "8.7 \taluminum nitride",
        "11.9 \tsilicon",
        "12.9 \tGaAs",
    ];
    let mut out = Vec::new();
    out.try_reserve(values.len()).map_err(|_| Error::Alloc)?;
    for value in values {
        out.push(text(value)?);
    }
    Ok(out)
}

/// `StandardLossTangentList()`: preserve literal spelling, tabs, and source order.
pub fn standard_loss_tangent_list() -> Result<Vec<WxString>> {
    let values: &[&str] = &[
        "0.02 \tFR4 @ 1GHz",
        "0.012 \tIsola FR408 @ 2 GHz",
        "0.021 \tIsola 370HR @ 2 GHz",
        "0.0027 \tRogers RO4003C @ 10 GHz",
        "0.0021 \tRogers RO4003C @ 2.5 GHz",
        "0.0037 \tRogers RO4350B @ 10 GHz",
        "0.0031 \tRogers RO4350B @ 2.5 GHz",
        "3e-4 \tberyllia @ 10GHz",
        "2e-4 \taluminia (Al2O3) @ 10GHz",
        "1e-4 \tfused quartz @ 10GHz",
        "0.002 \tRO4003 @ 10GHz",
        "9e-4 \tRT/duroid 5880 @ 10GHz",
        "2e-4 \tteflon (PTFE) @ 1MHz",
        "0.05 \tPVC @ 1MHz",
        "2e-4 \tPE @ 1MHz",
        "0.001 \taluminum nitride @ 10GHz",
        "0.015 \tsilicon @ 10GHz",
        "0.002 \tGaAs @ 10GHz",
    ];
    let mut out = Vec::new();
    out.try_reserve(values.len()).map_err(|_| Error::Alloc)?;
    for value in values {
        out.push(text(value)?);
    }
    Ok(out)
}

/// `StandardResistivityList()`: preserve literal spelling, tabs, and source order.
pub fn standard_resistivity_list() -> Result<Vec<WxString>> {
    let values: &[&str] = &[
        "2.4e-8 \tgold",
        "1.72e-8 \tcopper",
        "1.62e-8 \tsilver",
        "12.4e-8 \ttin",
        "10.5e-8 \tplatinum",
        "2.62e-8 \taluminum",
        "6.9e-8 \tnickel",
        "3.9e-8 \tbrass (66Cu 34Zn)",
        "9.71e-8 \tiron",
        "6.0e-8 \tzinc",
    ];
    let mut out = Vec::new();
    out.try_reserve(values.len()).map_err(|_| Error::Alloc)?;
    for value in values {
        out.push(text(value)?);
    }
    Ok(out)
}

/// `StandardCableConductorList()`: preserve literal spelling, tabs, and source order.
pub fn standard_cable_conductor_list() -> Result<Vec<WxString>> {
    let values: &[&str] = &[
        "1.72e-8 \tCu, Copper",
        "2.62e-8 \tAl, Aluminum",
        "100e-8 \tNiCr, Nichrome",
        "9.71e-8 \tFe, Iron",
        "5.6e-8 \tW, Tungsten",
    ];
    let mut out = Vec::new();
    out.try_reserve(values.len()).map_err(|_| Error::Alloc)?;
    for value in values {
        out.push(text(value)?);
    }
    Ok(out)
}

/// `StandardCableTempCoefList()`: preserve literal spelling, tabs, and source order.
pub fn standard_cable_temp_coef_list() -> Result<Vec<WxString>> {
    let values: &[&str] = &[
        "3.93e-3 \tCu, Copper",
        "4.29e-3 \tAl, Aluminum",
        "0.4e-3 \tNiCr, Nichrome",
        "5e-3 \tFe, Iron",
        "4.5e-3 \tW, Tungsten",
    ];
    let mut out = Vec::new();
    out.try_reserve(values.len()).map_err(|_| Error::Alloc)?;
    for value in values {
        out.push(text(value)?);
    }
    Ok(out)
}

/// Source-created transmission-line identity. Construction belongs to the UI unit;
/// private list state cannot be invented by callers of these three header methods.
pub struct TranslineIdent<'a, P> {
    parameters: Vec<Option<&'a P>>,
}
impl<'a, P> TranslineIdent<'a, P> {
    pub fn new(_kind: u32) -> Result<Self> {
        // UNPORTED(pcb_calculator.application.ui.p001): TRANSLINE_IDENT::TRANSLINE_IDENT
        Err(Error::Unported {
            unit: "pcb_calculator.application.ui.p001",
            upstream: "TRANSLINE_IDENT::TRANSLINE_IDENT",
        })
    }
    pub fn add_prm(&mut self, parameter: Option<&'a P>) -> Result<()> {
        self.parameters.try_reserve(1).map_err(|_| Error::Alloc)?;
        self.parameters.push(parameter);
        Ok(())
    }
    pub fn get_prm(&self, index: u32) -> Option<&'a P> {
        self.parameters.get(index as usize).copied().flatten()
    }
    pub fn get_prms_count(&self) -> u32 {
        self.parameters.len() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// This checks the three header continuations on isolated supplied list state,
    /// not the unavailable source constructor or a successful native object.
    #[test]
    fn parameter_list_keeps_nulls_and_borrowed_aliases() -> Result<()> {
        let parameter = 17;
        let mut value = TranslineIdent {
            parameters: Vec::new(),
        };
        value.add_prm(Some(&parameter))?;
        value.add_prm(None)?;
        value.add_prm(Some(&parameter))?;
        assert_eq!(value.get_prms_count(), 3);
        assert!(value
            .get_prm(0)
            .is_some_and(|p| core::ptr::eq(p, &parameter)));
        assert!(value
            .get_prm(2)
            .is_some_and(|p| core::ptr::eq(p, &parameter)));
        assert!(value.get_prm(1).is_none());
        assert!(value.get_prm(u32::MAX).is_none());
        Ok(())
    }
}
