// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Complete PADS attribute mapping and unit conversion at the recorded KiCad pin.
//! Strings are arbitrary bytes, like std::string. Lowercasing follows the oracle's
//! initial C locale; no Unicode folding or trimming occurs.
use alloc::vec::Vec;

pub const UNIT: &str = "common.io.pads.application.pure.p001";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Alloc,
    /// C++ floating-to-int64 conversion has no defined result here.
    ConversionOutsideInt64,
}

fn copy(bytes: &[u8]) -> Result<Vec<u8>, Error> {
    let mut result = Vec::new();
    result.try_reserve(bytes.len()).map_err(|_| Error::Alloc)?;
    result.extend_from_slice(bytes);
    Ok(result)
}

fn normalize(name: &[u8]) -> Result<Vec<u8>, Error> {
    let mut result = copy(name)?;
    result.make_ascii_lowercase();
    Ok(result)
}

/// The private standard table cannot be changed by the source API. Custom entries
/// are kept in unsigned byte lexical order, matching std::map<std::string,...>.
#[derive(Debug, Default)]
pub struct AttributeMapper {
    custom: Vec<(Vec<u8>, Vec<u8>)>,
}

impl AttributeMapper {
    pub const FIELD_REFERENCE: &'static [u8] = b"Reference";
    pub const FIELD_VALUE: &'static [u8] = b"Value";
    pub const FIELD_FOOTPRINT: &'static [u8] = b"Footprint";
    pub const FIELD_DATASHEET: &'static [u8] = b"Datasheet";
    pub const FIELD_MPN: &'static [u8] = b"MPN";
    pub const FIELD_MANUFACTURER: &'static [u8] = b"Manufacturer";

    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_kicad_field_name(&self, name: &[u8]) -> Result<Vec<u8>, Error> {
        let normalized = normalize(name)?;
        if let Ok(index) = self
            .custom
            .binary_search_by(|(key, _)| key.cmp(&normalized))
        {
            if let Some((_, value)) = self.custom.get(index) {
                return copy(value);
            }
        }
        let field: &[u8] = match normalized.as_slice() {
            b"ref.des." | b"ref des" | b"ref-des" | b"refdes" | b"reference" => {
                Self::FIELD_REFERENCE
            }
            b"part type" | b"part-type" | b"parttype" | b"value" | b"part_type" => {
                Self::FIELD_VALUE
            }
            b"pcb decal" | b"pcb_decal" | b"decal" | b"footprint" | b"pattern" => {
                Self::FIELD_FOOTPRINT
            }
            b"datasheet" | b"data sheet" | b"spec" | b"specification" => Self::FIELD_DATASHEET,
            b"part number" | b"part_number" | b"partnumber" | b"pn" | b"mpn"
            | b"mfr part number" | b"mfr_part_number" => Self::FIELD_MPN,
            b"manufacturer" | b"mfr" | b"mfg" | b"vendor" => Self::FIELD_MANUFACTURER,
            _ => name,
        };
        copy(field)
    }

    pub fn is_reference_field(&self, name: &[u8]) -> Result<bool, Error> {
        Ok(self.get_kicad_field_name(name)? == Self::FIELD_REFERENCE)
    }
    pub fn is_value_field(&self, name: &[u8]) -> Result<bool, Error> {
        Ok(self.get_kicad_field_name(name)? == Self::FIELD_VALUE)
    }
    pub fn is_footprint_field(&self, name: &[u8]) -> Result<bool, Error> {
        Ok(self.get_kicad_field_name(name)? == Self::FIELD_FOOTPRINT)
    }
    pub fn is_standard_field(&self, name: &[u8]) -> Result<bool, Error> {
        Ok(self.is_reference_field(name)?
            || self.is_value_field(name)?
            || self.is_footprint_field(name)?)
    }
    pub fn add_mapping(&mut self, name: &[u8], field: &[u8]) -> Result<(), Error> {
        let key = normalize(name)?;
        let value = copy(field)?;
        match self.custom.binary_search_by(|(k, _)| k.cmp(&key)) {
            Ok(index) => {
                if let Some(entry) = self.custom.get_mut(index) {
                    entry.1 = value;
                }
            }
            Err(index) => {
                self.custom.try_reserve(1).map_err(|_| Error::Alloc)?;
                self.custom.insert(index, (key, value));
            }
        }
        Ok(())
    }
    pub fn get_mappings(&self) -> &[(Vec<u8>, Vec<u8>)] {
        &self.custom
    }
}

/// C++ enum class has the fixed underlying type int; unknown int32 values are
/// legal stores and take no branch in updateScaleFactor's switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitType(pub i32);
impl UnitType {
    pub const MILS: Self = Self(0);
    pub const METRIC: Self = Self(1);
    pub const INCHES: Self = Self(2);
}

#[derive(Debug)]
pub struct UnitConverter {
    unit_type: UnitType,
    scale_factor: f64,
    basic_mode: bool,
    basic_scale: f64,
    overrides: Vec<UnitType>,
}

impl Default for UnitConverter {
    fn default() -> Self {
        Self {
            unit_type: UnitType::MILS,
            scale_factor: Self::MILS_TO_NM,
            basic_mode: false,
            basic_scale: Self::BASIC_TO_NM,
            overrides: Vec::new(),
        }
    }
}

impl UnitConverter {
    pub const MILS_TO_NM: f64 = 25400.0;
    pub const MM_TO_NM: f64 = 1000000.0;
    pub const INCHES_TO_NM: f64 = 25400000.0;
    pub const BASIC_TO_NM: f64 = Self::MILS_TO_NM / 38100.0;
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set_base_units(&mut self, unit: UnitType) {
        self.unit_type = unit;
        self.update_scale_factor();
    }
    pub fn get_unit_type(&self) -> UnitType {
        self.unit_type
    }
    pub fn set_basic_units_mode(&mut self, enabled: bool) {
        self.basic_mode = enabled;
        self.update_scale_factor();
    }
    pub fn is_basic_units_mode(&self) -> bool {
        self.basic_mode
    }
    pub fn set_basic_units_scale(&mut self, scale: f64) {
        self.basic_scale = scale;
        if self.basic_mode {
            self.update_scale_factor();
        }
    }
    pub fn get_basic_units_scale(&self) -> f64 {
        self.basic_scale
    }
    pub fn has_unit_override(&self) -> bool {
        !self.overrides.is_empty()
    }
    pub fn get_override_depth(&self) -> usize {
        self.overrides.len()
    }

    pub fn parse_file_header(&mut self, header: &[u8]) -> bool {
        let has = |a: &[u8], b: &[u8]| {
            header.windows(a.len()).any(|s| s == a) || header.windows(b.len()).any(|s| s == b)
        };
        if has(b"BASIC", b"basic") {
            self.set_basic_units_mode(true);
            return true;
        }
        for (upper, lower, unit) in [
            (b"MILS".as_slice(), b"mils".as_slice(), UnitType::MILS),
            (b"METRIC".as_slice(), b"metric".as_slice(), UnitType::METRIC),
            (b"INCHES".as_slice(), b"inches".as_slice(), UnitType::INCHES),
        ] {
            if has(upper, lower) {
                self.set_basic_units_mode(false);
                self.set_base_units(unit);
                return true;
            }
        }
        false
    }
    pub fn parse_unit_code(code: &[u8]) -> Option<UnitType> {
        match code {
            b"M" | b"m" | b"D" | b"d" | b"MILS" | b"mils" | b"MIL" | b"mil" => Some(UnitType::MILS),
            b"MM" | b"mm" | b"METRIC" | b"metric" => Some(UnitType::METRIC),
            b"I" | b"i" | b"INCHES" | b"inches" | b"INCH" | b"inch" => Some(UnitType::INCHES),
            _ => None,
        }
    }
    pub fn push_unit_override(&mut self, code: &[u8]) -> Result<bool, Error> {
        let Some(unit) = Self::parse_unit_code(code) else {
            return Ok(false);
        };
        self.overrides.try_reserve(1).map_err(|_| Error::Alloc)?;
        self.overrides.push(unit);
        self.update_scale_factor();
        Ok(true)
    }
    pub fn pop_unit_override(&mut self) {
        if self.overrides.pop().is_some() {
            self.update_scale_factor();
        }
    }
    fn update_scale_factor(&mut self) {
        if self.basic_mode {
            self.scale_factor = self.basic_scale;
            return;
        }
        match self.overrides.last().copied().unwrap_or(self.unit_type) {
            UnitType::MILS => self.scale_factor = Self::MILS_TO_NM,
            UnitType::METRIC => self.scale_factor = Self::MM_TO_NM,
            UnitType::INCHES => self.scale_factor = Self::INCHES_TO_NM,
            _ => (),
        }
    }
    pub fn to_nanometers(&self, value: f64) -> Result<i64, Error> {
        let rounded = libm::round(value * self.scale_factor);
        // The upper bound is exclusive: i64::MAX rounds to +2^63 as double.
        if !(-9223372036854775808.0..9223372036854775808.0).contains(&rounded) {
            return Err(Error::ConversionOutsideInt64);
        }
        Ok(rounded as i64)
    }
    pub fn to_nanometers_size(&self, value: f64) -> Result<i64, Error> {
        self.to_nanometers(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returned_field_copy_survives_replacement_and_preserves_raw_bytes() -> Result<(), Error> {
        let mut m = AttributeMapper::new();
        m.add_mapping(b"REFDES", &[255, 0, 128])?;
        let saved = m.get_kicad_field_name(b"refdes")?;
        m.add_mapping(b"RefDes", b"Value")?;
        assert_eq!(saved, [255, 0, 128]);
        assert!(m.is_value_field(b"REFDES")?);
        assert!(!m.is_reference_field(b"refdes")?);
        assert_eq!(m.get_mappings().len(), 1);
        assert_eq!(m.get_kicad_field_name(b" RefDes ")?, b" RefDes ");
        Ok(())
    }
    #[test]
    fn basic_mode_hides_overrides_until_disabled() -> Result<(), Error> {
        let mut c = UnitConverter::new();
        c.push_unit_override(b"MM")?;
        c.set_basic_units_mode(true);
        c.set_basic_units_scale(3.0);
        c.push_unit_override(b"I")?;
        assert_eq!(c.to_nanometers(-0.5)?, -2);
        c.pop_unit_override();
        assert_eq!(c.to_nanometers(1.0)?, 3);
        c.set_base_units(UnitType::INCHES);
        c.set_basic_units_mode(false);
        assert_eq!(c.to_nanometers(1.0)?, 1000000);
        c.pop_unit_override();
        assert_eq!(c.to_nanometers(1.0)?, 25400000);
        Ok(())
    }
    #[test]
    fn unknown_fixed_int_enum_retains_previous_scale() -> Result<(), Error> {
        let mut c = UnitConverter::new();
        c.set_basic_units_scale(7.0);
        c.set_basic_units_mode(true);
        c.set_base_units(UnitType(i32::MIN));
        c.set_basic_units_mode(false);
        assert_eq!(c.get_unit_type(), UnitType(i32::MIN));
        assert_eq!(c.to_nanometers(1.0)?, 7);
        assert!(!c.parse_file_header(b"Metric"));
        assert!(c.parse_file_header(b"INCHES MILS"));
        assert_eq!(c.get_unit_type(), UnitType::MILS);
        Ok(())
    }
    #[test]
    fn conversion_int64_domain_and_latent_nonfinite_scale() -> Result<(), Error> {
        let mut c = UnitConverter::new();
        c.set_basic_units_scale(f64::from_bits(0xfff0_0000_0000_00bb));
        assert_eq!(c.get_basic_units_scale().to_bits(), 0xfff0_0000_0000_00bb);
        assert_eq!(c.to_nanometers(1.0)?, 25400);
        c.set_basic_units_mode(true);
        assert_eq!(c.to_nanometers(1.0), Err(Error::ConversionOutsideInt64));
        c.set_basic_units_scale(1.0);
        assert_eq!(c.to_nanometers(-9223372036854775808.0)?, i64::MIN);
        assert_eq!(
            c.to_nanometers(9223372036854775808.0),
            Err(Error::ConversionOutsideInt64)
        );
        assert_eq!(c.to_nanometers_size(-1.5)?, -2);
        Ok(())
    }
}

/// The three inline `pads_common.h` RELATED_FILES predicates, on canonical strings.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RelatedFiles {
    pub pcb_file: kicad_map_helpers::wx_string::WxString,
    pub schematic_file: kicad_map_helpers::wx_string::WxString,
}
impl RelatedFiles {
    pub fn has_pcb(&self) -> bool {
        !self.pcb_file.is_empty()
    }
    pub fn has_schematic(&self) -> bool {
        !self.schematic_file.is_empty()
    }
    pub fn has_both(&self) -> bool {
        self.has_pcb() && self.has_schematic()
    }
}
