// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2023 Mike Williams <mike@mikebwilliams.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]
//! `common/settings/bom_settings.cpp`, on canonical strings/serializers and the
//! host's nlohmann value operations. Standard allocation traces remain host work.
extern crate alloc;
use alloc::vec::Vec;
use kicad_core_json::{AdlSerializer, NlohmannJson, SerializerError};
use kicad_font::wx_conv::OnAssert;
use kicad_map_helpers::wx_string::{WxError, WxString};
pub const UNIT: &str = "common.settings.application.thin.replacement.p001";
pub const HEADER_UNIT: &str = "include.settings.application.pure.p001";

/// Exactly the additional library primitives used by the BOM source. The host
/// supplies nlohmann's operations/errors; BOM conversion/mutation stays here.
pub trait BomJson: NlohmannJson + Default + Sized {
    fn at(&self, key: &str) -> Result<&Self, Self::Error>;
    /// `value(key,default)` first requires an object, then tests for the key.
    fn value_member(&self, key: &str) -> Result<Option<&Self>, Self::Error>;
    fn get_array(&self) -> Result<&[Self], Self::Error>;
    fn get_bool(&self) -> Result<bool, Self::Error>;
    fn bool_value(value: bool) -> Self;
    fn string_equals(&self, bytes: &[u8]) -> bool;
    fn object<const N: usize>(fields: [(&'static str, Self); N]) -> Result<Self, Self::Error>;
    fn array(values: Vec<Self>) -> Result<Self, Self::Error>;
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FilterScope(pub i32);
impl FilterScope {
    pub const REFERENCE: Self = Self(0);
    pub const VISIBLE: Self = Self(1);
    pub const ALL: Self = Self(2);
    pub fn from_json<J: BomJson>(j: &J) -> Self {
        if j.string_equals(b"reference") {
            Self::REFERENCE
        } else if j.string_equals(b"visible") {
            Self::VISIBLE
        } else if j.string_equals(b"all") {
            Self::ALL
        } else {
            Self::REFERENCE
        }
    }
    pub fn to_json<J: BomJson>(&self) -> Result<J, SerializerError<J::Error>> {
        let mut j = J::default();
        j.assign_c_string(match *self {
            Self::VISIBLE => b"visible",
            Self::ALL => b"all",
            _ => b"reference",
        })
        .map_err(SerializerError::Json)?;
        Ok(j)
    }
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct BomField {
    pub name: WxString,
    pub label: WxString,
    pub show: bool,
    pub group_by: bool,
}
#[derive(Debug, PartialEq, Eq)]
pub struct BomPreset {
    pub name: WxString,
    pub read_only: bool,
    pub fields_ordered: Vec<BomField>,
    pub sort_field: WxString,
    pub sort_asc: bool,
    pub filter_string: WxString,
    pub filter_scope: FilterScope,
    pub group_symbols: bool,
    pub exclude_dnp: bool,
    pub include_excluded_from_bom: bool,
}
impl Default for BomPreset {
    fn default() -> Self {
        Self {
            name: WxString::new(),
            read_only: false,
            fields_ordered: Vec::new(),
            sort_field: WxString::new(),
            sort_asc: true,
            filter_string: WxString::new(),
            filter_scope: FilterScope::REFERENCE,
            group_symbols: false,
            exclude_dnp: false,
            include_excluded_from_bom: false,
        }
    }
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct BomFormatPreset {
    pub name: WxString,
    pub read_only: bool,
    pub field_delimiter: WxString,
    pub string_delimiter: WxString,
    pub ref_delimiter: WxString,
    pub ref_range_delimiter: WxString,
    pub keep_tabs: bool,
    pub keep_line_breaks: bool,
    pub include_byte_order_mark: bool,
}
impl BomField {
    pub fn name_less(&self, rhs: &Self) -> bool {
        self.name < rhs.name
    }
}
impl BomPreset {
    pub fn name_less(&self, rhs: &Self) -> bool {
        self.name < rhs.name
    }
}
impl BomFormatPreset {
    pub fn name_less(&self, rhs: &Self) -> bool {
        self.name < rhs.name
    }
}

fn wx_json<J: BomJson>(
    value: &WxString,
    on_assert: &mut OnAssert<'_>,
) -> Result<J, SerializerError<J::Error>> {
    let mut out = J::default();
    WxString::to_json(&mut out, value, on_assert)?;
    Ok(out)
}
fn read_wx<J: BomJson>(
    j: &J,
    key: &str,
    out: &mut WxString,
) -> Result<(), SerializerError<J::Error>> {
    WxString::from_json(j.at(key).map_err(SerializerError::Json)?, out)
}
fn read_bool<J: BomJson>(j: &J, key: &str) -> Result<bool, SerializerError<J::Error>> {
    j.at(key)
        .and_then(J::get_bool)
        .map_err(SerializerError::Json)
}
fn value_bool<J: BomJson>(
    j: &J,
    key: &str,
    default: bool,
) -> Result<bool, SerializerError<J::Error>> {
    match j.value_member(key).map_err(SerializerError::Json)? {
        Some(value) => value.get_bool().map_err(SerializerError::Json),
        None => Ok(default),
    }
}
impl<J: BomJson> AdlSerializer<J> for BomField {
    fn to_json(
        j: &mut J,
        f: &Self,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), SerializerError<J::Error>> {
        let result = J::object([
            ("name", wx_json(&f.name, on_assert)?),
            ("label", wx_json(&f.label, on_assert)?),
            ("show", J::bool_value(f.show)),
            ("group_by", J::bool_value(f.group_by)),
        ])
        .map_err(SerializerError::Json)?;
        *j = result;
        Ok(())
    }
    fn from_json(j: &J, f: &mut Self) -> Result<(), SerializerError<J::Error>> {
        read_wx(j, "name", &mut f.name)?;
        read_wx(j, "label", &mut f.label)?;
        f.show = read_bool(j, "show")?;
        f.group_by = read_bool(j, "group_by")?;
        Ok(())
    }
}
impl<J: BomJson> AdlSerializer<J> for BomPreset {
    fn to_json(
        j: &mut J,
        p: &Self,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), SerializerError<J::Error>> {
        let name = wx_json(&p.name, on_assert)?;
        let mut fields = Vec::new();
        fields
            .try_reserve_exact(p.fields_ordered.len())
            .map_err(|_| SerializerError::Alloc {
                upstream: "std::vector",
            })?;
        for field in &p.fields_ordered {
            let mut value = J::default();
            BomField::to_json(&mut value, field, on_assert)?;
            fields.push(value);
        }
        let result = J::object([
            ("name", name),
            (
                "fields_ordered",
                J::array(fields).map_err(SerializerError::Json)?,
            ),
            ("sort_field", wx_json(&p.sort_field, on_assert)?),
            ("sort_asc", J::bool_value(p.sort_asc)),
            ("filter_string", wx_json(&p.filter_string, on_assert)?),
            ("filter_scope", p.filter_scope.to_json()?),
            ("group_symbols", J::bool_value(p.group_symbols)),
            ("exclude_dnp", J::bool_value(p.exclude_dnp)),
            (
                "include_excluded_from_bom",
                J::bool_value(p.include_excluded_from_bom),
            ),
        ])
        .map_err(SerializerError::Json)?;
        *j = result;
        Ok(())
    }
    fn from_json(j: &J, p: &mut Self) -> Result<(), SerializerError<J::Error>> {
        read_wx(j, "name", &mut p.name)?;
        let mut fields = Vec::new();
        if let Some(value) = j
            .value_member("fields_ordered")
            .map_err(SerializerError::Json)?
        {
            let values = value.get_array().map_err(SerializerError::Json)?;
            fields
                .try_reserve_exact(values.len())
                .map_err(|_| SerializerError::Alloc {
                    upstream: "std::vector",
                })?;
            for value in values {
                let mut field = BomField::default();
                BomField::from_json(value, &mut field)?;
                fields.push(field);
            }
        }
        p.fields_ordered = fields;
        read_wx(j, "sort_field", &mut p.sort_field)?;
        p.sort_asc = read_bool(j, "sort_asc")?;
        read_wx(j, "filter_string", &mut p.filter_string)?;
        p.filter_scope = match j
            .value_member("filter_scope")
            .map_err(SerializerError::Json)?
        {
            Some(v) => FilterScope::from_json(v),
            None => FilterScope::REFERENCE,
        };
        p.group_symbols = read_bool(j, "group_symbols")?;
        p.exclude_dnp = read_bool(j, "exclude_dnp")?;
        p.include_excluded_from_bom = value_bool(j, "include_excluded_from_bom", false)?;
        Ok(())
    }
}
impl<J: BomJson> AdlSerializer<J> for BomFormatPreset {
    fn to_json(
        j: &mut J,
        p: &Self,
        on_assert: &mut OnAssert<'_>,
    ) -> Result<(), SerializerError<J::Error>> {
        let result = J::object([
            ("name", wx_json(&p.name, on_assert)?),
            ("field_delimiter", wx_json(&p.field_delimiter, on_assert)?),
            ("string_delimiter", wx_json(&p.string_delimiter, on_assert)?),
            ("ref_delimiter", wx_json(&p.ref_delimiter, on_assert)?),
            (
                "ref_range_delimiter",
                wx_json(&p.ref_range_delimiter, on_assert)?,
            ),
            ("keep_tabs", J::bool_value(p.keep_tabs)),
            ("keep_line_breaks", J::bool_value(p.keep_line_breaks)),
            (
                "include_byte_order_mark",
                J::bool_value(p.include_byte_order_mark),
            ),
        ])
        .map_err(SerializerError::Json)?;
        *j = result;
        Ok(())
    }
    fn from_json(j: &J, p: &mut Self) -> Result<(), SerializerError<J::Error>> {
        read_wx(j, "name", &mut p.name)?;
        read_wx(j, "field_delimiter", &mut p.field_delimiter)?;
        read_wx(j, "string_delimiter", &mut p.string_delimiter)?;
        read_wx(j, "ref_delimiter", &mut p.ref_delimiter)?;
        read_wx(j, "ref_range_delimiter", &mut p.ref_range_delimiter)?;
        p.keep_tabs = read_bool(j, "keep_tabs")?;
        p.keep_line_breaks = read_bool(j, "keep_line_breaks")?;
        p.include_byte_order_mark = value_bool(j, "include_byte_order_mark", false)?;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AllocError {
    pub upstream: &'static str,
}
impl From<WxError> for AllocError {
    fn from(_: WxError) -> Self {
        Self {
            upstream: "wxString",
        }
    }
}
fn text(bytes: &[u8]) -> Result<WxString, AllocError> {
    let mut units = Vec::new();
    units
        .try_reserve_exact(bytes.len())
        .map_err(|_| AllocError {
            upstream: "wxString",
        })?;
    units.extend(bytes.iter().map(|b| i32::from(*b)));
    Ok(WxString::from_units(&units)?)
}
type FieldSpec = (&'static [u8], &'static [u8], bool, bool);
fn preset(
    name: &[u8],
    include_excluded: bool,
    spec: &[FieldSpec],
) -> Result<BomPreset, AllocError> {
    let mut p = BomPreset {
        name: text(name)?,
        read_only: true,
        sort_field: text(b"Reference")?,
        group_symbols: true,
        include_excluded_from_bom: include_excluded,
        ..BomPreset::default()
    };
    p.fields_ordered
        .try_reserve_exact(spec.len())
        .map_err(|_| AllocError {
            upstream: "std::vector",
        })?;
    for (name, label, show, group) in spec {
        p.fields_ordered.push(BomField {
            name: text(name)?,
            label: text(label)?,
            show: *show,
            group_by: *group,
        });
    }
    Ok(p)
}
impl BomPreset {
    pub fn default_editing() -> Result<Self, AllocError> {
        preset(
            b"Default Editing",
            true,
            &[
                (b"Reference", b"Reference", true, false),
                (b"${QUANTITY}", b"Qty", true, false),
                (b"Value", b"Value", true, true),
                (b"${DNP}", b"DNP", true, true),
                (b"${EXCLUDE_FROM_BOM}", b"Exclude from BOM", true, true),
                (b"${EXCLUDE_FROM_BOARD}", b"Exclude from Board", true, true),
                (
                    b"${EXCLUDE_FROM_SIM}",
                    b"Exclude from Simulation",
                    true,
                    true,
                ),
                (
                    b"${EXCLUDE_FROM_POS_FILES}",
                    b"Exclude from Position Files",
                    true,
                    true,
                ),
                (b"Footprint", b"Footprint", true, true),
                (b"Datasheet", b"Datasheet", true, false),
            ],
        )
    }
    pub fn grouped_by_value() -> Result<Self, AllocError> {
        preset(
            b"Grouped By Value",
            false,
            &[
                (b"Reference", b"Reference", true, false),
                (b"Value", b"Value", true, true),
                (b"Datasheet", b"Datasheet", true, false),
                (b"Footprint", b"Footprint", true, false),
                (b"${QUANTITY}", b"Qty", true, false),
                (b"${DNP}", b"DNP", true, true),
            ],
        )
    }
    pub fn grouped_by_value_footprint() -> Result<Self, AllocError> {
        preset(
            b"Grouped By Value and Footprint",
            false,
            &[
                (b"Reference", b"Reference", true, false),
                (b"Value", b"Value", true, true),
                (b"Datasheet", b"Datasheet", true, false),
                (b"Footprint", b"Footprint", true, true),
                (b"${QUANTITY}", b"Qty", true, false),
                (b"${DNP}", b"DNP", true, true),
            ],
        )
    }
    pub fn attributes() -> Result<Self, AllocError> {
        preset(
            b"Attributes",
            true,
            &[
                (b"Reference", b"Reference", true, false),
                (b"Value", b"Value", true, true),
                (b"Datasheet", b"Datasheet", false, false),
                (b"Footprint", b"Footprint", false, true),
                (b"${DNP}", b"Do Not Place", true, false),
                (b"${EXCLUDE_FROM_BOM}", b"Exclude from BOM", true, false),
                (b"${EXCLUDE_FROM_BOARD}", b"Exclude from Board", true, false),
                (
                    b"${EXCLUDE_FROM_SIM}",
                    b"Exclude from Simulation",
                    true,
                    false,
                ),
                (
                    b"${EXCLUDE_FROM_POS_FILES}",
                    b"Exclude from Position Files",
                    true,
                    false,
                ),
            ],
        )
    }
    pub fn built_in_presets() -> Result<Vec<Self>, AllocError> {
        let mut v = Vec::new();
        v.try_reserve_exact(4).map_err(|_| AllocError {
            upstream: "std::vector",
        })?;
        v.push(Self::default_editing()?);
        v.push(Self::grouped_by_value()?);
        v.push(Self::grouped_by_value_footprint()?);
        v.push(Self::attributes()?);
        Ok(v)
    }
}
fn format(name: &[u8], field: &[u8], string: &[u8]) -> Result<BomFormatPreset, AllocError> {
    Ok(BomFormatPreset {
        name: text(name)?,
        read_only: true,
        field_delimiter: text(field)?,
        string_delimiter: text(string)?,
        ref_delimiter: text(b",")?,
        ..BomFormatPreset::default()
    })
}
impl BomFormatPreset {
    pub fn csv() -> Result<Self, AllocError> {
        format(b"CSV", b",", b"\"")
    }
    pub fn tsv() -> Result<Self, AllocError> {
        format(b"TSV", b"\t", b"")
    }
    pub fn semicolons() -> Result<Self, AllocError> {
        format(b"Semicolons", b";", b"'")
    }
    pub fn built_in_presets() -> Result<Vec<Self>, AllocError> {
        let mut v = Vec::new();
        v.try_reserve_exact(3).map_err(|_| AllocError {
            upstream: "std::vector",
        })?;
        v.push(Self::csv()?);
        v.push(Self::tsv()?);
        v.push(Self::semicolons()?);
        Ok(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn name_order_is_not_full_record_order() -> Result<(), AllocError> {
        let a = BomField {
            name: text(b"A")?,
            show: true,
            ..BomField::default()
        };
        let b = BomField {
            name: text(b"A")?,
            ..BomField::default()
        };
        assert_ne!(a, b);
        assert!(!a.name_less(&b));
        assert!(!b.name_less(&a));
        Ok(())
    }
    #[test]
    fn built_in_order_and_flags() -> Result<(), AllocError> {
        let list = BomPreset::built_in_presets()?;
        assert_eq!(list.len(), 4);
        let edit = list.first().ok_or(AllocError { upstream: "test" })?;
        assert!(edit.read_only && edit.include_excluded_from_bom);
        assert_eq!(edit.fields_ordered.len(), 10);
        let formats = BomFormatPreset::built_in_presets()?;
        assert_eq!(formats.len(), 3);
        assert_eq!(
            formats
                .first()
                .ok_or(AllocError { upstream: "test" })?
                .string_delimiter
                .units(),
            &[34]
        );
        Ok(())
    }
}
