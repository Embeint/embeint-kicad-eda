// SPDX-License-Identifier: GPL-3.0-or-later
//! Explicit classic-locale stream services. Production hosts may supply their own buffers;
//! the memory services preserve libstdc++'s good/eof/fail/bad state and formatting state.
use crate::IdfError;
use kicad_math::stream::{StreamInsert, StreamState};

pub fn c_str(bytes: &[u8]) -> &[u8] {
    bytes
        .get(..bytes.iter().position(|c| *c == 0).unwrap_or(bytes.len()))
        .unwrap_or(bytes)
}

pub(crate) fn sqrt(value: f64) -> f64 {
    if value.is_nan() {
        return f64::from_bits(value.to_bits() | (1 << 51));
    }
    if value < 0.0 {
        return f64::from_bits(0xfff8_0000_0000_0000);
    }
    value.sqrt()
}

pub trait Input {
    fn tell(&mut self) -> i64;
    fn getline(&mut self, line: &mut Vec<u8>);
    fn state(&self) -> u8;
    fn fail(&self) -> bool {
        self.state() & 5 != 0
    }
    fn good(&self) -> bool {
        self.state() == 0
    }
    fn eof(&self) -> bool {
        self.state() & 2 != 0
    }
}

#[derive(Debug, Clone)]
pub struct MemoryInput {
    pub bytes: Vec<u8>,
    pub position: usize,
    /// libstdc++ `badbit=1`, `eofbit=2`, `failbit=4`.
    pub state: u8,
}
impl MemoryInput {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self {
            bytes,
            position: 0,
            state: 0,
        }
    }
}
impl Input for MemoryInput {
    fn tell(&mut self) -> i64 {
        if self.state != 0 {
            self.state |= 4;
        }
        if self.fail() {
            -1
        } else {
            i64::try_from(self.position).unwrap_or(-1)
        }
    }
    fn state(&self) -> u8 {
        self.state
    }
    fn getline(&mut self, line: &mut Vec<u8>) {
        if !self.good() {
            self.state |= 4;
            return;
        }
        line.clear();
        let rest = self.bytes.get(self.position..).unwrap_or_default();
        if let Some(end) = rest.iter().position(|c| *c == b'\n') {
            line.extend_from_slice(rest.get(..end).unwrap_or_default());
            self.position += end + 1;
        } else {
            line.extend_from_slice(rest);
            self.state |= if rest.is_empty() { 6 } else { 2 };
            self.position = self.bytes.len();
        }
    }
}

pub trait Output {
    fn fixed(&mut self, precision: i64);
    fn bytes(&mut self, value: &[u8]) -> Result<(), IdfError>;
    fn number(&mut self, value: f64) -> Result<(), IdfError>;
    fn state(&self) -> u8;
    fn bad(&self) -> bool {
        self.state() & 1 != 0
    }
    fn fail(&self) -> bool {
        self.state() & 5 != 0
    }
}

#[derive(Debug, Default)]
pub struct MemoryOutput {
    pub bytes: Vec<u8>,
    pub format: StreamState,
    pub state: u8,
}
impl Output for MemoryOutput {
    fn fixed(&mut self, precision: i64) {
        self.format.flags.fixed = true;
        self.format.precision = precision;
    }
    fn state(&self) -> u8 {
        self.state
    }
    fn bytes(&mut self, value: &[u8]) -> Result<(), IdfError> {
        if self.state != 0 {
            if self.state & 1 != 0 {
                self.state |= 4;
            }
            return Ok(());
        }
        self.format.validate().map_err(|_| IdfError::Limit {
            operation: "stream formatting",
        })?;
        let padding = usize::try_from(self.format.width)
            .unwrap_or(0)
            .saturating_sub(value.len());
        let fill = u8::try_from(u32::from(self.format.fill)).map_err(|_| IdfError::Limit {
            operation: "stream fill byte",
        })?;
        let left =
            self.format.flags.left && !self.format.flags.right && !self.format.flags.internal;
        if !left {
            self.bytes.extend(core::iter::repeat_n(fill, padding));
        }
        self.bytes.extend_from_slice(value);
        if left {
            self.bytes.extend(core::iter::repeat_n(fill, padding));
        }
        self.format.width = 0;
        Ok(())
    }
    fn number(&mut self, value: f64) -> Result<(), IdfError> {
        if self.state != 0 {
            if self.state & 1 != 0 {
                self.state |= 4;
            }
            return Ok(());
        }
        let text = value
            .insert(&mut self.format)
            .map_err(|_| IdfError::Limit {
                operation: "stream formatting",
            })?;
        self.bytes.extend(text.chars().map(|c| c as u8));
        Ok(())
    }
}

/// Classic `num_get<double>`: longest decimal field, failed fields write zero, overflow
/// writes signed DBL_MAX and fails, underflow retains the correctly rounded value. A sentry
/// that finds no non-space input leaves the destination alone.
pub fn extract_double(token: &[u8], target: &mut f64) -> bool {
    let token = token
        .iter()
        .position(|c| !c.is_ascii_whitespace())
        .and_then(|i| token.get(i..))
        .unwrap_or_default();
    if token.is_empty() {
        return false;
    }
    let mut end = 0;
    if matches!(token.first(), Some(b'+' | b'-')) {
        end += 1;
    }
    let mut digits = 0;
    while token.get(end).is_some_and(u8::is_ascii_digit) {
        end += 1;
        digits += 1;
    }
    if token.get(end) == Some(&b'.') {
        end += 1;
        while token.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
            digits += 1;
        }
    }
    let mut valid = digits > 0;
    if matches!(token.get(end), Some(b'e' | b'E')) {
        end += 1;
        if matches!(token.get(end), Some(b'+' | b'-')) {
            end += 1;
        }
        let start = end;
        while token.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }
        valid &= end > start;
    }
    if !valid {
        *target = 0.0;
        return false;
    }
    let parsed = token
        .get(..end)
        .and_then(|s| core::str::from_utf8(s).ok())
        .and_then(|s| s.parse::<f64>().ok());
    if let Some(value) = parsed {
        if value.is_infinite() {
            *target = f64::MAX.copysign(value);
            return false;
        }
        *target = value;
        return true;
    }
    *target = 0.0;
    false
}
