// SPDX-License-Identifier: GPL-3.0-or-later
//! The PEG operators instantiated by this grammar, with required/active rewind and
//! action spans. Rule tables come directly from the pinned C++ declarations.
use crate::{actions, grammar, model::State, Error, MAX_BYTES};
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    Seq,
    Sor,
    Star,
    Plus,
    Opt,
    NotAt,
    Must,
    Rep,
    One,
    Range,
    Istring,
    Eof,
    Eol,
    Eolf,
    Bol,
    Any,
    Digit,
    Alpha,
    Alnum,
}
#[derive(Debug)]
pub(crate) struct Node {
    pub op: Op,
    pub children: &'static [usize],
    pub bytes: &'static [u8],
    pub min: usize,
    pub max: usize,
    pub name: &'static str,
    pub action: &'static str,
    pub span: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuleResult {
    pub matched: bool,
    pub position: usize,
}
struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
    state: &'a mut State,
}
impl Reader<'_> {
    fn sequence(
        &mut self,
        list: &[usize],
        active: bool,
        required: bool,
        depth: usize,
    ) -> Result<bool, Error> {
        if let [only] = list {
            return self.run(*only, active, required, depth + 1);
        }
        let start = self.pos;
        let result = (|| {
            for node in list {
                if !self.run(*node, active, false, depth + 1)? {
                    return Ok(false);
                }
            }
            Ok(true)
        })();
        if required && !matches!(result, Ok(true)) {
            self.pos = start;
        }
        result
    }
    fn run(
        &mut self,
        id: usize,
        active: bool,
        required: bool,
        depth: usize,
    ) -> Result<bool, Error> {
        if depth > 128 {
            return Err(Error::Limit("grammar nesting"));
        }
        let node = grammar::NODES.get(id).ok_or(Error::InvalidRule)?;
        let start = self.pos;
        let marker = (active && node.span)
            || (required
                && (matches!(node.op, Op::Rep)
                    || (matches!(node.op, Op::Must) && node.children.len() > 1)));
        let inner_required = required && !(active && node.span);
        let outcome = (|| -> Result<bool, Error> {
            let matched = match node.op {
                Op::Seq => self.sequence(node.children, active, inner_required, depth)?,
                Op::Sor => {
                    let mut ok = false;
                    for (i, child) in node.children.iter().enumerate() {
                        if self.run(
                            *child,
                            active,
                            i + 1 < node.children.len() || inner_required,
                            depth + 1,
                        )? {
                            ok = true;
                            break;
                        }
                    }
                    ok
                }
                Op::Star | Op::Plus => {
                    let first = if matches!(node.op, Op::Plus) {
                        self.sequence(node.children, active, inner_required, depth)?
                    } else {
                        true
                    };
                    if first {
                        loop {
                            let before = self.pos;
                            if !self.sequence(node.children, active, true, depth)? {
                                break;
                            }
                            if before == self.pos {
                                return Err(Error::Limit("nullable grammar repetition"));
                            }
                        }
                    }
                    first
                }
                Op::Opt => {
                    self.sequence(node.children, active, true, depth)?;
                    true
                }
                Op::NotAt => {
                    let old = self.pos;
                    let found = self.sequence(node.children, false, true, depth)?;
                    self.pos = old;
                    !found
                }
                Op::Must => {
                    for child in node.children {
                        if !self.run(*child, active, false, depth + 1)? {
                            let rule = grammar::NODES.get(*child).ok_or(Error::InvalidRule)?;
                            return Err(Error::Parse {
                                position: self.pos,
                                message: format!("parse error matching {}", rule.name).into_bytes(),
                            });
                        }
                    }
                    true
                }
                Op::Rep => {
                    let mut ok = true;
                    for _ in 0..node.min {
                        if !self.sequence(node.children, active, false, depth)? {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        let mut count = node.min;
                        while count < node.max {
                            if !self.sequence(node.children, active, true, depth)? {
                                break;
                            }
                            count += 1;
                        }
                        if count == node.max {
                            let old = self.pos;
                            let extra = self.sequence(node.children, false, true, depth)?;
                            self.pos = old;
                            ok = !extra;
                        }
                    }
                    ok
                }
                Op::One => {
                    if self
                        .bytes
                        .get(self.pos)
                        .is_some_and(|b| node.bytes.contains(b))
                    {
                        self.pos += 1;
                        true
                    } else {
                        false
                    }
                }
                Op::Range => {
                    let [low, high] = node.bytes else {
                        return Err(Error::InvalidRule);
                    };
                    if self
                        .bytes
                        .get(self.pos)
                        .is_some_and(|b| b >= low && b <= high)
                    {
                        self.pos += 1;
                        true
                    } else {
                        false
                    }
                }
                Op::Istring => {
                    let end = self.pos + node.bytes.len();
                    let found = self.bytes.get(self.pos..end).is_some_and(|s| {
                        if matches!(node.op, Op::Istring) {
                            s.eq_ignore_ascii_case(node.bytes)
                        } else {
                            s == node.bytes
                        }
                    });
                    if found {
                        self.pos = end;
                    }
                    found
                }
                Op::Eof => self.pos == self.bytes.len(),
                Op::Bol => self.pos == 0 || self.bytes.get(self.pos - 1) == Some(&b'\n'),
                Op::Eol | Op::Eolf => {
                    if matches!(node.op, Op::Eolf) && self.pos == self.bytes.len() {
                        true
                    } else if self.bytes.get(self.pos) == Some(&b'\n') {
                        self.pos += 1;
                        true
                    } else if self.bytes.get(self.pos..self.pos + 2) == Some(b"\r\n".as_slice()) {
                        self.pos += 2;
                        true
                    } else {
                        false
                    }
                }
                Op::Any => {
                    if self.pos < self.bytes.len() {
                        self.pos += 1;
                        true
                    } else {
                        false
                    }
                }
                Op::Digit | Op::Alpha | Op::Alnum => {
                    let found = self.bytes.get(self.pos).is_some_and(|b| match node.op {
                        Op::Digit => b.is_ascii_digit(),
                        Op::Alpha => b.is_ascii_alphabetic(),
                        _ => b.is_ascii_alphanumeric(),
                    });
                    if found {
                        self.pos += 1;
                    }
                    found
                }
            };
            if matched && active && !node.action.is_empty() {
                actions::apply(
                    node.action,
                    self.bytes.get(start..self.pos).ok_or(Error::InvalidRule)?,
                    start,
                    self.state,
                )?;
            }
            Ok(matched)
        })();
        if marker && !matches!(outcome, Ok(true)) {
            self.pos = start;
        }
        outcome
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleObservation {
    pub matched: Option<bool>,
    pub position: usize,
    pub exception: Option<Error>,
}
pub fn observe_rule(
    rule: &str,
    bytes: &[u8],
    state: &mut State,
    actions: bool,
) -> Result<RuleObservation, Error> {
    if bytes.len() > MAX_BYTES {
        return Err(Error::Limit("input bytes"));
    }
    let (_, node) = grammar::RULES
        .iter()
        .find(|(name, _)| *name == rule)
        .ok_or(Error::InvalidRule)?;
    let mut reader = Reader {
        bytes,
        pos: 0,
        state,
    };
    let result = reader.run(*node, actions, true, 0);
    match result {
        Ok(matched) => Ok(RuleObservation {
            matched: Some(matched),
            position: reader.pos,
            exception: None,
        }),
        Err(e @ Error::Parse { .. }) => Ok(RuleObservation {
            matched: None,
            position: reader.pos,
            exception: Some(e),
        }),
        Err(e) => Err(e),
    }
}
pub fn parse_rule(
    rule: &str,
    bytes: &[u8],
    state: &mut State,
    actions: bool,
) -> Result<RuleResult, Error> {
    let result = observe_rule(rule, bytes, state, actions)?;
    if let Some(error) = result.exception {
        return Err(error);
    }
    Ok(RuleResult {
        matched: result.matched.unwrap_or(false),
        position: result.position,
    })
}
