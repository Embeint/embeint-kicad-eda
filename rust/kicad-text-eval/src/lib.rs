// SPDX-License-Identifier: GPL-3.0-or-later
//! Text evaluation header foundation at KiCad pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
//! Derived from include/text_eval, copyright The KiCad Developers.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
pub mod units;
pub mod values;
pub const UNIT: &str = "include.text_eval.application.pure.p001";
pub type CalcResult<T> = Result<T, Vec<u8>>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadVariantAccess;
pub trait ResultAccess<T> {
    fn has_value(&self) -> bool;
    fn has_error(&self) -> bool;
    fn get_value(&self) -> Result<&T, BadVariantAccess>;
    fn get_error(&self) -> Result<&[u8], BadVariantAccess>;
}
impl<T> ResultAccess<T> for CalcResult<T> {
    fn has_value(&self) -> bool {
        self.is_ok()
    }
    fn has_error(&self) -> bool {
        self.is_err()
    }
    fn get_value(&self) -> Result<&T, BadVariantAccess> {
        self.as_ref().map_err(|_| BadVariantAccess)
    }
    fn get_error(&self) -> Result<&[u8], BadVariantAccess> {
        self.as_ref()
            .err()
            .map(Vec::as_slice)
            .ok_or(BadVariantAccess)
    }
}

/// The source variant keeps numbers distinct from arbitrary std::string bytes.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    String(Vec<u8>),
}
pub fn make_value<T>(value: T) -> CalcResult<T> {
    Ok(value)
}
pub fn make_error<T>(error: Vec<u8>) -> CalcResult<T> {
    Err(error)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ErrorCollector {
    errors: Vec<Vec<u8>>,
    warnings: Vec<Vec<u8>>,
}
impl ErrorCollector {
    pub fn add_error(&mut self, error: Vec<u8>) {
        self.errors.push(error);
    }
    pub fn add_warning(&mut self, warning: Vec<u8>) {
        self.warnings.push(warning);
    }
    pub fn add_syntax_error(&mut self, line: i32, column: i32) {
        self.add_error(if line >= 0 && column >= 0 {
            format!("Syntax error at line {line}, column {column}").into_bytes()
        } else {
            b"Syntax error in calculation expression".to_vec()
        });
    }
    pub fn add_parse_failure(&mut self) {
        self.add_error(b"Parser failed to parse input".to_vec());
    }
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }
    pub fn errors(&self) -> &[Vec<u8>] {
        &self.errors
    }
    pub fn warnings(&self) -> &[Vec<u8>] {
        &self.warnings
    }
    pub fn all_messages(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for (prefix, values) in [
            (b"Error: ".as_slice(), &self.errors),
            (b"Warning: ".as_slice(), &self.warnings),
        ] {
            for value in values {
                out.extend_from_slice(prefix);
                out.extend(value);
                out.push(b'\n');
            }
        }
        out
    }
    pub fn clear(&mut self) {
        self.errors.clear();
        self.warnings.clear();
    }
}

#[derive(Clone, Debug)]
pub struct Token {
    text: Vec<u8>,
    pub number: f64,
    pub is_string: bool,
}
impl Token {
    pub fn string(bytes: &[u8]) -> Self {
        // strncpy stops at the first NUL, and reserves the 1024th byte for termination.
        let end = bytes
            .iter()
            .position(|b| *b == 0)
            .unwrap_or(bytes.len())
            .min(1023);
        Self {
            text: bytes.get(..end).unwrap_or_default().to_vec(),
            number: 0.0,
            is_string: true,
        }
    }
    pub fn number(number: f64) -> Self {
        Self {
            text: Vec::new(),
            number,
            is_string: false,
        }
    }
    pub fn text(&self) -> &[u8] {
        &self.text
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeType {
    Text,
    Calc,
    Var,
    Number,
    String,
    BinOp,
    Function,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BinOpData {
    pub left: Option<Box<Node>>,
    pub right: Option<Box<Node>>,
    pub op: u8,
}
impl BinOpData {
    pub fn new(left: Option<Box<Node>>, op: u8, right: Option<Box<Node>>) -> Self {
        Self { left, right, op }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct FuncData {
    pub name: Vec<u8>,
    pub args: Vec<Option<Box<Node>>>,
}
impl FuncData {
    pub fn new(name: Vec<u8>, args: Vec<Option<Box<Node>>>) -> Self {
        Self { name, args }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum NodeData {
    String(Vec<u8>),
    Number(f64),
    BinOp(BinOpData),
    Function(FuncData),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub kind: NodeType,
    pub data: NodeData,
}
impl Node {
    pub fn text(value: Vec<u8>) -> Box<Self> {
        Box::new(Self {
            kind: NodeType::Text,
            data: NodeData::String(value),
        })
    }
    pub fn var(value: Vec<u8>) -> Box<Self> {
        Box::new(Self {
            kind: NodeType::Var,
            data: NodeData::String(value),
        })
    }
    pub fn string(value: Vec<u8>) -> Box<Self> {
        Box::new(Self {
            kind: NodeType::String,
            data: NodeData::String(value),
        })
    }
    pub fn number(value: f64) -> Box<Self> {
        Box::new(Self {
            kind: NodeType::Number,
            data: NodeData::Number(value),
        })
    }
    pub fn calc(expr: Option<Box<Self>>) -> Box<Self> {
        Box::new(Self {
            kind: NodeType::Calc,
            data: NodeData::BinOp(BinOpData::new(expr, b'=', None)),
        })
    }
    pub fn bin_op(left: Option<Box<Self>>, op: u8, right: Option<Box<Self>>) -> Box<Self> {
        Box::new(Self {
            kind: NodeType::BinOp,
            data: NodeData::BinOp(BinOpData::new(left, op, right)),
        })
    }
    pub fn function(name: Vec<u8>, args: Vec<Option<Box<Self>>>) -> Box<Self> {
        Box::new(Self {
            kind: NodeType::Function,
            data: NodeData::Function(FuncData::new(name, args)),
        })
    }
    /// Raw-pointer C++ factories transfer exactly the same ownership. Rust transfers Boxes.
    pub fn accept<T>(&self, visitor: impl FnOnce(&Self) -> T) -> T {
        visitor(self)
    }
}
#[derive(Clone, Debug, Default)]
pub struct Document {
    nodes: Vec<Option<Box<Node>>>,
    errors: ErrorCollector,
}
impl Document {
    pub fn add_node(&mut self, node: Option<Box<Node>>) {
        self.nodes.push(node);
    }
    pub fn nodes(&self) -> &[Option<Box<Node>>] {
        &self.nodes
    }
    pub fn iter(&self) -> core::slice::Iter<'_, Option<Box<Node>>> {
        self.nodes.iter()
    }
    pub fn has_errors(&self) -> bool {
        self.errors.has_errors()
    }
    pub fn errors(&self) -> &[Vec<u8>] {
        self.errors.errors()
    }
    pub fn error_summary(&self) -> Vec<u8> {
        self.errors.all_messages()
    }
}

/// Explicit request-owned replacement for the native parser's thread_local callback pointer.
/// Constructing a nested context replaces the pointer; destroying either context clears it,
/// without restoring the previous pointer. The host controls collector identity and lifetime.
#[derive(Clone, Debug, Default)]
pub struct ParserCallbacks {
    active: std::rc::Rc<std::cell::Cell<Option<usize>>>,
}
impl ParserCallbacks {
    pub fn active(&self) -> Option<usize> {
        self.active.get()
    }
    pub fn open(&mut self, collector: usize) -> ParseContext {
        self.active.set(Some(collector));
        ParseContext {
            collector,
            active: self.active.clone(),
        }
    }
    pub fn close(&mut self, context: ParseContext) {
        drop(context);
    }
}
#[derive(Debug)]
pub struct ParseContext {
    pub collector: usize,
    active: std::rc::Rc<std::cell::Cell<Option<usize>>>,
}
impl Drop for ParseContext {
    fn drop(&mut self) {
        self.active.set(None);
    }
}
