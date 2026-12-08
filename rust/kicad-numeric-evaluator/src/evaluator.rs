// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2017 Michael Geselbracht; Copyright The KiCad Developers.
//! Source-ordered numeric evaluator and byte tokenizer, with explicit C locale/atof hosts.
use crate::{
    parser::{Parser, Semantic, Token},
    Error, Result,
};
use alloc::{collections::BTreeMap, vec::Vec};
use kicad_common::numeric_format::{self, NumericFormatHost};
use kicad_font::wx_conv;
use kicad_map_helpers::WxString;
pub use kicad_preview_items::coports::EdaUnits;
pub const UNIT: &str = "common.libeval.application.ui.p001";
pub const HEADER_UNIT: &str = "include.libeval.application.thin.replacement.p001";
pub const PARSER_UNIT: &str = "build.common.libeval.generated.thin.replacement.p001";
pub const MAX_INPUT: usize = 1 << 20;
pub trait EvalHost: NumericFormatHost<Error = Error> {
    fn decimal_separator(&mut self) -> Result<u8>;
    fn atof(&mut self, text: &[u8]) -> Result<f64>;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Invalid,
    Um,
    Mm,
    Cm,
    Inch,
    Mil,
    Degrees,
    Si,
    Fs,
    Ps,
    PsPerInch,
    PsPerCm,
    PsPerMm,
}
/// The five-field TokenStat constructor. Clear deliberately leaves lengths/position
/// unchanged, just as the source does; null buffer versus zero capacity matters.
#[derive(Default)]
struct TokenStat {
    input: Option<Vec<u8>>,
    token: Option<Vec<u8>>,
    input_len: usize,
    output_len: usize,
    pos: usize,
}
pub struct NumericEvaluator {
    parser: Option<Parser>,
    token: TokenStat,
    separator: u8,
    parse_error: bool,
    parse_finished: bool,
    default_units: Unit,
    original: WxString,
    variables: BTreeMap<WxString, f64>,
}
impl NumericEvaluator {
    pub fn new(units: EdaUnits, host: &mut dyn EvalHost) -> Result<Self> {
        let separator = host.decimal_separator()?;
        // ParseAlloc can return null; the C++ constructor still completes.
        // Empty Process and non-parser methods remain usable in that state.
        let parser = match Parser::new() {
            Ok(p) => Some(p),
            Err(Error::Alloc) => None,
            Err(e) => return Err(e),
        };
        let mut out = Self {
            parser,
            token: TokenStat::default(),
            separator,
            parse_error: false,
            parse_finished: false,
            default_units: Unit::Mm,
            original: WxString::new(),
            variables: BTreeMap::new(),
        };
        out.set_default_units(units);
        Ok(out)
    }
    pub fn clear(&mut self) {
        self.token.token = None;
        self.token.input = None;
        self.parse_error = true;
        self.original = WxString::new();
    }
    /// ParseFree first finalizes the stack, then Clear releases the token storage.
    fn release(&mut self) {
        self.parser = None;
        self.clear();
        self.variables.clear();
    }
    pub fn set_default_units(&mut self, units: EdaUnits) {
        self.default_units = match units {
            EdaUnits::MM => Unit::Mm,
            EdaUnits::MILS => Unit::Mil,
            EdaUnits::INCH => Unit::Inch,
            EdaUnits::DEGREES => Unit::Degrees,
            EdaUnits::FS => Unit::Fs,
            EdaUnits::PS => Unit::Ps,
            EdaUnits::PS_PER_INCH => Unit::PsPerInch,
            EdaUnits::PS_PER_CM => Unit::PsPerCm,
            EdaUnits::PS_PER_MM => Unit::PsPerMm,
            EdaUnits::UNSCALED => Unit::Si,
            _ => Unit::Mm,
        };
    }
    pub fn locale_changed(&mut self, host: &mut dyn EvalHost) -> Result<()> {
        self.separator = host.decimal_separator()?;
        Ok(())
    }
    pub fn parse_error(&mut self, _message: &[u8]) {
        self.parse_error = true;
    }
    pub fn parse_ok(&mut self) {
        self.parse_finished = true;
    }
    pub fn is_valid(&self) -> bool {
        !self.parse_error
    }
    pub fn original_text(&self) -> Result<WxString> {
        self.original.try_clone().map_err(|_| Error::Alloc)
    }
    pub fn result(&self) -> Result<WxString> {
        let Some(buffer) = self.token.token.as_ref() else {
            return Ok(WxString::new());
        };
        let n = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
        WxString::from_utf8_range(
            buffer
                .get(..n)
                .ok_or(Error::Undefined("output buffer bounds"))?,
        )
        .map_err(|_| Error::Alloc)
    }
    pub fn parse_set_result(&mut self, value: f64, host: &mut dyn EvalHost) -> Result<()> {
        let bytes = if value.is_nan() {
            b"NaN".to_vec()
        } else {
            numeric_format::ui_double_to_string(value, host)?
        };
        if self.token.output_len == 0 {
            return Ok(());
        }
        let buffer = self
            .token
            .token
            .as_mut()
            .ok_or(Error::Undefined("null evaluator output buffer"))?;
        let n = bytes
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(bytes.len())
            .min(self.token.output_len - 1);
        let source = bytes
            .get(..n)
            .ok_or(Error::Undefined("output buffer bounds"))?;
        buffer
            .get_mut(..n)
            .ok_or(Error::Undefined("output buffer bounds"))?
            .copy_from_slice(source);
        *buffer
            .get_mut(n)
            .ok_or(Error::Undefined("output buffer bounds"))? = 0;
        Ok(())
    }
    pub fn set_var(&mut self, name: &WxString, value: f64) -> Result<()> {
        if let Some(existing) = self.variables.get_mut(name) {
            *existing = value;
        } else {
            self.variables
                .insert(name.try_clone().map_err(|_| Error::Alloc)?, value);
        }
        Ok(())
    }
    pub fn get_var(&mut self, name: &WxString) -> f64 {
        if let Some(v) = self.variables.get(name) {
            *v
        } else {
            self.parse_error = true;
            0.0
        }
    }
    pub fn remove_var(&mut self, name: &WxString) {
        self.variables.remove(name);
    }
    pub fn clear_var(&mut self) {
        self.variables.clear();
    }
    pub fn new_string(&mut self, value: &WxString) -> Result<()> {
        self.clear();
        self.original = value.try_clone().map_err(|_| Error::Alloc)?;
        let mut bytes =
            wx_conv::utf8_str(value, &mut wx_conv::deferred_assert).map_err(|e| match e {
                wx_conv::ConvError::Alloc => Error::Alloc,
                wx_conv::ConvError::Font(kicad_font::FontError::Alloc { .. }) => Error::Alloc,
                wx_conv::ConvError::Font(kicad_font::FontError::Undefined { reason, .. }) => {
                    Error::Undefined(reason)
                }
                wx_conv::ConvError::Font(kicad_font::FontError::Unported { unit, upstream }) => {
                    Error::Unported { unit, upstream }
                }
            })?;
        if bytes.len() > MAX_INPUT {
            return Err(Error::Limit("evaluator input limit"));
        }
        self.token.input_len = bytes.len();
        self.token.output_len = 64.max(bytes.len() + 1);
        self.token.pos = 0;
        bytes.try_reserve(1).map_err(|_| Error::Alloc)?;
        bytes.push(0);
        self.token.input = Some(bytes);
        let mut output = Vec::new();
        output
            .try_reserve_exact(self.token.output_len)
            .map_err(|_| Error::Alloc)?;
        output.resize(self.token.output_len, 0);
        if let Some(first) = output.first_mut() {
            *first = b'0';
        }
        self.token.token = Some(output);
        self.parse_finished = false;
        Ok(())
    }
    pub fn process(&mut self, value: &WxString, host: &mut dyn EvalHost) -> Result<bool> {
        self.new_string(value)?;
        self.parse_error = false;
        self.parse_finished = false;
        if value.is_empty() {
            self.parse_finished = true;
            return Ok(true);
        }
        let mut parser = self.parser.take();
        let result = (|| {
            loop {
                let token = self.get_token(host)?;
                let major = token.major;
                let p = parser
                    .as_mut()
                    .ok_or(Error::Undefined("null evaluator parser"))?;
                p.feed(token.clone(), self, host)?;
                if self.parse_finished || major == 9 {
                    p.feed(
                        Token {
                            major: 0,
                            value: token.value,
                        },
                        self,
                        host,
                    )?;
                    break;
                }
                if major == 0 {
                    break;
                }
            }
            Ok(!self.parse_error)
        })();
        self.parser = parser;
        result
    }
    /// Direct generated parser entry used by its owner and stateful parity driver.
    pub fn feed_parser(&mut self, token: Token, host: &mut dyn EvalHost) -> Result<()> {
        let mut parser = self
            .parser
            .take()
            .ok_or(Error::Undefined("null evaluator parser"))?;
        let result = parser.feed(token, self, host);
        self.parser = Some(parser);
        result
    }
    pub fn finalize_parser(&mut self) -> Result<()> {
        self.parser
            .as_mut()
            .ok_or(Error::Undefined("null evaluator parser"))?
            .finalize();
        Ok(())
    }
    fn byte(&self, pos: usize) -> Result<u8> {
        self.token
            .input
            .as_ref()
            .and_then(|v| v.get(pos))
            .copied()
            .ok_or(Error::Undefined("tokenizer input bounds"))
    }
    fn write_token(&mut self, index: usize, value: u8) -> Result<()> {
        *self
            .token
            .token
            .as_mut()
            .and_then(|v| v.get_mut(index))
            .ok_or(Error::Undefined("tokenizer output bounds"))? = value;
        Ok(())
    }
    fn extract_number(&mut self, scaler: &mut f64, allow: bool) -> Result<()> {
        let mut have_separator = false;
        let mut i = 0;
        let mut ch = self.byte(self.token.pos)?;
        loop {
            if is_decimal_separator(ch, self.separator, allow) {
                if have_separator {
                    break;
                }
                have_separator = true;
                if let Some(s) = old_school_byte(ch) {
                    *scaler = s;
                }
                self.write_token(i, self.separator)?;
            } else {
                self.write_token(i, ch)?;
            }
            i += 1;
            self.token.pos += 1;
            ch = self.byte(self.token.pos)?;
            if !is_digit(ch) && !is_decimal_separator(ch, self.separator, allow) {
                break;
            }
        }
        self.write_token(i, 0)
    }
    fn check_unit(&mut self, scaler: &mut f64, allow: bool) -> Result<Unit> {
        let pos = self.token.pos;
        let ch = self.byte(pos)?;
        if ch == b'"' {
            self.token.pos += 1;
            return Ok(Unit::Inch);
        }
        let remaining = self.token.input_len - pos;
        if remaining >= 2 && ch == 0xc2 && self.byte(pos + 1)? == 0xb0 {
            self.token.pos += 2;
            return Ok(Unit::Degrees);
        }
        for (name, unit) in [
            (&b"um"[..], Unit::Um),
            (&b"ps/in"[..], Unit::PsPerInch),
            (&b"ps/cm"[..], Unit::PsPerCm),
            (&b"ps/mm"[..], Unit::PsPerMm),
            (&b"fs"[..], Unit::Fs),
            (&b"ps"[..], Unit::Ps),
            (&b"mm"[..], Unit::Mm),
            (&b"cm"[..], Unit::Cm),
            (&b"in"[..], Unit::Inch),
            (&b"mil"[..], Unit::Mil),
            (&b"thou"[..], Unit::Mil),
        ] {
            if remaining >= name.len()
                && self
                    .token
                    .input
                    .as_ref()
                    .and_then(|b| b.get(pos..pos + name.len()))
                    == Some(name)
                && !c_alnum(self.byte(pos + name.len())?)?
            {
                self.token.pos += name.len();
                return Ok(unit);
            }
        }
        if allow {
            if let Some(s) = old_school_byte(ch) {
                *scaler = s;
                self.token.pos += 1;
                return Ok(Unit::Si);
            }
        }
        Ok(Unit::Invalid)
    }
    fn factor(&self, from: Unit, scaler: f64) -> f64 {
        match self.default_units {
            Unit::Mm => match from {
                Unit::Inch => 25.4,
                Unit::Mil => 25.4 / 1000.0,
                Unit::Um => 1.0 / 1000.0,
                Unit::Mm => 1.0,
                Unit::Cm => 10.0,
                _ => 0.0,
            },
            Unit::Inch => match from {
                Unit::Inch => 1.0,
                Unit::Mil => 1.0 / 1000.0,
                Unit::Um => 1.0 / 25400.0,
                Unit::Mm => 1.0 / 25.4,
                Unit::Cm => 1.0 / 2.54,
                _ => 0.0,
            },
            Unit::Mil => match from {
                Unit::Inch => 1.0 * 1000.0,
                Unit::Mil => 1.0,
                Unit::Um => 1.0 / 25.4,
                Unit::Mm => 1000.0 / 25.4,
                Unit::Cm => 1000.0 / 2.54,
                _ => 0.0,
            },
            Unit::Degrees => {
                if from == Unit::Degrees {
                    1.0
                } else {
                    0.0
                }
            }
            Unit::Si => scaler,
            Unit::Ps => match from {
                Unit::Ps => 1.0,
                Unit::Fs => 1.0 / 1000.0,
                _ => 0.0,
            },
            Unit::Fs => match from {
                Unit::Ps => 1000.0,
                Unit::Fs => 1.0,
                _ => 0.0,
            },
            Unit::PsPerInch => match from {
                Unit::PsPerInch => 1.0,
                Unit::PsPerCm => 2.54,
                Unit::PsPerMm => 25.4,
                _ => 0.0,
            },
            Unit::PsPerCm => match from {
                Unit::PsPerInch => 1.0 / 2.54,
                Unit::PsPerCm => 1.0,
                Unit::PsPerMm => 10.0,
                _ => 0.0,
            },
            Unit::PsPerMm => match from {
                Unit::PsPerInch => 1.0 / 25.4,
                Unit::PsPerCm => 1.0 / 10.0,
                Unit::PsPerMm => 1.0,
                _ => 0.0,
            },
            _ => 0.0,
        }
    }
    pub fn get_token(&mut self, host: &mut dyn EvalHost) -> Result<Token> {
        let mut token = Token {
            major: 9,
            value: Semantic::token(0.0, false, Vec::new()),
        };
        if self.token.token.is_none()
            || self.token.input.is_none()
            || self.token.pos >= self.token.input_len
        {
            return Ok(token);
        }
        let allow = self.default_units == Unit::Si;
        let ch = loop {
            let ch = self.byte(self.token.pos)?;
            if ch == b' ' {
                self.token.pos += 1;
            } else {
                break ch;
            }
        };
        let mut scaler = 1.0;
        if ch == 0 {
        } else if is_digit(ch) || is_decimal_separator(ch, self.separator, allow) {
            self.extract_number(&mut scaler, allow)?;
            token.major = 10;
            let buffer = self
                .token
                .token
                .as_ref()
                .ok_or(Error::Undefined("null tokenizer output"))?;
            let n = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
            token.value.number = Some(crate::parser::mul(
                host.atof(
                    buffer
                        .get(..n)
                        .ok_or(Error::Undefined("tokenizer output bounds"))?,
                )?,
                scaler,
            ));
        } else {
            let from = self.check_unit(&mut scaler, allow)?;
            if from != Unit::Invalid {
                token.major = 6;
                token.value.number = Some(self.factor(from, scaler));
            } else if c_alpha(ch)? {
                let begin = self.token.pos;
                let mut end = begin + 1;
                while c_alnum(self.byte(end)?)? {
                    end += 1;
                }
                token.major = 1;
                let n = (end - begin).min(31);
                token.value.text = self
                    .token
                    .input
                    .as_ref()
                    .and_then(|v| v.get(begin..begin + n))
                    .ok_or(Error::Undefined("tokenizer input bounds"))?
                    .to_vec();
                self.token.pos = end;
            } else {
                token.major = match ch {
                    b'+' => 4,
                    b'-' => 5,
                    b'*' => 8,
                    b'/' => 7,
                    b'(' => 11,
                    b')' => 12,
                    b'=' => 2,
                    b';' => 3,
                    _ => {
                        self.parse_error = true;
                        9
                    }
                };
                self.token.pos += 1;
            }
        }
        if !self.parse_error {
            token.value.valid = true;
        }
        Ok(token)
    }
}
impl Drop for NumericEvaluator {
    fn drop(&mut self) {
        self.release();
    }
}
pub fn old_school_wide(ch: u32) -> Option<f64> {
    if ch == 0xb5 || ch == 0x3bc {
        Some(1.0e-6)
    } else {
        u8::try_from(ch).ok().and_then(old_school_byte)
    }
}
pub fn old_school_byte(ch: u8) -> Option<f64> {
    Some(match ch {
        b'p' => 1.0e-12,
        b'n' => 1.0e-9,
        b'u' => 1.0e-6,
        b'm' | b'L' => 1.0e-3,
        b'R' | b'F' => 1.0,
        b'k' | b'K' => 1.0e3,
        b'M' => 1.0e6,
        b'G' => 1.0e9,
        b'T' => 1.0e12,
        _ => return None,
    })
}
pub fn is_decimal_separator(ch: u8, locale: u8, allow: bool) -> bool {
    ch == locale || ch == b'.' || ch == b',' || (allow && old_school_byte(ch).is_some())
}
pub fn is_digit(ch: u8) -> bool {
    ch.is_ascii_digit()
}
fn c_alpha(ch: u8) -> Result<bool> {
    if ch >= 128 && ch != 255 {
        return Err(Error::Undefined("negative character passed to ctype"));
    }
    Ok(ch.is_ascii_alphabetic())
}
fn c_alnum(ch: u8) -> Result<bool> {
    if ch >= 128 && ch != 255 {
        return Err(Error::Undefined("negative character passed to ctype"));
    }
    Ok(ch.is_ascii_alphanumeric())
}
