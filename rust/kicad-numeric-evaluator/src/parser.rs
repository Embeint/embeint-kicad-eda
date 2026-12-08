// SPDX-License-Identifier: GPL-3.0-or-later
//! Direct port of the mapped fixed-stack Lemon machine, not a replacement grammar.
//! Uninitialized generated semantic doubles stay absent until a reached read.
use crate::{
    evaluator::{EvalHost, NumericEvaluator},
    tables::*,
    Error, Result,
};
use alloc::vec::Vec;
use kicad_map_helpers::WxString;
#[derive(Clone, Debug)]
pub struct Semantic {
    pub number: Option<f64>,
    pub valid: bool,
    pub text: Vec<u8>,
}
impl Semantic {
    pub fn token(number: f64, valid: bool, text: Vec<u8>) -> Self {
        Self {
            number: Some(number),
            valid,
            text,
        }
    }
    fn blank() -> Self {
        Self {
            number: None,
            valid: false,
            text: Vec::new(),
        }
    }
    fn n(&self) -> Result<f64> {
        self.number
            .ok_or(Error::Undefined("indeterminate parser value"))
    }
}
#[derive(Clone, Debug)]
pub struct Token {
    pub major: u8,
    pub value: Semantic,
}
#[derive(Clone)]
struct Entry {
    state: u8,
    major: u8,
    value: Semantic,
}
pub struct Parser {
    stack: Vec<Entry>,
    errors: i32,
}
impl Parser {
    pub fn new() -> Result<Self> {
        let mut stack = Vec::new();
        stack.try_reserve_exact(100).map_err(|_| Error::Alloc)?;
        stack.push(Entry {
            state: 0,
            major: 0,
            value: Semantic::blank(),
        });
        Ok(Self { stack, errors: -1 })
    }
    /// ParseInit resets the supplied storage without allocating or touching the
    /// evaluator target that previous Parse calls stored in the native struct.
    pub fn init(&mut self) -> Result<()> {
        self.stack.truncate(1);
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
        self.stack.truncate(1);
    }
    pub fn fallback(_token: i32) -> i32 {
        0
    }
    fn top(&self) -> Result<&Entry> {
        self.stack
            .last()
            .ok_or(Error::Undefined("empty parser stack"))
    }
    fn shift_action(token: u8, state: u8) -> Result<u8> {
        if state > 17 {
            return Ok(state);
        }
        let offset = usize::from(
            *YY_SHIFT_OFST
                .get(usize::from(state))
                .ok_or(Error::Undefined("parser shift state"))?,
        );
        let i = offset + usize::from(token);
        if YY_LOOKAHEAD.get(i) == Some(&token) {
            YY_ACTION
                .get(i)
                .copied()
                .ok_or(Error::Undefined("parser shift table"))
        } else {
            YY_DEFAULT
                .get(usize::from(state))
                .copied()
                .ok_or(Error::Undefined("parser default state"))
        }
    }
    fn reduce_action(state: u8, token: u8) -> Result<u8> {
        let offset = *YY_REDUCE_OFST
            .get(usize::from(state))
            .ok_or(Error::Undefined("parser reduce state"))?;
        let i = usize::try_from(offset + i16::from(token))
            .map_err(|_| Error::Undefined("parser reduce table"))?;
        if YY_LOOKAHEAD.get(i) != Some(&token) {
            return Err(Error::Undefined("parser reduce lookahead"));
        }
        YY_ACTION
            .get(i)
            .copied()
            .ok_or(Error::Undefined("parser reduce table"))
    }
    fn shift(&mut self, mut state: u8, token: Token) {
        if self.stack.len() == 100 {
            self.finalize();
            return;
        }
        if state > 17 {
            state += 20;
        }
        self.stack.push(Entry {
            state,
            major: token.major,
            value: token.value,
        });
    }
    fn reduce(
        &mut self,
        rule: usize,
        eval: &mut Option<&mut NumericEvaluator>,
        host: &mut dyn EvalHost,
    ) -> Result<u8> {
        let count = usize::try_from(
            -*YYRULEINFONRHS
                .get(rule)
                .ok_or(Error::Undefined("parser rule"))?,
        )
        .map_err(|_| Error::Undefined("parser rule length"))?;
        let start = self
            .stack
            .len()
            .checked_sub(count)
            .ok_or(Error::Undefined("parser stack underflow"))?;
        if start == 0 {
            return Err(Error::Undefined("parser stack underflow"));
        }
        let rhs = self
            .stack
            .get(start..)
            .ok_or(Error::Undefined("parser stack underflow"))?;
        let first = rhs.first().ok_or(Error::Undefined("empty parser rule"))?;
        let last = rhs.last().ok_or(Error::Undefined("empty parser rule"))?;
        let mut value = first.value.clone();
        match rule {
            0 => {
                let number = if first.value.valid {
                    first.value.n()?
                } else {
                    f64::NAN
                };
                target(eval)?.parse_set_result(number, host)?;
            }
            1 => target(eval)?.parse_set_result(f64::NAN, host)?,
            2 => {
                value.number = Some(first.value.n()?);
                value.valid = true;
            }
            3 => {
                value.number = Some(mul(first.value.n()?, last.value.n()?));
                value.valid = first.value.valid;
            }
            4 => {
                value.number = Some(f64::from_bits(last.value.n()?.to_bits() ^ (1 << 63)));
                value.valid = last.value.valid;
            }
            5 => {
                value.number = Some(last.value.n()?);
                value.valid = last.value.valid;
            }
            6 => {
                value.number = Some(target(eval)?.get_var(&name(&first.value.text)?));
                value.valid = true;
            }
            7 => {
                let number = last.value.n()?;
                target(eval)?.set_var(&name(&first.value.text)?, number)?;
                value.number = Some(number);
                value.valid = false;
            }
            8 => {
                value.number = Some(add(first.value.n()?, last.value.n()?));
                value.valid = last.value.valid;
            }
            9 => {
                value.number = Some(sub(first.value.n()?, last.value.n()?));
                value.valid = last.value.valid;
            }
            10 => {
                value.number = Some(mul(first.value.n()?, last.value.n()?));
                value.valid = last.value.valid;
            }
            11 => {
                let denominator = last.value.n()?;
                value.number = if denominator != 0.0 {
                    Some(div(first.value.n()?, denominator))
                } else {
                    target(eval)?.parse_error(b"Divide by zero");
                    None
                };
                value.valid = last.value.valid;
            }
            12 => {
                let middle = rhs.get(1).ok_or(Error::Undefined("parser rule length"))?;
                value.number = Some(middle.value.n()?);
                value.valid = middle.value.valid;
            }
            13..=16 => {}
            _ => return Err(Error::Undefined("parser rule")),
        }
        let lhs = *YYRULEINFOLHS
            .get(rule)
            .ok_or(Error::Undefined("parser rule"))?;
        let state = self
            .stack
            .get(start - 1)
            .ok_or(Error::Undefined("parser stack underflow"))?
            .state;
        let action = Self::reduce_action(state, lhs)?;
        self.stack.truncate(start);
        self.stack.push(Entry {
            state: action,
            major: lhs,
            value,
        });
        Ok(action)
    }
    pub fn feed(
        &mut self,
        token: Token,
        eval: &mut NumericEvaluator,
        host: &mut dyn EvalHost,
    ) -> Result<()> {
        self.feed_with_target(token, Some(eval), host)
    }
    pub fn feed_with_target(
        &mut self,
        token: Token,
        mut eval: Option<&mut NumericEvaluator>,
        host: &mut dyn EvalHost,
    ) -> Result<()> {
        if token.major > 12 {
            return Err(Error::Undefined("nonterminal parser input"));
        }
        let mut state = self.top()?.state;
        loop {
            let action = Self::shift_action(token.major, state)?;
            if action >= 48 {
                state = self.reduce(usize::from(action - 48), &mut eval, host)?;
            } else if action <= 44 {
                self.shift(action, token);
                self.errors = self
                    .errors
                    .checked_sub(1)
                    .ok_or(Error::Undefined("parser error count overflow"))?;
                break;
            } else if action == 46 {
                self.stack.pop();
                self.errors = -1;
                target(&mut eval)?.parse_ok();
                return Ok(());
            } else {
                if self.errors <= 0 {
                    target(&mut eval)?.parse_error(b"Syntax error");
                }
                self.errors = 3;
                if token.major == 0 {
                    self.finalize();
                    self.errors = -1;
                }
                break;
            }
        }
        Ok(())
    }
    /// Diagnostics of the actual parser struct's initialized state only. No
    /// uninitialized semantic text or doubles are exposed by this observation.
    pub fn states(&self) -> Vec<(u8, u8)> {
        self.stack.iter().map(|e| (e.state, e.major)).collect()
    }
}
fn target<'a>(eval: &'a mut Option<&mut NumericEvaluator>) -> Result<&'a mut NumericEvaluator> {
    eval.as_deref_mut()
        .ok_or(Error::Undefined("null evaluator callback"))
}
/// The fixed reference profile's sizeof(yyParser): 24-byte prefix, 100 56-byte
/// entries, and an 8-byte stack-end pointer. The native adapter asserts this ABI.
pub const ALLOCATION_BYTES: usize = 5632;
/// The source's malloc/free callback contract: unique writable storage or null,
/// followed by release of that same allocation. Logical handles retain identity;
/// the port does not fabricate native addresses or byte-level parser storage.
pub trait ParserAllocator {
    type Handle;
    fn malloc(&mut self, bytes: usize) -> Result<Option<Self::Handle>>;
    fn free(&mut self, handle: Self::Handle) -> Result<()>;
}
pub struct Allocation<H> {
    pub parser: Parser,
    handle: H,
}
pub fn parse_alloc<A: ParserAllocator>(memory: &mut A) -> Result<Option<Allocation<A::Handle>>> {
    let Some(handle) = memory.malloc(ALLOCATION_BYTES)? else {
        return Ok(None);
    };
    match Parser::new() {
        Ok(parser) => Ok(Some(Allocation { parser, handle })),
        Err(error) => {
            memory.free(handle)?;
            Err(error)
        }
    }
}
pub fn parse_free<A: ParserAllocator>(
    allocation: Option<Allocation<A::Handle>>,
    memory: &mut A,
) -> Result<()> {
    if let Some(mut allocation) = allocation {
        allocation.parser.finalize();
        memory.free(allocation.handle)?;
    }
    Ok(())
}
fn name(bytes: &[u8]) -> Result<WxString> {
    let end = bytes.iter().position(|&c| c == 0).unwrap_or(bytes.len());
    let bytes = bytes
        .get(..end)
        .ok_or(Error::Undefined("parser variable bytes"))?;
    if bytes.iter().any(|&c| c >= 128) {
        return Ok(WxString::new());
    }
    WxString::from_units(&bytes.iter().map(|&c| i32::from(c)).collect::<Vec<_>>())
        .map_err(|_| Error::Alloc)
}
fn selected(left: f64, right: f64, value: f64) -> f64 {
    if left.is_nan() {
        f64::from_bits(left.to_bits() | 0x0008_0000_0000_0000)
    } else if right.is_nan() {
        f64::from_bits(right.to_bits() | 0x0008_0000_0000_0000)
    } else if value.is_nan() {
        f64::from_bits(0xfff8_0000_0000_0000)
    } else {
        value
    }
}
pub(crate) fn add(a: f64, b: f64) -> f64 {
    selected(a, b, a + b)
}
pub(crate) fn sub(a: f64, b: f64) -> f64 {
    selected(a, b, a - b)
}
pub(crate) fn mul(a: f64, b: f64) -> f64 {
    selected(a, b, a * b)
}
pub(crate) fn div(a: f64, b: f64) -> f64 {
    selected(a, b, a / b)
}
