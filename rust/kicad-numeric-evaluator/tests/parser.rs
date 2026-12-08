// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_common::numeric_format::{c_locale_snprintf50, NumericFormatHost, PrintFormat};
use kicad_numeric_evaluator::parser::*;
use kicad_numeric_evaluator::*;
struct Memory {
    success: bool,
    calls: Vec<usize>,
    frees: Vec<u32>,
}
impl ParserAllocator for Memory {
    type Handle = u32;
    fn malloc(&mut self, bytes: usize) -> Result<Option<u32>> {
        self.calls.push(bytes);
        Ok(self.success.then_some(73))
    }
    fn free(&mut self, handle: u32) -> Result<()> {
        self.frees.push(handle);
        Ok(())
    }
}
#[test]
fn supplied_allocation_and_release_preserve_identity_and_null_noop() -> Result<()> {
    for success in [false, true] {
        let mut memory = Memory {
            success,
            calls: vec![],
            frees: vec![],
        };
        let p = parse_alloc(&mut memory)?;
        assert_eq!(p.is_some(), success);
        assert_eq!(memory.calls, vec![5632]);
        parse_free(p, &mut memory)?;
        assert_eq!(memory.frees, if success { vec![73] } else { vec![] });
    }
    Ok(())
}
struct Host;
impl NumericFormatHost for Host {
    type Error = Error;
    fn snprintf50(&mut self, f: PrintFormat, n: f64) -> Result<Vec<u8>> {
        Ok(c_locale_snprintf50(f, n).into_bytes())
    }
}
impl EvalHost for Host {
    fn decimal_separator(&mut self) -> Result<u8> {
        Ok(b'.')
    }
    fn atof(&mut self, s: &[u8]) -> Result<f64> {
        Ok(core::str::from_utf8(s)
            .map_err(|_| Error::Undefined("utf8"))?
            .parse()
            .unwrap_or(0.0))
    }
}
#[test]
fn nullable_target_is_read_only_by_reached_callbacks() -> Result<()> {
    let mut p = Parser::new()?;
    p.feed_with_target(
        Token {
            major: 10,
            value: Semantic::token(2.0, true, vec![]),
        },
        None,
        &mut Host,
    )?;
    p.feed_with_target(
        Token {
            major: 4,
            value: Semantic::token(0.0, false, vec![]),
        },
        None,
        &mut Host,
    )?;
    p.feed_with_target(
        Token {
            major: 10,
            value: Semantic::token(3.0, true, vec![]),
        },
        None,
        &mut Host,
    )?;
    p.finalize();
    p.init()?;
    assert_eq!(p.states(), vec![(0, 0)]);
    assert_eq!(
        p.feed_with_target(
            Token {
                major: 12,
                value: Semantic::token(0.0, false, vec![])
            },
            None,
            &mut Host
        ),
        Err(Error::Undefined("null evaluator callback"))
    );
    Ok(())
}
