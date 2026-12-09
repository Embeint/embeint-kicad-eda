// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2016 Mark Roszko <mark.roszko@gmail.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Complete bodies of libs/sexpr/sexpr_parser.cpp. File and wx conversion
//! services are explicit; tree ownership and parser state reuse accepted types.
use crate::{
    ParseException, Sexpr, SexprDouble, SexprError, SexprInteger, SexprList, SexprOps, SexprString,
    SexprSymbol,
};
use alloc::{boxed::Box, vec::Vec};
use kicad_string_utils::{escaping, host::Host as StringHost, Error as StringError, WxString};
pub const UNIT: &str = "libs.sexpr.application.ui.p001";
pub const MAX_INPUT: usize = 65536;
pub const MAX_DEPTH: usize = 128;
pub const WHITESPACE: &[u8] = b" \t\n\r\x08\x0c\x0b";
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Tree(SexprError),
    Parse(ParseException),
    Limit(&'static str),
    Unported {
        unit: &'static str,
        upstream: &'static str,
    },
}
pub type Result<T> = core::result::Result<T, Error>;
impl From<SexprError> for Error {
    fn from(e: SexprError) -> Self {
        Self::Tree(e)
    }
}
impl From<StringError> for Error {
    fn from(e: StringError) -> Self {
        match e {
            StringError::Unported { unit, upstream } => Self::Unported { unit, upstream },
            StringError::Alloc => Self::Tree(SexprError::BadAlloc),
            StringError::Undefined(_) => Self::Tree(SexprError::Undefined),
            StringError::Limit(message) => Self::Limit(message),
        }
    }
}
/// A request-owned wxFFile. Its destructor closes the underlying host file,
/// including on every early return. Read's count is deliberately ignored by
/// GetFileContents, retaining the zero-filled tail after a short read.
pub trait InputFile {
    fn length(&mut self) -> Result<u64>;
    fn read(&mut self, bytes: &mut [u8]) -> Result<usize>;
}
pub trait Host {
    type File: InputFile;
    fn strings(&mut self) -> &mut dyn StringHost;
    fn open(&mut self, name: &WxString, mode: &[u8]) -> Result<Self::File>;
    /// Return the actually assigned double even when wx reports false. A host
    /// that does not write the output must refuse the source's undefined read.
    fn c_double(&mut self, bytes: &[u8]) -> Result<f64>;
}
fn parse_exception(message: &[u8]) -> Error {
    Error::Parse(ParseException::new(message))
}
/// strtoll(tmp.c_str(), nullptr, 0) for the source's already-validated numeric
/// alphabet: a leading zero selects octal, overflow saturates and errno is ignored.
fn integer(bytes: &[u8]) -> i64 {
    let negative = bytes.first() == Some(&b'-');
    let digits = bytes.get(usize::from(negative)..).unwrap_or_default();
    let radix = if digits.first() == Some(&b'0') { 8 } else { 10 };
    let limit = if negative {
        1u64 << 63
    } else {
        i64::MAX as u64
    };
    let mut value = 0u64;
    for &b in digits {
        if !(b'0'..b'0' + radix).contains(&b) {
            break;
        }
        value = value
            .saturating_mul(u64::from(radix))
            .saturating_add(u64::from(b - b'0'))
            .min(limit);
    }
    if negative {
        if value == 1u64 << 63 {
            i64::MIN
        } else {
            -(value as i64)
        }
    } else {
        value as i64
    }
}
#[derive(Debug)]
pub struct Parser {
    line_number: i32,
}
impl Default for Parser {
    fn default() -> Self {
        Self::new()
    }
}
impl Parser {
    pub const fn new() -> Self {
        Self { line_number: 1 }
    }
    // The empty C++ destructor contributes no state or host operation.
    pub fn parse(&mut self, bytes: &[u8], host: &mut impl Host) -> Result<Option<Box<Sexpr>>> {
        if bytes.len() > MAX_INPUT {
            return Err(Error::Limit("parser input limit"));
        }
        self.parse_string(bytes, &mut 0, 0, host)
    }
    pub fn parse_from_file(
        &mut self,
        filename: &[u8],
        host: &mut impl Host,
    ) -> Result<Option<Box<Sexpr>>> {
        let contents = Self::get_file_contents(filename, host)?;
        self.parse_string(&contents, &mut 0, 0, host)
    }
    pub fn get_file_contents(filename: &[u8], host: &mut impl Host) -> Result<Vec<u8>> {
        let name = escaping::from_utf8(filename, false, host.strings())?;
        let mut file = host.open(&name, b"rb")?;
        let length = file.length()?;
        if length == 0 {
            return Err(parse_exception(
                b"Error occurred attempting to read in file or empty file",
            ));
        }
        if length > crate::sexpr_cpp::STRING_MAX_SIZE {
            return Err(SexprError::LengthError(crate::sexpr_cpp::APPEND_LENGTH_ERROR).into());
        }
        let n = usize::try_from(length).map_err(|_| Error::Limit("parser file size limit"))?;
        if n > MAX_INPUT {
            return Err(Error::Limit("parser file size limit"));
        }
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(n)
            .map_err(|_| SexprError::BadAlloc)?;
        bytes.resize(n, 0);
        let _ = file.read(&mut bytes)?;
        Ok(bytes)
    }
    fn newline(&mut self) -> Result<()> {
        self.line_number = self
            .line_number
            .checked_add(1)
            .ok_or(SexprError::Undefined)?;
        Ok(())
    }
    fn parse_string(
        &mut self,
        bytes: &[u8],
        position: &mut usize,
        depth: usize,
        host: &mut impl Host,
    ) -> Result<Option<Box<Sexpr>>> {
        if depth > MAX_DEPTH {
            return Err(Error::Limit("parser recursion limit"));
        }
        while let Some(&byte) = bytes.get(*position) {
            if byte == b'\n' {
                self.newline()?;
            }
            if WHITESPACE.contains(&byte) {
                *position += 1;
                continue;
            }
            if byte == b'(' {
                *position += 1;
                let mut list = SexprList::with_line_number(self.line_number);
                while let Some(&next) = bytes.get(*position) {
                    if next == b')' {
                        break;
                    }
                    if next == b'\n' {
                        self.newline()?;
                    }
                    if WHITESPACE.contains(&next) {
                        *position += 1;
                        continue;
                    }
                    let child = self.parse_string(bytes, position, depth + 1, host)?;
                    list.add_child(child)?;
                }
                if *position < bytes.len() {
                    *position += 1;
                }
                return Ok(Some(Box::new(Sexpr::from(list))));
            } else if byte == b')' {
                return Ok(None);
            } else if byte == b'"' {
                *position += 1;
                let start = *position;
                while let Some(&ch) = bytes.get(*position) {
                    if ch == b'\\' {
                        *position += 1;
                        if *position == bytes.len() {
                            break;
                        }
                        *position += 1;
                        continue;
                    }
                    if ch == b'"' {
                        break;
                    }
                    *position += 1;
                }
                if *position == bytes.len() {
                    return Err(parse_exception(b"missing closing quote"));
                }
                let text = bytes.get(start..*position).ok_or(SexprError::Undefined)?;
                let node = SexprString::with_line_number(text, self.line_number);
                *position += 1;
                return Ok(Some(Box::new(Sexpr::from(node))));
            } else {
                let start = *position;
                let Some(offset) = bytes.get(start..).and_then(|s| {
                    s.iter()
                        .position(|c| WHITESPACE.contains(c) || *c == b'(' || *c == b')')
                }) else {
                    return Err(parse_exception(b"format error"));
                };
                let end = start + offset;
                let token = bytes.get(start..end).ok_or(SexprError::Undefined)?;
                let numeric = token.iter().all(|c| b"0123456789.".contains(c))
                    || (token.len() > 1
                        && token.first() == Some(&b'-')
                        && token
                            .get(1..)
                            .is_some_and(|s| s.iter().all(|c| b"0123456789.".contains(c))));
                let node = if numeric {
                    if token.contains(&b'.') {
                        Sexpr::from(SexprDouble::with_line_number(
                            host.c_double(token)?,
                            self.line_number,
                        ))
                    } else {
                        Sexpr::from(SexprInteger::with_line_number(
                            integer(token),
                            self.line_number,
                        ))
                    }
                } else {
                    Sexpr::from(SexprSymbol::with_line_number(token, self.line_number))
                };
                *position = end;
                return Ok(Some(Box::new(node)));
            }
        }
        Ok(None)
    }
}
