// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2023 Alex Shvartzkop <dudesuchamazing@gmail.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! EasyEDA value declarations and all eight source-owned JSON conversion bodies.
//! JSON library operations and wx numeric conversion are explicit host primitives.
use alloc::{collections::BTreeMap, vec::Vec};
use kicad_core_json::{AdlSerializer, NlohmannJson, SerializerError};
use kicad_map_helpers::wx_string::WxString;
pub const UNIT: &str = "common.io.easyeda.application.thin.replacement.p001";
pub const HEADER_UNIT: &str = "common.io.easyeda.application.pure.p001";
pub type Result<T, J> = core::result::Result<T, SerializerError<<J as NlohmannJson>::Error>>;
pub type StringMap = BTreeMap<WxString, WxString>;

/// Only external nlohmann/wx operations. Conversion ordering and mutations are
/// implemented below, rather than being delegated to a host parser.
pub trait EasyedaJson: NlohmannJson + Default + Sized {
    fn find(&self, name: &str) -> Option<&Self>;
    fn at(&self, name: &str) -> core::result::Result<&Self, Self::Error>;
    fn is_object(&self) -> bool;
    fn is_string(&self) -> bool;
    fn is_number(&self) -> bool;
    fn get_i32(&self) -> core::result::Result<i32, Self::Error>;
    fn get_double(&self) -> core::result::Result<f64, Self::Error>;
    fn get_array(&self) -> core::result::Result<&[Self], Self::Error>;
    fn get_string_map(&self) -> Result<StringMap, Self>;
    fn get_json_map(&self) -> Result<BTreeMap<WxString, Self>, Self>;
    fn take_member(&mut self, name: &str) -> Self;
    fn copy_value(&self) -> core::result::Result<Self, Self::Error>;
    /// `json::parse(bytes, nullptr, false)`: only an object is returned.
    fn parse_object_noexcept(bytes: &[u8]) -> core::result::Result<Option<Self>, Self::Error>;
    /// `ToInt(&out)` with out initialized to zero; preserve partial writes on false.
    fn wx_to_int(text: &WxString) -> Result<i32, Self>;
    /// `ToCDouble(&out)` with out initialized to zero; preserve partial writes on false.
    fn wx_to_c_double(text: &WxString) -> Result<f64, Self>;
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DocType(pub i32);
impl DocType {
    pub const UNKNOWN: Self = Self(0);
    pub const SCHEMATIC_SHEET: Self = Self(1);
    pub const SYMBOL: Self = Self(2);
    pub const PCB: Self = Self(3);
    pub const PCB_COMPONENT: Self = Self(4);
    pub const SCHEMATIC_LIST: Self = Self(5);
    pub const PCB_MODULE: Self = Self(14);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerFlagStyle(pub i32);
impl PowerFlagStyle {
    pub const UNKNOWN: Self = Self(-1);
    pub const CIRCLE: Self = Self(0);
    pub const ARROW: Self = Self(1);
    pub const BAR: Self = Self(2);
    pub const WAVE: Self = Self(3);
    pub const POWER_GROUND: Self = Self(4);
    pub const SIGNAL_GROUND: Self = Self(5);
    pub const EARTH: Self = Self(6);
    pub const GOST_ARROW: Self = Self(7);
    pub const GOST_POWER_GROUND: Self = Self(8);
    pub const GOST_EARTH: Self = Self(9);
    pub const GOST_BAR: Self = Self(10);
}
#[derive(Debug, Default)]
pub struct Head {
    pub doc_type: DocType,
    pub editor_version: WxString,
    pub title: WxString,
    pub description: WxString,
    pub x: f64,
    pub y: f64,
    pub c_para: Option<StringMap>,
}
#[derive(Debug, Default)]
pub struct Document<J> {
    pub doc_type: Option<DocType>,
    pub head: Head,
    pub canvas: WxString,
    pub title: WxString,
    pub shape: Vec<WxString>,
    pub data_str: Option<J>,
}
#[derive(Debug, Default)]
pub struct CPara {
    pub package: WxString,
    pub pre: WxString,
    pub contributor: WxString,
    pub link: WxString,
    pub model_3d: WxString,
}
#[derive(Debug, Default)]
pub struct DocumentPcb<J> {
    pub c_para: Option<StringMap>,
    pub layers: Vec<WxString>,
    pub uuid: Option<WxString>,
    pub drc_rule: Option<BTreeMap<WxString, J>>,
}
#[derive(Debug, Default)]
pub struct DocumentSym {
    pub c_para: Option<StringMap>,
}
#[derive(Debug, Default)]
pub struct DocumentSchematics<J> {
    pub schematics: Option<Vec<Document<J>>>,
}

fn read_wx<J: EasyedaJson>(j: &J, key: &str, value: &mut WxString) -> Result<(), J> {
    if let Some(field) = j.find(key) {
        WxString::from_json(field, value)?;
    }
    Ok(())
}
fn strings<J: EasyedaJson>(j: &J) -> Result<Vec<WxString>, J> {
    let values = j.get_array().map_err(SerializerError::Json)?;
    let mut out = Vec::new();
    out.try_reserve_exact(values.len())
        .map_err(|_| SerializerError::Alloc {
            upstream: "std::vector",
        })?;
    for value in values {
        let mut text = WxString::new();
        WxString::from_json(value, &mut text)?;
        out.push(text);
    }
    Ok(out)
}
fn optional_map<J: EasyedaJson>(j: &J) -> Result<Option<StringMap>, J> {
    if j.is_null() {
        Ok(None)
    } else {
        j.get_string_map().map(Some)
    }
}
pub fn from_json_doc_type<J: EasyedaJson>(j: &J, d: &mut DocType) -> Result<(), J> {
    if j.is_string() {
        let mut text = WxString::new();
        WxString::from_json(j, &mut text)?;
        d.0 = J::wx_to_int(&text)?;
    } else if j.is_number() {
        d.0 = j.get_i32().map_err(SerializerError::Json)?;
    }
    Ok(())
}
fn parse_double<J: EasyedaJson>(j: &J, key: &str, value: &mut f64) -> Result<(), J> {
    match j.find(key) {
        None => *value = 0.0,
        Some(field) if field.is_string() => {
            let mut text = WxString::new();
            WxString::from_json(field, &mut text)?;
            *value = J::wx_to_c_double(&text)?;
        }
        Some(field) if field.is_number() => {
            *value = field.get_double().map_err(SerializerError::Json)?
        }
        _ => {}
    }
    Ok(())
}
pub fn from_json_head<J: EasyedaJson>(j: &J, d: &mut Head) -> Result<(), J> {
    if let Some(field) = j.find("docType") {
        from_json_doc_type(field, &mut d.doc_type)?;
    }
    read_wx(j, "editorVersion", &mut d.editor_version)?;
    read_wx(j, "title", &mut d.title)?;
    read_wx(j, "description", &mut d.description)?;
    if let Some(field) = j.find("c_para").filter(|v| v.is_object()) {
        d.c_para = Some(field.get_string_map()?);
    }
    parse_double(j, "x", &mut d.x)?;
    parse_double(j, "y", &mut d.y)
}
pub fn from_json_document<J: EasyedaJson>(j: &J, d: &mut Document<J>) -> Result<(), J> {
    if let Some(field) = j.find("docType") {
        d.doc_type = if field.is_null() {
            None
        } else {
            let mut value = DocType::default();
            from_json_doc_type(field, &mut value)?;
            Some(value)
        };
    }
    if let Some(field) = j.find("head") {
        from_json_head(field, &mut d.head)?;
    }
    read_wx(j, "canvas", &mut d.canvas)?;
    read_wx(j, "title", &mut d.title)?;
    if let Some(field) = j.find("shape") {
        d.shape = strings(field)?;
    }
    if let Some(field) = j.find("dataStr") {
        d.data_str = if field.is_null() {
            None
        } else {
            Some(field.copy_value().map_err(SerializerError::Json)?)
        };
    }
    if let Some(field) = d.data_str.as_ref().filter(|v| v.is_string()) {
        let bytes = field.get_string().map_err(SerializerError::Json)?;
        if let Some(inner) = J::parse_object_noexcept(&bytes).map_err(SerializerError::Json)? {
            d.data_str = Some(inner);
        }
    }
    Ok(())
}
pub fn from_json_document_pcb<J: EasyedaJson>(j: &J, d: &mut DocumentPcb<J>) -> Result<(), J> {
    if let Some(field) = j.find("c_para") {
        d.c_para = optional_map(field)?;
    }
    d.layers = strings(j.at("layers").map_err(SerializerError::Json)?)?;
    if let Some(field) = j.find("DRCRULE").filter(|v| v.is_object()) {
        d.drc_rule = Some(field.get_json_map()?);
    }
    Ok(())
}
pub fn from_json_document_sym<J: EasyedaJson>(j: &J, d: &mut DocumentSym) -> Result<(), J> {
    if let Some(field) = j.find("c_para") {
        d.c_para = optional_map(field)?;
    }
    Ok(())
}
pub fn from_json_document_schematics<J: EasyedaJson>(
    j: &J,
    d: &mut DocumentSchematics<J>,
) -> Result<(), J> {
    if let Some(field) = j.find("schematics") {
        if field.is_null() {
            d.schematics = None;
        } else {
            let values = field.get_array().map_err(SerializerError::Json)?;
            let mut documents = Vec::new();
            documents
                .try_reserve_exact(values.len())
                .map_err(|_| SerializerError::Alloc {
                    upstream: "std::vector",
                })?;
            for value in values {
                let mut doc = Document::default();
                from_json_document(value, &mut doc)?;
                documents.push(doc);
            }
            d.schematics = Some(documents);
        }
    }
    Ok(())
}
pub fn from_json_c_para<J: EasyedaJson>(j: &J, d: &mut CPara) -> Result<(), J> {
    read_wx(j, "package", &mut d.package)?;
    read_wx(j, "pre", &mut d.pre)?;
    read_wx(j, "Contributor", &mut d.contributor)?;
    read_wx(j, "link", &mut d.link)?;
    read_wx(j, "Model_3D", &mut d.model_3d)
}
pub fn unwrap_data_str<J: EasyedaJson>(j: &mut J) -> Result<bool, J> {
    if !j.is_object() || j.find("head").is_some() {
        return Ok(false);
    }
    let Some(inner) = j
        .find("dataStr")
        .filter(|v| v.is_object() && v.find("head").is_some())
    else {
        return Ok(false);
    };
    let _ = inner;
    let inner = j.take_member("dataStr");
    *j = inner;
    Ok(true)
}
