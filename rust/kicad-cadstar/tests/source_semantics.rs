// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_cadstar::{model::State, observe_rule, parse_rule, string_to_long, Error, Parser};

#[test]
fn derived_pin_rule_replaces_the_base_action() -> Result<(), Error> {
    let mut state = State::default();
    parse_rule("EQUIVALENT_PIN", b"42", &mut state, true)?;
    assert_eq!(state.number, 0);
    assert_eq!(state.equivalent_pins, vec![42]);
    parse_rule("PINNUM", b"17", &mut state, true)?;
    assert_eq!(state.number, 17);
    Ok(())
}

#[test]
fn failed_alternatives_keep_actions_and_exception_rewinds_follow_operators() -> Result<(), Error> {
    let mut state = State::default();
    let result = observe_rule("PIN_LIST", b"1.0!I:2 2.3!", &mut state, true)?;
    assert_eq!(result.matched, None);
    assert_eq!(result.position, 8);
    assert_eq!(state.pins.len(), 1);
    assert_eq!(state.pin.identifier, 2);
    assert_eq!(state.pin.position.0, 3);
    let mut state = State::default();
    let result = observe_rule("GRAMMAR", b" garbage", &mut state, true)?;
    assert_eq!(result.position, 0);
    assert!(matches!(
        result.exception,
        Some(Error::Parse { position: 1, .. })
    ));
    Ok(())
}

#[test]
fn duplicate_value_returns_completed_parts_and_original_diagnostic() -> Result<(), Error> {
    let result =
        Parser::new().read_content(b".First\nPCB\n.Second\nPCB\n*VALUE x\n*VALUE y\n.END\n")?;
    assert_eq!(result.model.parts.len(), 1);
    assert_eq!(
        result.model.parts.first().map(|p| p.name.as_slice()),
        Some(b"First".as_slice())
    );
    assert!(result
        .stderr
        .ends_with(b"PART_VALUE was already defined for this part!\n"));
    assert!(result.stdout.is_empty());
    Ok(())
}

#[test]
fn extraction_distinguishes_undefined_sentry_from_defined_failure() -> Result<(), Error> {
    assert!(matches!(string_to_long(b" \n\t"), Err(Error::Undefined(_))));
    for value in [b"-".as_slice(), b"invalid", b"+", b"\0"] {
        assert_eq!(string_to_long(value)?, 0);
    }
    assert_eq!(string_to_long(b"-92233720368547758089999 tail")?, i64::MIN);
    assert_eq!(string_to_long(b"92233720368547758089999")?, i64::MAX);
    assert_eq!(string_to_long(b" +0017tail")?, 17);
    Ok(())
}

#[test]
fn binary_strings_first_insert_and_disabled_actions_are_preserved() -> Result<(), Error> {
    let mut state = State::default();
    parse_rule(
        "PIN_NAMES_LIST",
        b"*PNM 1=First 1=Second\n",
        &mut state,
        true,
    )?;
    assert_eq!(
        state.part.pin_names.get(&1).map(Vec::as_slice),
        Some(b"First".as_slice())
    );
    parse_rule("PART_NAME", b"Na\0me\xff", &mut state, true)?;
    assert_eq!(state.part.name, b"Na\0me\xff");
    let before = state.clone();
    parse_rule("PART_NAME", b"Different", &mut state, false)?;
    assert_eq!(state, before);
    Ok(())
}

#[test]
fn header_limit_and_byte_columns() -> Result<(), Error> {
    assert!(Parser::new().check_content_header(b"#FORMAT 32\ngarbage")?);
    assert!(!Parser::new().check_content_header(b"garbage\n")?);
    assert_eq!(kicad_cadstar::position(b"\xff\r\n\xc3\xa9?", 5), (2, 3));
    assert!(matches!(
        Parser::new().read_content(&vec![b'x'; 65537]),
        Err(Error::Limit(_))
    ));
    Ok(())
}
