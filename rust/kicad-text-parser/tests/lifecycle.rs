// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_text_eval::{Document, ErrorCollector, Node, Token};
use kicad_text_parser::{
    parser::{AllocationHost, Parser, ALLOCATION_BYTES},
    Result,
};
#[derive(Default)]
struct Host {
    success: bool,
    requests: Vec<usize>,
    frees: usize,
}
impl AllocationHost for Host {
    fn allocate(&mut self, bytes: usize) -> bool {
        self.requests.push(bytes);
        self.success
    }
    fn free(&mut self) {
        self.frees += 1;
    }
}
#[test]
fn allocation_failure_and_null_free_preserve_callback_contract() -> Result<()> {
    let mut h = Host::default();
    assert!(Parser::allocate(&mut h)?.is_none());
    Parser::free(None, &mut h);
    assert_eq!(h.requests, vec![ALLOCATION_BYTES]);
    assert_eq!(h.frees, 0);
    h.success = true;
    let p = Parser::allocate(&mut h)?;
    assert!(p.is_some());
    Parser::free(p, &mut h);
    assert_eq!(h.frees, 1);
    Ok(())
}
#[test]
fn precedence_builds_original_ast_and_accept_can_be_reused() -> Result<()> {
    let mut p = Parser::new()?;
    let mut doc = None;
    // @{1+2*3}; reductions preserve the grammar's original order.
    for (code, n) in [
        (16, 0.0),
        (20, 1.0),
        (7, 0.0),
        (20, 2.0),
        (9, 0.0),
        (20, 3.0),
        (17, 0.0),
        (0, 0.0),
    ] {
        p.feed(code, Token::number(n), &mut doc, None)?;
    }
    let expected = Node::calc(Some(Node::bin_op(
        Some(Node::number(1.0)),
        b'+',
        Some(Node::bin_op(
            Some(Node::number(2.0)),
            b'*',
            Some(Node::number(3.0)),
        )),
    )));
    assert_eq!(
        doc.as_ref().map(|d| d.nodes()),
        Some([Some(expected)].as_slice())
    );
    assert_eq!(p.entries().len(), 1);
    assert_eq!(p.error_count(), -1);
    p.feed(0, Token::number(0.0), &mut doc, None)?;
    assert_eq!(doc.as_ref().map(|d| d.nodes().len()), Some(0));
    Ok(())
}
#[test]
fn finalize_preserves_suppression_but_init_resets_it() -> Result<()> {
    let mut p = Parser::new()?;
    let mut doc = None;
    let mut c = ErrorCollector::default();
    p.feed(1, Token::number(0.0), &mut doc, Some(&mut c))?;
    assert_eq!(p.error_count(), 3);
    assert_eq!(c.errors().len(), 1);
    p.finalize();
    assert_eq!(p.error_count(), 3);
    assert_eq!(p.entries().len(), 1);
    p.feed(1, Token::number(0.0), &mut doc, Some(&mut c))?;
    assert_eq!(c.errors().len(), 1);
    p.init()?;
    assert_eq!(p.error_count(), -1);
    p.feed(1, Token::number(0.0), &mut doc, Some(&mut c))?;
    assert_eq!(c.errors().len(), 2);
    Ok(())
}
#[test]
fn deferred_number_reduction_uses_current_output_and_collector() -> Result<()> {
    let mut p = Parser::new()?;
    let mut a = Some(Document::default());
    let mut b = None;
    p.feed(16, Token::number(0.0), &mut a, None)?;
    p.feed(20, Token::string(b"bad"), &mut a, None)?;
    let mut c = ErrorCollector::default();
    p.feed(17, Token::number(0.0), &mut b, Some(&mut c))?;
    assert_eq!(c.errors(), [b"Invalid number format: bad".to_vec()]);
    assert!(b.is_none());
    p.feed(0, Token::number(0.0), &mut b, None)?;
    assert_eq!(a.as_ref().map(|d| d.nodes().len()), Some(0));
    assert_eq!(
        b.as_ref().map(|d| d.nodes()),
        Some([Some(Node::calc(Some(Node::number(0.0))))].as_slice())
    );
    Ok(())
}
#[test]
fn overflow_clears_stack_without_diagnostic_and_parser_recovers() -> Result<()> {
    let mut p = Parser::new()?;
    let mut doc = None;
    let mut c = ErrorCollector::default();
    p.feed(16, Token::number(0.0), &mut doc, Some(&mut c))?;
    while p.entries().len() < 100 {
        p.feed(18, Token::number(0.0), &mut doc, Some(&mut c))?;
    }
    let before = p.error_count();
    p.feed(18, Token::number(0.0), &mut doc, Some(&mut c))?;
    assert_eq!(p.entries().len(), 1);
    assert_eq!(p.error_count(), before - 1);
    assert!(!c.has_errors());
    p.feed(15, Token::string(b"ok"), &mut doc, Some(&mut c))?;
    p.feed(0, Token::number(0.0), &mut doc, Some(&mut c))?;
    assert_eq!(
        doc.as_ref().map(|d| d.nodes()),
        Some([Some(Node::text(b"ok".to_vec()))].as_slice())
    );
    Ok(())
}
