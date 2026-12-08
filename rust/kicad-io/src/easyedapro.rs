// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2023 Alex Shvartzkop <dudesuchamazing@gmail.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! EasyEDA Pro canonical value declarations and source-owned JSON converters.
//! The JSON/wx operations are host primitives; conversion and mutation order live here.
use crate::easyeda::{EasyedaJson, Result, StringMap};
use alloc::vec::Vec;
use kicad_core_json::{AdlSerializer, SerializerError};
use kicad_map_helpers::wx_string::WxString;
use kicad_math::vector::Vector2;
pub type Position = Vector2<f64>;

pub const UNIT: &str = "common.io.easyedapro.application.thin.replacement.p001";
pub const HEADER_UNIT: &str = "common.io.easyedapro.application.pure.p001";
pub const SOURCE_UNIT: &str = "common.io.easyedapro.application.ui.p001";
pub const IMPORT_POURED: bool = true;
pub const IMPORT_POURED_ECOP: bool = false;

pub trait EasyedaProJson: EasyedaJson {
    fn at_index(&self, index: usize) -> core::result::Result<&Self, Self::Error>;
    fn value_member(&self, key: &str) -> core::result::Result<Option<&Self>, Self::Error>;
    fn is_boolean(&self) -> bool;
    fn get_bool(&self) -> core::result::Result<bool, Self::Error>;
    /// nlohmann's non-JSON-native `get<int>()` also accepts booleans.
    fn get_int(&self) -> core::result::Result<i32, Self::Error>;
    fn is_integer(&self) -> bool;
    fn append_i32(text: &mut WxString, value: i32) -> Result<(), Self>;
    /// Assignment from std::string uses explicit length and the initial C locale,
    /// unlike the JSON ADL wxString decoder (UTF-8, terminated at NUL).
    fn locale_string(bytes: &[u8]) -> Result<WxString, Self>;
}

/// Scoped enums have fixed int underlying types, including unnamed int32 values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymbolType(pub i32);
impl SymbolType {
    pub const NORMAL: Self = Self(2);
    pub const POWER_PORT: Self = Self(18);
    pub const NETPORT: Self = Self(19);
    pub const SHEET_SYMBOL: Self = Self(20);
    pub const SHORT: Self = Self(22);
}
impl Default for SymbolType {
    fn default() -> Self {
        Self::NORMAL
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FootprintType(pub i32);
impl FootprintType {
    pub const NORMAL: Self = Self(4);
}
impl Default for FootprintType {
    fn default() -> Self {
        Self::NORMAL
    }
}

#[derive(Debug, Default)]
pub struct SchAttr {
    pub id: WxString,
    pub parent_id: WxString,
    pub key: WxString,
    pub value: WxString,
    pub key_visible: bool,
    pub val_visible: bool,
    pub position: Option<Vector2<f64>>,
    pub rotation: f64,
    pub font_style: WxString,
}
#[derive(Debug, Default)]
pub struct PcbAttr {
    pub id: WxString,
    pub layer: i32,
    pub parent_id: WxString,
    pub text_origin: i32,
    pub position: Vector2<f64>,
    pub key: WxString,
    pub value: WxString,
    pub key_visible: bool,
    pub val_visible: bool,
    pub font_name: WxString,
    pub height: f64,
    pub stroke_width: f64,
    pub rotation: f64,
    pub inverted: i32,
}
#[derive(Debug, Default)]
pub struct SchComponent<J> {
    pub id: WxString,
    pub name: WxString,
    pub position: Vector2<f64>,
    pub rotation: f64,
    pub mirror: bool,
    pub custom_props: J,
    pub unk1: i32,
    pub unk2: i32,
}
#[derive(Debug, Default)]
pub struct SchWire {
    pub id: WxString,
    pub geometry: Vec<Vec<f64>>,
    pub line_style: WxString,
    pub unk1: i32,
}
#[derive(Debug, Default)]
pub struct SymPin {
    pub id: WxString,
    pub position: Vector2<f64>,
    pub length: f64,
    pub rotation: f64,
    pub inverted: bool,
}
#[derive(Debug, Default)]
pub struct SymHead {
    pub origin: Vector2<f64>,
    pub version: WxString,
    pub max_id: i32,
    pub symbol_type: SymbolType,
}
#[derive(Debug, Default)]
pub struct PrjSheet {
    pub id: i32,
    pub name: WxString,
    pub uuid: WxString,
}
#[derive(Debug, Default)]
pub struct PrjSchematic {
    pub name: WxString,
    pub sheets: Vec<PrjSheet>,
}
#[derive(Debug, Default)]
pub struct PrjBoard {
    pub schematic: WxString,
    pub pcb: WxString,
}
#[derive(Debug, Default)]
pub struct PrjSymbol<J> {
    pub source: WxString,
    pub desc: WxString,
    pub tags: J,
    pub custom_tags: J,
    pub title: WxString,
    pub version: WxString,
    pub symbol_type: SymbolType,
}
#[derive(Debug, Default)]
pub struct PrjFootprint<J> {
    pub source: WxString,
    pub desc: WxString,
    pub tags: J,
    pub custom_tags: J,
    pub title: WxString,
    pub version: WxString,
    pub footprint_type: FootprintType,
}
#[derive(Debug, Default)]
pub struct PrjDevice<J> {
    pub source: WxString,
    pub description: WxString,
    pub tags: J,
    pub custom_tags: J,
    pub title: WxString,
    pub version: WxString,
    pub attributes: StringMap,
}
/// Declarations from easyedapro_import_utils.h; helper bodies belong to SOURCE_UNIT.
#[derive(Debug, Default)]
pub struct V3DeviceData {
    pub found: bool,
    pub description: WxString,
    pub attributes: StringMap,
}
#[derive(Debug, Default)]
pub struct V3SymbolLibItem<J> {
    pub symbol_uuid: WxString,
    pub device: PrjDevice<J>,
    pub has_device: bool,
}
#[derive(Debug, Default)]
pub struct Blob {
    pub object_id: WxString,
    pub url: WxString,
}
#[derive(Debug, Default)]
pub struct Poured<J> {
    pub poured_id: WxString,
    pub parent_id: WxString,
    pub unki: i32,
    pub is_poly: bool,
    pub poly_data: J,
}

fn at<J: EasyedaProJson>(j: &J, i: usize) -> Result<&J, J> {
    j.at_index(i).map_err(SerializerError::Json)
}
fn integer<J: EasyedaProJson>(j: &J) -> Result<i32, J> {
    j.get_int().map_err(SerializerError::Json)
}
fn double<J: EasyedaProJson>(j: &J) -> Result<f64, J> {
    j.get_double().map_err(SerializerError::Json)
}
fn text<J: EasyedaProJson>(j: &J, value: &mut WxString) -> Result<(), J> {
    WxString::from_json(j, value)
}
fn numeric_flag<J: EasyedaProJson>(j: &J, value: &mut bool) -> Result<(), J> {
    if j.is_number() {
        *value = integer(j)? != 0;
    } else if j.is_boolean() {
        *value = j.get_bool().map_err(SerializerError::Json)?;
    }
    Ok(())
}
fn position<J: EasyedaProJson>(j: &J, x: usize, y: usize) -> Result<Option<Vector2<f64>>, J> {
    if at(j, x)?.is_number() && at(j, y)?.is_number() {
        Ok(Some(Vector2::new(double(at(j, x)?)?, double(at(j, y)?)?)))
    } else {
        Ok(None)
    }
}
fn value_int<J: EasyedaProJson>(j: &J, key: &str, default: i32) -> Result<i32, J> {
    match j.value_member(key).map_err(SerializerError::Json)? {
        Some(v) => integer(v),
        None => Ok(default),
    }
}
fn value_text<J: EasyedaProJson>(j: &J, key: &str) -> Result<WxString, J> {
    let mut v = WxString::new();
    if let Some(j) = j.value_member(key).map_err(SerializerError::Json)? {
        v = J::locale_string(&j.get_string().map_err(SerializerError::Json)?)?;
    }
    Ok(v)
}
pub fn from_json_sch_attr<J: EasyedaProJson>(j: &J, d: &mut SchAttr) -> Result<(), J> {
    text(at(j, 1)?, &mut d.id)?;
    text(at(j, 2)?, &mut d.parent_id)?;
    text(at(j, 3)?, &mut d.key)?;
    if at(j, 4)?.is_string() {
        text(at(j, 4)?, &mut d.value)?;
    }
    numeric_flag(at(j, 5)?, &mut d.key_visible)?;
    numeric_flag(at(j, 6)?, &mut d.val_visible)?;
    if let Some(p) = position(j, 7, 8)? {
        d.position = Some(p);
    }
    if at(j, 9)?.is_number() {
        d.rotation = double(at(j, 9)?)?;
    }
    if at(j, 10)?.is_string() {
        text(at(j, 10)?, &mut d.font_style)?;
    }
    Ok(())
}
pub fn from_json_pcb_attr<J: EasyedaProJson>(j: &J, d: &mut PcbAttr) -> Result<(), J> {
    text(at(j, 1)?, &mut d.id)?;
    text(at(j, 3)?, &mut d.parent_id)?;
    d.layer = integer(at(j, 4)?)?;
    if let Some(p) = position(j, 5, 6)? {
        d.position = p;
    }
    text(at(j, 7)?, &mut d.key)?;
    if at(j, 8)?.is_string() {
        text(at(j, 8)?, &mut d.value)?;
    } else if J::is_integer(at(j, 8)?) {
        J::append_i32(&mut d.value, integer(at(j, 8)?)?)?;
    }
    numeric_flag(at(j, 9)?, &mut d.key_visible)?;
    numeric_flag(at(j, 10)?, &mut d.val_visible)?;
    if at(j, 11)?.is_string() {
        text(at(j, 11)?, &mut d.font_name)?;
    }
    if at(j, 12)?.is_number() {
        d.height = double(at(j, 12)?)?;
    }
    if at(j, 13)?.is_number() {
        d.stroke_width = double(at(j, 13)?)?;
    }
    if at(j, 16)?.is_number() {
        d.text_origin = integer(at(j, 16)?)?;
    }
    if at(j, 17)?.is_number() {
        d.rotation = double(at(j, 17)?)?;
    }
    if at(j, 18)?.is_number() {
        d.inverted = integer(at(j, 18)?)?;
    }
    Ok(())
}
pub fn from_json_sch_component<J: EasyedaProJson>(j: &J, d: &mut SchComponent<J>) -> Result<(), J> {
    text(at(j, 1)?, &mut d.id)?;
    text(at(j, 2)?, &mut d.name)?;
    if let Some(p) = position(j, 3, 4)? {
        d.position = p;
    }
    if at(j, 5)?.is_number() {
        d.rotation = double(at(j, 5)?)?;
    }
    if at(j, 6)?.is_number() {
        d.mirror = integer(at(j, 6)?)? != 0;
    }
    if at(j, 6)?.is_number() {
        d.unk1 = integer(at(j, 6)?)?;
    }
    if at(j, 7)?.is_object() {
        d.custom_props = at(j, 7)?.copy_value().map_err(SerializerError::Json)?;
    }
    if at(j, 8)?.is_number() {
        d.unk2 = integer(at(j, 8)?)?;
    }
    Ok(())
}
pub fn from_json_sch_wire<J: EasyedaProJson>(j: &J, d: &mut SchWire) -> Result<(), J> {
    text(at(j, 1)?, &mut d.id)?;
    let outer = at(j, 2)?.get_array().map_err(SerializerError::Json)?;
    let mut geometry = Vec::new();
    geometry
        .try_reserve(outer.len())
        .map_err(|_| SerializerError::Alloc {
            upstream: "std::vector",
        })?;
    for row in outer {
        let values = row.get_array().map_err(SerializerError::Json)?;
        let mut points = Vec::new();
        points
            .try_reserve(values.len())
            .map_err(|_| SerializerError::Alloc {
                upstream: "std::vector",
            })?;
        for v in values {
            points.push(double(v)?);
        }
        geometry.push(points);
    }
    d.geometry = geometry;
    if at(j, 3)?.is_string() {
        text(at(j, 3)?, &mut d.line_style)?;
    }
    Ok(())
}
pub fn from_json_sym_pin<J: EasyedaProJson>(j: &J, d: &mut SymPin) -> Result<(), J> {
    text(at(j, 1)?, &mut d.id)?;
    if let Some(p) = position(j, 4, 5)? {
        d.position = p;
    }
    if at(j, 6)?.is_number() {
        d.length = double(at(j, 6)?)?;
    }
    if at(j, 7)?.is_number() {
        d.rotation = double(at(j, 7)?)?;
    }
    if at(j, 9)?.is_number() {
        d.inverted = integer(at(j, 9)?)? == 2;
    }
    Ok(())
}
pub fn from_json_sym_head<J: EasyedaProJson>(j: &J, d: &mut SymHead) -> Result<(), J> {
    let config = at(j, 1)?;
    if !config.is_object() {
        return Ok(());
    }
    d.origin.x = f64::from(value_int(config, "originX", 0)?);
    d.origin.y = f64::from(value_int(config, "originY", 0)?);
    d.max_id = value_int(config, "maxId", 0)?;
    d.version = value_text(config, "version")?;
    d.symbol_type = SymbolType(
        match config
            .value_member("symbolType")
            .map_err(SerializerError::Json)?
        {
            Some(v) => v.get_i32().map_err(SerializerError::Json)?,
            None => SymbolType::NORMAL.0,
        },
    );
    Ok(())
}
pub fn from_json_prj_sheet<J: EasyedaProJson>(j: &J, d: &mut PrjSheet) -> Result<(), J> {
    d.name = value_text(j, "name")?;
    d.uuid = value_text(j, "uuid")?;
    d.id = value_int(j, "id", 0)?;
    Ok(())
}
pub fn from_json_prj_schematic<J: EasyedaProJson>(j: &J, d: &mut PrjSchematic) -> Result<(), J> {
    d.name = value_text(j, "name")?;
    let mut sheets = Vec::new();
    if let Some(v) = j.value_member("sheets").map_err(SerializerError::Json)? {
        let array = v.get_array().map_err(SerializerError::Json)?;
        sheets
            .try_reserve(array.len())
            .map_err(|_| SerializerError::Alloc {
                upstream: "std::vector",
            })?;
        for v in array {
            let mut sheet = PrjSheet::default();
            from_json_prj_sheet(v, &mut sheet)?;
            sheets.push(sheet);
        }
    }
    d.sheets = sheets;
    Ok(())
}
pub fn from_json_prj_board<J: EasyedaProJson>(j: &J, d: &mut PrjBoard) -> Result<(), J> {
    d.schematic = value_text(j, "schematic")?;
    d.pcb = value_text(j, "pcb")?;
    Ok(())
}
fn metadata<J: EasyedaProJson>(
    j: &J,
    source: &mut WxString,
    desc: &mut WxString,
    title: &mut WxString,
    version: &mut WxString,
) -> Result<(), J> {
    if let Some(v) = j.find("source").filter(|v| v.is_string()) {
        text(v, source)?;
    }
    if let Some(v) = j.find("desc") {
        text(v, desc)?;
    } else if let Some(v) = j.find("description") {
        text(v, desc)?;
    }
    if let Some(v) = j.find("display_title") {
        text(v, title)?;
    } else if let Some(v) = j.find("title") {
        text(v, title)?;
    }
    if let Some(v) = j.find("version").filter(|v| v.is_string()) {
        text(v, version)?;
    }
    Ok(())
}
fn tags<J: EasyedaProJson>(j: &J, d: &mut J, custom: &mut J) -> Result<(), J> {
    if let Some(v) = j.find("tags").filter(|v| v.is_object()) {
        *d = v.copy_value().map_err(SerializerError::Json)?;
    }
    if let Some(v) = j.find("custom_tags").filter(|v| v.is_object()) {
        *custom = v.copy_value().map_err(SerializerError::Json)?;
    }
    Ok(())
}
pub fn from_json_prj_symbol<J: EasyedaProJson>(j: &J, d: &mut PrjSymbol<J>) -> Result<(), J> {
    metadata(j, &mut d.source, &mut d.desc, &mut d.title, &mut d.version)?;
    if let Some(v) = j.find("type").filter(|v| v.is_number()) {
        d.symbol_type = SymbolType(integer(v)?);
    }
    tags(j, &mut d.tags, &mut d.custom_tags)
}
pub fn from_json_prj_footprint<J: EasyedaProJson>(j: &J, d: &mut PrjFootprint<J>) -> Result<(), J> {
    metadata(j, &mut d.source, &mut d.desc, &mut d.title, &mut d.version)?;
    if let Some(v) = j.find("type").filter(|v| v.is_number()) {
        d.footprint_type = FootprintType(integer(v)?);
    }
    tags(j, &mut d.tags, &mut d.custom_tags)
}
pub fn from_json_prj_device<J: EasyedaProJson>(j: &J, d: &mut PrjDevice<J>) -> Result<(), J> {
    metadata(
        j,
        &mut d.source,
        &mut d.description,
        &mut d.title,
        &mut d.version,
    )?;
    tags(j, &mut d.tags, &mut d.custom_tags)?;
    if let Some(v) = j.find("attributes").filter(|v| v.is_object()) {
        let _input = v.get_json_map()?;
        // UNPORTED(common.io.easyedapro.application.ui.p001): AnyMapToStringMap
        return Err(SerializerError::Unported {
            upstream: "EASYEDAPRO::AnyMapToStringMap",
            unit: SOURCE_UNIT,
        });
    }
    Ok(())
}
pub fn from_json_blob<J: EasyedaProJson>(j: &J, d: &mut Blob) -> Result<(), J> {
    text(at(j, 1)?, &mut d.object_id)?;
    text(at(j, 3)?, &mut d.url)?;
    Ok(())
}
pub fn from_json_poured<J: EasyedaProJson>(j: &J, d: &mut Poured<J>) -> Result<(), J> {
    text(at(j, 1)?, &mut d.poured_id)?;
    text(at(j, 2)?, &mut d.parent_id)?;
    d.unki = integer(at(j, 3)?)?;
    d.is_poly = at(j, 4)?.get_bool().map_err(SerializerError::Json)?;
    d.poly_data = at(j, 5)?.copy_value().map_err(SerializerError::Json)?;
    Ok(())
}

/// Header-owned getters on the canonical parser state. Construction and archive
/// loading belong to the separate UI source unit and remain unavailable.
pub struct V3DocParser<J> {
    project2: J,
    library_index: J,
    skipped_count: i32,
}
impl<J> V3DocParser<J> {
    pub fn new(
        _file_name: &WxString,
    ) -> core::result::Result<Self, SerializerError<core::convert::Infallible>> {
        // UNPORTED(common.io.easyedapro.application.ui.p001): V3_DOC_PARSER::V3_DOC_PARSER
        Err(SerializerError::Unported {
            upstream: "EASYEDAPRO::V3_DOC_PARSER::V3_DOC_PARSER",
            unit: SOURCE_UNIT,
        })
    }
    pub fn project2(&self) -> &J {
        &self.project2
    }
    pub fn library_index(&self) -> &J {
        &self.library_index
    }
    pub fn skipped_count(&self) -> i32 {
        self.skipped_count
    }
}
