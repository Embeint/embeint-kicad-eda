// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]
//! CADSTAR parts-library grammar/model/source actions at the pinned KiCad revision.
//! Input and action mutation are separate: a failed PEG alternative rewinds bytes,
//! while completed C++ actions retain their mutations. The public parser returns
//! completed parts/nodes even when a later parse error emits a diagnostic.
mod actions;
mod engine;
pub mod grammar;
pub mod model;
pub const UNIT: &str = "common.io.cadstar.application.pure.p001";
pub const MAX_BYTES: usize = 65536;
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Parse {
        position: usize,
        message: Vec<u8>,
    },
    Undefined(&'static str),
    Limit(&'static str),
    InvalidRule,
    Host {
        code: i32,
        category: Vec<u8>,
        message: Vec<u8>,
    },
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
pub use actions::string_to_long;
pub use engine::{observe_rule, parse_rule, RuleObservation, RuleResult};
pub trait Files {
    fn read(&mut self, path: &[u8]) -> Result<Vec<u8>, Error>;
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReadResult {
    pub model: model::Model,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}
#[derive(Debug, Default)]
pub struct Parser;
impl Parser {
    pub fn new() -> Self {
        Self
    }
    pub fn check_content_header(&self, bytes: &[u8]) -> Result<bool, Error> {
        let mut state = model::State::default();
        match parse_rule("VALID_HEADER", bytes, &mut state, false) {
            Ok(v) => Ok(v.matched),
            Err(Error::Parse { .. }) => Ok(false),
            Err(e) => Err(e),
        }
    }
    pub fn check_file_header(&self, path: &[u8], files: &mut dyn Files) -> Result<bool, Error> {
        self.check_content_header(&files.read(path)?)
    }
    pub fn read_content(&self, bytes: &[u8]) -> Result<ReadResult, Error> {
        let mut state = model::State::default();
        let mut out = ReadResult::default();
        match parse_rule("GRAMMAR", bytes, &mut state, true) {
            Ok(result) => {
                if !result.matched {
                    out.stdout.extend_from_slice(b"Some error occurred!\n");
                }
            }
            Err(Error::Parse { position, message }) => {
                out.stderr = diagnostic(bytes, position, &message)
            }
            Err(e) => return Err(e),
        }
        out.model = state.model;
        Ok(out)
    }
    pub fn read_file(&self, path: &[u8], files: &mut dyn Files) -> Result<ReadResult, Error> {
        self.read_content(&files.read(path)?)
    }
}
pub fn position(bytes: &[u8], offset: usize) -> (usize, usize) {
    let prefix = bytes.get(..offset).unwrap_or(bytes);
    let line = prefix.iter().filter(|b| **b == b'\n').count() + 1;
    let column = prefix.len()
        - prefix
            .iter()
            .rposition(|b| *b == b'\n')
            .map(|i| i + 1)
            .unwrap_or(0)
        + 1;
    (line, column)
}
pub fn diagnostic(bytes: &[u8], offset: usize, message: &[u8]) -> Vec<u8> {
    let (line, column) = position(bytes, offset);
    let begin = offset.saturating_sub(column - 1);
    let mut end = offset.min(bytes.len());
    while end < bytes.len() {
        if bytes.get(end) == Some(&b'\n') || bytes.get(end..end + 2) == Some(b"\r\n".as_slice()) {
            break;
        }
        end += 1;
    }
    let mut out = format!("Error at line {line}, column {column}\n").into_bytes();
    out.extend_from_slice(bytes.get(begin..end).unwrap_or_default());
    out.push(b'\n');
    out.extend(core::iter::repeat_n(b' ', column - 1));
    out.extend_from_slice(b"^\n");
    out.extend_from_slice(message);
    out.push(b'\n');
    out
}
