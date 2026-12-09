// SPDX-License-Identifier: GPL-3.0-or-later
//! Fixed-stack Lemon parser, preserving the mapped source tables and 33 reductions.
use crate::{number, tables::*, Error, Result};
use kicad_text_eval::{Document, ErrorCollector, Node, Token};

/// sizeof(yyParser) for the declared x86-64 reference ABI. The allocation callback
/// sees this logical storage request; Rust owns its safe typed storage separately.
pub const ALLOCATION_BYTES: usize = 104832;
pub trait AllocationHost {
    fn allocate(&mut self, bytes: usize) -> bool;
    fn free(&mut self);
}
#[derive(Clone, Debug)]
pub enum Minor {
    Empty,
    Token(Token),
    Node(Option<Box<Node>>),
    Document(Option<Document>),
    Arguments(Vec<Option<Box<Node>>>),
}
#[derive(Clone, Debug)]
pub struct Entry {
    pub state: u8,
    pub major: u8,
    pub minor: Minor,
}
pub struct Parser {
    stack: Vec<Entry>,
    errors: i32,
}
impl Parser {
    pub fn allocate(host: &mut impl AllocationHost) -> Result<Option<Self>> {
        if !host.allocate(ALLOCATION_BYTES) {
            return Ok(None);
        }
        Self::new().map(Some)
    }
    pub fn free(parser: Option<Self>, host: &mut impl AllocationHost) {
        if let Some(mut parser) = parser {
            parser.finalize();
            drop(parser);
            host.free();
        }
    }
    pub fn new() -> Result<Self> {
        let mut stack = Vec::new();
        stack.try_reserve_exact(100).map_err(|_| Error::Alloc)?;
        stack.push(Entry {
            state: 0,
            major: 0,
            minor: Minor::Empty,
        });
        Ok(Self { stack, errors: -1 })
    }
    pub fn init(&mut self) -> Result<()> {
        // The C initializer abandons any live semantic pointers without destroying
        // them. Retain that source behavior rather than silently repair its leak.
        while self.stack.len() > 1 {
            if let Some(entry) = self.stack.pop() {
                match entry.minor {
                    Minor::Node(_) | Minor::Document(_) | Minor::Arguments(_) => {
                        core::mem::forget(entry)
                    }
                    // Native tokens are inline POD; their Rust byte storage is not
                    // a source semantic allocation and need not be abandoned.
                    _ => {}
                }
            }
        }
        let first = self
            .stack
            .first_mut()
            .ok_or(Error::Undefined("empty parser stack"))?;
        first.state = 0;
        first.major = 0;
        self.errors = -1;
        Ok(())
    }
    pub fn finalize(&mut self) {
        while self.stack.len() > 1 {
            self.stack.pop();
        }
    }
    pub fn fallback(_token: i32) -> i32 {
        0
    }
    pub fn entries(&self) -> &[Entry] {
        &self.stack
    }
    pub fn error_count(&self) -> i32 {
        self.errors
    }
    pub fn shift_action(token: u8, state: u8) -> Result<u8> {
        if state > 38 {
            return Ok(state);
        }
        if token >= 24 {
            return Err(Error::Undefined("nonterminal lookahead"));
        }
        let offset = usize::from(
            *YY_SHIFT_OFST
                .get(usize::from(state))
                .ok_or(Error::Undefined("shift state"))?,
        );
        let i = offset + usize::from(token);
        let lookahead = YY_LOOKAHEAD
            .get(i)
            .ok_or(Error::Undefined("shift lookahead"))?;
        if *lookahead == token {
            YY_ACTION
                .get(i)
                .copied()
                .ok_or(Error::Undefined("shift action"))
        } else {
            YY_DEFAULT
                .get(usize::from(state))
                .copied()
                .ok_or(Error::Undefined("shift default"))
        }
    }
    pub fn reduce_action(state: u8, token: u8) -> Result<u8> {
        let offset = i32::from(
            *YY_REDUCE_OFST
                .get(usize::from(state))
                .ok_or(Error::Undefined("reduce state"))?,
        );
        let i = usize::try_from(offset + i32::from(token))
            .map_err(|_| Error::Undefined("reduce lookahead"))?;
        if YY_LOOKAHEAD.get(i) != Some(&token) {
            return Err(Error::Undefined("reduce lookahead"));
        }
        YY_ACTION
            .get(i)
            .copied()
            .ok_or(Error::Undefined("reduce action"))
    }
    fn top(&self) -> Result<&Entry> {
        self.stack
            .last()
            .ok_or(Error::Undefined("empty parser stack"))
    }
    fn token(entry: &Entry) -> Result<&Token> {
        match &entry.minor {
            Minor::Token(t) => Ok(t),
            _ => Err(Error::Undefined("indeterminate token")),
        }
    }
    fn take_node(entry: Entry) -> Result<Option<Box<Node>>> {
        match entry.minor {
            Minor::Node(n) => Ok(n),
            _ => Err(Error::Undefined("indeterminate node")),
        }
    }
    fn take_document(entry: Entry) -> Result<Document> {
        match entry.minor {
            Minor::Document(Some(d)) => Ok(d),
            _ => Err(Error::Undefined("null document")),
        }
    }
    fn take_arguments(entry: Entry) -> Result<Vec<Option<Box<Node>>>> {
        match entry.minor {
            Minor::Arguments(a) => Ok(a),
            _ => Err(Error::Undefined("indeterminate arguments")),
        }
    }
    fn reduce(
        &mut self,
        rule: usize,
        output: &mut Option<Document>,
        collector: &mut Option<&mut ErrorCollector>,
    ) -> Result<u8> {
        let rhs = *YYRULEINFONRHS
            .get(rule)
            .ok_or(Error::Undefined("reduction"))?;
        let len = usize::try_from(-rhs).map_err(|_| Error::Undefined("reduction size"))?;
        let start = self
            .stack
            .len()
            .checked_sub(len)
            .filter(|s| *s > 0)
            .ok_or(Error::Undefined("reduction stack"))?;
        let mut values = self.stack.split_off(start).into_iter();
        let missing = || Error::Undefined("reduction operand");
        let minor = match rule {
            0 => {
                let doc = Self::take_document(values.next().ok_or_else(missing)?)?;
                *output = Some(doc);
                Minor::Document(None)
            }
            1 => Minor::Document(Some(Document::default())),
            2 => {
                let mut doc = Self::take_document(values.next().ok_or_else(missing)?)?;
                doc.add_node(Self::take_node(values.next().ok_or_else(missing)?)?);
                Minor::Document(Some(doc))
            }
            3 => {
                let text = Self::token(&values.next().ok_or_else(missing)?)?
                    .text()
                    .to_vec();
                Minor::Node(Some(Node::text(text)))
            }
            4 | 15 | 19 | 26 | 27 => {
                Minor::Node(Self::take_node(values.next().ok_or_else(missing)?)?)
            }
            5 => Minor::Node(Some(Node::calc(Self::take_node(
                values.next().ok_or_else(missing)?,
            )?))),
            6 => {
                values.next();
                Minor::Node(Some(Node::calc(Self::take_node(
                    values.next().ok_or_else(missing)?,
                )?)))
            }
            7..=14 | 16..=18 | 20 => {
                let op = match rule {
                    7 => b'<',
                    8 => b'>',
                    9 => 1,
                    10 => 2,
                    11 => 3,
                    12 => 4,
                    13 => b'+',
                    14 => b'-',
                    16 => b'*',
                    17 => b'/',
                    18 => b'%',
                    _ => b'^',
                };
                let left = Self::take_node(values.next().ok_or_else(missing)?)?;
                values.next();
                let right = Self::take_node(values.next().ok_or_else(missing)?)?;
                Minor::Node(Some(Node::bin_op(left, op, right)))
            }
            21 => {
                values.next();
                let right = Self::take_node(values.next().ok_or_else(missing)?)?;
                Minor::Node(Some(Node::bin_op(Some(Node::number(0.0)), b'-', right)))
            }
            22 | 23 => {
                values.next();
                Minor::Node(Self::take_node(values.next().ok_or_else(missing)?)?)
            }
            24 => {
                let entry = values.next().ok_or_else(missing)?;
                let token = Self::token(&entry)?;
                let n = if token.is_string {
                    match number::stod(token.text()) {
                        Ok(n) => n,
                        Err(_) => {
                            if let Some(c) = collector.as_deref_mut() {
                                let mut error = b"Invalid number format: ".to_vec();
                                error.extend_from_slice(token.text());
                                c.add_error(error);
                            }
                            0.0
                        }
                    }
                } else {
                    token.number
                };
                Minor::Node(Some(Node::number(n)))
            }
            25 => {
                let text = Self::token(&values.next().ok_or_else(missing)?)?
                    .text()
                    .to_vec();
                Minor::Node(Some(Node::string(text)))
            }
            28 | 29 => {
                let name = Self::token(&values.next().ok_or_else(missing)?)?
                    .text()
                    .to_vec();
                values.next();
                let args = if rule == 29 {
                    Self::take_arguments(values.next().ok_or_else(missing)?)?
                } else {
                    Vec::new()
                };
                Minor::Node(Some(Node::function(name, args)))
            }
            30 => Minor::Arguments(vec![Self::take_node(values.next().ok_or_else(missing)?)?]),
            31 => {
                let mut args = Self::take_arguments(values.next().ok_or_else(missing)?)?;
                values.next();
                args.push(Self::take_node(values.next().ok_or_else(missing)?)?);
                Minor::Arguments(args)
            }
            32 => {
                values.next();
                let text = Self::token(&values.next().ok_or_else(missing)?)?
                    .text()
                    .to_vec();
                Minor::Node(Some(Node::var(text)))
            }
            _ => return Err(Error::Undefined("reduction")),
        };
        let major = *YYRULEINFOLHS
            .get(rule)
            .ok_or(Error::Undefined("reduction lhs"))?;
        let action = Self::reduce_action(self.top()?.state, major)?;
        self.stack.push(Entry {
            state: action,
            major,
            minor,
        });
        Ok(action)
    }
    pub fn feed(
        &mut self,
        major: i32,
        minor: Token,
        output: &mut Option<Document>,
        mut collector: Option<&mut ErrorCollector>,
    ) -> Result<()> {
        let token = major as u8;
        // These are terminal codes in the generated API, including wrapped int
        // representations whose YYCODETYPE conversion names the same terminal.
        if token >= 24 {
            return Err(Error::Undefined("nonterminal input"));
        }
        loop {
            let action = Self::shift_action(token, self.top()?.state)?;
            if action >= 93 {
                let rule = usize::from(action - 93);
                if YYRULEINFONRHS.get(rule) == Some(&0) && self.stack.len() >= 100 {
                    self.finalize();
                    break;
                }
                self.reduce(rule, output, &mut collector)?;
            } else if action <= 89 {
                if self.stack.len() >= 100 {
                    self.finalize();
                } else {
                    let state = if action > 38 { action + 36 } else { action };
                    self.stack.push(Entry {
                        state,
                        major: token,
                        minor: Minor::Token(minor),
                    });
                }
                self.errors = self
                    .errors
                    .checked_sub(1)
                    .ok_or(Error::Undefined("error counter overflow"))?;
                break;
            } else if action == 91 {
                self.stack.pop();
                self.errors = -1;
                break;
            } else if action == 90 {
                if self.errors <= 0 {
                    if let Some(c) = collector.as_deref_mut() {
                        c.add_syntax_error(-1, -1);
                    }
                }
                self.errors = 3;
                if major == 0 {
                    self.finalize();
                    if let Some(c) = collector.as_deref_mut() {
                        c.add_parse_failure();
                    }
                    self.errors = -1;
                }
                break;
            } else {
                return Err(Error::Undefined("parser action"));
            }
        }
        Ok(())
    }
}
