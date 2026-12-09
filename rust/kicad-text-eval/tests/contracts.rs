// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_text_eval::{units as u, values as v, *};
#[test]
fn context_destruction_clears_instead_of_restoring() {
    let mut runtime = ParserCallbacks::default();
    let outer = runtime.open(1);
    let inner = runtime.open(2);
    assert_eq!(runtime.active(), Some(2));
    drop(outer);
    assert_eq!(runtime.active(), None);
    let later = runtime.open(0);
    drop(inner);
    assert_eq!(runtime.active(), None);
    drop(later);
}
#[test]
fn tokens_preserve_byte_truncation_and_nul_boundary() {
    let mut b = vec![255; 1025];
    let a = Token::string(&b);
    assert_eq!(a.text().len(), 1023);
    b[17] = 0;
    assert_eq!(Token::string(&b).text(), &[255; 17]);
    let n = Token::number(f64::from_bits(0xfff0000000000056));
    assert_eq!(n.number.to_bits(), 0xfff0000000000056);
    assert_eq!(n.text(), b"");
}
#[test]
fn diagnostic_group_order_and_reset_are_observable() {
    let mut c = ErrorCollector::default();
    c.add_warning(b"first".to_vec());
    c.add_error(b"second\0".to_vec());
    c.add_syntax_error(-1, 3);
    assert_eq!(
        c.all_messages(),
        b"Error: second\0\nError: Syntax error in calculation expression\nWarning: first\n"
    );
    c.clear();
    assert!(!c.has_errors() && !c.has_warnings());
}
#[test]
fn result_access_cannot_confuse_error_and_value() {
    let ok = make_value(Value::String(b"error-looking text".to_vec()));
    let err = make_error::<Value>(b"failed".to_vec());
    assert!(ok.has_value() && !ok.has_error() && ok.get_error().is_err());
    assert!(err.has_error() && !err.has_value() && err.get_value().is_err());
    assert_eq!(err.get_error(), Ok(b"failed".as_slice()));
}
#[test]
fn units_keep_alias_priority_and_invalid_info() {
    assert_eq!(u::parse_unit(b"mil"), u::parse_unit(b"mils"));
    assert_eq!(u::unit_string(u::parse_unit(b"mils")), "mil");
    assert!(u::unit_info(u::INVALID).is_some());
    assert!(u::unit_info(u::Unit(-1)).is_none());
    assert_eq!(u::conversion_factor(u::Unit(0), u::Unit(2)), 1.0);
    assert_eq!(u::from_eda_units(u::EdaUnits(i32::MIN)), u::Unit(5));
}
#[test]
fn value_errors_precede_operator_errors_and_string_concat_is_bytes() {
    let bad = Value::String(b"bad\0".to_vec());
    assert_eq!(
        v::arithmetic(&bad, &Value::Number(0.0), b'/'),
        Err(b"Cannot convert 'bad\0' to number".to_vec())
    );
    assert_eq!(
        v::arithmetic(&Value::Number(1.0), &Value::Number(-0.0), b'%'),
        Err(b"Modulo by zero".to_vec())
    );
    assert_eq!(
        v::concat_strings(&bad, &Value::String(vec![255])),
        Value::String(b"bad\0\xff".to_vec())
    );
}
#[test]
fn document_retains_nulls_and_accept_forwards_custom_visitor() {
    let mut doc = Document::default();
    doc.add_node(None);
    let node = Node::calc(None);
    let mut calls = 0;
    let answer = node.accept(|n| {
        calls += 1;
        n.kind
    });
    assert_eq!(answer, NodeType::Calc);
    assert_eq!(calls, 1);
    doc.add_node(Some(node));
    assert_eq!(doc.iter().count(), 2);
    assert_eq!(doc.nodes().first(), Some(&None));
    assert!(!doc.has_errors());
}

#[test]
fn remainder_keeps_the_target_glibc_left_nan_priority() {
    let a = Value::Number(f64::from_bits(0x7ff0000000000056));
    let b = Value::Number(f64::from_bits(0xfff8000000001234));
    let got = v::arithmetic(&a, &b, b'%');
    assert!(matches!(got,Ok(Value::Number(n)) if n.to_bits()==0xfff8000000001234));
}

#[test]
fn fmt_ties_use_the_even_shortest_decimal_and_identity_keeps_snan_bits() {
    assert_eq!(
        v::to_string(&Value::Number(f64::from_bits(0x430c6bf526340002))),
        b"1000000000000000.2"
    );
    assert_eq!(
        v::to_string(&Value::Number(f64::from_bits(0xc30c6bf526340002))),
        b"-1000000000000000.2"
    );
    let n = f64::from_bits(0x7ff0000000000056);
    assert_eq!(
        u::convert_to_eda_units(n, b"mils", u::EdaUnits::MILS).to_bits(),
        n.to_bits()
    );
}
